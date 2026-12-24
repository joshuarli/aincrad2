//! The climb: a floor's labyrinth as a chain of levels with the boss that bars the way
//! in, and what the ground of a place is. A `labyrinth` is written under the floor it is
//! of and lists its levels in the order they are climbed; a `ground` is named for the
//! place it is the ground of.

use super::*;
use a2_base::ids::*;

pub(super) fn owns(category:&str)->bool {matches!(category,"labyrinth"|"ground")}
/// Whether a field of one of these may be written more than once.
pub(super) fn repeated(category:&str,field:&str)->bool {matches!((category,field),("labyrinth","level")|("ground","is"))}

/// A declaration of one name and no properties.
fn named(source:&SourceNode)->Result<String> {
    if source.node.entries().len()!=1 || source.node.entries()[0].name().is_some() {return Err(source.error(format!("{} takes one name and no properties",source.category())));}
    Ok(source.name()?.to_owned())
}
/// A field of `node` written exactly once, with one string and nothing else.
fn word<'a>(source:&SourceNode,node:&'a Node,name:&str)->Result<&'a str> {
    let mut found=children(node).iter().filter(|child|child.name()==name);
    let first=found.next().ok_or_else(||source.error(format!("missing string {name}")))?;
    if found.next().is_some() {return Err(source.error(format!("duplicate field {name}")));}
    if first.entries().len()!=1 || first.children().is_some() {return Err(source.error(format!("{name} takes one string")));}
    string(first,0).filter(|text|!text.is_empty()).ok_or_else(||source.error(format!("{name} takes one string")))
}
fn id(source:&SourceNode,ids:&Ids,category:&str,name:&str)->Result<u16> {
    ids.values.get(&(category.to_owned(),name.to_owned())).copied().ok_or_else(||source.error(format!("unknown {category} {name}")))
}

pub(super) fn compile(source:&SourceNode,ids:&Ids,pack:&mut Content)->Result<()> {
    let name=named(source)?;
    match source.category() {
        "labyrinth"=>{
            check_fields(source,&source.node,&["entrance","level"],&[])?;
            let entrance=EdgeId(id(source,ids,"edge",word(source,&source.node,"entrance")?)?);
            let mut levels=Vec::new();
            for level in children(&source.node).iter().filter(|child|child.name()=="level") {
                check_fields(source,level,&["describe","holds"],&["stair","difficulty","barred-by"])?;
                let place=string(level,0).filter(|_|level.entries().iter().filter(|entry|entry.name().is_none()).count()==1).ok_or_else(||source.error("level names one location"))?;
                let said=|property:&str|level.prop(property).map(|value|value.as_string().ok_or_else(||source.error(format!("level {place}: {property} is a name")))).transpose();
                let stair=said("stair")?.ok_or_else(||source.error(format!("level {place} requires stair=")))?;
                let stair_difficulty=level.prop("difficulty").and_then(|value|value.as_integer()).and_then(|found|u16::try_from(found).ok()).ok_or_else(||source.error(format!("level {place} requires difficulty=, a whole number")))?;
                levels.push(LevelDef {location:LocationId(id(source,ids,"location",place)?),stair:EdgeId(id(source,ids,"edge",stair)?),stair_difficulty,
                    barred_by:said("barred-by")?.map(|boss|id(source,ids,"boss",boss).map(BossId)).transpose()?,describe:word(source,level,"describe")?.to_owned(),holds:word(source,level,"holds")?.to_owned()});
            }
            // The floor is the one the file is written under, which whoever read the files knows.
            pack.labyrinths.push(LabyrinthDef {name,floor:0,entrance,levels});
        }
        "ground"=>{
            check_fields(source,&source.node,&["is","note"],&[])?;
            let mut ground=Vec::new();
            for child in children(&source.node).iter().filter(|child|child.name()=="is") {
                let spelled=string(child,0).filter(|_|child.entries().len()==1 && child.children().is_none()).ok_or_else(||source.error("is takes one string"))?;
                let known=Ground::parse(spelled).ok_or_else(||source.error(format!("unknown ground {spelled}")))?;
                if ground.contains(&known) {return Err(source.error(format!("ground {name} is {spelled} twice")));}
                ground.push(known);
            }
            if ground.is_empty() {return Err(source.error(format!("ground {name} says what it is at least once, in is")));}
            let note=if field(&source.node,"note").is_some() {word(source,&source.node,"note")?.to_owned()} else {String::new()};
            pack.grounds.push(GroundDef {location:LocationId(id(source,ids,"location",&name)?),ground,note});
        }
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

/// Says which floor each labyrinth is of: the one whose directory it is written under.
pub(super) fn place(placed:&[(u8,SourceNode)],pack:&mut Content)->Result<()> {
    for (floor,source) in placed.iter().filter(|(_,source)|source.category()=="labyrinth") {
        let name=source.name()?;
        pack.labyrinths.iter_mut().find(|def|def.name==name).expect("compiled labyrinth").floor=*floor;
    }
    Ok(())
}

/// What the chain says of the rest of the pack once every table is full: its levels are
/// labyrinth places joined in their order by their stairs, the last stair ends in a boss
/// room, the way gets no easier to find, and a boss bars one way.
pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let called=|location:LocationId|pack.locations[location.index()].name.as_str();
    let joins=|edge:EdgeId,a:LocationId,b:LocationId|{let edge=&pack.edges[edge.index()];(edge.from==a && edge.to==b) || (edge.from==b && edge.to==a)};
    let mut barring:Vec<BossId>=Vec::new();
    for source in nodes.iter().filter(|source|source.category()=="labyrinth") {
        let name=source.name()?;
        let (at,def)=pack.labyrinths.iter().enumerate().find(|(_,def)|def.name==name).expect("compiled labyrinth");
        let refuse=|message:String|Err(source.error(format!("labyrinth {name}: {message}")));
        if def.floor==0 {return refuse("it is written under no floor: a labyrinth is its floor's, in floors/<number>/".into());}
        if pack.labyrinths[..at].iter().any(|earlier|earlier.floor==def.floor) {return refuse(format!("floor {} already has a labyrinth",def.floor));}
        let Some(first)=def.levels.first() else {return refuse("it has no level".into());};
        let entrance=&pack.edges[def.entrance.index()];
        let outside=if entrance.from==first.location {entrance.to} else if entrance.to==first.location {entrance.from} else {return refuse(format!("its entrance does not lead to its first level, {}",called(first.location)));};
        if def.levels.iter().any(|level|level.location==outside) || pack.locations[outside.index()].kind==LocationKind::Boss {return refuse(format!("its entrance comes from {}, which is not the country outside it",called(outside)));}
        for (order,level) in def.levels.iter().enumerate() {
            let place=called(level.location);
            if pack.locations[level.location.index()].kind!=LocationKind::Labyrinth {return refuse(format!("its level {place} is not a place of kind labyrinth"));}
            if pack.labyrinths[..at].iter().flat_map(|earlier|&earlier.levels).chain(&def.levels[..order]).any(|earlier|earlier.location==level.location) {return refuse(format!("{place} is a level twice"));}
            match def.levels.get(order+1) {
                Some(next)=>{
                    if !joins(level.stair,level.location,next.location) {return refuse(format!("the stair of {place} does not join it to the next level, {}",called(next.location)));}
                    if next.stair_difficulty<level.stair_difficulty {return refuse(format!("the stair of {} is easier to find than the one before it",called(next.location)));}
                }
                None=>{
                    let stair=&pack.edges[level.stair.index()];
                    let room=if stair.from==level.location {stair.to} else if stair.to==level.location {stair.from} else {return refuse(format!("the stair of its last level, {place}, does not leave it"));};
                    if pack.locations[room.index()].kind!=LocationKind::Boss {return refuse(format!("the stair of its last level, {place}, ends in {}, which is not a boss room",called(room)));}
                }
            }
            if let Some(boss)=level.barred_by {
                if barring.contains(&boss) {return refuse(format!("{} bars more than one way",pack.bosses[boss.index()].name));}
                barring.push(boss);
            }
        }
        // A floor with a labyrinth has all of it in the chain, or part of the tower could be reached by no stair anyone can find.
        if let Some(floor)=pack.floors.iter().find(|floor|floor.number==def.floor) && let Some(stray)=floor.locations.iter().find(|location|pack.locations[location.index()].kind==LocationKind::Labyrinth && !def.levels.iter().any(|level|level.location==**location)) {
            return refuse(format!("{} is a labyrinth place of floor {} and no level of it",called(*stray),def.floor));
        }
    }
    for source in nodes.iter().filter(|source|source.category()=="ground") {
        let name=source.name()?;
        if pack.grounds.iter().filter(|def|called(def.location)==name).count()!=1 {return Err(source.error(format!("ground {name} is written twice")));}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    #[test]
    fn shipped_dungeons_have_half_depth_and_keep_their_guarded_boss_routes() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let pack=crate::compile(&root).unwrap();
        assert_eq!(pack.floors.len(),10);
        let first=&pack.floors[0];
        let tiers:Vec<_>=first.locations.iter().copied().filter(|location|pack.locations[location.index()].kind==LocationKind::Labyrinth).collect();
        assert_eq!(tiers.iter().map(|location|pack.locations[location.index()].name.as_str()).collect::<Vec<_>>(),["Town Watch Beat","Burrow Depths"]);
        let first_boss=pack.bosses[first.boss.unwrap().index()].location;
        for pair in tiers.windows(2).chain(std::slice::from_ref(&[tiers[1],first_boss]).iter().map(|pair|&pair[..])) {
            let ways:Vec<_>=pack.edges.iter().filter(|edge|(edge.from==pair[0]&&edge.to==pair[1])||(edge.from==pair[1]&&edge.to==pair[0])).collect();
            assert_eq!(ways.len(),1);
            assert!(ways[0].hidden&&(1001..2000).contains(&ways[0].difficulty),"the first floor's ways have to be found too");
        }
        for floor in &pack.floors[1..] {
            let labyrinth=pack.labyrinth(floor.number).unwrap();
            assert_eq!(labyrinth.levels.len(),3,"floor {}",floor.number);
            assert_eq!(floor.locations.iter().filter(|location|pack.locations[location.index()].kind==LocationKind::Labyrinth).count(),3);
            let guard=labyrinth.levels[0].barred_by.unwrap();
            assert!(pack.bosses[guard.index()].field);
            assert_eq!(pack.edges[labyrinth.entrance.index()].opens,a2_content::Opens::Fallen(guard));
            assert_eq!(pack.bars(guard),Some(labyrinth.entrance));
            for (order,level) in labyrinth.levels.iter().enumerate() {
                let destination=labyrinth.levels.get(order+1).map_or(pack.bosses[floor.boss.unwrap().index()].location,|next|next.location);
                let stair=&pack.edges[level.stair.index()];
                assert!((stair.from==level.location&&stair.to==destination)||(stair.to==level.location&&stair.from==destination),"floor {} stair {}",floor.number,order+1);
                assert!(stair.hidden,"the way up a labyrinth has to be found");
                assert_eq!(stair.difficulty,1000+level.stair_difficulty,"floor {} stair {} takes the searching the chain says it does",floor.number,order+1);
                assert!((1001..2000).contains(&stair.difficulty),"and nobody finds it who has never searched, nor is it past finding");
            }
        }
        let battle=crate::battle::compile_battle(&root).unwrap();
        crate::battle::check_bridge(&pack,&battle).unwrap();
        crate::battle::text::compile_text(&root,&battle).unwrap();
        crate::codex::compile(&root,&pack).unwrap();
        crate::story::compile(&root,&[],&pack).unwrap();
    }

    #[test]
    fn an_explicitly_quiet_labyrinth_level_has_no_encounter_table_or_spawn_pool() {
        let fixture=Fixture::new();
        fixture.replace("world.kdl","    encounters-per-hour 2\n    spawn-pool 70\n    respawn-per-hour 3\n    encounter-table \"Town Watch Beat\"\n","    encounters-per-hour 0\n    spawn-pool 0\n    respawn-per-hour 0\n");
        let pack=crate::compile(&fixture.dir).unwrap();
        let place=pack.locations.iter().find(|location|location.name=="Town Watch Beat").unwrap();
        assert_eq!((place.kind,place.safe,place.encounter_table,place.encounters_per_hour,place.spawn_pool,place.respawn_per_hour),(LocationKind::Labyrinth,false,None,0,0,0));
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap(),pack);
    }

    const FILE:&str="floors/1/labyrinth.kdl";
    /// The first floor's four tiers as a chain, entered from Tolbana, the second barred by a boss of its own.
    const CHAIN:&str="pattern \"Chain and Hook\" {\n}\nboss \"Rusk the Chain Captain\" {\n    location \"Town Watch Beat\"\n    sentinel \"Ruin Kobold Sentry\"\n    reward \"Anneal Blade\"\n    recommended-power 400\n    xp 300\n    col 400\n    raid-min-level 1\n    raid-min-size 1\n    phase 1 below-hp=1000 pattern=\"Chain and Hook\" hp=900\n}\nlabyrinth \"Town Watch Beat\" {\n    entrance \"route-7\"\n    level \"Town Watch Beat\" stair=\"route-8\" difficulty=240 {\n        describe \"Patrolled streets.\"\n        holds \"A cellar.\"\n    }\n    level \"Kobold Warrens\" stair=\"route-9\" difficulty=280 barred-by=\"Rusk the Chain Captain\" {\n        describe \"Low tunnels.\"\n        holds \"A forge.\"\n    }\n    level \"Sunken Spider Den\" stair=\"route-10\" difficulty=320 {\n        describe \"Black water.\"\n        holds \"A ledge.\"\n    }\n    level \"Burrow Depths\" stair=\"route-11\" difficulty=360 {\n        describe \"Deep burrows.\"\n        holds \"A door.\"\n    }\n}\nground \"Sunken Spider Den\" {\n    is \"dark\"\n    is \"loose-footing\"\n    note \"Half flooded.\"\n}\nground \"East Hills\" {\n    is \"heights\"\n}\n";

    fn four_tier_fixture()->Fixture {
        let fixture=Fixture::new();
        let path=fixture.dir.join("floors/1/world.kdl");
        let world=std::fs::read_to_string(&path).unwrap().replacen("to \"Burrow Depths\"","to \"Kobold Warrens\"",1);
        std::fs::write(path,world.replacen("location \"Burrow Depths\"",&format!("{LEGACY_TIERS}\nlocation \"Burrow Depths\""),1)).unwrap();
        fixture
    }

    const LEGACY_TIERS:&str=r#"location "Kobold Warrens" {
    kind "labyrinth"
    safe #false
    level-min 2
    level-max 3
    inn-price 0
    encounters-per-hour 2
    spawn-pool 60
    respawn-per-hour 3
    encounter-table "Kobold Warrens"
}
location "Sunken Spider Den" {
    kind "labyrinth"
    safe #false
    level-min 2
    level-max 3
    inn-price 0
    encounters-per-hour 2
    spawn-pool 50
    respawn-per-hour 3
    encounter-table "Sunken Spider Den"
}
edge "route-9" {
    from "Kobold Warrens"
    to "Sunken Spider Den"
    minutes 30
    hidden #false
    encounter-rate 1
}
edge "route-10" {
    from "Sunken Spider Den"
    to "Burrow Depths"
    minutes 30
    hidden #false
    encounter-rate 1
}
encounter-table "Kobold Warrens" {
    group "Ruin Kobold Guard" count=1 weight=85
    group "Ruin Kobold Guard" count=2 weight=15
}
encounter-table "Sunken Spider Den" {
    group "Ruin Kobold Trooper" count=1 weight=85
    group "Ruin Kobold Trooper" count=2 weight=15
}
"#;

    fn written(fixture:&Fixture,text:&str) {std::fs::create_dir_all(fixture.dir.join("floors/1")).unwrap();std::fs::write(fixture.dir.join(FILE),text).unwrap();}

    #[test]
    fn a_chain_of_levels_a_barring_boss_and_the_ground_are_read_and_the_floor_keeps_its_own_boss() {
        let fixture=four_tier_fixture();
        let before=crate::compile(&fixture.dir).unwrap();
        assert!(before.labyrinths.is_empty() && before.grounds.is_empty(),"the parser fixture starts without a labyrinth declaration or ground");
        written(&fixture,CHAIN);
        let pack=crate::compile(&fixture.dir).unwrap();
        let place=|name:&str|pack.locations.iter().find(|def|def.name==name).unwrap().id;
        let edge=|name:&str|{let lock=std::fs::read_to_string(fixture.root.join("ids.lock")).unwrap();EdgeId(lock.lines().find_map(|line|line.strip_prefix(&format!("edge {name:?} "))).unwrap().parse().unwrap())};
        let boss=|name:&str|pack.bosses.iter().find(|def|def.name==name).unwrap().id;
        let [tower]=&pack.labyrinths[..] else {panic!("one labyrinth")};
        assert_eq!((tower.name.as_str(),tower.floor,tower.entrance),("Town Watch Beat",1,edge("route-7")));
        assert_eq!(tower.levels.iter().map(|level|(level.location,level.stair,level.stair_difficulty,level.barred_by)).collect::<Vec<_>>(),[
            (place("Town Watch Beat"),edge("route-8"),240,None),(place("Kobold Warrens"),edge("route-9"),280,Some(boss("Rusk the Chain Captain"))),
            (place("Sunken Spider Den"),edge("route-10"),320,None),(place("Burrow Depths"),edge("route-11"),360,None)]);
        assert_eq!((tower.levels[2].describe.as_str(),tower.levels[2].holds.as_str()),("Black water.","A ledge."));
        // The captain bars the stair down from the level he holds, and the floor is still Illfang's to complete.
        assert_eq!(pack.bars(boss("Rusk the Chain Captain")),Some(edge("route-8")));
        assert_eq!(pack.barred_by(edge("route-8")),Some(boss("Rusk the Chain Captain")));
        assert_eq!(pack.floors[0].boss,Some(boss("Illfang the Kobold Lord")));
        assert_eq!(pack.ground(place("Sunken Spider Den")),[Ground::Dark,Ground::LooseFooting]);
        assert_eq!((pack.ground(place("East Hills")),pack.ground(place("Tolbana"))),(&[Ground::Heights][..],&[][..]));
        assert_eq!(pack.grounds[0].note,"Half flooded.");
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        // A fear is of ground as it is of a kind of place, in the one field: the shipped fears of heights and of the dark.
        let fear=|name:&str|pack.traits.iter().find(|def|def.name==name).unwrap();
        let (heights,dark)=(fear("afraid-of-heights"),fear("afraid-of-dark-places"));
        assert!(matches!(&heights.about,TraitAbout::Feared(feared) if feared.ground==[Ground::Heights] && feared.places.is_empty()));
        assert!(matches!(&dark.about,TraitAbout::Feared(feared) if feared.ground==[Ground::Dark] && feared.places==[LocationKind::Labyrinth,LocationKind::Boss]));
        assert_eq!((pack.fear_at([(heights.id,3)].into_iter(),place("East Hills")),pack.fear_at([(heights.id,3)].into_iter(),place("West Field"))),(3,0));
        assert_eq!((pack.fear_at([(dark.id,2)].into_iter(),place("Kobold Warrens")),pack.fear_at([(dark.id,2)].into_iter(),place("East Hills"))),(2,0));
    }

    #[test]
    fn a_chain_that_could_not_be_climbed_is_refused_where_it_is_written() {
        for (from,to,message) in [
            ("    entrance \"route-7\"\n","","missing string entrance"),
            ("entrance \"route-7\"","entrance \"route-9\"","its entrance does not lead to its first level, Town Watch Beat"),
            ("entrance \"route-7\"","entrance \"route-8\"","its entrance comes from Kobold Warrens, which is not the country outside it"),
            ("stair=\"route-9\" difficulty=280","stair=\"route-10\" difficulty=280","the stair of Kobold Warrens does not join it to the next level, Sunken Spider Den"),
            ("stair=\"route-11\" difficulty=360","stair=\"route-10\" difficulty=360","the stair of its last level, Burrow Depths, ends in Sunken Spider Den, which is not a boss room"),
            ("difficulty=320","difficulty=270","the stair of Sunken Spider Den is easier to find than the one before it"),
            (" difficulty=320","","level Sunken Spider Den requires difficulty="),
            ("stair=\"route-10\" ","","level Sunken Spider Den requires stair="),
            ("level \"Sunken Spider Den\"","level \"Horunka\"","the stair of Kobold Warrens does not join it to the next level, Horunka"),
            ("    level \"Burrow Depths\" stair=\"route-11\" difficulty=360 {\n        describe \"Deep burrows.\"\n        holds \"A door.\"\n    }\n","","the stair of its last level, Sunken Spider Den, ends in Burrow Depths, which is not a boss room"),
            ("stair=\"route-10\" difficulty=320 {","stair=\"route-10\" difficulty=320 barred-by=\"Rusk the Chain Captain\" {","Rusk the Chain Captain bars more than one way"),
            ("barred-by=\"Rusk the Chain Captain\"","barred-by=\"Rusk\"","unknown boss Rusk"),
            ("        holds \"A ledge.\"\n","","missing string holds"),
            ("        holds \"A ledge.\"\n","        holds \"A ledge.\"\n        trap \"deadfall\"\n","unknown field trap"),
            ("    is \"dark\"\n    is \"loose-footing\"\n","","ground Sunken Spider Den says what it is at least once"),
            ("is \"loose-footing\"","is \"dark\"","ground Sunken Spider Den is dark twice"),
            ("is \"loose-footing\"","is \"boggy\"","unknown ground boggy"),
            ("ground \"East Hills\"","ground \"East Ridge\"","unknown location East Ridge"),
            ("ground \"East Hills\" {\n    is \"heights\"\n}\n","ground \"East Hills\" {\n    is \"heights\"\n}\nlabyrinth \"Second Tower\" {\n    entrance \"route-7\"\n    level \"Town Watch Beat\" stair=\"route-8\" difficulty=1 {\n        describe \"D\"\n        holds \"H\"\n    }\n}\n","floor 1 already has a labyrinth"),
        ] {
            let fixture=four_tier_fixture();
            assert!(CHAIN.contains(from),"{from}");
            written(&fixture,&CHAIN.replacen(from,to,1));
            let error=crate::compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(message)&&error.contains(FILE),"{message}: {error}");
        }
        // Without the chain to say which boss bars the way, a floor with two bosses does not say which completes it.
        let fixture=four_tier_fixture();
        written(&fixture,&CHAIN.replacen(" barred-by=\"Rusk the Chain Captain\"","",1));
        let error=crate::compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("floor 1 already has a boss; only one boss's fall completes a floor"),"{error}");
        // Written outside every floor, a labyrinth is nobody's.
        let fixture=four_tier_fixture();
        std::fs::write(fixture.dir.join("rules/world/labyrinth.kdl"),CHAIN).unwrap();
        let error=crate::compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("it is written under no floor"),"{error}");
    }
}

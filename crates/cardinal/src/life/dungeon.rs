//! What waits in a place beyond its creatures: the kinds of trap and the traps set, the
//! hidden rooms, the kinds of chance event with where each can happen, and the one block
//! of numbers traps and rooms run on.

use super::*;
use a2_content::{ChanceAt, ChanceDef, ChanceKind, DungeonRules, HiddenRoomDef, RoomHolds, TrapDef, TrapKind, TrapKindDef};

/// The categories whose declarations get ids of their own: a trap and a hidden room.
pub(super) const NAMED:&[&str]=&["trap","hidden-room"];
/// The categories named for what they say more about: a kind of trap, a kind of chance
/// event, a place by what chance can bring there, and the one block of rules.
pub(super) const KEYED:&[&str]=&["trap-kind","chance","chance-at","dungeon"];
/// The one name the rules block is written under.
const RULES:&str="rules";

const WHOLE:Is=Is::Whole;
const TRAP_KIND:&[Field]=&[req("title",T),req("describe",T),req("disarm",W),req("harm",W),opt("fatigue",W),opt("condition",T),opt("wound",&[]).with(&[("part",Is::Text,true),("wound",Is::Text,true)]),opt("brings",W)];
const TRAP:&[Field]=&[req("location",T),req("kind",T),req("difficulty",W),req("describe",T)];
const HIDDEN_ROOM:&[Field]=&[req("location",T),req("difficulty",W),req("describe",T),
    opt("cache",&[]).with(&[("col",WHOLE,true),("item",Is::Text,false)]),opt("rest",&[]),opt("quiet",&[]),opt("lair",T).with(&[("count",WHOLE,true)])];
const CHANCE:&[Field]=&[req("describe",T),req("amount",W)];
const CHANCE_AT:&[Field]=&[many("happens",T).with(&[("odds",WHOLE,true)])];
const DUNGEON:&[Field]=&[req("notice",&[]).with(&[("walking",WHOLE,true),("searching",WHOLE,true)]),req("rearm-minutes",W),req("rest",&[]).with(&[("heals",WHOLE,true),("eases",WHOLE,true)]),req("practice",W)];

pub(super) fn shape(category:&str)->Option<&'static [Field]> {Some(match category {"trap-kind"=>TRAP_KIND,"trap"=>TRAP,"hidden-room"=>HIDDEN_ROOM,"chance"=>CHANCE,"chance-at"=>CHANCE_AT,"dungeon"=>DUNGEON,_=>return None})}
pub(super) fn owns(category:&str)->bool {NAMED.contains(&category) || KEYED.contains(&category)}

pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    let source=d.source;
    let permille=|field:&str,found:u16|if found>1000 {Err(source.error(format!("{field} must be 0..1000")))}else{Ok(found)};
    match source.category() {
        "trap-kind"=>{
            let kind=d.listed("kind of trap",name,TrapKind::parse)?;
            if pack.trap_kinds.iter().any(|def|def.kind==kind) {return Err(source.error(format!("trap-kind {name} is written twice")));}
            let wound=d.one("wound").map(|node|{let said=|prop:&str|node.prop(prop).and_then(|value|value.as_string()).expect(CHECKED).to_owned();(said("part"),said("wound"))});
            let brings:u8=d.opt_whole("brings")?.unwrap_or(0);
            if brings>4 {return Err(source.error("brings is at most 4 groups"));}
            pack.trap_kinds.push(TrapKindDef {kind,title:d.text("title"),describe:d.text("describe"),disarm:permille("disarm",d.whole("disarm")?)?,harm:permille("harm",d.whole("harm")?)?,
                fatigue:permille("fatigue",d.opt_whole("fatigue")?.unwrap_or(0))?,condition:d.opt_text("condition").map(|condition|d.condition(&condition)).transpose()?,wound,brings});
        }
        "trap"=>pack.traps.push(TrapDef {id:TrapId(d.own()?),name:name.to_owned(),location:d.location("location")?,kind:d.listed("kind of trap",&d.text("kind"),TrapKind::parse)?,difficulty:d.whole("difficulty")?,describe:d.text("describe")}),
        "hidden-room"=>{
            let held:Vec<&str>=["cache","rest","lair","quiet"].into_iter().filter(|field|d.one(field).is_some()).collect();
            let holds=match held[..] {
                []=>RoomHolds::Nothing,
                ["cache"]=>{let node=d.one("cache").expect(CHECKED);RoomHolds::Cache {col:d.need(node,"col")?,item:node.prop("item").map(|item|d.item(item.as_string().expect(CHECKED))).transpose()?}},
                ["rest"]=>RoomHolds::Rest,
                ["quiet"]=>RoomHolds::Quiet,
                ["lair"]=>{
                    let node=d.one("lair").expect(CHECKED);let count:u16=d.need(node,"count")?;
                    if count==0 {return Err(source.error("a lair holds at least one creature"));}
                    RoomHolds::Lair {monster:MonsterId(d.id("monster",value(node,0))?),count}
                },
                _=>return Err(source.error("a hidden room holds one thing: a cache, a rest or a lair, or nothing")),
            };
            pack.hidden_rooms.push(HiddenRoomDef {id:RoomId(d.own()?),name:name.to_owned(),location:d.location("location")?,difficulty:d.whole("difficulty")?,holds,describe:d.text("describe")});
        }
        "chance"=>{
            let kind=d.listed("kind of chance event",name,ChanceKind::parse)?;
            if pack.chances.iter().any(|def|def.kind==kind) {return Err(source.error(format!("chance {name} is written twice")));}
            pack.chances.push(ChanceDef {kind,describe:d.text("describe"),amount:d.whole("amount")?});
        }
        "chance-at"=>{
            let location=LocationId(d.id("location",name)?);
            for node in d.all("happens") {
                let kind=d.listed("kind of chance event",value(node,0),ChanceKind::parse)?;
                if pack.chance_places.iter().any(|known|known.location==location && known.kind==kind) {return Err(source.error(format!("{} happens at {name} twice",kind.name())));}
                pack.chance_places.push(ChanceAt {location,kind,odds:permille("odds",d.need(node,"odds")?)?});
            }
        }
        "dungeon"=>{
            if name!=RULES || pack.dungeon!=DungeonRules::default() {return Err(source.error("a pack has one dungeon block, named rules"));}
            let (notice,rest)=(d.one("notice").expect(CHECKED),d.one("rest").expect(CHECKED));
            pack.dungeon=DungeonRules {notice_walking:d.need(notice,"walking")?,notice_searching:d.need(notice,"searching")?,rearm_minutes:d.whole("rearm-minutes")?,
                rest_heals:permille("rest heals",d.need(rest,"heals")?)?,rest_eases:permille("rest eases",d.need(rest,"eases")?)?,practice:d.whole("practice")?};
            if pack.dungeon.rearm_minutes==0 {return Err(source.error("rearm-minutes is at least 1"));}
        }
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

/// What the tables say of each other once all are full: a trap is of a kind the pack
/// describes and stands somewhere wild, as a hidden room does and a chance event's
/// places do; and a pack that sets traps or hides rooms says what they run on.
pub(super) fn validate(pack:&Content)->Result<()> {
    let wild=|location:LocationId|!pack.locations[location.index()].safe;
    let called=|location:LocationId|pack.locations[location.index()].name.as_str();
    let refuse=|message:String|Err(Error::new(message));
    for trap in &pack.traps {
        if pack.trap_kind(trap.kind).is_none() {return refuse(format!("trap {}: the pack says nothing of what a {} is; write trap-kind {:?}",trap.name,trap.kind.name(),trap.kind.name()));}
        if !wild(trap.location) {return refuse(format!("trap {} is set in {}, which is a safe place",trap.name,called(trap.location)));}
    }
    for room in &pack.hidden_rooms {
        if !wild(room.location) {return refuse(format!("hidden-room {} is off {}, which is a safe place",room.name,called(room.location)));}
        if room.difficulty>2000 {return refuse(format!("hidden-room {}: a difficulty past 2000 is found by nobody",room.name));}
    }
    for place in &pack.chance_places {
        if !wild(place.location) {return refuse(format!("chance-at {}: it is a safe place, where nothing comes by chance",called(place.location)));}
        if pack.chance(place.kind).is_none() {return refuse(format!("chance-at {}: the pack says nothing of what {} is; write chance {:?}",called(place.location),place.kind.name(),place.kind.name()));}
    }
    if (!pack.traps.is_empty() || !pack.hidden_rooms.is_empty()) && pack.dungeon==DungeonRules::default() {return refuse("the pack sets traps or hides rooms and has no dungeon \"rules\" block for them to run on".into());}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    const FLOOR:&str="floors/1/dungeon.kdl";
    const RULES:&str="rules/world/dungeon.kdl";
    fn rewritten(fixture:&Fixture,file:&str,change:impl Fn(String)->String) {let path=fixture.dir.join(file);let text=std::fs::read_to_string(&path).unwrap();std::fs::write(path,change(text)).unwrap();}

    #[test]
    fn the_shipped_first_floor_sets_its_traps_hides_its_rooms_and_says_what_each_kind_is() {
        let fixture=Fixture::new();
        let pack=crate::compile(&fixture.dir).unwrap();
        let place=|name:&str|pack.locations.iter().find(|def|def.name==name).unwrap().id;
        assert_eq!(pack.dungeon,DungeonRules {notice_walking:300,notice_searching:700,rearm_minutes:4320,rest_heals:250,rest_eases:300,practice:6});
        assert_eq!(pack.trap_kinds.iter().map(|def|(def.kind,def.disarm,def.harm,def.brings,def.wound.is_some(),def.condition.is_some())).collect::<Vec<_>>(),
            [(TrapKind::Pit,0,180,0,true,false),(TrapKind::Dart,350,90,0,true,false),(TrapKind::Snare,200,20,0,false,false),(TrapKind::Alarm,450,0,1,false,false),(TrapKind::Gas,550,60,0,false,true),(TrapKind::Charnel,300,0,0,false,false),(TrapKind::Idol,350,0,0,false,false),(TrapKind::Snuffer,250,0,0,false,false)]);
        // Ids are dense in source order, and each trap is where it was written.
        assert!(pack.traps.iter().enumerate().all(|(at,trap)|trap.id.index()==at) && pack.hidden_rooms.iter().enumerate().all(|(at,room)|room.id.index()==at));
        let first=&pack.traps[0];
        assert_eq!((first.name.as_str(),first.location,first.kind,first.difficulty),("hollow-vine-snare",place("Hidden Hollow"),TrapKind::Snare,200));
        assert_eq!(pack.traps_at(place("Burrow Depths")).map(|trap|(trap.kind,trap.difficulty)).collect::<Vec<_>>(),[(TrapKind::Snare,350),(TrapKind::Gas,400),(TrapKind::Pit,400),(TrapKind::Alarm,450),(TrapKind::Dart,450),(TrapKind::Idol,550),(TrapKind::Snuffer,550)]);
        let monster=|name:&str|pack.monsters.iter().find(|def|def.name==name).unwrap().id;
        assert_eq!(pack.hidden_rooms.iter().map(|room|(room.name.as_str(),room.location,room.difficulty,room.holds)).collect::<Vec<_>>(),
            [("dry-cistern",place("Town Watch Beat"),1100,RoomHolds::Rest),("silk-store",place("Burrow Depths"),1200,RoomHolds::Cache {col:400,item:None}),("old-guardroom",place("Burrow Depths"),1250,RoomHolds::Lair {monster:monster("Ruin Kobold Vanguard"),count:1}),("warren-window",place("Town Watch Beat"),300,RoomHolds::Quiet)]);
        assert_eq!(pack.chances.iter().map(|def|(def.kind,def.amount)).collect::<Vec<_>>(),[(ChanceKind::Stranger,120),(ChanceKind::Collapse,200),(ChanceKind::Spring,250),(ChanceKind::Cache,150),(ChanceKind::Meeting,0),(ChanceKind::Flooded,60)]);
        assert_eq!(pack.chance_places.iter().filter(|known|known.location==place("Burrow Depths")).map(|known|(known.kind,known.odds)).collect::<Vec<_>>(),[(ChanceKind::Collapse,40),(ChanceKind::Cache,25),(ChanceKind::Meeting,60),(ChanceKind::Spring,40),(ChanceKind::Stranger,30)]);
        // Where a trap is and where a room is are facts of the pack, each about its own kind of thing.
        for (name,about) in [("trap-set",a2_content::FactType::Trap),("hidden-room",a2_content::FactType::Room)] {
            let fact=pack.facts.iter().find(|def|def.name==name).unwrap();
            assert_eq!((fact.args.clone(),fact.truth.as_deref(),fact.price>0),(vec![about],Some(name),true));
        }
        // The wounds the kinds leave are wounds the battle rules have, on parts a person has.
        let battle=crate::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0;
        // The fixture is one floor against the whole battle pack, which has more to say of the two than this: only what it says of traps is asked.
        assert!(crate::battle::check_bridge(&pack,&battle).err().is_none_or(|error|!error.to_string().contains("trap-kind")));
    }

    #[test]
    fn what_a_floor_writes_of_its_dungeon_is_held_to_the_rules() {
        for (file,from,to,wrong) in [
            (FLOOR,"location \"Hidden Hollow\"\n    kind \"snare\"","location \"Tolbana\"\n    kind \"snare\"","is set in Tolbana, which is a safe place"),
            (FLOOR,"kind \"snare\"\n    difficulty 200","kind \"spikes\"\n    difficulty 200","unknown kind of trap spikes"),
            (FLOOR,"    rest\n","    rest\n    cache col=5\n","a hidden room holds one thing"),
            (FLOOR,"happens \"spring\" odds=40","happens \"spring\" odds=4000","odds must be 0..1000"),
            (FLOOR,"chance-at \"Burrow Depths\"","chance-at \"Tolbana\"","chance-at Tolbana: it is a safe place"),
            (RULES,"trap-kind \"gas\"","trap-kind \"pit\"","duplicate entity"),
            (RULES,"dungeon \"rules\"","dungeon \"numbers\"","a pack has one dungeon block, named rules"),
            (RULES,"wound part=\"left-leg\" wound=\"sprain\"","wound part=\"left-leg\"","wound requires wound="),
        ] {
            let fixture=Fixture::new();
            rewritten(&fixture,file,|text|{assert!(text.contains(from),"{from}");text.replacen(from,to,1)});
            let error=crate::compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(wrong),"{wrong}: {error}");
        }
        // A wound the battle rules do not have is caught where the two packs are held to each other.
        let fixture=Fixture::new();
        rewritten(&fixture,RULES,|text|text.replacen("wound=\"sprain\"","wound=\"splinter\"",1));
        let (pack,battle)=(crate::compile(&fixture.dir).unwrap(),crate::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0);
        assert!(crate::battle::check_bridge(&pack,&battle).unwrap_err().to_string().contains("trap-kind \"pit\" leaves a splinter, which is no wound of the battle rules"));
    }
}

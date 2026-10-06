//! Who a person is in a fight: the styles people fight in and who fights in each, and
//! what meeting a fear does. A `fighting-style` is tried in the order the pack declares
//! them; the one `fighting` block holds what fear costs.

use super::*;
use a2_base::ids::*;

pub(super) fn owns(category:&str)->bool {matches!(category,"fighting"|"fighting-style")}

/// A field written at most once, with one value and nothing else.
fn only<'a>(source:&'a SourceNode,name:&str)->Result<Option<&'a Node>> {
    let mut found=children(&source.node).iter().filter(|child|child.name()==name);
    let first=found.next();
    if found.next().is_some() {return Err(source.error(format!("duplicate field {name}")));}
    if let Some(node)=first && (node.entries().len()!=1 || node.entries()[0].name().is_some() || node.children().is_some()) {return Err(source.error(format!("{name} takes one value")));}
    Ok(first)
}
fn level(source:&SourceNode,node:&Node)->Result<u8> {
    let level=match node.prop("level") {None=>1,Some(value)=>value.as_integer().ok_or_else(||source.error("level must be an integer"))?};
    u8::try_from(level).ok().filter(|level|(1..=5).contains(level)).ok_or_else(||source.error("a level runs from 1 to 5"))
}
fn trait_id(source:&SourceNode,ids:&Ids,name:&str)->Result<TraitId> {
    ids.values.get(&("trait".to_owned(),name.to_owned())).copied().map(TraitId).ok_or_else(||source.error(format!("unknown trait {name}")))
}

pub(super) fn compile(source:&SourceNode,ids:&Ids,pack:&mut Content)->Result<()> {
    match source.category() {
        "fighting"=>{
            if !source.node.entries().is_empty() {return Err(source.error("fighting takes no name: a pack has one"));}
            check_fields(source,&source.node,&["afraid","feared-danger-per-level"],&[])?;
            let afraid=only(source,"afraid")?.map(|node|{
                let name=string(node,0).ok_or_else(||source.error("afraid names a condition"))?;
                ids.values.get(&("condition".to_owned(),name.to_owned())).copied().map(ConditionId).ok_or_else(||source.error(format!("unknown person condition {name}")))
            }).transpose()?;
            let per_level=only(source,"feared-danger-per-level")?.ok_or_else(||source.error("missing integer feared-danger-per-level"))?;
            let feared_danger_per_level=integer(per_level,0).and_then(|levels|u16::try_from(levels).ok()).ok_or_else(||source.error("feared-danger-per-level is a count of levels"))?;
            pack.fighting=FightingDef {afraid,feared_danger_per_level};
        }
        "fighting-style"=>{
            if source.node.entries().len()!=1 || source.node.entries()[0].name().is_some() {return Err(source.error("fighting-style takes one name and no properties"));}
            check_fields(source,&source.node,&["fights-as","temperament","holds","proficiency","slotted","carries"],&[])?;
            let fights_as=only(source,"fights-as")?.and_then(|node|string(node,0)).filter(|name|!name.is_empty()).ok_or_else(||source.error("missing string fights-as"))?.to_owned();
            let (mut needs,mut carries)=(Vec::new(),Vec::new());
            for child in children(&source.node) {
                if child.children().is_some() {return Err(source.error(format!("unexpected nested block in {}",child.name())));}
                let names=||child.entries().iter().filter(|entry|entry.name().is_none()).map(|entry|entry.value().as_string().ok_or_else(||source.error(format!("{} names traits",child.name())))).collect::<Result<Vec<&str>>>();
                let props=|allowed:&[&str]|match child.entries().iter().filter_map(|entry|entry.name()).find(|name|!allowed.contains(name)) {Some(name)=>Err(source.error(format!("unknown property {name} on {}",child.name()))),None=>Ok(())};
                match child.name() {
                    "temperament"=>{
                        props(&["end","level"])?;
                        let [axis]=names()?[..] else {return Err(source.error("temperament names one axis"));};
                        let end=match child.prop("end").and_then(|value|value.as_string()) {Some("high")=>TemperamentEnd::High,Some("low")=>TemperamentEnd::Low,_=>return Err(source.error("a temperament end is high or low"))};
                        if child.prop("level").is_none() {return Err(source.error("temperament requires level="));}
                        needs.push(StyleNeed::Temperament {axis:trait_id(source,ids,axis)?,end,level:level(source,child)?});
                    }
                    "holds"=>{
                        props(&["level"])?;
                        let any=names()?.into_iter().map(|name|trait_id(source,ids,name)).collect::<Result<Vec<_>>>()?;
                        if any.is_empty() {return Err(source.error("holds names at least one trait"));}
                        needs.push(StyleNeed::Holds {any,level:level(source,child)?});
                    }
                    "proficiency"=>{
                        props(&[])?;
                        let least=integer(child,0).filter(|_|child.entries().len()==1).and_then(|least|u16::try_from(least).ok()).filter(|least|(1..=1000).contains(least)).ok_or_else(||source.error("proficiency is one value within 1..1000"))?;
                        needs.push(StyleNeed::Proficiency(least));
                    }
                    "slotted"=>{
                        props(&[])?;
                        let [skill]=names()?[..] else {return Err(source.error("slotted names one skill"));};
                        needs.push(StyleNeed::Slotted(SkillId(*ids.values.get(&("skill".to_owned(),skill.to_owned())).ok_or_else(||source.error(format!("unknown skill {skill}")))?)));
                    }
                    "carries"=>{
                        props(&[])?;
                        for name in names()? {carries.push(a2_content::RemedyKind::parse(name).ok_or_else(||source.error(format!("unknown remedy kind {name}")))?);}
                    }
                    _=>{}
                }
            }
            pack.styles.push(StyleDef {name:source.name()?.to_owned(),fights_as,needs,carries});
        }
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

/// What the tables say of each other once all are full: a style asks something of a
/// person, a temperament need is of an axis and a held trait is not one, and what
/// someone afraid takes on is held at a level.
pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    if nodes.iter().filter(|source|source.category()=="fighting").count()>1 {return Err(nodes.iter().filter(|source|source.category()=="fighting").nth(1).expect("counted").error("a pack has one fighting block"));}
    if let Some(source)=nodes.iter().find(|source|source.category()=="fighting") && let Some(afraid)=pack.fighting.afraid && !pack.conditions[afraid.index()].graded {
        return Err(source.error(format!("afraid names {}, which is not graded: a fear is held at a level",pack.conditions[afraid.index()].name)));
    }
    for source in nodes.iter().filter(|source|source.category()=="fighting-style") {
        let name=source.name()?;
        let style=pack.styles.iter().find(|style|style.name==name).expect("compiled fighting-style");
        let refuse=|message:String|Err(source.error(format!("fighting-style {name}: {message}")));
        if style.needs.is_empty() {return refuse("it asks nothing of a person, so nobody after it would ever be reached; whoever meets no style fights as the battle pack's bridge says".into());}
        for need in &style.needs {
            match need {
                StyleNeed::Temperament {axis,..}=>if pack.traits[axis.index()].family!=TraitFamily::Temperament {return refuse(format!("{} is not a temperament axis",pack.traits[axis.index()].name));},
                StyleNeed::Holds {any,..}=>if let Some(kind)=any.iter().find(|kind|pack.traits[kind.index()].family==TraitFamily::Temperament) {return refuse(format!("{} is a temperament axis, which nobody holds at a level: ask for it with temperament",pack.traits[kind.index()].name));},
                StyleNeed::Proficiency(_)|StyleNeed::Slotted(_)=>{}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    const FILE:&str="rules/world/fighting.kdl";

    /// Puts `text` in place of the shipped file, so that what is read is what is written here.
    fn written(fixture:&Fixture,text:&str) {std::fs::create_dir_all(fixture.dir.join("rules/world")).unwrap();std::fs::write(fixture.dir.join(FILE),text).unwrap();}

    #[test]
    fn the_shipped_styles_are_read_in_order_with_what_each_asks() {
        let fixture=Fixture::new();
        written(&fixture,"fighting {\n    afraid \"hungry-graded\"\n    feared-danger-per-level 2\n}\ncondition \"hungry-graded\" {\n    title \"T\"\n    describe \"D\"\n    lasts-minutes 30\n    graded #true\n}\nchronicle \"overcome-by-fear\" {\n    significance 1\n    template \"{fighter}\"\n    actor \"fighter\"\n    value \"fear\" type=\"trait\"\n}\nfighting-style \"first\" {\n    fights-as \"cautious\"\n    temperament \"boldness\" end=\"low\" level=2\n    proficiency 300\n}\nfighting-style \"second\" {\n    fights-as \"duelist\"\n    holds \"knack-riposte\" \"knack-feint\" level=2\n}\n");
        let pack=crate::compile(&fixture.dir).unwrap();
        let named=|name:&str|pack.traits.iter().find(|def|def.name==name).unwrap().id;
        let afraid=pack.conditions.iter().find(|def|def.name=="hungry-graded").unwrap().id;
        assert_eq!(pack.fighting,FightingDef {afraid:Some(afraid),feared_danger_per_level:2});
        assert_eq!(pack.styles,[
            StyleDef {name:"first".into(),fights_as:"cautious".into(),needs:vec![StyleNeed::Temperament {axis:named("boldness"),end:TemperamentEnd::Low,level:2},StyleNeed::Proficiency(300)],carries:Vec::new()},
            StyleDef {name:"second".into(),fights_as:"duelist".into(),needs:vec![StyleNeed::Holds {any:vec![named("knack-riposte"),named("knack-feint")],level:2}],carries:Vec::new()},
        ]);
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        // An overlay sends a style's people to fight another way, and changes what fear costs.
        let overlay=fixture.root.join("plain.kdl");
        std::fs::write(&overlay,"patch fighting-style \"first\" { fights-as \"adventurer\" }\npatch fighting { feared-danger-per-level 0 }\n").unwrap();
        let patched=compile_with_overlays(&fixture.dir,&[overlay]).unwrap();
        assert_eq!((patched.styles[0].fights_as.as_str(),&patched.styles[0].needs,&patched.styles[1]),("adventurer",&pack.styles[0].needs,&pack.styles[1]));
        assert_eq!(patched.fighting,FightingDef {afraid:Some(afraid),feared_danger_per_level:0});
    }

    #[test]
    fn the_overlay_that_takes_the_styles_away_leaves_everyone_fighting_as_people_ordinarily_do() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (battle,_)=crate::battle::compile_battle_unlocked(&root.join("content")).unwrap();
        let ordinary=&battle.doctrines[battle.bridge.as_ref().unwrap().player_doctrine.index()].name;
        let fixture=Fixture::new();
        let shipped=crate::compile(&fixture.dir).unwrap();
        assert!(shipped.styles.iter().any(|style|style.fights_as!=*ordinary),"the shipped pack hands styles out");
        let plain=compile_with_overlays(&fixture.dir,&[root.join("experiments/everyone-adventurer.kdl")]).unwrap();
        assert_eq!(plain.styles.len(),shipped.styles.len());
        for style in &plain.styles {assert_eq!(style.fights_as,*ordinary,"{} still fights its own way: the overlay has no line for it",style.name);}
        assert_eq!((&plain.traits,&plain.fighting),(&shipped.traits,&shipped.fighting),"knacks and fears are as they were");
    }

    #[test]
    fn a_style_or_a_fear_that_could_not_work_is_refused_where_it_is_written() {
        let base="fighting {\n    feared-danger-per-level 1\n}\nfighting-style \"only\" {\n    fights-as \"cautious\"\n    temperament \"boldness\" end=\"low\" level=2\n}\n";
        for (from,to,message) in [
            ("    temperament \"boldness\" end=\"low\" level=2\n","","it asks nothing of a person"),
            ("end=\"low\"","end=\"middle\"","a temperament end is high or low"),
            ("level=2","level=6","a level runs from 1 to 5"),
            (" level=2","","temperament requires level="),
            ("temperament \"boldness\"","temperament \"hardy\"","hardy is not a temperament axis"),
            ("temperament \"boldness\" end=\"low\" level=2","holds \"boldness\"","boldness is a temperament axis"),
            ("temperament \"boldness\" end=\"low\" level=2","holds \"knack-juggling\"","unknown trait knack-juggling"),
            ("temperament \"boldness\" end=\"low\" level=2","proficiency 0","proficiency is one value within 1..1000"),
            ("    fights-as \"cautious\"\n","","missing string fights-as"),
            ("    fights-as \"cautious\"\n","    fights-as \"cautious\"\n    parries #true\n","unknown field parries"),
            ("fighting-style \"only\" {","fighting-style \"only\" {\n    fights-as \"bold\"","duplicate field fights-as"),
            ("fighting {\n    feared-danger-per-level 1\n}\n","fighting {\n    afraid \"hungry\"\n    feared-danger-per-level 1\n}\n","hungry, which is not graded"),
            ("fighting {\n    feared-danger-per-level 1\n}\n","fighting {\n    afraid \"terror\"\n    feared-danger-per-level 1\n}\n","unknown person condition terror"),
            ("fighting {\n    feared-danger-per-level 1\n}\n","fighting {\n}\n","missing integer feared-danger-per-level"),
            ("fighting {\n    feared-danger-per-level 1\n}\n","fighting {\n    feared-danger-per-level 1\n}\nfighting {\n    feared-danger-per-level 1\n}\n","a pack has one fighting block"),
            ("fighting-style \"only\" {\n    fights-as \"cautious\"\n    temperament \"boldness\" end=\"low\" level=2\n}\n","fighting-style \"only\" {\n    fights-as \"cautious\"\n    proficiency 5\n}\nfighting-style \"only\" {\n    fights-as \"bold\"\n    proficiency 5\n}\n","duplicate entity"),
        ] {
            let fixture=Fixture::new();
            assert!(base.contains(from),"{from}");
            written(&fixture,&base.replacen(from,to,1));
            let error=crate::compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(message)&&error.contains(FILE),"{message}: {error}");
        }
    }
}

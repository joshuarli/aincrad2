//! Going out: how much of its expeditions a run keeps. The one `expeditions` block says
//! how many logs are kept, how long one may be, and what makes an outing worth telling.

use super::*;

pub(super) fn owns(category:&str)->bool {matches!(category,"expeditions")}

/// A field of the block written exactly once, as one whole number that fits `T`.
fn count<T:TryFrom<i128>>(source:&SourceNode,name:&str)->Result<T> {
    let mut found=children(&source.node).iter().filter(|child|child.name()==name);
    let first=found.next().ok_or_else(||source.error(format!("missing integer {name}")))?;
    if found.next().is_some() {return Err(source.error(format!("duplicate field {name}")));}
    if first.entries().len()!=1 || first.entries()[0].name().is_some() || first.children().is_some() {return Err(source.error(format!("{name} takes one whole number")));}
    integer(first,0).and_then(|value|T::try_from(value).ok()).ok_or_else(||source.error(format!("{name} takes one whole number")))
}

pub(super) fn compile(source:&SourceNode,_ids:&Ids,pack:&mut Content)->Result<()> {
    match source.category() {
        "expeditions"=>{
            if !source.node.entries().is_empty() {return Err(source.error("expeditions takes no name: a pack has one"));}
            const WEIGHTS:[&str;9]=["death","raid","boss","fight","find","trap","chance","chest","depth"];
            check_fields(source,&source.node,&["kept","told","log-entries","weigh"],&[])?;
            let weigh=field(&source.node,"weigh").ok_or_else(||source.error("missing weigh"))?;
            if children(&source.node).iter().filter(|child|child.name()=="weigh").count()>1 {return Err(source.error("duplicate field weigh"));}
            check_fields(source,weigh,&[],&WEIGHTS)?;
            if weigh.entries().iter().any(|entry|entry.name().is_none()) {return Err(source.error("weigh takes only properties"));}
            let weight=|name:&str|weigh.prop(name).ok_or_else(||source.error(format!("weigh requires {name}=")))?.as_integer().and_then(|value|u32::try_from(value).ok()).ok_or_else(||source.error(format!("weigh {name}= is a whole number")));
            pack.expeditions=ExpeditionRules {kept:count(source,"kept")?,told:count(source,"told")?,log_entries:count(source,"log-entries")?,
                weigh:ExpeditionWeights {death:weight("death")?,raid:weight("raid")?,boss:weight("boss")?,fight:weight("fight")?,find:weight("find")?,trap:weight("trap")?,chance:weight("chance")?,chest:weight("chest")?,depth:weight("depth")?}};
        }
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

pub(super) fn validate(nodes:&[SourceNode],_pack:&Content)->Result<()> {
    if let Some(second)=nodes.iter().filter(|source|source.category()=="expeditions").nth(1) {return Err(second.error("a pack has one expeditions block"));}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE:&str="rules/world/expeditions.kdl";
    const WHOLE:&str="expeditions {\n    kept 900\n    told 48\n    log-entries 400\n    weigh death=40 raid=100 boss=60 fight=8 find=15 trap=4 chance=3 chest=2 depth=6\n}\n";

    #[test]
    fn the_expeditions_block_says_what_is_kept_and_an_overlay_changes_a_number_of_it() {
        let fixture=crate::tests::Fixture::new();
        std::fs::create_dir_all(fixture.dir.join("rules/world")).unwrap();
        std::fs::write(fixture.dir.join(FILE),format!("pack \"world\"\n{WHOLE}")).unwrap();
        let pack=crate::compile(&fixture.dir).unwrap();
        assert_eq!(pack.expeditions,ExpeditionRules {kept:900,told:48,log_entries:400,weigh:ExpeditionWeights {death:40,raid:100,boss:60,fight:8,find:15,trap:4,chance:3,chest:2,depth:6}});
        let overlay=fixture.dir.join("../overlay-expeditions.kdl");
        std::fs::write(&overlay,"patch \"expeditions\" {\n    told 2\n}\n").unwrap();
        let patched=crate::compile_with_overlays(&fixture.dir,&[overlay.clone()]);let _=std::fs::remove_file(&overlay);
        assert_eq!(patched.unwrap().expeditions.told,2);
        for (written,wrong) in [("expeditions {\n    kept 900\n    told 48\n    log-entries 400\n    weigh death=40\n}","weigh requires raid="),("expeditions \"named\" {\n    told 1\n}","takes no name"),("expeditions {\n    kept 1\n    told 70000\n    log-entries 1\n    weigh death=1 raid=1 boss=1 fight=1 find=1 trap=1 chance=1 chest=1 depth=1\n}","told takes one whole number"),(&format!("{WHOLE}{WHOLE}"),"a pack has one expeditions block")] {
            std::fs::write(fixture.dir.join(FILE),format!("pack \"world\"\n{written}\n")).unwrap();
            let error=crate::compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(wrong),"{error}");
        }
    }
}

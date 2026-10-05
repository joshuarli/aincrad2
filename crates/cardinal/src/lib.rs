//! Cardinal compiles authored KDL into validated, direct-indexed content tables.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use a2_content::*;
use kdl::{KdlDocument, KdlNode};
use miette::{IntoDiagnostic, Result, WrapErr, miette};

mod tables;

#[derive(Clone)]
struct SourceNode { node:KdlNode, path:String, line:usize }
impl SourceNode {
    fn error(&self, message:impl std::fmt::Display)->miette::Report {
        miette!("{}:{}: {}",self.path,self.line,message)
    }
    fn category(&self)->&str { self.node.name().value() }
    fn name(&self)->Result<&str> { string(&self.node,0).filter(|name|!name.is_empty()).ok_or_else(||self.error("expected a nonempty entity name")) }
}

const CATEGORIES:&[&str]=&["location","edge","monster","encounter-table","pattern","strike","boss","item","vendor","quest","skill","fact","trait","drift","curve","consideration","career","goal","method","verb","rel-rule","memory","chronicle","storylet","name"];

/// Compile a base pack, writing dense source-order IDs only after validation succeeds.
pub fn compile(dir:&Path)->Result<Content> { compile_with_overlays(dir,&[]) }

/// Patches are applied in argument order and become part of the fingerprint.
pub fn compile_with_overlays(dir:&Path, overlays:&[PathBuf])->Result<Content> {
    compile_using_ids(dir,overlays,IdPolicy::Dense)
}

#[derive(Clone,Copy)]
enum IdPolicy {
    Dense,
    #[cfg(test)]
    LegacyAppendOnly,
}

#[cfg(test)]
fn compile_legacy(dir:&Path)->Result<Content> {compile_using_ids(dir,&[],IdPolicy::LegacyAppendOnly)}

fn compile_using_ids(dir:&Path,overlays:&[PathBuf],policy:IdPolicy)->Result<Content> {
    let mut files=Vec::new();
    for entry in std::fs::read_dir(dir).into_diagnostic().wrap_err_with(||format!("reading {}",dir.display()))? {
        let path=entry.into_diagnostic()?.path();
        if path.extension().is_some_and(|extension|extension=="kdl") { files.push(path); }
    }
    files.sort();
    let mut nodes=Vec::new();
    let mut sources=Vec::new();
    for path in &files { read_source(path,dir,false,&mut nodes,&mut sources)?; }
    for path in overlays { read_source(path,dir,true,&mut nodes,&mut sources)?; }
    let lock_path=dir.parent().unwrap_or(dir).join("ids.lock");
    if matches!(policy,IdPolicy::Dense) {
        for source in &nodes {
            if source.node.get("retired").is_some() {return Err(source.error("retirement is disabled; delete the declaration instead"));}
            if source.category()=="name" {return Err(source.error("author given-names and family-names in population instead of full names"));}
        }
    }
    expand_names(&mut nodes)?;
    let (ids,lock)=match policy {
        IdPolicy::Dense=>assign_dense_ids(&nodes)?,
        #[cfg(test)]
        IdPolicy::LegacyAppendOnly=>assign_legacy_ids(&nodes,&lock_path)?,
    };
    let mut pack=Content::empty(&dir.file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or_default());
    pack.meta.sources=sources;
    tables::compile(&nodes,&ids,&mut pack)?;
    tables::validate(&nodes,&pack)?;
    let previous=if lock_path.exists() {std::fs::read_to_string(&lock_path).into_diagnostic()?} else {String::new()};
    if previous!=lock {
        static NEXT_LOCK:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
        let temporary=lock_path.with_extension(format!("lock.{}.{}.tmp",std::process::id(),NEXT_LOCK.fetch_add(1,std::sync::atomic::Ordering::Relaxed)));
        std::fs::write(&temporary,lock).into_diagnostic().wrap_err_with(||format!("writing {}",temporary.display()))?;
        std::fs::rename(&temporary,&lock_path).into_diagnostic().wrap_err_with(||format!("replacing {}",lock_path.display()))?;
    }
    Ok(pack)
}

fn read_source(path:&Path,dir:&Path,overlay:bool,nodes:&mut Vec<SourceNode>,sources:&mut Vec<SourceFile>)->Result<()> {
    let text=std::fs::read_to_string(path).into_diagnostic()?.replace("\r\n","\n");
    let doc:KdlDocument=text.parse().map_err(|error:kdl::KdlError|miette::Report::new(error).with_source_code(text.clone())).wrap_err_with(||format!("parsing {}",path.display()))?;
    let rel=if overlay { format!("overlay/{}",path.file_name().unwrap_or_default().to_string_lossy()) } else {path.strip_prefix(dir).unwrap_or(path).to_string_lossy().replace('\\',"/")};
    sources.push(SourceFile {path:rel,blake3:*blake3::hash(text.as_bytes()).as_bytes()});
    for node in doc.nodes() {
        let source=SourceNode {node:node.clone(),path:path.display().to_string(),line:text[..node.span().offset()].bytes().filter(|byte|*byte==b'\n').count()+1};
        if source.category()=="patch" {
            if !overlay { return Err(source.error("patch is allowed only in an overlay")); }
            let category=string(node,0).ok_or_else(||source.error("patch requires a category"))?;
            let name=string(node,1).ok_or_else(||source.error("patch requires an entity name"))?;
            let target=nodes.iter_mut().find(|existing|existing.category()==category && existing.name().ok()==Some(name)).ok_or_else(||source.error(format!("cannot patch missing {category} {name}")))?;
            let changes=node.children().ok_or_else(||source.error("patch requires fields"))?;
            let target_children=target.node.ensure_children();
            for change in changes.nodes() {
                let key=change.name().value();
                let repeated=matches!(key,"point"|"needs"|"group"|"stock"|"goal"|"consider"|"phase"|"role"|"step"|"drop"|"trait"|"beta-trait"|"tavern-session"|"xp-danger"|"require"|"abandon-if");
                let candidates:Vec<_>=target_children.nodes().iter().enumerate().filter(|(_,field)|field.name().value()==key && (!repeated || field.get(0)==change.get(0)) && (key!="group" || field.get("count")==change.get("count")) && (key!="step" || change.get("selector").is_none() || field.get("selector")==change.get("selector"))).map(|(index,_)|index).collect();
                if candidates.len()>1 {return Err(source.error(format!("ambiguous patch field {key}")));}
                let matching=candidates.first().copied();
                if let Some(index)=matching {target_children.nodes_mut()[index]=change.clone();} else {
                    // Curve points are keyed by input and must remain ordered when an overlay adds an interior point.
                    let insertion=if key=="point" {integer(change,0).and_then(|input|target_children.nodes().iter().position(|field|field.name().value()=="point" && integer(field,0).is_some_and(|existing|existing>input)))}else{None};
                    if let Some(index)=insertion {target_children.nodes_mut().insert(index,change.clone());}else{target_children.nodes_mut().push(change.clone());}
                }
            }
            target.path=source.path;target.line=source.line;
        } else {
            if !CATEGORIES.contains(&source.category()) && !matches!(source.category(),"tuning"|"population"|"upgrade"|"beta-fact"|"commitment"|"template") {return Err(source.error(format!("unknown category {}",source.category())));}
            if (CATEGORIES.contains(&source.category()) || matches!(source.category(),"template"|"commitment")) && nodes.iter().any(|existing|existing.category()==source.category() && existing.name().ok()==source.name().ok()) {return Err(source.error("duplicate entity"));}
            nodes.push(source);
        }
    }
    Ok(())
}

struct Ids { values:BTreeMap<(String,String),u16>, retired:BTreeSet<(String,String)> }
// Dense IDs make every table directly indexable after authored content is deleted.
fn assign_dense_ids(nodes:&[SourceNode])->Result<(Ids,String)> {
    let mut ids=Ids {values:BTreeMap::new(),retired:BTreeSet::new()};
    let mut next=BTreeMap::<String,u16>::new();
    let mut lock=String::from("// generated by cardinal; dense IDs follow source order\n");
    for source in nodes.iter().filter(|source|CATEGORIES.contains(&source.category())) {
        let key=(source.category().to_owned(),source.name()?.to_owned());
        let cursor=next.entry(key.0.clone()).or_default();let id=*cursor;
        *cursor=cursor.checked_add(1).ok_or_else(||source.error("content ID capacity exhausted"))?;
        if ids.values.insert(key.clone(),id).is_some() {return Err(source.error("duplicate entity"));}
        lock.push_str(&format!("{} {:?} {}\n",key.0,key.1,id));
    }
    Ok((ids,lock))
}

// Keep the legacy contract executable while normal compilation permits deletion.
#[cfg(test)]
fn assign_legacy_ids(nodes:&[SourceNode],path:&Path)->Result<(Ids,String)> {
    let mut ids=Ids{values:BTreeMap::new(),retired:BTreeSet::new()};let mut next=BTreeMap::<String,u16>::new();let mut numeric_ids=BTreeSet::new();let mut lock=String::new();
    if path.exists() {
        lock=std::fs::read_to_string(path).into_diagnostic()?;
        let doc:KdlDocument=lock.parse().map_err(|error:kdl::KdlError|miette::Report::new(error)).wrap_err("parsing ids.lock")?;
        for node in doc.nodes() {
            let category=node.name().value().to_owned();
            if !CATEGORIES.contains(&category.as_str()) || node.entries().iter().filter(|entry|entry.name().is_none()).count()!=2 || node.children().is_some() {return Err(miette!("{}: invalid ID lock declaration",path.display()));}
            for entry in node.entries(){if let Some(property)=entry.name() && (property.value()!="retired" || entry.value().as_bool().is_none()){return Err(miette!("{}: invalid ID lock property",path.display()));}}
            let name=string(node,0).ok_or_else(||miette!("{}: invalid name in ids.lock",path.display()))?.to_owned();
            let id=u16::try_from(integer(node,1).ok_or_else(||miette!("invalid ID in ids.lock"))?).into_diagnostic()?;
            if !numeric_ids.insert((category.clone(),id)) {return Err(miette!("{}: duplicate numeric ID in {category}",path.display()));}
            let key=(category.clone(),name);
            if node.get("retired").and_then(|value|value.as_bool())==Some(true){ids.retired.insert(key.clone());}
            if ids.values.insert(key,id).is_some() {return Err(miette!("duplicate entry in ids.lock"));}
            let cursor=next.entry(category).or_default(); *cursor=(*cursor).max(id.checked_add(1).ok_or_else(||miette!("content ID capacity exhausted"))?);
        }
        for (category,count) in &next {if numeric_ids.iter().filter(|(entry,_)|entry==category).count()!=usize::from(*count){return Err(miette!("{}: {category} IDs must be contiguous from zero",path.display()));}}
    } else {lock.push_str("// generated by cardinal; IDs are append-only\n");}
    for source in nodes.iter().filter(|source|CATEGORIES.contains(&source.category())) {
        let key=(source.category().to_owned(),source.name()?.to_owned());
        if !ids.values.contains_key(&key) {
            let cursor=next.entry(key.0.clone()).or_default();let id=*cursor;
            *cursor=cursor.checked_add(1).ok_or_else(||source.error("content ID capacity exhausted"))?;
            ids.values.insert(key.clone(),id);lock.push_str(&format!("{} {:?} {}\n",key.0,key.1,id));
        }
    }
    for source in nodes.iter().filter(|source|CATEGORIES.contains(&source.category())) {
        let key=(source.category().to_owned(),source.name()?.to_owned());
        let retired=source.node.get("retired").and_then(|value|value.as_bool()).unwrap_or(false);
        if ids.retired.contains(&key) && !retired {return Err(source.error("retired IDs cannot become active again"));}
        if retired && ids.retired.insert(key.clone()) {
            let id=ids.values[&key];let row=format!("{} {:?} {}",key.0,key.1,id);
            lock=lock.replace(&format!("{row}\n"),&format!("{row} retired=#true\n"));
        }
    }
    let active:BTreeSet<_>=nodes.iter().filter(|source|CATEGORIES.contains(&source.category())).map(|source|Ok((source.category().to_owned(),source.name()?.to_owned()))).collect::<Result<_>>()?;
    for key in ids.values.keys() { if !active.contains(key) {return Err(miette!("{}: removed {} {}; retain its definition as a tombstone to preserve direct table indexing",path.display(),key.0,key.1));} }
    Ok((ids,lock))
}
// Names are generated once at compilation; the simulation selects without replacement
// through its keyed name stream, keeping naming independent of all other randomness.
fn expand_names(nodes:&mut Vec<SourceNode>)->Result<()> {
    let source=nodes.iter().find(|source|source.category()=="population").ok_or_else(||miette!("exactly one population block is required"))?;
    let given=name_pool(source,"given-names")?;let family=name_pool(source,"family-names")?;
    let count=given.len().checked_mul(family.len()).filter(|count|*count<=usize::from(u16::MAX)).ok_or_else(||source.error("name ID capacity exhausted"))?;
    let mut names=BTreeSet::new();let mut generated=Vec::with_capacity(count);
    for surname in &family {
        for first in &given {
            let name=format!("{first} {surname}");
            if !names.insert(name.clone()) {return Err(source.error(format!("duplicate generated name {name}")));}
            let mut node=KdlNode::new("name");node.push(name);
            generated.push(SourceNode {node,path:source.path.clone(),line:source.line});
        }
    }
    nodes.extend(generated);Ok(())
}

fn name_pool(source:&SourceNode,field_name:&str)->Result<Vec<String>> {
    let fields:Vec<_>=children(&source.node).iter().filter(|node|node.name().value()==field_name).collect();
    let node=match fields.as_slice() {
        [node]=>*node,
        []=>return Err(source.error(format!("missing {field_name}"))),
        _=>return Err(source.error(format!("duplicate field {field_name}"))),
    };
    if node.children().is_some() || node.entries().is_empty() {return Err(source.error(format!("{field_name} requires a nonempty string list")));}
    let mut seen=BTreeSet::new();let mut names=Vec::new();
    for entry in node.entries() {
        let value=entry.value().as_string().filter(|value|!value.is_empty() && value.trim()==*value);
        if entry.name().is_some() || value.is_none() {return Err(source.error(format!("{field_name} requires nonempty trimmed strings")));}
        let value=value.expect("validated name component");
        if !seen.insert(value) {return Err(source.error(format!("duplicate {field_name} component {value}")));}
        names.push(value.to_owned());
    }
    Ok(names)
}

fn string(node:&KdlNode,index:usize)->Option<&str> {node.get(index).and_then(|value|value.as_string())}
fn integer(node:&KdlNode,index:usize)->Option<i128> {node.get(index).and_then(|value|value.as_integer())}
fn children(node:&KdlNode)->&[KdlNode] {node.children().map_or(&[],|doc|doc.nodes())}
fn field<'a>(node:&'a KdlNode,name:&str)->Option<&'a KdlNode> {children(node).iter().find(|child|child.name().value()==name)}
fn text(node:&KdlNode,name:&str)->Option<String> {field(node,name).and_then(|child|string(child,0)).map(str::to_owned)}
fn number(node:&KdlNode,name:&str)->Option<i128> {field(node,name).and_then(|child|integer(child,0))}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT:AtomicU32=AtomicU32::new(0);
    struct Fixture { root:PathBuf, dir:PathBuf }
    impl Fixture {
        fn new()->Self {
            let root=std::env::temp_dir().join(format!("a2-cardinal-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
            let dir=root.join("floor1");std::fs::create_dir_all(&dir).unwrap();
            let original=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/floor1");
            for entry in std::fs::read_dir(original).unwrap() {let entry=entry.unwrap();std::fs::copy(entry.path(),dir.join(entry.file_name())).unwrap();}
            Self {root,dir}
        }
        fn replace(&self,file:&str,from:&str,to:&str) {let path=self.dir.join(file);let text=std::fs::read_to_string(&path).unwrap();assert!(text.contains(from));std::fs::write(path,text.replace(from,to)).unwrap();}
    }
    impl Drop for Fixture {fn drop(&mut self){std::fs::remove_dir_all(&self.root).unwrap();}}

    impl Fixture {
        fn name_pools(&self,given:Option<&[&str]>,family:Option<&[&str]>) {
            let path=self.dir.join("population.kdl");
            let source=std::fs::read_to_string(&path).unwrap().lines().filter(|line|!line.trim_start().starts_with("given-names ") && !line.trim_start().starts_with("family-names ")).collect::<Vec<_>>().join("\n");
            let mut fields=String::new();
            for (name,pool) in [("given-names",given),("family-names",family)] {
                if let Some(pool)=pool {fields.push_str(&format!("    {name}{}\n",pool.iter().map(|value|format!(" {value:?}")).collect::<String>()));}
            }
            std::fs::write(path,source.replacen("\n}",&format!("\n{fields}}}"),1)).unwrap();
        }
    }

    #[test]
    fn content_deletion_reindexes_dense_tables_and_rebuilds_the_lock() {
        let fixture=Fixture::new();let base=compile(&fixture.dir).unwrap();
        let path=fixture.dir.join("skills.kdl");let source=std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,format!("skill \"temporary-skill\" {{}}\n{source}")).unwrap();
        let extended=compile(&fixture.dir).unwrap();assert_eq!(extended.skills[0].name,"temporary-skill");
        for skill in &base.skills {assert_eq!(extended.skills[skill.id.index()+1].name,skill.name);}
        assert_ne!(base.fingerprint(),extended.fingerprint());
        std::fs::write(path,source).unwrap();let removed=compile(&fixture.dir).unwrap();assert_eq!(base,removed);
        for (index,skill) in removed.skills.iter().enumerate() {assert_eq!(skill.id.index(),index);}
        let lock_path=fixture.root.join("ids.lock");let lock=std::fs::read_to_string(&lock_path).unwrap();
        assert!(!lock.contains("temporary-skill"));assert!(removed.retired.is_empty());
        std::fs::write(&lock_path,"stale or invalid generated lock\n").unwrap();
        assert_eq!(removed,compile(&fixture.dir).unwrap());assert_eq!(lock,std::fs::read_to_string(lock_path).unwrap());
    }

    #[test]
    fn dense_compilation_requires_removing_retired_declarations() {
        let fixture=Fixture::new();fixture.replace("skills.kdl","skill \"smithing\"", "skill \"smithing\" retired=#true");
        let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("skills.kdl:"));assert!(error.contains("delete the declaration"));
    }

    #[test]
    fn generated_names_are_unique_and_seeded_at_spawn() {
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();assert_eq!(pack.names.len(),1000);
        assert_eq!(pack.names.iter().collect::<BTreeSet<_>>().len(),pack.names.len());
        assert_eq!(pack.names[0],"Haruto Sato");assert_eq!(pack.names.last().unwrap(),"Akira Yamazaki");
        let names=|seed|a2_sim::World::new(&pack,seed).players.iter().map(|player|player.name).collect::<Vec<_>>();
        let first=names(1);assert_eq!(first,names(1));assert_ne!(first,names(2));
        assert_eq!(first.iter().collect::<BTreeSet<_>>().len(),usize::from(pack.population.count));
    }

    #[test]
    fn generated_name_pools_reject_missing_empty_duplicate_and_small_pools() {
        for (given,family,message) in [
            (None,Some(&["Sato"][..]),"missing given-names"),
            (Some(&["Haruto"][..]),None,"missing family-names"),
            (Some(&[][..]),Some(&["Sato"][..]),"nonempty string list"),
            (Some(&["Haruto","Haruto"][..]),Some(&["Sato"][..]),"duplicate given-names"),
            (Some(&["Haruto"][..]),Some(&["Sato","Sato"][..]),"duplicate family-names"),
            (Some(&[" Haruto"][..]),Some(&["Sato"][..]),"trimmed strings"),
            (Some(&["Haruto"][..]),Some(&["Sato"][..]),"population and names do not match"),
        ] {
            let fixture=Fixture::new();fixture.name_pools(given,family);let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains("population.kdl:"),"{error}");assert!(error.contains(message),"{error}");assert!(!fixture.root.join("ids.lock").exists());
        }
    }

    #[test]
    fn generated_names_reject_duplicate_pairs_and_id_capacity_exhaustion() {
        let fixture=Fixture::new();fixture.name_pools(Some(&["A","A B"]),Some(&["B C","C"]));
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("duplicate generated name A B C"));
        let pool:Vec<_>=(0..256).map(|value|format!("Component{value}")).collect();let borrowed:Vec<_>=pool.iter().map(String::as_str).collect();
        let fixture=Fixture::new();fixture.name_pools(Some(&borrowed),Some(&borrowed));
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("name ID capacity exhausted"));
    }

    #[test]
    fn strikes_name_every_weapon_monster_and_boss_pattern_exactly_once() {
        let fixture=Fixture::new();
        let pack=compile(&fixture.dir).unwrap();
        let slash=pack.strikes.iter().find(|strike|strike.name=="slash").unwrap();
        assert!(slash.tiers.last().unwrap().up_to.is_none());
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        let cases=[
            ("a weapon without a strike","    weapon \"Anneal Blade\"\n","","every weapon belongs to exactly one strike","items.kdl:"),
            ("a monster claimed by two strikes","    monster \"Ruin Kobold Sentry\"\n","    monster \"Ruin Kobold Sentry\"\n    monster \"Dire Wolf\"\n","every monster belongs to exactly one strike","monsters.kdl:"),
            ("a pattern without a strike","    pattern \"Talwar\" intro=\"swings a curved talwar in a wide, hungry arc\"\n","","every boss pattern belongs to exactly one strike","boss.kdl:"),
            ("a closed final tier","    tier \"carved through\" \"hewed into\"","    tier up-to=900 \"carved through\" \"hewed into\"","must be open-ended","strikes.kdl:"),
            ("tiers out of order","tier up-to=90 \"slashed\" \"cut\"","tier up-to=30 \"slashed\" \"cut\"","strictly increasing","strikes.kdl:"),
            ("a tier without verbs","    tier up-to=40 \"nicked\" \"grazed\"","    tier up-to=40","at least one verb","strikes.kdl:"),
            ("no finisher","    finisher \"cut down\" \"felled\"\n","","at least one finisher","strikes.kdl:"),
        ];
        // Orphans are reported where the orphan is authored; malformed strikes where the strike is.
        for (what,from,to,message,file) in cases {
            let fixture=Fixture::new();
            // Replace only inside the first strike so each case breaks exactly one rule.
            let path=fixture.dir.join("strikes.kdl");let text=std::fs::read_to_string(&path).unwrap();
            let end=text.find("strike \"chop\"").unwrap();
            assert!(text[..end].contains(from),"{what}");
            std::fs::write(&path,format!("{}{}",text[..end].replacen(from,to,1),&text[end..])).unwrap();
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(file)&&error.contains(message),"{what}: {error}");
        }
    }

    #[test]
    fn every_item_rarity_is_authored_and_pack_roundtrips_it() {
        for (name,rarity) in [("poor",ItemRarity::Poor),("common",ItemRarity::Common),("uncommon",ItemRarity::Uncommon),("rare",ItemRarity::Rare),("epic",ItemRarity::Epic),("legendary",ItemRarity::Legendary)] {
            let fixture=Fixture::new();fixture.replace("items.kdl","rarity \"poor\"",&format!("rarity {name:?}"));
            let pack=compile(&fixture.dir).unwrap();let item=pack.items.iter().find(|item|item.name=="Recruit's Practice Blade").unwrap();assert_eq!(item.rarity,rarity);
            assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        }
        let fixture=Fixture::new();fixture.replace("items.kdl","    rarity \"poor\"\n","");
        let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("items.kdl:"));assert!(error.contains("missing string rarity"));
        let fixture=Fixture::new();fixture.replace("items.kdl","rarity \"poor\"","rarity \"mythic\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("unknown item rarity"));
    }

    #[test]
    fn floor_pack_roundtrip_and_stable_ids() {
        let fixture=Fixture::new();let first=compile(&fixture.dir).unwrap();let lock=std::fs::read(fixture.root.join("ids.lock")).unwrap();
        let second=compile(&fixture.dir).unwrap();assert_eq!(first,second);assert_eq!(first,Content::from_bytes(&first.to_bytes()).unwrap());
        assert_eq!(lock,std::fs::read(fixture.root.join("ids.lock")).unwrap());
        assert_eq!(first.locations.iter().filter(|location|!first.is_retired(location.id)).count(),12);assert_eq!(first.population.count,100);assert_eq!(first.facts.len(),17);assert_eq!(first.verbs.len(),27);
        assert!(first.beta_pack.iter().any(|fact|fact.stale));
        assert!(first.chronicle_kinds.iter().find(|kind|kind.name=="upgrade").unwrap().magnitude_curve.is_some());
        assert!(first.chronicle_kinds.iter().find(|kind|kind.name=="career-change").unwrap().magnitude_curve.is_none());
        for entry in std::fs::read_dir(&fixture.dir).unwrap() {let path=entry.unwrap().path();let source=std::fs::read_to_string(&path).unwrap();std::fs::write(path,source.replace('\n',"\r\n")).unwrap();}
        assert_eq!(first,compile(&fixture.dir).unwrap());
        for (index,location) in first.locations.iter().enumerate(){assert_eq!(location.id.index(),index);}
    }
    #[test]
    fn boss_scouting_waits_for_preparation_in_the_authored_pack() {
        use a2_base::{Permille,SimTime};
        use a2_base::ids::PlayerId;
        use a2_sim::{Belief,FactKey,Source,World};
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let mut world=World::new(&pack,1);
        let player=PlayerId(0);
        let danger=pack.facts.iter().find(|fact|fact.name=="zone-danger").unwrap().id;
        let field=pack.locations.iter().find(|location|location.name=="West Field").unwrap().id;
        world.players[player.index()].beliefs.push(Belief {key:FactKey {kind:danger,a:u32::from(field.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
        let scout=pack.methods.iter().find(|method|method.name=="scout-boss-room").unwrap().id;
        let train=pack.methods.iter().find(|method|method.name=="train-for-boss").unwrap().id;
        let mut view=world.observe(player);
        for value in &mut view.mind.traits {value.value=if matches!(value.kind.name.as_str(),"boldness"|"ambition"){Permille::ONE}else{Permille::ZERO};}
        view.mind=a2_sim::agent::review(&view,&pack);assert_eq!(view.mind.career.as_ref().unwrap().name,"frontliner");
        let trace=a2_sim::agent::trace(&view,&pack);
        assert!(!trace.methods.iter().find(|method|method.id==scout.0).unwrap().allowed,"boss scouting must not eclipse its level prerequisite");
        assert!(trace.methods.iter().find(|method|method.id==train.0).unwrap().allowed,"a known rewarding training source must remain available");
        view.me.level=u8::try_from(pack.tuning.raid_min_level).unwrap();view.mind.intention=None;
        let trace=a2_sim::agent::trace(&view,&pack);
        assert!(trace.methods.iter().find(|method|method.id==scout.0).unwrap().allowed,"prepared players can still scout a subjectively safe novel frontier");
    }
    #[test]
    fn authored_armor_preparation_buys_equips_and_keeps_training_available() {
        use a2_base::{Permille,SimTime};
        use a2_base::ids::PlayerId;
        use a2_sim::{Belief,FactKey,Source,World};
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let mut world=World::new(&pack,1);
        let player=PlayerId(0);world.setup_external(player,0).unwrap();world.queue.clear();
        let danger=pack.facts.iter().find(|fact|fact.name=="zone-danger").unwrap().id;
        let field=pack.locations.iter().find(|location|location.name=="West Field").unwrap().id;
        world.players[player.index()].beliefs.push(Belief {key:FactKey {kind:danger,a:u32::from(field.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
        let material=pack.facts.iter().find(|fact|fact.name=="zone-material").unwrap().id;let needed=pack.upgrades[0].needs[0].0;
        world.players[player.index()].beliefs.push(Belief {key:FactKey {kind:material,a:u32::from(field.0),b:u32::from(needed.0)},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
        let armor=pack.methods.iter().find(|method|method.name=="buy-armor-for-boss").expect("authored armor preparation is reachable from boss preparation").id;
        let train=pack.methods.iter().find(|method|method.name=="train-for-boss").unwrap().id;
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();
        for value in &mut view.mind.traits {value.value=if matches!(value.kind.name.as_str(),"boldness"|"ambition"){Permille::ONE}else{Permille::ZERO};}
        view.mind=a2_sim::agent::review(&view,&pack);
        assert_eq!(view.mind.intention.as_ref().unwrap().method.id,armor);
        let mut poor=view.clone();poor.me.col=0;poor.mind.intention=None;
        let trace=a2_sim::agent::trace(&poor,&pack);
        assert!(!trace.methods.iter().find(|method|method.id==armor.0).unwrap().allowed);
        assert!(trace.methods.iter().find(|method|method.id==train.0).unwrap().allowed);
        world.players[player.index()].mind=view.mind.clone();
        let report=world.apply(player,a2_sim::agent::decide(&view,&pack));assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        let owned=world.players[player.index()].unique_items.iter().copied().filter(|id|pack.items[world.items[id.index()].kind.index()].kind==ItemKind::Armor).collect::<Vec<_>>();
        assert_eq!(owned.len(),1);assert_eq!(world.items[owned[0].index()].durability,0);
        let ends=world.players[player.index()].activity.as_ref().unwrap().ends;world.run_until(ends);
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();view.mind=a2_sim::agent::review(&view,&pack);
        assert!(!a2_sim::agent::trace(&view,&pack).methods.iter().any(|method|method.allowed && pack.methods[usize::from(method.id)].name.starts_with("buy-armor-for-")),"owned armor prevents a duplicate purchase before equipping");
        let report=world.apply(player,a2_sim::agent::decide(&view,&pack));assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        assert_eq!(world.players[player.index()].armor,Some(owned[0]));
        assert_eq!(world.players[player.index()].unique_items.iter().filter(|id|pack.items[world.items[id.index()].kind.index()].kind==ItemKind::Armor).count(),1);
    }
    #[test]
    fn an_accepted_quest_teaches_its_source_and_earned_weapon_is_equipped() {
        use a2_base::ids::PlayerId;
        use a2_sim::World;
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let mut world=World::new(&pack,1);
        let player=PlayerId(0);let quest=&pack.quests[0];world.setup_external(player,0).unwrap();
        world.players[player.index()].body.location=quest.location;world.players[player.index()].visited.push(quest.location);
        assert_eq!(world.advance_until_external(),Some(player));world.queue.clear();
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();view.mind=a2_sim::agent::review(&view,&pack);
        let acquire=pack.goals.iter().find(|goal|goal.name=="acquire-item").unwrap();let mut goal=view.mind.goals[0].clone();
        goal.kind.id=acquire.id;goal.kind.name=acquire.name.clone();goal.target=i32::from(quest.reward.0);goal.failures=0;goal.abandonment.clear();
        view.mind.goals=vec![goal];view.mind.intention=None;view.mind.last_review_day=Some(view.time.day);view.mind=a2_sim::agent::review(&view,&pack);
        assert_eq!(view.mind.intention.as_ref().unwrap().method.name,"quest-reward");world.players[player.index()].mind=view.mind.clone();
        let report=world.submit_external(player,a2_sim::agent::decide(&view,&pack));assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        assert!(world.players[player.index()].quests.contains(&quest.id));
        let source=quest.teaches.iter().find(|fact|pack.facts[fact.kind.index()].name=="zone-material").unwrap();
        assert!(world.players[player.index()].beliefs.iter().any(|belief|belief.key.kind==source.kind && belief.key.a==source.a && belief.key.b==source.b && belief.value>0));
        let ends=world.players[player.index()].activity.as_ref().unwrap().ends;world.run_until(ends);
        world.players[player.index()].inventory.insert(quest.needs,quest.quantity);
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();view.mind=a2_sim::agent::review(&view,&pack);
        let report=world.submit_external(player,a2_sim::agent::decide(&view,&pack));assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        assert!(world.players[player.index()].completed_quests.contains(&quest.id));
        let earned=world.players[player.index()].unique_items.iter().copied().find(|id|world.items[id.index()].kind==quest.reward).unwrap();assert_eq!(world.items[earned.index()].plus,0);
        let ends=world.players[player.index()].activity.as_ref().unwrap().ends;world.run_until(ends);
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();view.mind=a2_sim::agent::review(&view,&pack);
        let report=world.submit_external(player,a2_sim::agent::decide(&view,&pack));assert!(report.act_failures.is_empty());
        assert_eq!(world.players[player.index()].weapon,Some(earned));
    }
    #[test]
    fn references_and_registry_errors_have_source_lines() {
        let fixture=Fixture::new();fixture.replace("world.kdl","from \"Town of Beginnings\"","from \"missing-location\"");
        let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("world.kdl:"));assert!(error.contains("unknown location missing-location"));
        assert!(!fixture.root.join("ids.lock").exists());
        let fixture=Fixture::new();fixture.replace("chronicle.kdl","magnitude-curve \"chronicle-upgrade-magnitude\"","magnitude-curve \"missing-magnitude-curve\"");
        let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("chronicle.kdl:"));assert!(error.contains("unknown curve missing-magnitude-curve"));
        let fixture=Fixture::new();fixture.replace("verbs.kdl","resolver \"hunt\"","resolver \"unimplemented\"");
        let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("verbs.kdl:"));assert!(error.contains("unknown resolver function unimplemented"));
    }
    #[test]
    fn remembered_relationship_rules_require_an_active_memory_kind() {
        let fixture=Fixture::new();fixture.replace("social.kdl","memory \"refused-my-proposal\" {","memory \"unmatched-refusal\" {");
        let error=compile(&fixture.dir).expect_err("remembered rules must resolve their memory kind").to_string();
        assert!(error.contains("social.kdl:"));assert!(error.contains("missing active memory kind refused-my-proposal"));
        let fixture=Fixture::new();fixture.replace("social.kdl","memory \"refused-my-proposal\" {","memory \"refused-my-proposal\" retired=#true {");
        assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("missing active memory kind refused-my-proposal"));
    }
    #[test]
    fn recovered_players_can_fund_one_full_hunting_hour() {
        for (field,value) in [("hunt-fatigue 200","hunt-fatigue 701"),("emergency-fatigue 850","emergency-fatigue 199")] {
            let fixture=Fixture::new();fixture.replace("tuning.kdl",field,value);
            let error=compile(&fixture.dir).expect_err("impossible hunting preparation must fail").to_string();
            assert!(error.contains("tuning.kdl:1:"));assert!(error.contains("hunt-fatigue must permit one full hour within emergency-fatigue and fatigue-penalty-at"));
        }
        let fixture=Fixture::new();fixture.replace("tuning.kdl","hunt-fatigue 200","hunt-fatigue 700");assert!(compile(&fixture.dir).is_ok());
        let fixture=Fixture::new();fixture.replace("tuning.kdl","hunt-fatigue 200","hunt-fatigue 0");fixture.replace("tuning.kdl","fatigue-penalty-at 700","fatigue-penalty-at 0");fixture.replace("tuning.kdl","emergency-fatigue 850","emergency-fatigue 0");assert!(compile(&fixture.dir).is_ok());
    }
    #[test]
    fn balance_coefficients_are_required_and_divisors_are_positive() {
        let fields=[("player-upgrade-success-base",500),("player-upgrade-skill-divisor",2),("smithing-success-gain-multiplier",2),("conflicting-evidence-divisor",2),("misinformation-trust-divisor",5),("encounter-group-danger-after",2),("encounter-group-danger-cap",2)];
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let tuning=&pack.tuning;
        assert_eq!((tuning.player_upgrade_success_base,tuning.player_upgrade_skill_divisor,tuning.smithing_success_gain_multiplier,tuning.conflicting_evidence_divisor,tuning.misinformation_trust_divisor,tuning.encounter_group_danger_after,tuning.encounter_group_danger_cap),(500,2,2,2,5,2,2));
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().tuning,pack.tuning);
        for (name,value) in fields {
            let fixture=Fixture::new();let path=fixture.dir.join("tuning.kdl");let source=std::fs::read_to_string(&path).unwrap();
            let declaration=format!("    {name} {value}\n");
            std::fs::write(path,source.replacen(&declaration,"",1)).unwrap();
            let error=compile(&fixture.dir).expect_err("every balance coefficient must be authored").to_string();
            assert!(error.contains("tuning.kdl:1:"));assert!(error.contains(&format!("missing integer {name}")),"{error}");
        }
        for (name,value) in [("player-upgrade-skill-divisor",2),("conflicting-evidence-divisor",2),("misinformation-trust-divisor",5)] {
            let fixture=Fixture::new();fixture.replace("tuning.kdl",&format!("{name} {value}"),&format!("{name} 0"));
            let error=compile(&fixture.dir).expect_err("division by zero must be rejected before simulation").to_string();
            assert!(error.contains("tuning.kdl:1:"));assert!(error.contains(&format!("{name} must be positive")),"{error}");
        }
    }
    #[test]
    fn balance_coefficients_allow_zero_effects_and_clamped_ranges() {
        let fixture=Fixture::new();
        for (name,value) in [("player-upgrade-success-base",500),("smithing-success-gain-multiplier",2),("encounter-group-danger-after",2),("encounter-group-danger-cap",2)] {
            fixture.replace("tuning.kdl",&format!("{name} {value}"),&format!("{name} 0"));
        }
        let pack=compile(&fixture.dir).unwrap();
        assert_eq!((pack.tuning.player_upgrade_success_base,pack.tuning.smithing_success_gain_multiplier,pack.tuning.encounter_group_danger_after,pack.tuning.encounter_group_danger_cap),(0,0,0,0));
        fixture.replace("tuning.kdl","player-upgrade-success-base 0","player-upgrade-success-base 65535");
        fixture.replace("tuning.kdl","encounter-group-danger-cap 0","encounter-group-danger-cap 65535");
        assert!(compile(&fixture.dir).is_ok(),"clamping mechanics do not impose arbitrary content bounds");
        fixture.replace("tuning.kdl","player-upgrade-success-base 65535","player-upgrade-success-base 65536");
        let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("tuning.kdl:1:"));assert!(error.contains("player-upgrade-success-base is outside its valid range"));
    }
    #[test]
    fn legacy_disabled_gossip_does_not_require_active_topic_bonus_curves() {
        let fixture=Fixture::new();
        for name in ["gossip-worth-by-price","gossip-stake-by-relevance"] {fixture.replace("tuning.kdl",&format!("curve {name:?} {{"),&format!("curve {name:?} retired=#true {{"));}
        let content=compile_legacy(&fixture.dir).unwrap();assert_eq!(content.tuning.gossip_facts,0);
    }
    #[test]
    fn gossip_ranking_requires_active_nonnegative_bonus_curves() {
        for name in ["gossip-worth-by-price","gossip-stake-by-relevance"] {
            let fixture=Fixture::new();fixture.replace("tuning.kdl","gossip-facts 0","gossip-facts 3");fixture.replace("tuning.kdl",&format!("curve {name:?} {{"),&format!("curve \"unused-{name}\" {{"));
            let error=compile(&fixture.dir).expect_err("playable gossip requires both authored bonus curves").to_string();
            assert!(error.contains("tuning.kdl:"));assert!(error.contains(&format!("missing active gossip curve {name}")));
        }
        let fixture=Fixture::new();fixture.replace("tuning.kdl","gossip-facts 0","gossip-facts 3");fixture.replace("tuning.kdl","curve \"gossip-worth-by-price\" {","curve \"gossip-worth-by-price\" retired=#true {");
        assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("missing active gossip curve gossip-worth-by-price"));
        let fixture=Fixture::new();fixture.replace("tuning.kdl","gossip-facts 0","gossip-facts 3");fixture.replace("tuning.kdl","point 120 6000","point 120 -1");
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("gossip bonuses must start at zero and remain nonnegative and nondecreasing"));
    }
    #[test]
    fn overlay_changes_values_and_fingerprint_without_renumbering() {
        let fixture=Fixture::new();let base=compile(&fixture.dir).unwrap();
        let overlay=fixture.root.join("hard-field.kdl");std::fs::write(&overlay,"patch monster \"Dire Wolf\" { attack 99 }\npatch curve \"risk-acceptance\" { point 200 50 }\npatch curve \"uncertainty-danger-by-travel-minutes\" {\npoint 90 5\npoint 240 6\n}\n").unwrap();
        let patched=compile_with_overlays(&fixture.dir,&[overlay]).unwrap();let original=base.monsters.iter().find(|monster|monster.name=="Dire Wolf").unwrap();let changed=&patched.monsters[original.id.index()];
        assert_eq!(changed.attack,99);assert_eq!(changed.id,original.id);assert_ne!(base.fingerprint(),patched.fingerprint());
        let uncertainty=patched.curves.iter().find(|curve|curve.name=="uncertainty-danger-by-travel-minutes").unwrap();
        for (minutes,levels) in [(20,1),(60,2),(90,5),(240,6)] {assert_eq!(uncertainty.curve.eval(minutes),levels);}
        assert_eq!(patched.curves.iter().find(|curve|curve.name=="risk-acceptance").unwrap().curve.eval(200),50);
    }
    #[test]
    fn invalid_curves_unknown_fields_and_missing_tuning_fail() {
        let fixture=Fixture::new();fixture.replace("tuning.kdl","point 200 100","point 0 100");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("strictly ascending"));
        let fixture=Fixture::new();fixture.replace("world.kdl","inn-price 10","inn-price 10\n    typo 7");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("unknown field typo"));
        let fixture=Fixture::new();fixture.replace("tuning.kdl","    hp-base 200\n","");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("missing integer hp-base"));
        let fixture=Fixture::new();fixture.replace("items.kdl","attack 20","attack \"invalid\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("attack must be an integer"));
        let fixture=Fixture::new();fixture.replace("careers.kdl","gate=#true","gate=1");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("invalid property type gate"));
        let fixture=Fixture::new();fixture.replace("tuning.kdl","wealth-loss-threshold 500","wealth-loss-threshold 1001");let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("tuning.kdl:"));assert!(error.contains("shock thresholds"));
        let fixture=Fixture::new();fixture.replace("tuning.kdl","knowledge-sales-week-target 5","knowledge-sales-week-target 0");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("weekly knowledge sales target must be positive"));
    }
    #[test]
    fn legacy_removed_entities_are_rejected_and_additions_append() {
        let fixture=Fixture::new();let base=compile_legacy(&fixture.dir).unwrap();let path=fixture.dir.join("skills.kdl");let source=std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,format!("{source}\nskill \"fourth-skill\" {{}}\n")).unwrap();let extended=compile_legacy(&fixture.dir).unwrap();assert_eq!(extended.skills.len(),base.skills.len()+1);for skill in &base.skills{assert_eq!(&extended.skills[skill.id.index()],skill);}
        std::fs::write(&path,source).unwrap();assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("removed skill fourth-skill"));
    }
    #[test]
    fn offers_cannot_read_history_and_disconnected_maps_fail() {
        let fixture=Fixture::new();fixture.replace("storylets.kdl","require \"needs-party\"","require \"recurring-party\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("truth or history"));
        let fixture=Fixture::new();fixture.replace("world.kdl","to \"Illfang's Chamber\"","to \"Burrow Depths\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("disconnected"));
    }
    #[test]
    fn methods_and_quest_teachings_are_checked_against_executable_contracts() {
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();assert_eq!(pack.quests[0].teaches.len(),2);
        let fixture=Fixture::new();fixture.replace("considerations.kdl","input \"upgrade-material-source-unavailable\"","input \"undefined-material-source\"");let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("considerations.kdl:"));assert!(error.contains("unknown input function undefined-material-source"));
        let fixture=Fixture::new();fixture.replace("methods.kdl","argument=\"buy-materials\"","argument=\"undefined-proposal\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("unsupported propose argument"));
        let fixture=Fixture::new();fixture.replace("methods.kdl","argument=\"armor\"","argument=\"undefined-armor\"");let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("methods.kdl:"));assert!(error.contains("unsupported buy argument undefined-armor"));
        let fixture=Fixture::new();fixture.replace("methods.kdl","step \"hunt\" until=\"level-at-least\"","step \"tell\" until=\"level-at-least\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("until can only repeat"));
        let fixture=Fixture::new();fixture.replace("quests.kdl","a \"Horunka Forest\"","a \"undefined-zone\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("unknown location undefined-zone"));
    }
    #[test]
    fn raw_and_expanded_methods_fit_the_intention_budget() {
        let method=|name:&str,goal:&str,count:usize|format!("method {name:?} {{\n for {goal:?}\n min-minutes 60\n{}\n}}\n", " step \"wait\"\n".repeat(count));
        let fixture=Fixture::new();let path=fixture.dir.join("methods.kdl");let source=std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,format!("{source}{}",method("too-long","level-up",9))).unwrap();
        let error=compile(&fixture.dir).expect_err("nine authored steps must fail").to_string();
        assert!(error.contains("methods.kdl:"));assert!(error.contains("authored steps exceed 8"));

        let fixture=Fixture::new();let path=fixture.dir.join("methods.kdl");let source=std::fs::read_to_string(&path).unwrap();
        let parent="method \"expanded-parent\" {\n for \"level-up\"\n min-minutes 60\n step \"wait\"\n step \"acquire-item\" kind=\"subgoal\"\n step \"wait\"\n}\n";
        fixture.replace("goals.kdl","methods \"buy-from-vendor\" \"quest-reward\" \"buy-from-player\"", "methods \"buy-from-vendor\" \"quest-reward\" \"buy-from-player\" \"bounded-child\"");
        std::fs::write(&path,format!("{source}{parent}{}",method("bounded-child","acquire-item",6))).unwrap();
        assert!(compile(&fixture.dir).is_ok());
        std::fs::write(&path,format!("{source}{parent}{}",method("bounded-child","acquire-item",7))).unwrap();
        let error=compile(&fixture.dir).expect_err("nine expanded steps must fail").to_string();
        assert!(error.contains("methods.kdl:"));assert!(error.contains("expanded steps exceed 8"));
    }
    #[test]
    fn extra_scalar_arguments_and_duplicate_numeric_ids_are_rejected() {
        let fixture=Fixture::new();fixture.replace("items.kdl","attack 20","attack 20 999");
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("attack requires 1 positional argument"));
        let fixture=Fixture::new();compile(&fixture.dir).unwrap();let path=fixture.root.join("ids.lock");
        let lock=std::fs::read_to_string(&path).unwrap();std::fs::write(&path,format!("{lock}name \"duplicate-name\" 0\n")).unwrap();
        assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("duplicate numeric ID"));
    }
    #[test]
    fn calibration_warnings_do_not_prevent_experiments() {
        let fixture=Fixture::new();fixture.replace("monsters.kdl","level 3","level 20");assert!(compile(&fixture.dir).is_ok());
        let fixture=Fixture::new();fixture.replace("beta-pack.kdl","stale #true","stale #false");assert!(compile(&fixture.dir).is_ok());
    }
    #[test]
    fn legacy_retirement_keeps_table_slots_and_rejects_live_references() {
        let fixture=Fixture::new();let path=fixture.dir.join("skills.kdl");
        let source=std::fs::read_to_string(&path).unwrap();std::fs::write(&path,format!("{source}\nskill \"retired-skill\" {{}}\n")).unwrap();
        let before=compile_legacy(&fixture.dir).unwrap();let id=before.skills.last().unwrap().id;
        fixture.replace("skills.kdl","skill \"retired-skill\" {}","skill \"retired-skill\" retired=#true {}");
        let retired=compile_legacy(&fixture.dir).unwrap();assert_eq!(retired.skills.len(),before.skills.len());assert!(retired.is_retired(id));
        assert!(std::fs::read_to_string(fixture.root.join("ids.lock")).unwrap().contains("retired=#true"));
        fixture.replace("skills.kdl","retired=#true", "retired=#false");assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("cannot become active"));
        let fixture=Fixture::new();compile_legacy(&fixture.dir).unwrap();fixture.replace("skills.kdl","skill \"smithing\"", "skill \"smithing\" retired=#true");
        assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("reference to retired skill smithing"));
    }

}

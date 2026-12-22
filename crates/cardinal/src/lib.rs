//! Cardinal compiles authored KDL into validated, direct-indexed content tables.

use std::collections::BTreeSet;
#[cfg(test)]
use std::collections::BTreeMap;
#[cfg(test)]
use hashbrown::HashMap;
use hashbrown::HashSet;
use std::path::{Path, PathBuf};
use a2_content::*;
use a2_base::calibration as global_calibration;

pub mod battle;
pub mod release;
pub mod calibration;
mod calibrate;
pub mod story;
pub mod codex;
pub mod telling;
mod error;
mod fighting;
mod fare;
/// The supported KDL reader shared by authored content and native tool configuration.
pub mod kdl;
mod labyrinth;
mod bands;
mod guilds;
mod expeditions;
mod impressions;
mod life;
mod origins;
mod source;
mod tables;

use source::*;
use kdl::Node;
pub use error::{Error, Result};
pub use source::{declarations,export_facet,ways,Declared,numeric_declarations,NumericDeclared,NumericField,NumericSlot};

const CATEGORIES:&[&str]=&["location","edge","monster","encounter-table","pattern","boss","item","vendor","quest","skill","fact","trait","drift","curve","consideration","career","goal","method","verb","rel-rule","memory","chronicle","storylet","name","condition","habit","scale","weapon-type","background","cast","water","game","recipe","chest","dwelling","vista","feast-day","errand","pastime","trap","hidden-room","stress-cause","nerve-entry","deed","fortune-kind","moment","soil","crop","plot","incident","impression"];

/// Compile a base pack, writing dense source-order IDs only after validation succeeds.
pub fn compile(dir:&Path)->Result<Content> { compile_with_overlays(dir,&[]) }

/// Patches are applied in argument order and become part of the fingerprint.
pub fn compile_with_overlays(dir:&Path, overlays:&[PathBuf])->Result<Content> {
    compile_with_calibration(dir,overlays,&global_calibration::CALIBRATION)
}

/// Compile authored values and overlays with one explicit global calibration.
pub fn compile_with_calibration(dir:&Path, overlays:&[PathBuf], calibration:&global_calibration::Calibration)->Result<Content> {
    compile_using_ids(dir,overlays,IdPolicy::Dense,calibration)
}

#[derive(Clone,Copy)]
enum IdPolicy {
    Dense,
    #[cfg(test)]
    LegacyAppendOnly,
}

#[cfg(test)]
fn compile_legacy(dir:&Path)->Result<Content> {compile_using_ids(dir,&[],IdPolicy::LegacyAppendOnly,&global_calibration::CALIBRATION)}

fn compile_using_ids(dir:&Path,overlays:&[PathBuf],policy:IdPolicy,calibration:&global_calibration::Calibration)->Result<Content> {
    let mut nodes=Vec::new();
    let mut entities=Entities::default();
    let mut sources=Vec::new();
    // What each floor's own files declare, kept until the declarations have ids.
    let mut placed=Vec::new();
    for file in source::read_facet(dir,source::Facet::World)? {
        if let Some(floor)=source::floor_of(&file.path)? {
            for source in file.nodes.iter().filter(|source|FLOOR_CATEGORIES.contains(&source.category())) {placed.push((floor,source.clone()));}
        }
        sources.push(SourceFile {path:file.path,blake3:file.blake3});
        absorb_among(file.nodes,false,&mut nodes,&mut entities)?;
    }
    for path in overlays {
        if let Some(file)=source::read_overlay(path,source::Facet::World)? {
            sources.push(SourceFile {path:file.path,blake3:file.blake3});
            absorb_among(file.nodes,true,&mut nodes,&mut entities)?;
        }
    }
    if let Some(source)=nodes.iter().find(|source|source.category()=="storylet"&&text(&source.node,"kind").as_deref()==Some("observe")) {
        return Err(source.error("observer storylets belong to the story facet, not the world pack"));
    }
    let lock_path=source::lock_path(dir,source::Facet::World)?;
    if matches!(policy,IdPolicy::Dense) {
        for source in &nodes {
            if source.node.prop("retired").is_some() {return Err(source.error("retirement is disabled; delete the declaration instead"));}
            if source.category()=="name" {return Err(source.error("author given-names and family-names in population instead of full names"));}
        }
    }
    expand_names(&mut nodes)?;
    let calibrator=calibrate::Calibrator::new(calibration);
    calibrator.validate()?;
    let calibration_stamp=calibrator.stamp(&calibrate::boss_classes(&nodes)?);
    let (ids,lock)=match policy {
        IdPolicy::Dense=>assign_dense_ids(&nodes,CATEGORIES)?,
        #[cfg(test)]
        IdPolicy::LegacyAppendOnly=>assign_legacy_ids(&nodes,&lock_path)?,
    };
    // Calibration cannot turn malformed authored content into an accepted pack.
    // Validate the original resolved declarations before applying nonneutral controls.
    if *calibration!=global_calibration::Calibration::default() { compile_tables(dir,&nodes,&placed,&ids,policy)?; }
    calibrator.world(&mut nodes)?;
    for (_,source) in &mut placed {
        if let Some(effective)=nodes.iter().find(|effective|effective.category()==source.category()&&effective.name().ok()==source.name().ok()) { *source=effective.clone(); }
    }
    sources.push(SourceFile {path:calibrate::SOURCE_PATH.to_owned(),blake3:calibration_stamp});
    let mut pack=compile_tables(dir,&nodes,&placed,&ids,policy)?;
    pack.meta.sources=sources;
    pack.agent_scoring=calibration.agent_scoring;
    pack.world_physics=calibration.world_physics;
    pack.encounter_frequency=calibration.supplies.encounter_frequency;
    pack.remedy_grade_floor=calibration.remedy_grade_floor;
    write_lock(&lock_path,&lock)?;
    Ok(pack)
}

fn compile_tables(dir:&Path,nodes:&[SourceNode],placed:&[(u8,SourceNode)],ids:&Ids,policy:IdPolicy)->Result<Content> {
    let mut pack=Content::empty(&source::pack_name(dir)?);
    tables::compile(nodes,ids,&mut pack)?;
    labyrinth::place(placed,&mut pack)?;
    // A boss a labyrinth names as barring a level is a field boss, and the way it bars is
    // shut until it has fallen: the way's own `opens` is what the world reads.
    for (boss,way) in pack.labyrinths.iter().flat_map(|def|def.levels.iter().enumerate().filter_map(|(order,level)|level.barred_by.map(|boss|(boss,def.way_into(order))))).collect::<Vec<_>>() {
        pack.bosses[boss.index()].field=true;
        let edge=&mut pack.edges[way.index()];
        if edge.opens==a2_content::Opens::Always {edge.opens=a2_content::Opens::Fallen(boss);}
    }
    pack.floors=floors_table(dir,placed,ids,&pack.bosses)?;
    // Hub pairs belong to the generated paid gate graph. An authored route would
    // precede its generated gate and let travel resolve through the wrong edge.
    for source in nodes.iter().filter(|source|source.category()=="edge") {
        let id=ids.values.get(&("edge".to_owned(),source.name()?.to_owned())).expect("authored edges have assigned IDs");
        let edge=&pack.edges[usize::from(*id)];
        if !pack.is_retired(edge.id)&&pack.hub_travel_fee(edge.from,edge.to).is_some() {
            return Err(source.error("floor-hub gates cannot share endpoints with authored routes"));
        }
    }
    climb(&mut pack);
    tables::validate(nodes,&pack)?;
    pack.validate_public_briefings().map_err(Error::new)?;
    pack.resolve_runtime().map_err(Error::new)?;
    if matches!(policy,IdPolicy::Dense) { pack.validate_runtime().map_err(Error::new)?; }
    Ok(pack)
}

/// What follows from the floors table for the ways between floors. A way between two
/// floors that says nothing of what opens it is a stair: it is shut until the boss of the
/// lower floor has fallen. Each floor's first safe authored location is its hub.
/// Instant gates join every pair of hubs, opening when the upper floor unlocks.
/// Gates are written nowhere: their ids follow every written way's.
fn climb(pack:&mut Content) {
    use a2_content::{EdgeDef,Opens};
    let floor_of=|pack:&Content,location:a2_base::ids::LocationId|pack.floors.iter().position(|floor|floor.locations.contains(&location));
    let hubs:Vec<Option<a2_base::ids::LocationId>>=pack.floors.iter().map(|floor|pack.floor_hub(floor.number)).collect();
    for index in 0..pack.edges.len() {
        let edge=pack.edges[index].clone();
        if edge.opens!=Opens::Always {continue;}
        let (Some(from),Some(to))=(floor_of(pack,edge.from),floor_of(pack,edge.to)) else {continue;};
        if from==to {continue;}
        let lower=from.min(to);
        if let Some(boss)=pack.floors[lower].boss {pack.edges[index].opens=Opens::Fallen(boss);}
    }
    if pack.tuning.gate_fee==0 {return;}
    for upper in 0..pack.floors.len() {
        for lower in 0..upper {
            let (Some(from),Some(to))=(hubs[lower],hubs[upper]) else {continue;};
            let Some(boss)=pack.floors[upper-1].boss else {continue;};
            let id=a2_base::ids::EdgeId(u16::try_from(pack.edges.len()).expect("ways fit"));
            pack.edges.push(EdgeDef {id,from,to,minutes:0,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Fallen(boss)});
        }
    }
}

/// The kinds of declaration a floor is said to hold when written under it.
const FLOOR_CATEGORIES:&[&str]=&["location","monster","boss","item","vendor","quest","labyrinth"];

/// The floors a pack is built from, each with what its own files declare, in source order.
/// A floor the manifest lists has a row even when nothing was written under it; a plain
/// directory has the floors its paths name.
fn floors_table(dir:&Path,placed:&[(u8,SourceNode)],ids:&Ids,bosses:&[a2_content::BossDef])->Result<Vec<FloorDef>> {
    use a2_base::ids::{BossId,ItemKindId,LocationId,MonsterId,QuestId,VendorId};
    let mut floors=std::collections::BTreeMap::<u8,FloorDef>::new();
    let row=|number|FloorDef {number,locations:Vec::new(),monsters:Vec::new(),boss:None,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
    for listed in source::manifest(dir)?.map(|manifest|manifest.floors).unwrap_or_default() {
        let number=u8::try_from(listed).map_err(|_|Error::new(format!("{}: floor {listed} is past 255, the last a pack can number",dir.join(source::MANIFEST).display())))?;
        floors.insert(number,row(number));
    }
    // A labyrinth has no id of its own: it is of its floor, and the floor's row has nothing to hold of it.
    for (number,source) in placed.iter().filter(|(_,source)|source.category()!="labyrinth") {
        let floor=floors.entry(*number).or_insert_with(||row(*number));
        let id=ids.values[&(source.category().to_owned(),source.name()?.to_owned())];
        match source.category() {
            "location"=>floor.locations.push(LocationId(id)),
            "monster"=>floor.monsters.push(MonsterId(id)),
            // A floor is complete when its boss falls. A field boss only stands in the way to somewhere, so a floor may have any number of those beside the one.
            "boss"=>if !bosses[usize::from(id)].field && floor.boss.replace(BossId(id)).is_some() {return Err(source.error(format!("floor {number} already has a boss; only one boss's fall completes a floor, and any other is a field boss")));},
            "item"=>floor.items.push(ItemKindId(id)),
            "vendor"=>floor.vendors.push(VendorId(id)),
            "quest"=>floor.quests.push(QuestId(id)),
            other=>unreachable!("{other} is not a floor category"),
        }
    }
    Ok(floors.into_values().collect())
}

/// `absorb_among` for a caller that reads one tree once. `calibrate.rs` uses it, and that file's bytes are part of every
/// pack's calibration stamp, so its call keeps this shape.
#[cfg(test)]
fn absorb(declared:Vec<SourceNode>,overlay:bool,nodes:&mut Vec<SourceNode>)->Result<()> {
    let mut entities=Entities::default();
    for source in nodes.iter() {entities.declare(source);}
    absorb_among(declared,overlay,nodes,&mut entities)
}

/// Takes one file's declarations into the pack being read. An overlay may patch what
/// is already there; a pack's own files only declare. `entities` holds what `nodes` declare.
fn absorb_among(declared:Vec<SourceNode>,overlay:bool,nodes:&mut Vec<SourceNode>,entities:&mut Entities)->Result<()> {
    for source in declared {
        let node=&source.node;
        if source.category()=="patch" {
            if !overlay { return Err(source.error("patch is allowed only in an overlay")); }
            let category=string(node,0).ok_or_else(||source.error("patch requires a category"))?;
            // A pack has one tuning block, one population and one fighting block, so a patch of any of them names nothing more.
            let name=match (matches!(category,"tuning"|"population"|"fighting"|"fare"|"expeditions"|"bands"|"guilds"),string(node,1)) {
                (true,None)=>None,
                (false,Some(name))=>Some(name),
                (true,Some(_))=>return Err(source.error(format!("a patch of {category} names no entity: a pack has one"))),
                (false,None)=>return Err(source.error("patch requires an entity name")),
            };
            let target=nodes.iter_mut().find(|existing|existing.category()==category && name.is_none_or(|name|existing.name().ok()==Some(name))).ok_or_else(||source.error(format!("cannot patch missing {category} {}",name.unwrap_or_default())))?;
            let changes=node.children().ok_or_else(||source.error("patch requires fields"))?;
            let target_children=target.node.ensure_children();
            for change in changes {
                let key=change.name();
                let repeated=matches!(key,"point"|"needs"|"group"|"stock"|"goal"|"consider"|"phase"|"role"|"step"|"drop"|"trait"|"tavern-session"|"xp-danger"|"require"|"abandon-if"|"modifier"|"rung"|"background"|"buy"|"grant"|"standard"|"comfort-food"|"temperament"|"friend"|"starts-with") || (key=="weapon-type" && category=="population") || life::repeated(category,key) || fare::repeated(category,key) || labyrinth::repeated(category,key);
                let candidates:Vec<_>=target_children.iter().enumerate().filter(|(_,field)|field.name()==key && (!repeated || field.arg(0)==change.arg(0)) && (key!="group" || field.prop("count")==change.prop("count")) && (key!="step" || change.prop("selector").is_none() || field.prop("selector")==change.prop("selector")) && (key!="modifier" || (field.prop("stat")==change.prop("stat") && field.prop("kind")==change.prop("kind")))).map(|(index,_)|index).collect();
                if candidates.len()>1 {return Err(source.error(format!("ambiguous patch field {key}")));}
                let matching=candidates.first().copied();
                // `remove=#true` on a line of a repeated field takes the line it names out.
                if change.prop("remove").and_then(|value|value.as_bool())==Some(true) {
                    let index=matching.filter(|_|repeated).ok_or_else(||source.error(format!("cannot remove {key}: no such line, or the field is not repeated")))?;
                    target_children.remove(index);continue;
                }
                if let Some(index)=matching {target_children[index]=change.clone();} else {
                    // Curve points and scale rungs are keyed by input and must remain ordered when an overlay adds an interior one.
                    let insertion=if matches!(key,"point"|"rung") {integer(change,0).and_then(|input|target_children.iter().position(|field|field.name()==key && integer(field,0).is_some_and(|existing|existing>input)))}else{None};
                    if let Some(index)=insertion {target_children.insert(index,change.clone());}else{target_children.push(change.clone());}
                }
            }
            target.path=source.path;target.line=source.line;
        } else {
            if !CATEGORIES.contains(&source.category()) && !life::KEYED.contains(&source.category()) && !matches!(source.category(),"tuning"|"population"|"fare"|"commitment"|"shelf"|"pages"|"briefing"|"chance-draw"|"renown"|"crime"|"violence") && !fighting::owns(source.category()) && !labyrinth::owns(source.category()) && !expeditions::owns(source.category()) && !guilds::owns(source.category()) && !bands::owns(source.category()) {return Err(source.error(format!("unknown category {}",source.category())));}
            if (CATEGORIES.contains(&source.category()) || life::KEYED.contains(&source.category()) || labyrinth::owns(source.category()) || matches!(source.category(),"commitment"|"fighting-style"|"chance-draw")) && !entities.declare(&source) {return Err(source.error("duplicate entity"));}
            nodes.push(source);
        }
    }
    Ok(())
}

// Keep the legacy contract executable while normal compilation permits deletion.
#[cfg(test)]
fn assign_legacy_ids(nodes:&[SourceNode],path:&Path)->Result<(Ids,String)> {
    let mut ids=Ids{values:HashMap::new(),retired:BTreeSet::new()};let mut next=BTreeMap::<String,u16>::new();let mut numeric_ids=BTreeSet::new();let mut lock=String::new();
    if path.exists() {
        lock=std::fs::read_to_string(path)?;
        let doc=kdl::parse(&lock).map_err(|error|Error::new(error).context("parsing ids.lock"))?;
        for node in &doc {
            let category=node.name().to_owned();
            if !CATEGORIES.contains(&category.as_str()) || node.entries().iter().filter(|entry|entry.name().is_none()).count()!=2 || node.children().is_some() {return Err(Error::new(format!("{}: invalid ID lock declaration",path.display())));}
            for entry in node.entries(){if let Some(property)=entry.name() && (property!="retired" || entry.value().as_bool().is_none()){return Err(Error::new(format!("{}: invalid ID lock property",path.display())));}}
            let name=string(node,0).ok_or_else(||Error::new(format!("{}: invalid name in ids.lock",path.display())))?.to_owned();
            let id=u16::try_from(integer(node,1).ok_or_else(||Error::new("invalid ID in ids.lock"))?).map_err(Error::new)?;
            if !numeric_ids.insert((category.clone(),id)) {return Err(Error::new(format!("{}: duplicate numeric ID in {category}",path.display())));}
            let key=(category.clone(),name);
            if node.prop("retired").and_then(|value|value.as_bool())==Some(true){ids.retired.insert(key.clone());}
            if ids.values.insert(key,id).is_some() {return Err(Error::new("duplicate entry in ids.lock"));}
            let cursor=next.entry(category).or_default(); *cursor=(*cursor).max(id.checked_add(1).ok_or_else(||Error::new("content ID capacity exhausted"))?);
        }
        for (category,count) in &next {if numeric_ids.iter().filter(|(entry,_)|entry==category).count()!=usize::from(*count){return Err(Error::new(format!("{}: {category} IDs must be contiguous from zero",path.display())));}}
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
        let retired=source.node.prop("retired").and_then(|value|value.as_bool()).unwrap_or(false);
        if ids.retired.contains(&key) && !retired {return Err(source.error("retired IDs cannot become active again"));}
        if retired && ids.retired.insert(key.clone()) {
            let id=ids.values[&key];let row=format!("{} {:?} {}",key.0,key.1,id);
            lock=lock.replace(&format!("{row}\n"),&format!("{row} retired=#true\n"));
        }
    }
    let active:BTreeSet<_>=nodes.iter().filter(|source|CATEGORIES.contains(&source.category())).map(|source|Ok((source.category().to_owned(),source.name()?.to_owned()))).collect::<Result<_>>()?;
    let mut assigned:Vec<_>=ids.values.keys().collect();assigned.sort();
    for key in assigned { if !active.contains(key) {return Err(Error::new(format!("{}: removed {} {}; retain its definition as a tombstone to preserve direct table indexing",path.display(),key.0,key.1)));} }
    Ok((ids,lock))
}
// Names are generated once at compilation; the simulation selects without replacement
// through its keyed name stream, keeping naming independent of all other randomness.
fn expand_names(nodes:&mut Vec<SourceNode>)->Result<()> {
    let source=nodes.iter().find(|source|source.category()=="population").ok_or_else(||Error::new("exactly one population block is required"))?;
    let given=name_pool(source,"given-names")?;let family=name_pool(source,"family-names")?;
    let more_given=optional_name_pool(source,"more-given-names")?;let more_family=optional_name_pool(source,"more-family-names")?;
    let mut every_given=given.clone();every_given.extend(more_given);let mut every_family=family.clone();every_family.extend(more_family);
    for (label,pool) in [("given-names",&every_given),("family-names",&every_family)] {
        let mut seen=HashSet::new();
        if let Some(repeated)=pool.iter().find(|component|!seen.insert(component.as_str())) {return Err(source.error(format!("duplicate {label} component {repeated}")));}
    }
    every_given.len().checked_mul(every_family.len()).filter(|count|*count<=usize::from(u16::MAX)).ok_or_else(||source.error("name ID capacity exhausted"))?;
    let mut names=HashSet::new();let mut base=Vec::new();let mut appended=Vec::new();
    for (family_at,surname) in every_family.iter().enumerate() {
        for (given_at,first) in every_given.iter().enumerate() {
            let name=format!("{first} {surname}");
            if !names.insert(name.clone()) {return Err(source.error(format!("duplicate generated name {name}")));}
            let mut node=Node::new("name");node.push(name);
            let generated=SourceNode {node,path:source.path.clone(),line:source.line};
            if family_at<family.len()&&given_at<given.len() {base.push(generated);} else {appended.push(generated);}
        }
    }
    // An authored person goes by a name of their own, and it is theirs alone: nobody generated can be given it.
    let mut handles=Vec::new();
    for member in nodes.iter().filter(|source|source.category()=="cast") {
        let handle=text(&member.node,"handle").filter(|handle|!handle.is_empty() && handle.trim()==handle).ok_or_else(||member.error("missing string handle"))?;
        if !names.insert(handle.clone()) {return Err(member.error(format!("handle {handle} is already someone's name")));}
        let mut node=Node::new("name");node.push(handle);
        handles.push(SourceNode {node,path:member.path.clone(),line:member.line});
    }
    nodes.extend(base);nodes.extend(handles);nodes.extend(appended);Ok(())
}

fn optional_name_pool(source:&SourceNode,field_name:&str)->Result<Vec<String>> {
    if children(&source.node).iter().any(|node|node.name()==field_name) {name_pool(source,field_name)} else {Ok(Vec::new())}
}

fn name_pool(source:&SourceNode,field_name:&str)->Result<Vec<String>> {
    let fields:Vec<_>=children(&source.node).iter().filter(|node|node.name()==field_name).collect();
    let node=match fields.as_slice() {
        [node]=>*node,
        []=>return Err(source.error(format!("missing {field_name}"))),
        _=>return Err(source.error(format!("duplicate field {field_name}"))),
    };
    if node.children().is_some() || node.entries().is_empty() {return Err(source.error(format!("{field_name} requires a nonempty string list")));}
    let mut seen=HashSet::new();let mut names=Vec::new();
    for entry in node.entries() {
        let value=entry.value().as_string().filter(|value|!value.is_empty() && value.trim()==*value);
        if entry.name().is_some() || value.is_none() {return Err(source.error(format!("{field_name} requires nonempty trimmed strings")));}
        let value=value.expect("validated name component");
        if !seen.insert(value) {return Err(source.error(format!("duplicate {field_name} component {value}")));}
        names.push(value.to_owned());
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
    static NEXT:AtomicU32=AtomicU32::new(0);

    /// Checks every case of a table whose cases each compile a tree of their own, on as many
    /// threads as the machine has, so the table costs its slowest share and not the sum of its
    /// cases. A case that fails panics again here with its own message.
    pub(crate) fn each_in_parallel<T:Sync>(cases:&[T],check:impl Fn(&T)+Sync) {
        let threads=std::thread::available_parallelism().map_or(1,usize::from).min(cases.len().max(1));
        let next=AtomicUsize::new(0);
        std::thread::scope(|scope| {
            let workers:Vec<_>=(0..threads).map(|_|scope.spawn(|| while let Some(case)=cases.get(next.fetch_add(1,Ordering::Relaxed)) {check(case);})).collect();
            for worker in workers {if let Err(panic)=worker.join() {std::panic::resume_unwind(panic);}}
        });
    }
    pub(crate) struct Fixture { pub(crate) root:PathBuf, pub(crate) dir:PathBuf }
    impl Fixture {
        pub(crate) fn new()->Self {
            let root=std::env::temp_dir().join(format!("a2-cardinal-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
            let dir=root.join("floor1");std::fs::create_dir_all(&dir).unwrap();
            // The world's part of the shipped tree, as a directory of that pack alone.
            source::export_facet(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),"world",&dir).unwrap();
            // These tests are of one floor, whatever the shipped packs are built from: of what
            // was written out, the fixture keeps the first floor's.
            for entry in std::fs::read_dir(dir.join("floors")).unwrap() {let path=entry.unwrap().path();if path.file_name().is_some_and(|name|name!="1") {std::fs::remove_dir_all(path).unwrap();}}
            Self {root,dir}
        }
        /// The one file of that name, wherever in the pack it lies. A name with a directory in
        /// it is matched by its last components, for a file name more than one directory uses.
        fn file(&self,name:&str)->PathBuf {
            let rules=self.dir.join("rules/world").join(name);
            if rules.is_file() {return rules;}
            let found:Vec<_>=source::source_files(&self.dir).unwrap().into_iter().filter(|path|path.ends_with(name)).collect();
            assert_eq!(found.len(),1,"one file named {name}");
            found.into_iter().next().unwrap()
        }
        pub(crate) fn replace(&self,file:&str,from:&str,to:&str) {let path=self.file(file);let text=std::fs::read_to_string(&path).unwrap();assert!(text.contains(from));std::fs::write(path,text.replace(from,to)).unwrap();}
        fn remove_field(&self,file:&str,field:&str) {
            let path=self.file(file);let source=std::fs::read_to_string(&path).unwrap();
            let prefix=format!("{field} ");let lines:Vec<_>=source.lines().filter(|line|line.trim_start().starts_with(&prefix)).collect();
            assert_eq!(lines.len(),1,"the fixture removes exactly one domain field");
            std::fs::write(path,source.replacen(&format!("{}\n",lines[0]),"",1)).unwrap();
        }
        fn declared(&self,category:&str)->Vec<source::SourceNode> {
            source::read_facet(&self.dir,source::Facet::World).unwrap().into_iter().flat_map(|file|file.nodes).filter(|node|node.category()==category).collect()
        }
        fn names(&self,category:&str)->Vec<String> {self.declared(category).into_iter().map(|node|node.name().unwrap().to_owned()).collect()}
    }
    impl Drop for Fixture {fn drop(&mut self){std::fs::remove_dir_all(&self.root).unwrap();}}

    impl Fixture {
        fn name_pools(&self,given:Option<&[&str]>,family:Option<&[&str]>) {
            let path=self.file("population.kdl");
            let source=std::fs::read_to_string(&path).unwrap().lines().filter(|line|!["given-names ","family-names ","more-given-names ","more-family-names "].iter().any(|field|line.trim_start().starts_with(field))).collect::<Vec<_>>().join("\n");
            let mut fields=String::new();
            for (name,pool) in [("given-names",given),("family-names",family)] {
                if let Some(pool)=pool {fields.push_str(&format!("    {name}{}\n",pool.iter().map(|value|format!(" {value:?}")).collect::<String>()));}
            }
            std::fs::write(path,source.replacen("\n}",&format!("\n{fields}}}"),1)).unwrap();
        }
    }

    #[test]
    fn exploration_durations_are_required_positive_and_within_the_shared_verb_bounds() {
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();
        assert_eq!((pack.tuning.explore_minutes,pack.tuning.dungeon_explore_minutes),(120,60));
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().tuning,pack.tuning);
        for (name,value) in [("explore-minutes",120),("dungeon-explore-minutes",60)] {
            let fixture=Fixture::new();fixture.replace("tuning.kdl",&format!("    {name} {value}\n"),"");
            assert!(compile(&fixture.dir).unwrap_err().to_string().contains(&format!("missing integer {name}")));
            for invalid in [0,59,121] {
                let fixture=Fixture::new();fixture.replace("tuning.kdl",&format!("{name} {value}"),&format!("{name} {invalid}"));
                let error=compile(&fixture.dir).unwrap_err().to_string();
                assert!(error.contains("tuning.kdl:1:"),"{error}");
                assert!(error.contains(&format!("{name} must be positive and within the explore verb bounds")),"{error}");
            }
        }
    }

    #[test]
    fn progression_tuning_compiles_and_rejects_invalid_curve_fields() {
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();
        assert_eq!((pack.tuning.xp_first_level,pack.tuning.xp_growth,pack.tuning.encounter_xp,pack.tuning.discovery_xp),(1000,1150,300,80));
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().tuning,pack.tuning);
        for (name,value,invalid,message) in [("xp-first-level",1000,0,"xp-first-level must be positive"),("encounter-xp",300,0,"encounter-xp must be positive"),("xp-growth",1150,1000,"xp-growth must exceed 1000")] {
            let fixture=Fixture::new();fixture.replace("tuning.kdl",&format!("{name} {value}"),&format!("{name} {invalid}"));
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains("tuning.kdl:1:"));assert!(error.contains(message),"{error}");
        }
        let fixture=Fixture::new();fixture.replace("tuning.kdl","xp-first-level 1000","xp-first-level 1");
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("level XP cost must grow each level"));
        for (name,value) in [("xp-first-level",1000),("xp-growth",1150),("encounter-xp",300)] {
            let fixture=Fixture::new();fixture.replace("tuning.kdl",&format!("    {name} {value}\n"),"");
            assert!(compile(&fixture.dir).unwrap_err().to_string().contains(&format!("missing integer {name}")));
        }
    }

    #[test]
    fn content_deletion_reindexes_dense_tables_and_rebuilds_the_lock() {
        let fixture=Fixture::new();let base=compile(&fixture.dir).unwrap();
        let path=fixture.file("skills.kdl");let source=std::fs::read_to_string(&path).unwrap();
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
    fn shipped_encounter_rosters_fit_their_advertised_level_bands() {
        let pack=compile(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        for location in &pack.locations {if let Some(table)=location.encounter_table {
            for group in &pack.encounter_tables[table.index()].groups {let monster=&pack.monsters[group.monster.index()];
                assert!((location.level_min..=location.level_max).contains(&monster.level),"{} level {} outside {} {}..{}",monster.name,monster.level,location.name,location.level_min,location.level_max);
            }
        }}
    }
    #[test]
    fn the_ladder_keeps_the_levels_and_beds_of_the_floors_written_by_hand_and_the_kill_pay_of_the_tenth() {
        let pack=compile(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        for floor in &pack.floors {
            let rung=a2_content::ladder::rung(floor.number).unwrap();
            let levels=floor.monsters.iter().map(|monster|pack.monsters[monster.index()].level);
            assert_eq!((levels.clone().min().unwrap(),levels.max().unwrap()),(u16::from(rung.new_levels.least),u16::from(rung.new_levels.most)),"floor {} levels",floor.number);
            let lord=&pack.bosses[floor.boss.unwrap().index()];
            assert_eq!(lord.raid_min_level,u16::from(rung.lord_level),"floor {} lord",floor.number);
            if let Some(field)=pack.bosses.iter().find(|boss|boss.field&&floor.locations.contains(&boss.location)) {assert_eq!(field.raid_min_level,u16::from(rung.field_boss_level),"floor {} field boss",floor.number);}
            let bed=floor.locations.iter().map(|location|u32::from(pack.locations[location.index()].inn_price)).filter(|price|*price>0).min().unwrap();
            assert_eq!(bed,rung.bed_price,"floor {} bed",floor.number);
        }
        let ten=pack.floors.iter().find(|floor|floor.number==10).unwrap();
        let pay=ten.monsters.iter().map(|monster|&pack.monsters[monster.index()]);
        let prices=a2_content::ladder::rung(10).unwrap().prices.unwrap();
        assert_eq!((u32::from(pay.clone().map(|monster|monster.col_min).min().unwrap()),u32::from(pay.map(|monster|monster.col_max).max().unwrap())),(prices.kill_pay.least,prices.kill_pay.most));
    }
    #[test]
    fn the_cost_of_a_level_fits_at_the_top_of_the_ladder() {
        let pack=compile(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let highest=a2_content::ladder::rungs().map(|rung|rung.lord_level).max().unwrap();
        assert!(highest<=a2_content::ladder::LEVEL_CEILING);
        let cost=pack.tuning.xp_to_next(a2_content::ladder::LEVEL_CEILING);
        assert!(cost>pack.tuning.xp_to_next(highest));
        assert!(pack.tuning.total_xp(a2_content::ladder::LEVEL_CEILING,cost-1)>u64::from(cost));
    }
    #[test]
    fn generated_names_are_unique_and_seeded_at_spawn() {
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();assert_eq!(pack.names.len(),10_500+pack.cast.len(),"every generated name, and every handle");
        assert_eq!(pack.names.iter().collect::<BTreeSet<_>>().len(),pack.names.len());
        assert_eq!(pack.names[0],"Haruto Sato");assert_eq!(pack.names[999],"Akira Yamazaki");
        let names=|seed|a2_sim::World::new(&pack,&a2_battle::BattlePack::default(),seed).players.iter().map(|player|player.name).collect::<Vec<_>>();
        let first=names(1);assert_eq!(first,names(1));assert_ne!(first,names(2));
        assert_eq!(first.iter().collect::<BTreeSet<_>>().len(),usize::from(pack.population.count));
    }

    #[test]
    fn more_name_pools_append_after_the_handles_and_never_move_a_locked_name_id() {
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let handles=pack.cast.len();
        let handle_ids:BTreeSet<usize>=pack.cast.iter().map(|member|member.handle.index()).collect();
        assert_eq!(handle_ids,(1000..1000+handles).collect(),"the handles follow the first thousand pairs");
        assert_eq!(pack.names[1000+handles],"Hiroto Sato","the first appended pair is the first family with the first more-given name");
        assert!(pack.names[1000+handles..].iter().all(|name|name.contains(' ')),"everything after the handles is a generated pair");
        assert_eq!(pack.names.len(),1000+handles+9500);
        let capped:Vec<_>=(0..300).map(|value|format!("More{value}")).collect();let borrowed:Vec<_>=capped.iter().map(String::as_str).collect();
        let base=Fixture::new();base.name_pools(Some(&["Haruto"]),Some(&["Sato"]));
        let path=base.file("population.kdl");let source=std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,source.replacen("\n}",&format!("\n    more-given-names{}\n    more-family-names{}\n}}",borrowed.iter().map(|value|format!(" {value:?}")).collect::<String>(),borrowed.iter().map(|value|format!(" {value:?}")).collect::<String>()),1)).unwrap();
        assert!(compile(&base.dir).unwrap_err().to_string().contains("name ID capacity exhausted"));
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
    fn armor_slots_are_authored_and_refuse_missing_unknown_or_nonarmor_slots() {
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();
        assert!(pack.items.iter().all(|item|(item.kind==ItemKind::Armor)==item.armor_slot.is_some()));
        for (from,to,message) in [
            ("        armor-slot \"torso\"\n","","every armor item requires an armor-slot"),
            ("armor-slot \"torso\"","armor-slot \"finger\"","unknown armor-slot finger"),
            ("kind \"weapon\"","kind \"weapon\"\n        armor-slot \"head\"","other items cannot have one"),
        ] {
            let fixture=Fixture::new();fixture.replace("items.kdl",from,to);
            let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains(message),"{error}");
        }
    }

    #[test]
    fn runtime_references_reject_missing_named_definitions_at_compile_and_load() {
        let fixture=Fixture::new();
        fixture.replace("facts.kdl","fact \"vendor-price\"","fact \"vendor-prcie\"");
        let error=compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("missing runtime fact vendor-price"),"{error}");
        assert!(!fixture.root.join("ids.lock").exists());

        let fixture=Fixture::new();
        let mut pack=compile(&fixture.dir).unwrap();
        pack.facts.iter_mut().find(|fact|fact.name=="vendor-price").unwrap().name="vendor-prcie".into();
        assert!(matches!(Content::from_bytes(&pack.to_bytes()),Err(a2_content::LoadError::Runtime(message)) if message.contains("missing runtime fact vendor-price")));
    }

    #[test]
    fn floor_pack_roundtrip_and_stable_ids() {
        let fixture=Fixture::new();let first=compile(&fixture.dir).unwrap();let lock=std::fs::read(fixture.root.join("ids.lock")).unwrap();
        let second=compile(&fixture.dir).unwrap();assert_eq!(first,second);assert_eq!(first,Content::from_bytes(&first.to_bytes()).unwrap());
        assert_eq!(lock,std::fs::read(fixture.root.join("ids.lock")).unwrap());
        assert_eq!(first.locations.iter().map(|location|location.name.clone()).collect::<Vec<_>>(),fixture.names("location"));
        assert_eq!(first.facts.iter().map(|fact|fact.name.clone()).collect::<Vec<_>>(),fixture.names("fact"));
        assert_eq!(first.verbs.iter().map(|verb|verb.name.clone()).collect::<Vec<_>>(),fixture.names("verb"));
        assert_eq!(first.population.count,200);
        assert!(first.chronicle_kinds.iter().find(|kind|kind.name=="upgrade").unwrap().magnitude_curve.is_some());
        assert!(first.chronicle_kinds.iter().find(|kind|kind.name=="career-change").unwrap().magnitude_curve.is_none());
        let death=&first.chronicle_kinds.iter().find(|kind|kind.name=="death").unwrap().schema;
        assert_eq!(death.roles.iter().map(|role|role.name.as_str()).collect::<Vec<_>>(),vec!["who"]);
        assert_eq!(death.fields[0].name,"cause");
        assert_eq!(death.fields[0].value_type,ChronicleValueType::Id(a2_content::ChronicleDomain::DeathCause));
        assert!(death.caused);
        for path in source_files(&fixture.dir).unwrap() {let source=std::fs::read_to_string(&path).unwrap();std::fs::write(path,source.replace('\n',"\r\n")).unwrap();}
        assert_eq!(first,compile(&fixture.dir).unwrap());
        for (index,location) in first.locations.iter().enumerate(){assert_eq!(location.id.index(),index);}
    }
    #[test]
    fn the_shared_source_module_reproduces_the_committed_world_lock_and_a_stable_fingerprint() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf();
        let committed=std::fs::read(root.join("content/ids.lock")).unwrap();
        let first=compile(&root.join("content")).unwrap();
        assert_eq!(std::fs::read(root.join("content/ids.lock")).unwrap(),committed,"compiling the shipped tree must not change content/ids.lock");
        assert_eq!(first.fingerprint(),compile(&root.join("content")).unwrap().fingerprint());
    }
    #[test]
    fn chronicle_actor_roles_are_ordered_and_the_optional_role_must_be_last() {
        let fixture=Fixture::new();
        fixture.replace("chronicle.kdl","    actor \"who\"\n    value \"cause\" type=\"death-cause\"","    actor \"who\" optional=#true\n    actor \"witness\"\n    value \"cause\" type=\"death-cause\"");
        let error=compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("the optional actor role is last"),"{error}");
    }
    #[test]
    fn boss_scouting_waits_for_preparation_in_the_authored_pack() {
        use a2_base::{Permille,SimTime};
        use a2_base::ids::PlayerId;
        use a2_sim::{Belief,FactKey,Source,World};
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let mut world=World::new(&pack,&a2_battle::BattlePack::default(),1);
        let player=PlayerId(0);
        let danger=pack.facts.iter().find(|fact|fact.name=="zone-danger").unwrap().id;
        let field=pack.locations.iter().find(|location|location.name=="West Field").unwrap().id;
        world.players[player.index()].beliefs.push(Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:danger,a:u32::from(field.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
        let scout=pack.methods.iter().find(|method|method.name=="scout-boss-room").unwrap().id;
        let train=pack.methods.iter().find(|method|method.name=="train-for-boss").unwrap().id;
        let navigation=pack.considerations.iter().find(|consideration|consideration.input=="boss-navigation-needed").unwrap().id;
        assert!(pack.methods[scout.index()].considerations.iter().any(|consideration|consideration.consideration==navigation&&consideration.gate),"boss scouting requires a remaining navigation need in the compiled authored pack");
        let mut view=world.observe(player);
        for value in &mut view.mind.traits {value.value=if matches!(pack.traits[value.kind.index()].name.as_str(),"boldness"|"ambition"){Permille::ONE}else{Permille::ZERO};}
        view.mind=a2_sim::agent::review(&view,&pack);assert_eq!(pack.careers[view.mind.career.as_ref().unwrap().index()].name,"frontliner");
        let trace=a2_sim::agent::trace(&view,&pack);
        assert!(!trace.methods.iter().find(|method|method.id==scout.0).unwrap().allowed,"boss scouting must not eclipse its level prerequisite");
        assert!(trace.methods.iter().find(|method|method.id==train.0).unwrap().allowed,"a known rewarding training source must remain available");
        view.me.level=u8::try_from(pack.bosses[pack.floors[0].boss.unwrap().index()].raid_min_level).unwrap();view.mind.intention=None;
        let trace=a2_sim::agent::trace(&view,&pack);
        assert!(trace.methods.iter().find(|method|method.id==scout.0).unwrap().allowed,"prepared players can still scout a subjectively safe novel frontier");
    }
    #[test]
    fn authored_armor_preparation_buys_equips_and_keeps_training_available() {
        use a2_base::{Permille,SimTime};
        use a2_base::ids::PlayerId;
        use a2_sim::{Belief,FactKey,Source,World};
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let mut world=World::new(&pack,&a2_battle::BattlePack::default(),1);
        let player=PlayerId(0);world.setup_external(player,0).unwrap();world.queue.clear();
        let danger=pack.facts.iter().find(|fact|fact.name=="zone-danger").unwrap().id;
        let field=pack.locations.iter().find(|location|location.name=="West Field").unwrap().id;
        world.players[player.index()].beliefs.push(Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:danger,a:u32::from(field.0),b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
        let material=pack.facts.iter().find(|fact|fact.name=="zone-material").unwrap().id;let needed=pack.items.iter().find(|item|item.name=="Boar Hide").unwrap().id;
        world.players[player.index()].beliefs.push(Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:material,a:u32::from(field.0),b:u32::from(needed.0)},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
        let armor=pack.methods.iter().find(|method|method.name=="buy-armor-for-boss").expect("authored armor preparation is reachable from boss preparation").id;
        let train=pack.methods.iter().find(|method|method.name=="train-for-boss").unwrap().id;
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();
        for value in &mut view.mind.traits {value.value=if matches!(pack.traits[value.kind.index()].name.as_str(),"boldness"|"ambition"){Permille::ONE}else{Permille::ZERO};}
        view.mind=a2_sim::agent::review(&view,&pack);
        assert_eq!(view.mind.intention.as_ref().unwrap().method,armor);
        let mut poor=view.clone();poor.me.col=0;poor.mind.intention=None;
        let trace=a2_sim::agent::trace(&poor,&pack);
        assert!(!trace.methods.iter().find(|method|method.id==armor.0).unwrap().allowed);
        assert!(trace.methods.iter().find(|method|method.id==train.0).unwrap().allowed);
        let mut pledged=view.clone();pledged.mind.intention=None;
        pledged.me.raid=Some(a2_protocol::RaidStatus {id:a2_base::ids::RaidId(0),boss:pack.floors[0].boss.unwrap(),leader:PlayerId(1),members:vec![PlayerId(1),player],next_action:None});
        let trace=a2_sim::agent::trace(&pledged,&pack);
        assert!(!trace.methods.iter().any(|method|method.allowed&&matches!(pack.methods[usize::from(method.id)].name.as_str(),"buy-armor-for-boss"|"buy-weapon-for-boss")),"a raider pledged to a formed raid does not leave it to shop for the boss");
        world.players[player.index()].mind=view.mind.clone().into();
        let report=world.apply(player,a2_sim::agent::decide(&view,&pack));assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        let owned=world.players[player.index()].unique_items.iter().copied().filter(|id|pack.items[world.items[id.index()].kind.index()].kind==ItemKind::Armor).collect::<Vec<_>>();
        assert_eq!(owned.len(),1);assert_eq!(world.items[owned[0].index()].durability,pack.items[world.items[owned[0].index()].kind.index()].durability,"bought whole");assert!(world.items[owned[0].index()].durability>0,"armor wears, so it has something to wear down");
        let ends=world.players[player.index()].activity.as_ref().unwrap().ends;world.run_until(ends);
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();view.mind=a2_sim::agent::review(&view,&pack);
        assert!(!a2_sim::agent::trace(&view,&pack).methods.iter().any(|method|method.allowed && pack.methods[usize::from(method.id)].name.starts_with("buy-armor-for-")),"owned armor prevents a duplicate purchase before equipping");
        let report=world.apply(player,a2_sim::agent::decide(&view,&pack));assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        assert!(world.players[player.index()].armor.contains(owned[0]));
        assert_eq!(world.players[player.index()].unique_items.iter().filter(|id|pack.items[world.items[id.index()].kind.index()].kind==ItemKind::Armor).count(),1);
    }
    #[test]
    fn an_accepted_quest_teaches_its_source_and_earned_weapon_is_equipped() {
        use a2_base::ids::PlayerId;
        use a2_sim::World;
        // A pack with no rules for the shelf, the pack or medicine: nothing is bought or seen to before the quest is taken.
        let fixture=Fixture::new();let mut pack=compile(&fixture.dir).unwrap();pack.medicine=Default::default();pack.apothecary=Default::default();pack.population.kit=Vec::new();
        let mut world=World::new(&pack,&a2_battle::BattlePack::default(),1);
        let player=PlayerId(0);let quest=&pack.quests[0];world.setup_external(player,0).unwrap();
        world.players[player.index()].body.location=quest.location;world.players[player.index()].map.stand_in(quest.location);
        assert_eq!(world.advance_until_external(),Some(player));world.queue.clear();
        let mut view=world.observe(player);view.here.players.clear();view.opportunities.clear();view.mind=a2_sim::agent::review(&view,&pack);
        let acquire=pack.goals.iter().find(|goal|goal.name=="acquire-item").unwrap();let mut goal=view.mind.goals[0].clone();
        goal.kind=acquire.id;goal.target=i32::from(quest.reward.0);goal.failures=0;goal.abandonment.clear();
        view.mind.goals=[goal].into();view.mind.intention=None;view.mind.last_review_day=Some(view.time.day);view.mind=a2_sim::agent::review(&view,&pack);
        assert_eq!(pack.methods[view.mind.intention.as_ref().unwrap().method.index()].name,"quest-reward");world.players[player.index()].mind=view.mind.clone().into();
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
        let fields=[("player-upgrade-success-base",500),("player-upgrade-skill-divisor",2),("smithing-success-gain-multiplier",2),("conflicting-evidence-divisor",2),("misinformation-trust-divisor",5),("encounter-group-danger-after",2),("encounter-group-danger-cap",1)];
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();let tuning=&pack.tuning;
        assert_eq!((tuning.player_upgrade_success_base,tuning.player_upgrade_skill_divisor,tuning.smithing_success_gain_multiplier,tuning.conflicting_evidence_divisor,tuning.misinformation_trust_divisor,tuning.encounter_group_danger_after,tuning.encounter_group_danger_cap),(500,2,2,2,5,2,1));
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().tuning,pack.tuning);
        for (name,value) in fields {
            let fixture=Fixture::new();let path=fixture.file("tuning.kdl");let source=std::fs::read_to_string(&path).unwrap();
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
        for (name,value) in [("player-upgrade-success-base",500),("smithing-success-gain-multiplier",2),("encounter-group-danger-after",2),("encounter-group-danger-cap",1)] {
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
        let fixture=Fixture::new();fixture.replace("tuning.kdl","gossip-facts 2","gossip-facts 0");
        for name in ["gossip-worth-by-price","gossip-stake-by-relevance"] {fixture.replace("tuning.kdl",&format!("curve {name:?} {{"),&format!("curve {name:?} retired=#true {{"));}
        let mut disabled=global_calibration::CALIBRATION;disabled.tuning.gossip_facts=Some(0);
        let content=compile_using_ids(&fixture.dir,&[],IdPolicy::LegacyAppendOnly,&disabled).unwrap();assert_eq!(content.tuning.gossip_facts,0);
    }
    #[test]
    fn gossip_ranking_requires_active_nonnegative_bonus_curves() {
        for name in ["gossip-worth-by-price","gossip-stake-by-relevance"] {
            let fixture=Fixture::new();fixture.replace("tuning.kdl","gossip-facts 2","gossip-facts 3");fixture.replace("tuning.kdl",&format!("curve {name:?} {{"),&format!("curve \"unused-{name}\" {{"));
            let error=compile(&fixture.dir).expect_err("playable gossip requires both authored bonus curves").to_string();
            assert!(error.contains("tuning.kdl:"));assert!(error.contains(&format!("missing active gossip curve {name}")));
        }
        let fixture=Fixture::new();fixture.replace("tuning.kdl","gossip-facts 2","gossip-facts 3");fixture.replace("tuning.kdl","curve \"gossip-worth-by-price\" {","curve \"gossip-worth-by-price\" retired=#true {");
        assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("missing active gossip curve gossip-worth-by-price"));
        let fixture=Fixture::new();fixture.replace("tuning.kdl","gossip-facts 2","gossip-facts 3");fixture.replace("tuning.kdl","point 120 6000","point 120 -1");
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("gossip bonuses must start at zero and remain nonnegative and nondecreasing"));
    }
    #[test]
    fn overlay_changes_values_and_fingerprint_without_renumbering() {
        let fixture=Fixture::new();let base=compile(&fixture.dir).unwrap();
        let overlay=fixture.root.join("hard-field.kdl");std::fs::write(&overlay,"patch monster \"Dire Wolf\" { level 99 }\npatch curve \"risk-acceptance\" { point 200 50 }\npatch curve \"uncertainty-danger-by-travel-minutes\" {\npoint 90 5\npoint 240 6\n}\n").unwrap();
        let patched=compile_with_overlays(&fixture.dir,&[overlay]).unwrap();let original=base.monsters.iter().find(|monster|monster.name=="Dire Wolf").unwrap();let changed=&patched.monsters[original.id.index()];
        assert_eq!(changed.level,99);assert_eq!(changed.id,original.id);assert_ne!(base.fingerprint(),patched.fingerprint());
        let uncertainty=patched.curves.iter().find(|curve|curve.name=="uncertainty-danger-by-travel-minutes").unwrap();
        // The points the overlay names take its values; the ones it does not are the pack's as authored.
        let authored=base.curves.iter().find(|curve|curve.name=="uncertainty-danger-by-travel-minutes").unwrap();
        for minutes in [20,60] {assert_eq!(uncertainty.curve.eval(minutes),authored.curve.eval(minutes));}
        for (minutes,levels) in [(90,5),(240,6)] {assert_eq!(uncertainty.curve.eval(minutes),levels);}
        assert_eq!(patched.curves.iter().find(|curve|curve.name=="risk-acceptance").unwrap().curve.eval(200),50);
    }
    #[test]
    fn curve_segment_overflow_is_rejected_at_its_source() {
        let fixture=Fixture::new();
        let path=fixture.dir.join("rules/world/portability-curve.kdl");
        std::fs::write(&path,"pack \"world\"\ncurve \"overflowing-interpolation\" {\npoint -2147483648 -2147483648\npoint 2147483647 2147483647\n}\n").unwrap();
        let error=compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("portability-curve.kdl:"),"{error}");
        assert!(error.contains("i64 interior interpolation products"),"{error}");
    }

    #[test]
    fn invalid_curves_unknown_fields_and_missing_tuning_fail() {
        let fixture=Fixture::new();fixture.replace("tuning.kdl","point 200 100","point 0 100");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("strictly ascending"));
        let fixture=Fixture::new();fixture.replace("world.kdl","inn-price 10","inn-price 10\n    typo 7");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("unknown field typo"));
        let fixture=Fixture::new();fixture.remove_field("tuning.kdl","hp-base");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("missing integer hp-base"));
        let fixture=Fixture::new();fixture.replace("items.kdl","attack 20","attack \"invalid\"");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("attack must be an integer"));
        let fixture=Fixture::new();fixture.replace("careers.kdl","gate=#true","gate=1");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("invalid property type gate"));
        let fixture=Fixture::new();fixture.replace("tuning.kdl","wealth-loss-threshold 500","wealth-loss-threshold 1001");let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("tuning.kdl:"));assert!(error.contains("shock thresholds"));
        let fixture=Fixture::new();fixture.replace("tuning.kdl","knowledge-sales-week-target 5","knowledge-sales-week-target 0");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("weekly knowledge sales target must be positive"));
    }
    #[test]
    fn legacy_removed_entities_are_rejected_and_additions_append() {
        let fixture=Fixture::new();let base=compile_legacy(&fixture.dir).unwrap();let path=fixture.file("skills.kdl");let source=std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,format!("{source}\nskill \"fourth-skill\" {{}}\n")).unwrap();let extended=compile_legacy(&fixture.dir).unwrap();assert_eq!(extended.skills.len(),base.skills.len()+1);for skill in &base.skills{assert_eq!(&extended.skills[skill.id.index()],skill);}
        std::fs::write(&path,source).unwrap();assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("removed skill fourth-skill"));
    }
    #[test]
    fn legacy_removal_reports_the_first_name_in_category_order() {
        let fixture=Fixture::new();let path=fixture.file("skills.kdl");let source=std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,format!("{source}\nskill \"z-last-skill\" {{}}\nskill \"a-first-skill\" {{}}\n")).unwrap();
        compile_legacy(&fixture.dir).unwrap();std::fs::write(&path,source).unwrap();
        let error=compile_legacy(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("removed skill a-first-skill"),"{error}");
    }
    #[test]
    fn offers_cannot_read_history_and_disconnected_maps_fail() {
        let fixture=Fixture::new();fixture.replace("storylets.kdl","require \"needs-party\"","require \"recurring-party\"");assert!(compile(&fixture.dir).is_err(),"a pattern over the chronicle is no predicate an offer can require");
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
    fn a_public_briefing_teaches_only_its_authored_fact_to_every_controller_at_its_hub() {
        use a2_base::ids::PlayerId;
        use a2_sim::{FactKey, Source, World};
        let fixture=Fixture::new();
        let pack=compile(&fixture.dir).unwrap();
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        let mut world=World::new(&pack,&a2_battle::BattlePack::default(),1);
        world.setup_external(PlayerId(0),0).unwrap();
        let danger=pack.facts.iter().find(|fact|fact.name=="zone-danger").unwrap().id;
        let west=pack.locations.iter().find(|place|place.name=="West Field").unwrap().id;
        let east=pack.locations.iter().find(|place|place.name=="East Hills").unwrap().id;
        let key=FactKey {kind:danger,a:u32::from(west.0),b:0};
        for id in [PlayerId(0),PlayerId(1)] {
            let held=world.players[id.index()].beliefs.iter().find(|belief|belief.key==key).unwrap();
            assert_eq!(held.value,world.truth(&key).unwrap());
            assert_eq!(held.source,Source::Observed);
            assert_eq!(held.confidence,a2_base::Permille::ONE);
            assert!(!world.players[id.index()].map.been(west));
            assert!(!world.players[id.index()].beliefs.iter().any(|belief|belief.key.kind==danger&&belief.key.a==u32::from(east.0)));
            let owned=world.observe(id);
            assert!(owned.beliefs.iter().any(|belief|belief.fact.kind==danger&&belief.fact.a==u32::from(west.0)));
        }
    }

    #[test]
    fn public_briefings_reject_unsafe_duplicate_secret_and_non_teaching_fields() {
        for (source,expected) in [
            ("briefing \"West Field\" { teach \"zone-danger\" { a \"West Field\"; } }", "safe public hub"),
            ("briefing \"Town of Beginnings\" { teach \"zone-danger\" { a \"West Field\"; } }\nbriefing \"Town of Beginnings\" { teach \"zone-danger\" { a \"East Hills\"; } }", "duplicate briefing"),
            ("briefing \"Town of Beginnings\" { teach \"zone-danger\" { a \"Hidden Hollow\"; } }", "hidden place"),
            ("briefing \"Town of Beginnings\" { goal \"level-up\"; }", "unknown field goal"),
        ] {
            let fixture=Fixture::new();std::fs::write(fixture.file("briefing.kdl"),format!("pack \"world\"\n{source}\n")).unwrap();
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(expected),"{error}");
        }
    }
    #[test]
    fn raw_and_expanded_methods_fit_the_intention_budget() {
        let method=|name:&str,goal:&str,count:usize|format!("method {name:?} {{\n says \"wait about\"\n for {goal:?}\n min-minutes 60\n{}\n}}\n", " step \"wait\"\n".repeat(count));
        let fixture=Fixture::new();let path=fixture.file("methods.kdl");let source=std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,format!("{source}{}",method("too-long","level-up",9))).unwrap();
        let error=compile(&fixture.dir).expect_err("nine authored steps must fail").to_string();
        assert!(error.contains("methods.kdl:"));assert!(error.contains("authored steps exceed 8"));

        let fixture=Fixture::new();let path=fixture.file("methods.kdl");let source=std::fs::read_to_string(&path).unwrap();
        let parent="method \"expanded-parent\" {\n says \"wait about\"\n for \"level-up\"\n min-minutes 60\n step \"wait\"\n step \"acquire-item\" kind=\"subgoal\"\n step \"wait\"\n}\n";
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
    fn a_native_receipt_schema_change_is_a_compile_error() {
        let fixture=Fixture::new();
        fixture.replace("apothecary.kdl","    actor \"carrier\"\n}","    actor \"carrier\"\n    value \"count\" type=\"number\"\n}");
        let error=compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("pack-full")&&error.contains("native receipt"),"{error}");
    }

    #[test]
    fn calibration_warnings_do_not_prevent_experiments() {
        let fixture=Fixture::new();
        let overlay=fixture.root.join("stronger-wolf.patch");
        std::fs::write(&overlay,"patch monster \"Dire Wolf\" { level 20; }\n").unwrap();
        assert!(compile_with_overlays(&fixture.dir,&[overlay]).is_ok());
    }
    impl Fixture {
        /// Adds declarations to the end of one of the pack's files.
        fn declare(&self,file:&str,text:&str) {let path=self.file(file);let source=std::fs::read_to_string(&path).unwrap();std::fs::write(path,format!("{source}\n{text}\n")).unwrap();}
    }
    /// The world rules' conditions; the whimsy tree has a conditions file of its own.
    const CONDITIONS:&str="world/conditions.kdl";
    const TEST_CONDITION:&str="condition \"test-warm\" {\n    title \"Warm\"\n    slot \"mood\"\n    describe \"Warm for now.\"\n    lasts-minutes 90\n    graded #true\n    modifier stat=\"fatigue-rate\" kind=\"scale\" amount=-17 per-level=#true\n    modifier stat=\"will\" kind=\"flat\" amount=1\n    modifier stat=\"speed:searching\" kind=\"scale\" amount=21\n    modifier stat=\"habit-gain:test-tea\" kind=\"scale\" amount=-100\n    modifier stat=\"stress-gain:fear\" kind=\"scale\" amount=41\n    in-a-fight \"Steadier.\"\n    then \"test-cold\"\n}\ncondition \"test-cold\" {\n    title \"Cold\"\n    describe \"Cold again.\"\n    lasts-minutes 10080\n}";
    const TEST_HABIT:&str="habit \"test-tea\" {\n    title \"Tea\"\n    describe \"A cup at the same hour.\"\n    gain-per-use 30\n    fade-per-day 5\n    tolerance-at 310\n    dependence-at 610\n    without \"test-cold\"\n    dry-days-to-clear 9\n}";
    const TEST_SCALE:&str="scale \"test-depth\" {\n    better \"higher\"\n    quantity \"depth\"\n    describe \"How far down.\"\n    below \"dry\"\n    rung -5 \"damp\"\n    rung 10 \"deep\" rank=\"II\"\n}";

    #[test]
    fn conditions_habits_and_scales_compile_from_their_declarations() {
        use a2_base::ids::{ConditionId,HabitId,ScaleId,SkillId};
        use a2_content::stats::{ConditionSlot,FightAttribute,ModifierDef,ModifierKind,Stat,StressCauseName};
        let fixture=Fixture::new();
        // The habit is declared after the condition that names it and before the one it names: references resolve in any order.
        fixture.declare(CONDITIONS,TEST_CONDITION);fixture.declare("habits.kdl",TEST_HABIT);fixture.declare("scales.kdl",TEST_SCALE);
        let pack=compile(&fixture.dir).unwrap();
        let warm=pack.conditions.iter().find(|condition|condition.name=="test-warm").unwrap();let cold=pack.conditions.iter().find(|condition|condition.name=="test-cold").unwrap();
        let tea=pack.habits.iter().find(|habit|habit.name=="test-tea").unwrap();let searching=pack.skills.iter().find(|skill|skill.name=="searching").unwrap().id;
        let modifier=|stat,kind,amount,per_level|ModifierDef {stat,kind,amount,per_level};
        assert_eq!(*warm,ConditionDef {id:warm.id,name:"test-warm".into(),title:"Warm".into(),slot:Some(ConditionSlot::Mood),describe:"Warm for now.".into(),lasts_minutes:90,graded:true,in_a_fight:Some("Steadier.".into()),then:Some(cold.id),
            modifiers:vec![modifier(Stat::FatigueRate,ModifierKind::Scale,-17,true),modifier(Stat::Fight(FightAttribute::Will),ModifierKind::Flat,1,false),modifier(Stat::Speed(searching),ModifierKind::Scale,21,false),modifier(Stat::HabitGain(tea.id),ModifierKind::Scale,-100,false),modifier(Stat::StressGainFrom(a2_base::ids::StressCauseId(StressCauseName::Fear as u16)),ModifierKind::Scale,41,false)]});
        assert_eq!(*cold,ConditionDef {id:cold.id,name:"test-cold".into(),title:"Cold".into(),slot:None,describe:"Cold again.".into(),lasts_minutes:10080,graded:false,modifiers:Vec::new(),in_a_fight:None,then:None});
        assert_eq!(*tea,HabitDef {id:tea.id,name:"test-tea".into(),title:"Tea".into(),describe:"A cup at the same hour.".into(),gain_per_use:30,fade_per_day:5,tolerance_at:310,dependence_at:610,without:cold.id,dry_days_to_clear:9});
        let depth=pack.scales.iter().find(|scale|scale.name=="test-depth").unwrap();
        assert_eq!((depth.quantity.as_str(),depth.describe.as_str(),depth.below.as_str()),("depth","How far down.","dry"));
        assert_eq!(depth.rungs,vec![ScaleRung {at:-5,rank:None,word:"damp".into()},ScaleRung {at:10,rank:Some("II".into()),word:"deep".into()}]);
        assert_eq!((depth.read(-6),depth.read(-5),depth.read(10)),((None,"dry"),(None,"damp"),(Some("II"),"deep")));
        for (index,condition) in pack.conditions.iter().enumerate() {assert_eq!(condition.id,ConditionId(u16::try_from(index).unwrap()));}
        for (index,habit) in pack.habits.iter().enumerate() {assert_eq!(habit.id,HabitId(u16::try_from(index).unwrap()));}
        for (index,scale) in pack.scales.iter().enumerate() {assert_eq!(scale.id,ScaleId(u16::try_from(index).unwrap()));}
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        let lock=std::fs::read_to_string(fixture.root.join("ids.lock")).unwrap();
        for line in [format!("condition \"test-warm\" {}",warm.id.0),format!("habit \"test-tea\" {}",tea.id.0),format!("scale \"test-depth\" {}",depth.id.0)] {assert!(lock.lines().any(|known|known==line),"{line}");}
        assert_ne!(searching,SkillId(u16::MAX));
    }

    const TEST_SHEET:&str="weapon-type \"test-whip\" {\n    title \"Whip\"\n}\ntrait \"test-lithe\" {\n    family \"gift\"\n    title \"Lithe\"\n    describe \"Bends.\"\n    weight 2\n    levels \"Lithe\" \"Limber\" \"Supple\" \"Fluid\" \"Boneless\"\n    modifier stat=\"agility\" kind=\"flat\" amount=1 per-level=#true\n    modifier stat=\"family-gain:test-whip\" kind=\"scale\" amount=-20\n    modifier stat=\"proficiency-gain:searching\" kind=\"scale\" amount=15 per-level=#true\n    opposite \"test-stiff\"\n}\ntrait \"test-stiff\" {\n    family \"flaw\"\n    title \"Stiff\"\n    describe \"Does not.\"\n    weight -2\n    levels \"Stiff\"\n    modifier stat=\"carry\" kind=\"flat\" amount=-1 per-level=#true\n    opposite \"test-lithe\"\n}\ntrait \"test-whip-aptitude\" {\n    family \"aptitude\"\n    title \"Whip Aptitude\"\n    describe \"Takes to it.\"\n    weight 1\n    levels \"Whip Aptitude\"\n    about-weapon \"test-whip\"\n}\ntrait \"test-snap\" {\n    family \"knack\"\n    title \"Snap\"\n    describe \"Cracks it.\"\n    weight 1\n    levels \"Snap\"\n    node \"knack-snap\"\n}\ntrait \"test-dread\" {\n    family \"fear\"\n    title \"Dread\"\n    describe \"Of it.\"\n    weight -1\n    levels \"Dread\"\n    feared \"the dark under stairs\"\n    fears-creature \"bat\" \"moth\"\n    fears-place \"labyrinth\" \"heights\"\n}\nbackground \"test-tamer\" {\n    title \"Tamer\"\n    ages 30 41\n    cost 3\n    grant \"test-whip-aptitude\" level=2\n    grant \"test-snap\" level=1\n    comfort-food \"test stew\"\n    comfort-food \"curry rice\"\n    first-line \"a {age}-year-old tamer\"\n}";

    #[test]
    fn traits_backgrounds_and_weapon_types_compile_from_their_declarations() {
        use a2_base::ids::ComfortFoodId;
        use a2_content::stats::{FightAttribute,ModifierDef,ModifierKind,Stat};
        let fixture=Fixture::new();
        fixture.declare("traits.kdl",TEST_SHEET);
        fixture.replace("population.kdl","    weapon-type \"sword\" share=30 weapon=\"Recruit's Practice Blade\"\n","    weapon-type \"sword\" share=30 weapon=\"Recruit's Practice Blade\"\n    weapon-type \"test-whip\" share=7 weapon=\"Anneal Blade\"\n    background \"test-tamer\" share=9\n");
        fixture.replace("items.kdl","item \"Anneal Blade\" {\n        rarity \"rare\"\n        kind \"weapon\"\n        weapon-type \"sword\"","item \"Anneal Blade\" {\n        rarity \"rare\"\n        kind \"weapon\"\n        weapon-type \"test-whip\"");
        let pack=compile(&fixture.dir).unwrap();
        let held=|name:&str|pack.traits.iter().find(|def|def.name==name).unwrap();
        let whip=pack.weapon_types.iter().find(|kind|kind.name=="test-whip").unwrap();
        assert_eq!((whip.title.as_str(),pack.weapon_types.iter().filter(|kind|kind.name=="test-whip").count(),pack.weapon_types[whip.id.index()].name.as_str()),("Whip",1,"test-whip"));
        let (lithe,stiff)=(held("test-lithe"),held("test-stiff"));
        let searching=pack.skills.iter().find(|skill|skill.name=="searching").unwrap().id;
        let modifier=|stat,kind,amount,per_level|ModifierDef {stat,kind,amount,per_level};
        assert_eq!(*lithe,TraitDef {id:lithe.id,name:"test-lithe".into(),title:"Lithe".into(),family:TraitFamily::Gift,low:Vec::new(),levels:["Lithe","Limber","Supple","Fluid","Boneless"].map(String::from).to_vec(),weight:2,describe:"Bends.".into(),opposite:Some(stiff.id),about:TraitAbout::Nothing,earned_by:None,
            modifiers:vec![modifier(Stat::Fight(FightAttribute::Agility),ModifierKind::Flat,1,true),modifier(Stat::FamilyGain(whip.id),ModifierKind::Scale,-20,false),modifier(Stat::ProficiencyGain(searching),ModifierKind::Scale,15,true)]});
        assert_eq!((stiff.family,stiff.weight,stiff.opposite,stiff.levels.len(),stiff.modifiers[0]),(TraitFamily::Flaw,-2,Some(lithe.id),1,modifier(Stat::Carry,ModifierKind::Flat,-1,true)));
        assert_eq!((&held("test-whip-aptitude").about,&held("test-snap").about,&held("test-dread").about),(&TraitAbout::Weapon(whip.id),&TraitAbout::Knack("knack-snap".into()),&TraitAbout::Feared(FearedDef {what:"the dark under stairs".into(),creatures:vec!["bat".into(),"moth".into()],places:vec![LocationKind::Labyrinth],ground:vec![Ground::Heights]})));
        let tamer=pack.backgrounds.iter().find(|def|def.name=="test-tamer").unwrap();
        let curry=ComfortFoodId(u16::try_from(pack.comfort_foods.iter().position(|dish|dish=="curry rice").unwrap()).unwrap());
        assert_eq!(*tamer,BackgroundDef {id:tamer.id,name:"test-tamer".into(),title:"Tamer".into(),age_min:30,age_max:41,cost:3,grants:vec![(held("test-whip-aptitude").id,2),(held("test-snap").id,1)],comfort_foods:vec![ComfortFoodId(u16::try_from(pack.comfort_foods.iter().position(|dish|dish=="test stew").unwrap()).unwrap()),curry],first_line:"a {age}-year-old tamer".into()});
        assert_eq!((pack.comfort_foods.iter().filter(|dish|*dish=="test stew" || *dish=="curry rice").count(),curry),(2,ComfortFoodId(0)),"a dish is in the pool once, where it was first named");
        assert!(pack.population.weapon_types.contains(&(whip.id,7))&&pack.population.backgrounds.contains(&(tamer.id,9)));
        let anneal=pack.items.iter().find(|item|item.name=="Anneal Blade").unwrap();
        assert_eq!(anneal.weapon_type,Some(whip.id));
        assert!(pack.population.starting_weapons.contains(&(whip.id,anneal.id)));
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        let lock=std::fs::read_to_string(fixture.root.join("ids.lock")).unwrap();
        for line in [format!("weapon-type \"test-whip\" {}",whip.id.0),format!("background \"test-tamer\" {}",tamer.id.0),format!("trait \"test-lithe\" {}",lithe.id.0)] {assert!(lock.lines().any(|known|known==line),"{line}");}
    }

    #[test]
    fn the_cast_compiles_as_written_and_is_refused_where_a_sheet_or_a_tie_does_not_hold() {
        use a2_base::Permille;
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();
        assert_eq!((pack.cast.len(),pack.cast_present().count(),pack.population.cast_extended_from),(35,35,200));
        for (index,member) in pack.cast.iter().enumerate() {
            assert_eq!(member.id.index(),index);
            assert_eq!(a2_content::sheet::cost(&pack,&member.sheet),i32::from(member.sheet.budget),"{}",member.name);
            a2_content::sheet::validate(&pack,&member.sheet).unwrap();
            for friend in &member.friends {assert!(pack.cast[friend.index()].friends.contains(&member.id));}
        }
        let named=|name:&str|pack.cast.iter().find(|member|member.name==name).unwrap();
        let held=|name:&str|pack.traits.iter().find(|def|def.name==name).unwrap().id;
        let (kirito,asuna)=(named("kirito"),named("asuna"));
        assert_eq!((pack.names[kirito.handle.index()].as_str(),kirito.real_name.as_str(),kirito.tier,kirito.sheet.age,kirito.sheet.budget,pack.weapon_types[kirito.weapon_type.index()].name.as_str()),("Kirito","Kazuto Kirigaya",CastTier::Core,14,40,"sword"));
        assert_eq!((pack.comfort_foods[kirito.sheet.comfort_food.index()].as_str(),kirito.sheet.level(held("aptitude-sword")),kirito.friends.as_slice()),("curry rice made hot enough to sting",5,&[named("klein").id][..]));
        // A level is the middle of its band on the side written, and reads back as that level.
        let stands=|member:&CastDef,axis:&str|member.temperament.iter().find(|(kind,_)|*kind==held(axis)).map(|(_,value)|*value);
        assert_eq!((stands(kirito,"boldness"),stands(kirito,"sociability"),stands(kirito,"loyalty"),stands(asuna,"ambition")),(Some(Permille::new(900)),Some(Permille::new(200)),None,Some(Permille::new(1000))));
        for member in &pack.cast {for (_,value) in &member.temperament {assert_eq!(i32::from(pack.temperament_level(*value).1)*100,(i32::from(value.get())-500).abs());}}
        assert_eq!((asuna.sheet.budget,asuna.starts_with.iter().map(|id|pack.conditions[id.index()].name.as_str()).collect::<Vec<_>>()),(40,vec!["broken-nerve"]));
        assert_eq!((named("dale").tier,named("mito").tier),(CastTier::Tied,CastTier::Extended));
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        let overlay=fixture.root.join("no-cast.kdl");std::fs::write(&overlay,"patch population { cast #false }\n").unwrap();
        let off=compile_with_overlays(&fixture.dir,&[overlay]).unwrap();
        assert_eq!((off.population.cast,off.cast_present().count(),&off.cast,&off.names),(false,0,&pack.cast,&pack.names));
        for (from,to,message) in [
            ("budget 40","budget 41","cast kirito: sheet costs 40 of a budget of 41"),
            ("age 14","age 30","cast kirito: sheet age is outside its background's"),
            ("trait \"tongue-tied\" 2","trait \"tongue-tied\" 2\n    trait \"persuasive\" 1","cast kirito: sheet holds a trait and its opposite"),
            ("trait \"tongue-tied\" 2","trait \"tongue-tied\" 2\n    trait \"knack-dodge\" 1","cast kirito: sheet holds more than one knack"),
            ("trait \"tongue-tied\" 2","trait \"tongue-tied\" 5","cast kirito: sheet costs 16 of a budget of 40"),
            ("trait \"light-footed\" 4","trait \"light-footed\" 6","cast kirito: sheet holds something that is no trait at a level from 1 to 5"),
            ("trait \"tongue-tied\" 2","trait \"tongue-tied\" 2\n    trait \"tongue-tied\" 1","cast kirito: holds tongue-tied twice"),
            ("friend \"klein\"","friend \"agil\"","cast kirito: its friend agil does not name it back"),
            ("friend \"klein\"","friend \"heathcliff\"","unknown cast heathcliff"),
            ("handle \"Kirito\"","handle \"Asuna\"","handle Asuna is already someone's name"),
            ("handle \"Kirito\"","handle \"Haruto Sato\"","handle Haruto Sato is already someone's name"),
            ("weapon-type \"sword\"","weapon-type \"claws\"","unknown weapon-type claws"),
            ("end=\"low\" level=3","end=\"low\" level=6","a temperament level runs from 1 to 5"),
            ("end=\"low\" level=3","end=\"middle\" level=3","a temperament end is high or low, not middle"),
            ("temperament \"boldness\"","temperament \"hardy\"","cast kirito: hardy is not a temperament axis"),
            ("temperament \"ambition\"","temperament \"boldness\"","cast kirito: stands on boldness twice"),
            ("tier \"core\"","tier \"lead\"","unknown cast tier lead"),
        ] {
            let fixture=Fixture::new();fixture.replace("kirito.kdl",from,to);
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains("kirito.kdl:") && error.contains(message),"{error}");
        }
    }

    #[test]
    fn cast_combat_multipliers_and_affinities_are_validated_without_clamping() {
        let fixture=Fixture::new();
        let pack=compile(&fixture.dir).unwrap();
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        let named=|name:&str|pack.cast.iter().find(|member|member.name==name).unwrap();
        let (kirito,asuna,klein)=(named("kirito"),named("asuna"),named("klein"));
        assert_eq!((kirito.combat_multiplier.get(),asuna.combat_multiplier.get(),klein.combat_multiplier.get()),(5,5,1));
        assert_eq!(kirito.affinities,vec![(asuna.id,a2_base::Signed::new(800))]);
        assert_eq!(asuna.affinities,vec![(kirito.id,a2_base::Signed::new(800))]);
        assert!(klein.affinities.is_empty());
        let multiple=Fixture::new();
        multiple.replace("kirito.kdl","affinity \"asuna\" 800","affinity \"asuna\" 800\n    affinity \"klein\" -1000");
        let compiled=compile(&multiple.dir).unwrap();
        assert_eq!(compiled.cast.iter().find(|member|member.name=="kirito").unwrap().affinities.len(),2);
        for value in [-1000,0,1000] {
            let fixture=Fixture::new();
            fixture.replace("kirito.kdl","affinity \"asuna\" 800",&format!("affinity \"asuna\" {value}"));
            let pack=compile(&fixture.dir).unwrap();
            let member=pack.cast.iter().find(|member|member.name=="kirito").unwrap();
            assert_eq!(member.affinities[0].1.get(),value);
        }
        for (written,message) in [
            ("combat-multiplier 0","combat-multiplier must be positive"),
            ("combat-multiplier 5\n    combat-multiplier 6","duplicate field combat-multiplier"),
            ("combat-multiplier -1","invalid combat-multiplier"),
            ("combat-multiplier 65536","invalid combat-multiplier"),
            ("combat-multiplier \"five\"","combat-multiplier must be an integer"),
            ("affinity \"asuna\" 1001","affinity must be within -1000..1000"),
            ("affinity \"asuna\" 800 900","affinity requires 2 positional argument(s)"),
            ("affinity \"asuna\" -1001","affinity must be within -1000..1000"),
            ("affinity \"heathcliff\" 800","unknown cast heathcliff"),
            ("affinity \"kirito\" 800","kirito is an affinity once, and nobody is their own"),
            ("affinity \"asuna\" 800\n    affinity \"asuna\" 700","asuna is an affinity once, and nobody is their own"),
        ] {
            let fixture=Fixture::new();
            fixture.replace("kirito.kdl","    combat-multiplier 5\n    affinity \"asuna\" 800\n",&format!("    {written}\n"));
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains("kirito.kdl:")&&error.contains(message),"{error}");
        }
    }

    #[test]
    fn identity_is_authored_and_population_gender_weights_are_validated() {
        use a2_base::Gender;
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();
        let named=|name:&str|pack.cast.iter().find(|member|member.name==name).unwrap();
        assert_eq!((named("kirito").gender,named("asuna").gender),(Gender::Man,Gender::Woman));
        assert_eq!((named("kirito").sheet.age,named("asuna").sheet.age),(14,15));
        assert_eq!(pack.population.gender_weights,vec![(Gender::Man,1),(Gender::Woman,1)]);
        for (file,from,to,message) in [
            ("kirito.kdl","    gender \"man\"\n","","missing string gender"),
            ("kirito.kdl","gender \"man\"","gender \"unknown\"","unknown gender unknown"),
            ("kirito.kdl","gender \"man\"","gender \"man\"\n    gender \"woman\"","duplicate field gender"),
            ("population.kdl","    gender \"man\" share=1\n    gender \"woman\" share=1\n","","a population needs a gender with a positive share"),
            ("population.kdl","gender \"man\" share=1","gender \"unknown\" share=1","unknown gender unknown"),
            ("population.kdl","gender \"man\" share=1","gender \"man\" share=0","a gender line needs a positive share"),
            ("population.kdl","gender \"man\" share=1","gender \"man\" share=-1","property share out of range"),
            ("population.kdl","gender \"man\" share=1","gender \"man\" share=65536","property share out of range"),
            ("population.kdl","gender \"man\" share=1","gender \"man\"","missing integer property share"),
            ("population.kdl","gender \"man\" share=1","gender \"man\" share=1\n    gender \"man\" share=2","gender man is given a share twice"),
        ] {
            let fixture=Fixture::new();fixture.replace(file,from,to);
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(message),"{error}");
        }
    }

    #[test]
    fn the_shipped_tree_holds_what_a_sheet_is_dealt_from() {
        use a2_content::runtime::{ScaleName,TraitName};
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();
        assert_eq!(pack.traits.iter().map(|definition|definition.name.clone()).collect::<Vec<_>>(),fixture.names("trait"));
        assert_eq!(pack.backgrounds.iter().map(|definition|definition.name.clone()).collect::<Vec<_>>(),fixture.names("background"));
        assert_eq!(pack.weapon_types.iter().map(|definition|definition.name.clone()).collect::<Vec<_>>(),fixture.names("weapon-type"));
        assert_eq!(pack.backgrounds.iter().flat_map(|def|&def.comfort_foods).collect::<BTreeSet<_>>().len(),36);
        assert_eq!(pack.backgrounds.iter().flat_map(|def|&def.comfort_foods).max().unwrap().index(),35,"the dishes of the backgrounds come first, whoever else names one");
        let count=|family:TraitFamily|pack.traits.iter().filter(|def|def.family==family).count();
        let authored_traits=fixture.declared("trait");
        for family in [TraitFamily::Temperament,TraitFamily::Gift,TraitFamily::Flaw,TraitFamily::Fear,TraitFamily::Aptitude,TraitFamily::Knack,TraitFamily::Appetite,TraitFamily::Keeping,TraitFamily::Lifestyle,TraitFamily::Innate] {
            assert_eq!(count(family),authored_traits.iter().filter(|source|source.node.children().unwrap_or(&[]).iter().any(|child|child.name()=="family"&&child.arg(0).and_then(kdl::Value::as_string)==Some(family.name()))).count());
        }
        // The axes decision code reads keep their names, in the order they are drawn; longing is drawn last.
        // Files are read by path, so traits written in files before the traits file come first.
        let axes:Vec<&TraitDef>=pack.traits.iter().filter(|def|def.family==TraitFamily::Temperament).collect();
        assert_eq!(axes.iter().map(|def|def.name.as_str()).collect::<Vec<_>>(),["boldness","ambition","curiosity","sociability","loyalty","greed","longing"]);
        assert_eq!(pack.population.trait_ranges.iter().map(|range|range.0).collect::<Vec<_>>(),axes.iter().map(|def|def.id).collect::<Vec<_>>());
        let boldness=&pack.traits[pack.runtime.trait_kind(TraitName::Boldness).unwrap().index()];
        assert_eq!((boldness.title.as_str(),boldness.low[4].as_str(),boldness.levels[1].as_str()),("Courage","Craven","Brave"));
        assert!(pack.runtime.trait_kind(TraitName::Longing).is_some());
        assert_eq!(pack.scales[pack.runtime.scale(ScaleName::TemperamentLevel).unwrap().index()].rungs.iter().map(|rung|rung.at).collect::<Vec<_>>(),[50,150,250,350,450]);
        let sword=pack.weapon_types.iter().find(|kind|kind.name=="sword").unwrap().id;
        assert!(pack.items.iter().all(|item|(item.kind==ItemKind::Weapon)==item.weapon_type.is_some()),"every weapon is of a type and nothing else is");
        assert_eq!(pack.items.iter().filter(|item|item.weapon_type==Some(sword)).map(|item|item.name.as_str()).collect::<Vec<_>>(),["Recruit's Practice Blade","Anneal Blade","Tolbana Iron Sword","Kobold-Iron Sword"]);
        let population=&pack.population;
        assert_eq!((population.sheet_budget,population.refund_cap,population.flaw_chance,population.flaw_level_two),(20,334,450,300));
        assert_eq!((population.backgrounds.len(),population.weapon_types.len(),population.buys.len()),(16,11,6));
        // Each type handed out comes with a practice weapon of that type, which the starting town sells.
        assert_eq!(population.starting_weapons.iter().map(|(kind,_)|*kind).collect::<Vec<_>>(),population.weapon_types.iter().map(|(kind,_)|*kind).collect::<Vec<_>>());
        let sold_at_start=|item:a2_base::ids::ItemKindId|pack.vendors.iter().filter(|vendor|vendor.location==population.start).any(|vendor|vendor.stock.iter().any(|stock|stock.item==item));
        for (kind,weapon) in &population.starting_weapons {assert_eq!(pack.items[weapon.index()].weapon_type,Some(*kind));assert!(sold_at_start(*weapon),"{}",pack.items[weapon.index()].name);}
        assert_eq!(pack.tuning.weapon_type_margin,250);
        assert_eq!((pack.tuning.belief_capacity_step,pack.tuning.haggle_step,pack.tuning.persuasion_weight),(8,20,50));
        // Every background can be afforded with a weapon aptitude beside it, and what it grants is written.
        assert!(pack.backgrounds.iter().all(|def|u16::from(def.cost)<u16::from(population.sheet_budget)));
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
    }

    #[test]
    fn what_a_sheet_is_dealt_from_is_refused_for_each_rule_it_breaks() {
        let hardy="    weight 2\n    levels \"Hardy\"";
        // Each case compiles a tree of its own, so the table runs side by side.
        crate::tests::each_in_parallel(&[
            ("traits.kdl","levels \"Bold\" \"Brave\" \"Daring\" \"Fearless\" \"Audacious\"","levels \"Bold\" \"Brave\"","names five levels toward each end"),
            ("traits.kdl","title \"Courage\"","title \"Courage\"\n    weight 1","a temperament has a zero weight"),
            ("traits.kdl","title \"Courage\"","title \"Courage\"\n    feared \"spiders\"","carries no modifier, opposite or subject"),
            ("traits.kdl",hardy,"    weight -2\n    levels \"Hardy\"","a gift has a positive weight"),
            ("traits.kdl",hardy,"    weight 2\n    low \"Soft\"\n    levels \"Hardy\"","only a temperament axis has a low end"),
            ("traits.kdl",hardy,"    weight 2\n    levels \"Hardy\" \"Hardier\"","one name for every level or five names"),
            ("traits.kdl",hardy,"    weight 2\n    levels \"Hardy\"\n    earned-by \"A winter outdoors.\"","only a lifestyle is earned"),
            ("traits.kdl",hardy,"    weight 2\n    levels \"Hardy\"\n    about-weapon \"sword\"","about-weapon and about-skill are an aptitude's"),
            ("traits.kdl","opposite \"tires-easily\"","opposite \"slow-learner\"","its opposite slow-learner does not name it back"),
            ("traits.kdl","about-weapon \"sword\"","about-weapon \"sword\"\n    opposite \"hardy\"","only gifts, flaws, appetites and keepings have opposites"),
            ("traits.kdl","about-weapon \"sword\"","about-weapon \"sword\"\n    about-skill \"combat\"","a trait is about one thing"),
            ("traits.kdl","about-weapon \"spear\"","about-weapon \"sword\"","sword already has an aptitude"),
            ("traits.kdl","family \"keeping\"","family \"hoarding\"","unknown trait family hoarding"),
            ("traits.kdl","modifier stat=\"family-gain:sword\"","modifier stat=\"family-gain:whip\"","modifier names an unknown weapon type whip"),
            ("drift.kdl","trait \"greed\" 40","trait \"hardy\" 40","drift wealth-loss moves hardy, which is not a temperament axis"),
            ("population.kdl","    trait \"longing\" 0 500 1000\n","","every temperament axis, and nothing else, needs one population distribution"),
            ("population.kdl","refund-cap 334","refund-cap 1334","are permille"),
            ("population.kdl","background \"cook\" share=3","background \"nurse\" share=3","background nurse is given a share twice"),
            ("population.kdl","weapon-type \"halberd\" share=4","weapon-type \"halberd\" share=0","a weapon-type line needs a positive share"),
            ("population.kdl","buy \"gift\" share=40","buy \"flaw\" share=40","points cannot buy a flaw"),
            ("population.kdl","buy \"gift\" share=40","buy \"luck\" share=40","buy names a trait family or raise, not luck"),
            ("population.kdl","weapon-type \"halberd\" share=4 weapon=\"Recruit's Practice Halberd\"","weapon-type \"halberd\" share=4 weapon=\"Recruit's Practice Halberd\"\n    weapon-type \"halberd\" share=4 weapon=\"Recruit's Practice Halberd\"","weapon-type halberd is given a share twice"),
            ("population.kdl"," weapon=\"Recruit's Practice Halberd\"","","missing string property weapon"),
            ("population.kdl","weapon=\"Recruit's Practice Halberd\"","weapon=\"Recruit's Practice Staff\"","weapon-type halberd is handed Recruit's Practice Staff, which is not a weapon of that type"),
            ("backgrounds.kdl","ages 15 18","ages 18 15","ages run from the younger to the older"),
            ("backgrounds.kdl","grant \"field-sense\" level=1","grant \"field-sense\" level=6","it grants field-sense at a level from 1 to 5"),
            ("backgrounds.kdl","grant \"field-sense\" level=1","grant \"knack-dodge\" level=1\n    grant \"knack-parry\" level=1","it grants more than one knack"),
            ("backgrounds.kdl","    comfort-food \"hamburg steak\"\n    comfort-food \"omurice\"\n","","it names two to four different comfort foods"),
            ("backgrounds.kdl","a {age}-year-old middle-school","a middle-school","its first-line says the age as {age}"),
            ("levels.kdl","    rung 450 \"V\"\n","","temperament-level has five rungs"),
            ("items.kdl","        kind \"material\"\n        buy-price 20","        kind \"material\"\n        weapon-type \"sword\"\n        buy-price 20","only a weapon has a weapon-type"),
            ("items.kdl","        weapon-type \"sword\"\n        attack 20","        weapon-type \"sword\"\n        weapon-type \"spear\"\n        attack 20","duplicate field weapon-type"),
            ("items.kdl","        weapon-type \"sword\"\n        attack 20","        attack 20","a weapon needs a weapon-type"),
        ],|&(file,from,to,message)| {
            let fixture=Fixture::new();fixture.replace(file,from,to);
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(&format!("{file}:"))&&error.contains(message),"{message}: {error}");
        });
        // A weapon type handed out has to be one somebody can have an aptitude for.
        let fixture=Fixture::new();fixture.declare("weapon-types.kdl","weapon-type \"whip\" {\n    title \"Whip\"\n}");fixture.replace("population.kdl","weapon-type \"halberd\" share=4","weapon-type \"whip\" share=4");
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("weapon-type whip is handed out and has no aptitude"));
    }

    #[test]
    fn the_shipped_tree_holds_the_scales_conditions_and_habits_and_roundtrips_them() {
        use a2_content::runtime::ScaleName;
        use a2_content::stats::Stat;
        let fixture=Fixture::new();let pack=compile(&fixture.dir).unwrap();
        assert_eq!(pack.scales.iter().map(|definition|definition.name.clone()).collect::<Vec<_>>(),fixture.names("scale"));
        assert_eq!(pack.conditions.iter().map(|definition|definition.name.clone()).collect::<Vec<_>>(),fixture.names("condition"));
        assert_eq!(pack.habits.iter().map(|definition|definition.name.clone()).collect::<Vec<_>>(),fixture.names("habit"));
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
        for &name in ScaleName::ALL {assert_eq!(pack.scales[pack.runtime.scale(name).unwrap().index()].name,name.name());}
        // Stress is carried on 0..100 and nerve is shaken at 60: the scale's word for 60 has to be that one.
        let stress=&pack.scales[pack.runtime.scale(ScaleName::Stress).unwrap().index()];
        assert_eq!((stress.read(59).1,stress.read(60).1),("strained","shaken"));
        for condition in &pack.conditions {
            assert!(!condition.title.is_empty()&&!condition.describe.is_empty(),"{}",condition.name);
            // Every skill a condition speeds or slows is one the world has.
            for modifier in &condition.modifiers {if let Stat::Speed(skill)=modifier.stat {assert!(skill.index()<pack.skills.len());}}
        }
        let chain:Vec<_>=std::iter::successors(pack.conditions.iter().find(|condition|condition.name=="well-fed"),|condition|condition.then.map(|next|&pack.conditions[next.index()])).map(|condition|condition.name.as_str()).collect();
        assert_eq!(chain,["well-fed","peckish","hungry"]);
        for habit in &pack.habits {assert!(pack.conditions[habit.without.index()].slot.is_some(),"{}",habit.name);}
    }

    #[test]
    fn invalid_conditions_habits_and_scales_are_refused_where_they_are_written() {
        let refused=|file:&str,from:&str,to:&str|{let fixture=Fixture::new();fixture.declare(CONDITIONS,TEST_CONDITION);fixture.declare("habits.kdl",TEST_HABIT);fixture.declare("scales.kdl",TEST_SCALE);fixture.replace(file,from,to);let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains(&format!("{file}:")),"{error}");assert!(!fixture.root.join("ids.lock").exists());error};
        crate::tests::each_in_parallel(&[
            ("lasts-minutes 90","lasts-minutes 0","lasts-minutes must be within 1..10080"),
            ("lasts-minutes 10080","lasts-minutes 10081","lasts-minutes must be within 1..10080"),
            ("amount=-17 per-level=#true","amount=-1001 per-level=#true","modifier on fatigue-rate: a scale amount stays within -1000..1000"),
            ("stat=\"will\" kind=\"flat\" amount=1","stat=\"will\" kind=\"flat\" amount=101","modifier on will: a flat amount stays within -100..100"),
            ("stat=\"will\" kind=\"flat\" amount=1","stat=\"will\" kind=\"scale\" amount=1","modifier on will: a fight attribute takes flat modifiers only"),
            ("stat=\"will\" kind=\"flat\" amount=1","stat=\"will\" kind=\"share\" amount=1","unknown modifier kind share"),
            ("stat=\"fatigue-rate\" kind=\"scale\" amount=-17","stat=\"luck\" kind=\"scale\" amount=-17","modifier names an unknown stat luck"),
            ("stat=\"stress-gain:fear\" kind=\"scale\" amount=41","stat=\"stress-gain:boredom\" kind=\"scale\" amount=41","modifier names an unknown stress cause boredom"),
            ("stat=\"speed:searching\" kind=\"scale\" amount=21","stat=\"speed:whittling\" kind=\"scale\" amount=21","modifier names an unknown skill whittling"),
            ("stat=\"habit-gain:test-tea\"","stat=\"habit-gain:test-coffee\"","modifier names an unknown habit test-coffee"),
            ("slot \"mood\"\n    describe \"Warm for now.\"","slot \"snack\"\n    describe \"Warm for now.\"","unknown condition slot snack"),
            ("then \"test-cold\"","then \"test-colder\"","unknown person condition test-colder"),
            ("then \"test-cold\"","then \"test-warm\"","person condition test-warm leads through `then` into a cycle that never ends"),
            ("describe \"Cold again.\"","describe \"Cold again.\"\n    then \"test-warm\"","into a cycle that never ends"),
            ("lasts-minutes 90\n    graded #true","lasts-minutes 90\n    graded 1","graded must be boolean"),
            ("amount=-17 per-level=#true","amount=-17 per-level=1","per-level must be boolean"),
            ("amount=-17 per-level=#true","amount=-17 per-grade=1","unknown property per-grade on modifier"),
            ("    title \"Warm\"\n","","missing string title"),
            ("lasts-minutes 90","lasts-minutes 90\n    grades 5","unknown field grades"),
        ],|&(from,to,message)|{let error=refused(CONDITIONS,from,to);assert!(error.contains(message),"{message}: {error}");});
        crate::tests::each_in_parallel(&[
            ("tolerance-at 310","tolerance-at 0","habit thresholds require 0 < tolerance-at < dependence-at <= 1000"),
            ("tolerance-at 310","tolerance-at 610","habit thresholds require"),
            ("dependence-at 610","dependence-at 1001","habit thresholds require"),
            ("dry-days-to-clear 9","dry-days-to-clear 0","dry-days-to-clear must be positive"),
            ("without \"test-cold\"","without \"test-thirst\"","unknown person condition test-thirst"),
            ("    fade-per-day 5\n","","missing integer fade-per-day"),
        ],|&(from,to,message)|{let error=refused("habits.kdl",from,to);assert!(error.contains(message),"{message}: {error}");});
        let nine:String=(0..9).map(|at|format!("    rung {at} \"r{at}\"\n")).collect();
        crate::tests::each_in_parallel(&[
            ("rung 10 \"deep\"","rung -5 \"deep\"","scale rungs must be strictly ascending"),
            ("    rung -5 \"damp\"\n    rung 10 \"deep\" rank=\"II\"\n","","a scale has 1..8 rungs"),
            ("    rung -5 \"damp\"\n    rung 10 \"deep\" rank=\"II\"\n",nine.as_str(),"a scale has 1..8 rungs"),
            ("rung 10 \"deep\" rank=\"II\"","rung 10 \"deep\" rank=2","invalid property type rank"),
            ("rung 10 \"deep\" rank=\"II\"","rung 10","rung requires a value and a word"),
            ("quantity \"depth\"","quantity 7","missing string quantity"),
        ],|&(from,to,message)|{let error=refused("scales.kdl",from,to);assert!(error.contains(message),"{message}: {error}");});
        // Every scale the game reads by name has to be there, as for every other named definition.
        let fixture=Fixture::new();fixture.replace("scales.kdl","scale \"stress\"","scale \"strain\"");
        let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains("missing runtime scale stress"),"{error}");assert!(!fixture.root.join("ids.lock").exists());
    }

    #[test]
    fn an_overlay_patches_one_modifier_or_rung_and_leaves_the_others() {
        use a2_content::stats::{ModifierKind,Stat};
        let fixture=Fixture::new();fixture.declare(CONDITIONS,TEST_CONDITION);fixture.declare("habits.kdl",TEST_HABIT);fixture.declare("scales.kdl",TEST_SCALE);
        let base=compile(&fixture.dir).unwrap();
        let overlay=fixture.root.join("warmer.kdl");
        std::fs::write(&overlay,"patch condition \"test-warm\" {\n    lasts-minutes 120\n    modifier stat=\"fatigue-rate\" kind=\"scale\" amount=-40 per-level=#true\n    modifier stat=\"rest-rate\" kind=\"scale\" amount=25\n}\npatch scale \"test-depth\" {\n    rung 10 \"deeper\"\n    rung 3 \"wet\"\n}\npatch habit \"test-tea\" { gain-per-use 44 }\n").unwrap();
        let patched=compile_with_overlays(&fixture.dir,&[overlay]).unwrap();
        let find=|pack:&Content|pack.conditions.iter().find(|condition|condition.name=="test-warm").unwrap().clone();
        let (before,after)=(find(&base),find(&patched));
        assert_eq!((after.id,after.lasts_minutes),(before.id,120));
        assert_eq!(after.modifiers.len(),before.modifiers.len()+1);
        assert_eq!((after.modifiers[0].stat,after.modifiers[0].kind,after.modifiers[0].amount,after.modifiers[0].per_level),(Stat::FatigueRate,ModifierKind::Scale,-40,true));
        assert_eq!(after.modifiers[1..before.modifiers.len()],before.modifiers[1..]);
        assert_eq!((after.modifiers.last().unwrap().stat,after.modifiers.last().unwrap().amount),(Stat::RestRate,25));
        let depth=patched.scales.iter().find(|scale|scale.name=="test-depth").unwrap();
        assert_eq!(depth.rungs.iter().map(|rung|(rung.at,rung.rank.as_deref(),rung.word.as_str())).collect::<Vec<_>>(),[(-5,None,"damp"),(3,None,"wet"),(10,None,"deeper")]);
        assert_eq!(patched.habits.iter().find(|habit|habit.name=="test-tea").unwrap().gain_per_use,44);
        assert_ne!(base.fingerprint(),patched.fingerprint());
    }

    #[test]
    fn legacy_retirement_keeps_table_slots_and_rejects_live_references() {
        let fixture=Fixture::new();let path=fixture.file("skills.kdl");
        let source=std::fs::read_to_string(&path).unwrap();std::fs::write(&path,format!("{source}\nskill \"retired-skill\" {{}}\n")).unwrap();
        let before=compile_legacy(&fixture.dir).unwrap();let id=before.skills.last().unwrap().id;
        fixture.replace("skills.kdl","skill \"retired-skill\" {}","skill \"retired-skill\" retired=#true {}");
        let retired=compile_legacy(&fixture.dir).unwrap();assert_eq!(retired.skills.len(),before.skills.len());assert!(retired.is_retired(id));
        assert!(std::fs::read_to_string(fixture.root.join("ids.lock")).unwrap().contains("retired=#true"));
        fixture.replace("skills.kdl","retired=#true", "retired=#false");assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("cannot become active"));
        let fixture=Fixture::new();compile_legacy(&fixture.dir).unwrap();fixture.replace("skills.kdl","skill \"smithing\"", "skill \"smithing\" retired=#true");
        assert!(compile_legacy(&fixture.dir).unwrap_err().to_string().contains("reference to retired skill smithing"));
    }

    #[test]
    fn a_labyrinth_level_with_no_encounters_has_no_spawn_pool_or_table() {
        let fixture=Fixture::new();
        let path=fixture.file("floors/1/world.kdl");
        let source=std::fs::read_to_string(&path).unwrap();
        let active="    encounters-per-hour 2\n    spawn-pool 70\n    respawn-per-hour 3\n    encounter-table \"Town Watch Beat\"\n";
        let quiet="    encounters-per-hour 0\n    spawn-pool 0\n    respawn-per-hour 0\n";
        assert!(source.contains(active));
        std::fs::write(&path,source.replacen(active,quiet,1)).unwrap();
        let pack=compile(&fixture.dir).unwrap();
        let location=pack.locations.iter().find(|location|location.name=="Town Watch Beat").unwrap();
        assert_eq!((location.encounters_per_hour,location.spawn_pool,location.respawn_per_hour,location.encounter_table),(0,0,0,None));

        let fixture=Fixture::new();
        let path=fixture.file("floors/1/world.kdl");
        let source=std::fs::read_to_string(&path).unwrap();
        assert!(source.contains(active));
        std::fs::write(&path,source.replacen(active,"    encounters-per-hour 0\n    spawn-pool 1\n    respawn-per-hour 0\n",1)).unwrap();
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("or no spawn settings at all"));
    }

    /// A second floor small enough to read: a boss room up a stair from the first lord's, its
    /// lord, and one thing only that floor sells.
    const SECOND_FLOOR:&str="location \"Taurus Throne\" {\n    kind \"boss\"\n    safe #false\n    level-min 0\n    level-max 0\n    inn-price 0\n    encounters-per-hour 0\n    spawn-pool 0\n    respawn-per-hour 0\n}\nedge \"floor-2-stair\" {\n    from \"Illfang's Chamber\"\n    to \"Taurus Throne\"\n    minutes 30\n    hidden #false\n    encounter-rate 0\n}\npattern \"Hammer\" {\n}\nboss \"Asterius the Taurus King\" {\n    location \"Taurus Throne\"\n    sentinel \"Ruin Kobold Sentinel\"\n    reward \"Coat of Midnight\"\n    recommended-power 2400\n    xp 2000\n    col 4000\n    raid-min-level 13\n    raid-min-size 3\n    phase 1 below-hp=1000 pattern=\"Hammer\" hp=3000\n}\n";

    #[test]
    fn the_shipped_pack_knows_what_each_of_its_floors_holds() {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let pack=compile(&root).unwrap();
        assert!(pack.floors.windows(2).all(|pair|pair[0].number<pair[1].number),"one row for each built floor, the lowest first");
        let first=&pack.floors[0];
        assert_eq!(first.number,1);
        assert_eq!(first.locations,pack.locations[..10].iter().map(|location|location.id).collect::<Vec<_>>(),"its ten places, in source order");
        assert_eq!(first.boss.map(|boss|pack.bosses[boss.index()].name.as_str()),Some("Illfang the Kobold Lord"));
        // Every place, creature, shop and errand is written under a floor, so the rows one
        // after another are the pack's own tables in source order.
        assert_eq!(pack.floors.iter().flat_map(|floor|floor.locations.iter().copied()).collect::<Vec<_>>(),pack.locations.iter().map(|location|location.id).collect::<Vec<_>>(),"every place is some floor's");
        assert_eq!(pack.floors.iter().flat_map(|floor|floor.monsters.iter().copied()).collect::<Vec<_>>(),pack.monsters.iter().map(|monster|monster.id).collect::<Vec<_>>(),"every creature is written in a floor's bestiary");
        assert_eq!(pack.floors.iter().flat_map(|floor|floor.vendors.iter().copied()).collect::<Vec<_>>(),pack.vendors.iter().map(|vendor|vendor.id).collect::<Vec<_>>());
        assert_eq!(pack.floors.iter().flat_map(|floor|floor.quests.iter().copied()).collect::<Vec<_>>(),pack.quests.iter().map(|quest|quest.id).collect::<Vec<_>>());
        for floor in &pack.floors {
            // One boss's fall completes a floor: it stands on that floor and is no field boss.
            let boss=&pack.bosses[floor.boss.unwrap_or_else(||panic!("floor {} has a boss",floor.number)).index()];
            assert!(!boss.field&&floor.locations.contains(&boss.location),"{} is the boss of floor {}",boss.name,floor.number);
            // What is written under a floor is that floor's, in source order. What every floor
            // shares (the larder, furnishings, books) is no floor's.
            assert!(floor.items.windows(2).all(|pair|pair[0]<pair[1])&&floor.items.len()<pack.items.len());
        }
        // Every weapon and coat the shipped world has is one floor's.
        for item in pack.items.iter().filter(|item|matches!(item.kind,a2_content::ItemKind::Weapon|a2_content::ItemKind::Armor)) {
            assert_eq!(pack.floors.iter().filter(|floor|floor.items.contains(&item.id)).count(),1,"{} is one floor's",item.name);
        }
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().floors,pack.floors,"the table is part of the pack");
    }

    #[test]
    fn hub_gates_join_every_pair_of_first_safe_places_and_cost_the_authored_fee() {
        let pack=compile(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let hubs:Vec<_>=pack.floors.iter().map(|floor|pack.floor_hub(floor.number).unwrap()).collect();
        let gates:Vec<_>=pack.edges.iter().filter(|edge|edge.minutes==0).collect();
        assert_eq!(gates.len(),hubs.len()*(hubs.len()-1)/2);assert_eq!(pack.tuning.gate_fee,5);
        for upper in 0..hubs.len() {for lower in 0..upper {
            let edge=gates.iter().find(|edge|edge.from==hubs[lower]&&edge.to==hubs[upper]).unwrap();
            assert_eq!(edge.opens,Opens::Fallen(pack.floors[upper-1].boss.unwrap()));
            assert_eq!(pack.hub_travel_fee(edge.from,edge.to),Some(5));assert!(!edge.hidden);assert_eq!(edge.encounter_rate,0);
        }}
        for floor in &pack.floors {
            let first=*floor.locations.iter().find(|location|pack.locations[location.index()].safe).unwrap();
            assert_eq!(pack.floor_hub(floor.number),Some(first));
            for other in floor.locations.iter().filter(|location|**location!=first&&pack.locations[location.index()].safe) {assert!(gates.iter().all(|edge|edge.from!=*other&&edge.to!=*other));}
        }
        let fixture=Fixture::new();fixture.replace("world.kdl","minutes 20","minutes 0");
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("edge duration must be positive"));
    }

    #[test]
    fn authored_routes_cannot_bypass_a_generated_paid_hub_gate() {
        for (from,to) in [("Town of Beginnings","Upper Hub"),("Upper Hub","Town of Beginnings")] {
            let fixture=Fixture::new();std::fs::create_dir_all(fixture.dir.join("floors/2")).unwrap();
            let town="location \"Upper Hub\" { kind \"town\"; safe #true; level-min 1; level-max 1; inn-price 0; encounters-per-hour 0; spawn-pool 0; respawn-per-hour 0; }";
            let source=format!("{SECOND_FLOOR}\n{town}\nedge \"free-hub-route\" {{ from {from:?}; to {to:?}; minutes 20; hidden #false; encounter-rate 0; }}\n");
            std::fs::write(fixture.dir.join("floors/2/world.kdl"),source).unwrap();
            let error=match compile(&fixture.dir) {Ok(_)=>panic!("an authored physical route bypassed the paid hub gate"),Err(error)=>error.to_string()};
            assert!(error.contains("floor-hub gates cannot share endpoints with authored routes"),"{error}");
            assert!(error.contains("floors/2/world.kdl"),"the error names the authored route: {error}");
        }
    }

    #[test]
    fn a_second_floor_has_its_own_row_and_one_boss_and_what_the_rules_declare_is_no_floors() {
        let fixture=Fixture::new();let first=compile(&fixture.dir).unwrap();
        std::fs::create_dir_all(fixture.dir.join("floors/2")).unwrap();
        std::fs::write(fixture.dir.join("floors/2/world.kdl"),SECOND_FLOOR).unwrap();
        let pack=compile(&fixture.dir).unwrap();
        let [lower,upper]=pack.floors.as_slice() else {panic!("two floors are built, not {}",pack.floors.len())};
        assert_eq!((lower.number,upper.number),(1,2));
        assert_eq!(lower,&first.floors[0],"a floor above adds nothing to the one below");
        let throne=pack.locations.iter().find(|location|location.name=="Taurus Throne").unwrap().id;
        let lord=pack.bosses.iter().find(|boss|boss.name=="Asterius the Taurus King").unwrap().id;
        assert_eq!(upper,&FloorDef {number:2,locations:vec![throne],monsters:Vec::new(),boss:Some(lord),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()});
        assert_ne!(lower.boss,upper.boss);
        // What the rules declare is no floor's, though it is in the pack like anything else.
        let rules=fixture.file("skills.kdl");let source=std::fs::read_to_string(&rules).unwrap();
        std::fs::write(&rules,format!("{source}\nitem \"Founder's Token\" {{\n    rarity \"poor\"\n    kind \"material\"\n    buy-price 0\n    sell-price 1\n}}\n")).unwrap();
        let with_token=compile(&fixture.dir).unwrap();
        let token=with_token.items.iter().find(|item|item.name=="Founder's Token").expect("the rules' item is in the pack").id;
        assert!(with_token.floors.iter().all(|floor|!floor.items.contains(&token)));
        assert_eq!(with_token.floors.iter().map(|floor|floor.items.len()).collect::<Vec<_>>(),[lower.items.len(),0]);
        std::fs::write(&rules,source).unwrap();
        // A directory that is not a number is not a floor, and one floor has one boss.
        std::fs::write(fixture.dir.join("floors/2/rival.kdl"),"boss \"Baran the General Taurus\" {\n    location \"Taurus Throne\"\n    sentinel \"Ruin Kobold Sentinel\"\n    reward \"Coat of Midnight\"\n    recommended-power 2000\n    xp 2000\n    col 4000\n    raid-min-level 13\n    raid-min-size 3\n    phase 1 below-hp=1000 pattern=\"Hammer\" hp=2000\n}\n").unwrap();
        let error=compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("floor 2 already has a boss; only one boss's fall completes a floor")&&(error.contains("rival.kdl:1:")||error.contains("world.kdl:")),"{error}");
        std::fs::remove_file(fixture.dir.join("floors/2/rival.kdl")).unwrap();
        std::fs::rename(fixture.dir.join("floors/2"),fixture.dir.join("floors/upper")).unwrap();
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("a floor's directory is named by its number"));
    }

    #[test]
    fn chance_rows_and_strain_consequences_compile_with_their_typed_contracts() {
        use a2_content::stats::StressCauseName;
        let fixture=Fixture::new();
        let pack=compile(&fixture.dir).unwrap();
        assert_eq!(pack.chance_rules.len(),DrawKind::ALL.len());
        let rule=pack.chance_rule(DrawKind::Infection);
        assert_eq!((rule.tag,rule.good),(a2_base::rng::RngTag::Infection,GoodDraw::Failure));
        let broken=pack.chronicle_kinds.iter().find(|kind|kind.name=="commitment-broken").unwrap();
        assert_eq!(broken.consequences,vec![
            ChronicleConsequence::Strain {role:0,cause:a2_base::ids::StressCauseId(StressCauseName::Betrayed as u16),amount:StrainAmount::Rule,when:StrainWhen::BrokenWord},
            ChronicleConsequence::Strain {role:0,cause:a2_base::ids::StressCauseId(StressCauseName::Debt as u16),amount:StrainAmount::Rule,when:StrainWhen::Debt},
            ChronicleConsequence::Strain {role:1,cause:a2_base::ids::StressCauseId(StressCauseName::Betrayed as u16),amount:StrainAmount::Rule,when:StrainWhen::LetDown},
            ChronicleConsequence::Deed {role:0,kind:pack.deeds.iter().find(|deed|deed.name=="broken-word").unwrap().id},
            ChronicleConsequence::Incident {kind:pack.incidents.iter().find(|incident|incident.name=="broke-word").unwrap().id,doer:0,target:Some(1)},
            ChronicleConsequence::Karma {role:0,amount:-40},
        ]);
        assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().chance_rules,pack.chance_rules);
    }

    #[test]
    fn deed_witness_rules_compile_roundtrip_and_reject_unknown_spelling() {
        for (spelling,witness) in [("all-present",DeedWitness::AllPresent),("actors",DeedWitness::Actors),("local-audience",DeedWitness::LocalAudience)] {
            let fixture=Fixture::new();fixture.replace("renown.kdl","witness \"local-audience\"","witness \"all-present\"");fixture.replace("renown.kdl","witness \"all-present\"",&format!("witness {spelling:?}"));
            let pack=compile(&fixture.dir).unwrap();
            let deed=pack.deeds.iter().find(|deed|deed.name=="discovered").unwrap();assert_eq!(deed.witness,witness);
            assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().deeds,pack.deeds);
        }
        let fixture=Fixture::new();fixture.replace("renown.kdl","witness \"all-present\"","witness \"local-audince\"");
        assert!(compile(&fixture.dir).unwrap_err().to_string().contains("unknown deed witness rule"));
    }

    #[test]
    fn renown_rejects_unknown_deeds_unbounded_lean_and_impossible_fortunes() {
        for (file,from,to,message) in [
            ("chronicle.kdl","deed \"explorer\" \"discovered\"","deed \"explorer\" \"missing\"","unknown deed kind"),
            ("chance.kdl","lean 50","lean 51","chance lean exceeds its ceiling"),
            ("renown.kdl","board-days 7","board-days 0","invalid renown rules"),
            ("renown.kdl","good #true\n    weight 1","good #true\n    weight 0","fortunes require positive weights"),
        ] {
            let fixture=Fixture::new();fixture.replace(file,from,to);
            let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains(message),"{error}");
        }
    }

    #[test]
    fn incident_kinds_compile_with_dense_ids_their_deeds_and_the_roles_of_the_acts_that_record_them() {
        let fixture=Fixture::new();
        let pack=compile(&fixture.dir).unwrap();
        let names:Vec<_>=pack.incidents.iter().map(|incident|incident.name.as_str()).collect();
        assert_eq!(names,["stole","broke-word","kept-word","abandoned","saved","treated","attacked","killed","misled","falsely-accused","refused-help"]);
        assert!(pack.incidents.iter().enumerate().all(|(at,incident)|incident.id.index()==at));
        let kind=|name:&str|pack.incidents.iter().find(|incident|incident.name==name).unwrap();
        let deed=|name:&str|Some(pack.deeds.iter().find(|deed|deed.name==name).unwrap().id);
        assert_eq!((kind("stole").deed,kind("misled").deed,kind("kept-word").deed),(deed("thief"),None,deed("kept-word")));
        // The commonest act counts least; it and the broken promise, which every onlooker holds, have caps of their own.
        assert!(pack.incidents.iter().all(|incident|incident.cap.is_some()==matches!(incident.name.as_str(),"kept-word"|"broke-word")));
        assert_eq!((kind("kept-word").cap,kind("broke-word").cap),(Some(12),Some(16)));
        assert_eq!(pack.incidents.iter().min_by_key(|incident|incident.weight).unwrap().name,"kept-word");
        // Another doer may be named only for the acts a person can be charged with at a Registry.
        let charged:Vec<_>=pack.incidents.iter().filter(|incident|incident.lie_allowed).map(|incident|incident.name.as_str()).collect();
        assert_eq!(charged,["stole","attacked","killed"]);
        assert!(pack.incidents.iter().filter(|incident|incident.lie_allowed).all(|incident|incident.deed.is_some_and(|deed|pack.crime.accusation_deeds.contains(&deed))));
        assert!(pack.tuning.incident_limit>0&&kind("kept-word").cap.unwrap()<pack.tuning.incident_limit);
        let lines=|chronicle:&str|pack.chronicle_kinds.iter().find(|kind|kind.name==chronicle).unwrap().consequences.iter().filter_map(|line|match *line {ChronicleConsequence::Incident {kind,doer,target}=>Some((pack.incidents[kind.index()].name.as_str(),doer,target)),_=>None}).collect::<Vec<_>>();
        for (chronicle,expected) in [("stole",("stole",0,Some(1))),("robbed",("stole",0,Some(1))),("caught-stealing",("stole",0,None)),("commitment-kept",("kept-word",0,Some(1))),("commitment-broken",("broke-word",0,Some(1))),
            ("abandoned",("abandoned",1,Some(0))),("saved",("saved",1,Some(0))),("treated",("treated",0,Some(1))),("attacked-player",("attacked",0,Some(1))),("killed-player",("killed",0,Some(1))),("misinformed",("misled",1,Some(0))),("commitment-refused",("refused-help",0,Some(1))),("posting-fell",("falsely-accused",2,Some(0)))] {
            assert_eq!(lines(chronicle),[expected],"{chronicle}");
        }
        // Every kind is recorded by some act, and only these acts record any.
        assert_eq!(pack.chronicle_kinds.iter().filter(|kind|kind.consequences.iter().any(|line|matches!(line,ChronicleConsequence::Incident {..}))).count(),13);
        let restored=Content::from_bytes(&pack.to_bytes()).unwrap();assert_eq!(restored.incidents,pack.incidents);assert_eq!(restored.tuning.incident_limit,pack.tuning.incident_limit);
        // An overlay can switch the whole of it off.
        let overlay=fixture.root.join("no-incidents.kdl");std::fs::write(&overlay,"patch \"tuning\" {\n    incident-limit 0\n}\n").unwrap();
        assert_eq!(compile_with_overlays(&fixture.dir,&[overlay]).unwrap().tuning.incident_limit,0);
        // Tavern talk has a switch of its own, and the overlay that switches everything off sets both.
        assert_eq!(pack.tuning.gossip_incidents,1);
        let experiments=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../experiments/deep-sim");
        let talk=compile_with_overlays(&fixture.dir,&[experiments.join("no-incident-talk.kdl")]).unwrap().tuning;
        assert_eq!((talk.gossip_incidents,talk.incident_limit),(0,pack.tuning.incident_limit));
        let off=compile_with_overlays(&fixture.dir,&[experiments.join("off.kdl")]).unwrap().tuning;
        assert_eq!((off.gossip_incidents,off.incident_limit,off.impression_limit),(0,0,0));
        // Impressions have a switch of their own, which leaves incidents and their telling alone.
        let silent=compile_with_overlays(&fixture.dir,&[experiments.join("no-impressions.kdl")]).unwrap().tuning;
        assert!(pack.tuning.impression_limit>0);
        assert_eq!((silent.impression_limit,silent.incident_limit,silent.gossip_incidents),(0,pack.tuning.incident_limit,pack.tuning.gossip_incidents));
    }

    #[test]
    fn incident_lines_reject_unknown_kinds_unknown_roles_duplicates_and_doers_that_are_not_one_person() {
        for (file,from,to,message) in [
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"rescued\" doer=\"rescuer\" target=\"saved\"","unknown incident kind `rescued`"),
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"saved\" doer=\"saviour\" target=\"saved\"","incident names unknown actor role `saviour`"),
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"saved\" doer=\"rescuer\" target=\"opponent\"","incident names unknown actor role `opponent`"),
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"saved\" target=\"saved\"","incident requires a doer role"),
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"saved\" doer=\"rescuer\" target=\"rescuer\"","an incident's doer and target are different roles"),
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"saved\" doer=\"rescuer\" target=\"saved\"\n    incident \"saved\" doer=\"saved\"","duplicate incident `saved`"),
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"saved\" doer=\"rescuer\" victim=1","unknown property victim on incident"),
            ("chronicle.kdl","incident \"saved\" doer=\"rescuer\" target=\"saved\"","incident \"saved\" doer=1","incident doer must be an actor role"),
            ("chronicle.kdl","incident \"kept-word\" doer=\"keeper\" target=\"beneficiaries\"","incident \"kept-word\" doer=\"beneficiaries\"","an incident's doer is one required person"),
            ("chronicle.kdl","incident \"treated\" doer=\"medic\" target=\"patient\"","incident \"treated\" doer=\"patient\" target=\"medic\"","an incident's doer is one required person"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { weight 600; lie-allowed #false; }\nincident \"misled\" { weight 500; lie-allowed #false; }","duplicate"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { deed \"missing\"; weight 600; lie-allowed #false; }","missing"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { weight 0; lie-allowed #false; }","incident kinds require a weight in 1..=1000"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { weight 1001; lie-allowed #false; }","incident kinds require a weight in 1..=1000"),
            ("incidents.kdl","weight 150; cap 12;","weight 150; cap 0;","a positive cap where they have one"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { weight 600; lie-allowed #true; }","an incident kind that may be told of another doer names its deed"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { weight 600; lie-allowed 1; }","lie-allowed must be boolean"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { weight 600; regard 5; lie-allowed #false; }","unknown field regard"),
            ("incidents.kdl","incident \"misled\" { weight 600; lie-allowed #false; }","incident \"misled\" { lie-allowed #false; }","missing integer weight"),
        ] {
            let fixture=Fixture::new();fixture.replace(file,from,to);
            let error=compile(&fixture.dir).unwrap_err().to_string();assert!(error.contains(message),"{message}: {error}");
        }
        let fixture=Fixture::new();fixture.remove_field("tuning.kdl","incident-limit");assert!(compile(&fixture.dir).unwrap_err().to_string().contains("missing integer incident-limit"));
    }

    #[test]
    fn chance_and_consequence_misspellings_fail_during_compilation() {
        for (file,from,to,message) in [
            ("chance.kdl","stream \"infection\"","stream \"infecton\"","unknown chance stream"),
            ("chance.kdl","good \"failure\"","good \"faliure\"","unknown favourable draw direction"),
            ("chronicle.kdl","strain \"breaker\" \"betrayed\"","strain \"absent-role\" \"betrayed\"","unknown actor role"),
            ("chronicle.kdl","strain \"breaker\" \"betrayed\"","strain \"breaker\" \"boredom\"","unknown stress cause"),
            ("chronicle.kdl","when=\"broken-word\"","when=\"no-such-condition\"","unknown strain condition"),
            ("chronicle.kdl","strain \"breaker\" \"betrayed\"","strain \"breaker\" \"betrayed\" amount=\"value\"","requires a numeric value field"),
        ] {
            let fixture=Fixture::new();fixture.replace(file,from,to);
            let error=compile(&fixture.dir).unwrap_err().to_string();
            assert!(error.contains(message),"{error}");
        }
    }

}

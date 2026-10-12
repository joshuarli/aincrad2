//! What every Cardinal compile target shares: reading KDL into source-located nodes,
//! assigning dense ids in source order, and replacing an id lock atomically. Each
//! target supplies its own category list, field allow-lists and lock path.

use std::collections::BTreeSet;
use hashbrown::HashMap;
use std::path::Path;
use crate::error::{Error, Result};
use crate::kdl::{self, Node};

#[derive(Clone)]
pub(crate) struct SourceNode { pub node:Node, pub path:String, pub line:usize }
impl SourceNode {
    pub fn error(&self, message:impl std::fmt::Display)->Error {
        Error::new(format!("{}:{}: {}",self.path,self.line,message))
    }
    pub fn category(&self)->&str { self.node.name() }
    pub fn name(&self)->Result<&str> { string(&self.node,0).filter(|name|!name.is_empty()).ok_or_else(||self.error("expected a nonempty entity name")) }
}

/// One parsed source file: its normalized text hash and its top-level nodes.
pub(crate) struct SourceText { pub blake3:[u8;32], pub text:String, pub nodes:Vec<SourceNode> }

/// What a release build has already read from its private staged copy. Every pack of one
/// release reads the same staged files, so reading each file and listing each directory once
/// replaces a dozen repeated passes over the tree.
#[derive(Default)]
struct StagedReads {
    files: std::collections::BTreeMap<std::path::PathBuf,std::rc::Rc<(String,[u8;32])>>,
    listings: std::collections::BTreeMap<std::path::PathBuf,Vec<std::path::PathBuf>>,
}

thread_local! { static STAGED_READS: std::cell::RefCell<Option<StagedReads>> = const { std::cell::RefCell::new(None) }; }

/// While alive, reads of source files and directory listings are remembered. It is only for
/// trees nothing else writes KDL into for its duration: a release's staged copy, where the
/// compilers add only ID lock files, which these reads never see.
pub(crate) struct StagedReadScope;

impl StagedReadScope {
    pub(crate) fn begin() -> StagedReadScope {
        STAGED_READS.with(|reads| { let mut reads=reads.borrow_mut(); assert!(reads.is_none(),"staged reads do not nest"); *reads=Some(StagedReads::default()); });
        StagedReadScope
    }
}

impl Drop for StagedReadScope {
    fn drop(&mut self) { STAGED_READS.with(|reads| *reads.borrow_mut()=None); }
}

/// A file's text with line endings normalized, and its hash.
fn normalized(text:String)->std::rc::Rc<(String,[u8;32])> {
    let text=text.replace("\r\n","\n");
    let blake3=*blake3::hash(text.as_bytes()).as_bytes();
    std::rc::Rc::new((text,blake3))
}

fn read_normalized(path:&Path)->Result<std::rc::Rc<(String,[u8;32])>> {
    if let Some(known)=STAGED_READS.with(|reads| reads.borrow().as_ref().and_then(|reads|reads.files.get(path).cloned())) { return Ok(known); }
    let text=std::fs::read_to_string(path).map_err(|error|Error::from(error).context(format!("reading {}",path.display())))?;
    let read=normalized(text);
    STAGED_READS.with(|reads| if let Some(reads)=reads.borrow_mut().as_mut() { reads.files.insert(path.to_owned(),read.clone()); });
    Ok(read)
}

/// Makes `bytes` the content of the source file at `path` for as long as the scope lives,
/// without writing it anywhere: the staged tree exists only in memory, apart from the lock
/// files the compilers write beside it.
pub(crate) fn stage_file(_scope:&StagedReadScope,path:&Path,bytes:&[u8])->Result<()> {
    let text=std::str::from_utf8(bytes).map_err(|error|Error::new(format!("reading {}: {error}",path.display())))?.to_owned();
    let read=normalized(text);
    STAGED_READS.with(|reads| reads.borrow_mut().as_mut().expect("a staged read scope is live while it is borrowed").files.insert(path.to_owned(),read));
    Ok(())
}

/// Whether `path` is a source file, staged or on disk.
fn is_source_file(path:&Path)->bool {
    STAGED_READS.with(|reads| reads.borrow().as_ref().is_some_and(|reads|reads.files.contains_key(path))) || path.is_file()
}

/// Parses a KDL file. Line endings are normalized first so a checkout's newline
/// convention never changes a fingerprint.
pub(crate) fn parse_source(path:&Path)->Result<SourceText> {
    let read=read_normalized(path)?;
    let (text,blake3)=(&read.0,read.1);
    let parsed=kdl::parse(text).map_err(|error|Error::new(format!("{}:{error}",path.display())))?;
    let nodes=parsed.into_iter().map(|node|SourceNode {path:path.display().to_string(),line:node.line(),node}).collect();
    Ok(SourceText {blake3,text:text.clone(),nodes})
}

/// The `.kdl` files of a pack directory and of every directory under it, ordered by
/// their path from the pack's root. Source order is ID order, so a pack's layout is
/// part of what it compiles to.
pub(crate) fn source_files(dir:&Path)->Result<Vec<std::path::PathBuf>> {
    if let Some(known)=STAGED_READS.with(|reads| reads.borrow().as_ref().and_then(|reads|reads.listings.get(dir).cloned())) { return Ok(known); }
    // A staged tree has no files on disk: its listing is the staged files under it.
    let staged:Vec<std::path::PathBuf>=STAGED_READS.with(|reads| reads.borrow().as_ref().map(|reads|reads.files.keys().filter(|path|path.starts_with(dir)).cloned().collect()).unwrap_or_default());
    let mut files=staged;
    fn walk(dir:&Path,files:&mut Vec<std::path::PathBuf>)->Result<()> {
        for entry in std::fs::read_dir(dir).map_err(|error|Error::from(error).context(format!("reading {}",dir.display())))? {
            let path=entry?.path();
            if path.is_dir() { walk(&path,files)?; }
            else if path.extension().is_some_and(|extension|extension=="kdl") { files.push(path); }
        }
        Ok(())
    }
    if files.is_empty() { walk(dir,&mut files)?; }
    // A directory named by a number sorts as that number, so floor 2 comes before floor 10.
    files.sort_by_key(|path|path.strip_prefix(dir).unwrap_or(path).components().map(|part|{
        let name=part.as_os_str().to_string_lossy().into_owned();
        (name.parse::<u32>().ok(),name)
    }).collect::<Vec<_>>());
    STAGED_READS.with(|reads| if let Some(reads)=reads.borrow_mut().as_mut() { reads.listings.insert(dir.to_owned(),files.clone()); });
    Ok(files)
}

/// Which pack a declaration belongs to. Story and codex source stay in files of their
/// own: a file's hash enters every pack it gives a declaration to, so an observer
/// pattern or a description beside a world declaration would change the simulation
/// pack's fingerprint whenever it was reworded.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum Facet { World, Battle, Text, Story, Codex, Telling }
impl Facet {
    pub const ALL:[Facet;6]=[Facet::World,Facet::Battle,Facet::Text,Facet::Story,Facet::Codex,Facet::Telling];
    pub fn name(self)->&'static str { match self {Facet::World=>"world",Facet::Battle=>"battle",Facet::Text=>"text",Facet::Story=>"story",Facet::Codex=>"codex",Facet::Telling=>"telling"} }
    fn named(name:&str)->Option<Facet> { Facet::ALL.into_iter().find(|facet|facet.name()==name) }
}

/// The file at a content tree's root that says what the tree is.
pub(crate) const MANIFEST:&str="pack.kdl";

/// What a content tree's manifest says: the packs' name and the floors they are built from.
pub(crate) struct Manifest { pub name:String, pub floors:Vec<u32> }

/// The manifest of a content tree, or nothing for a plain directory of one pack's files.
pub(crate) fn manifest(dir:&Path)->Result<Option<Manifest>> {
    let path=dir.join(MANIFEST);
    if !is_source_file(&path) { return Ok(None); }
    let parsed=parse_source(&path)?;
    let mut found=Manifest {name:String::new(),floors:Vec::new()};
    for source in &parsed.nodes {
        match source.category() {
            "name"=>found.name=source.name()?.to_owned(),
            "floors"=>for entry in source.node.entries() {
                let floor=entry.value().as_integer().and_then(|value|u32::try_from(value).ok()).ok_or_else(||source.error("floors are whole numbers"))?;
                found.floors.push(floor);
            },
            other=>return Err(source.error(format!("a manifest has `name` and `floors`, not {other}"))),
        }
    }
    if found.name.is_empty()||found.floors.is_empty() { return Err(Error::new(format!("{}: a manifest names the packs and lists at least one floor",path.display()))); }
    Ok(Some(found))
}

/// The floor a file is written under, from its path within the pack: `floors/<n>/…` is
/// floor `n`'s, and anything else is no floor's.
pub(crate) fn floor_of(rel:&str)->Result<Option<u8>> {
    let Some(rest)=rel.strip_prefix("floors/") else { return Ok(None); };
    let name=rest.split('/').next().unwrap_or_default();
    name.parse::<u8>().map(Some).map_err(|_|Error::new(format!("{rel}: a floor's directory is named by its number, 0 to 255")))
}

/// What a pack is called: what its tree's manifest says, or else its directory's name.
pub(crate) fn pack_name(dir:&Path)->Result<String> {
    Ok(match manifest(dir)? {Some(found)=>found.name,None=>dir.file_name().map(|name|name.to_string_lossy().into_owned()).unwrap_or_default()})
}

/// Where a content facet's id lock lives. The authored packs keep their locks at the
/// content root; a plain directory keeps its own (the world's beside the directory).
pub(crate) fn lock_path(dir:&Path,facet:Facet)->Result<std::path::PathBuf> {
    Ok(match (manifest(dir)?.is_some(),facet) {
        (true,Facet::World)=>dir.join("ids.lock"),
        (true,other)=>dir.join(format!("{}.ids.lock",other.name())),
        (false,Facet::World)=>dir.parent().unwrap_or(dir).join("ids.lock"),
        (false,_)=>dir.join("ids.lock"),
    })
}

/// One source file's share of a facet: its path from the root, its hash, its declarations.
pub(crate) struct FacetFile { pub path:String, pub blake3:[u8;32], pub text:String, pub nodes:Vec<SourceNode> }

/// Reads one facet out of a directory, in path order.
///
/// A file says which pack its declarations belong to in one of two ways: a first line
/// `pack "<facet>"` for a file that is all one pack's, or blocks `world { }`,
/// `battle { }` and `text { }` holding each pack's part. Story and codex declarations use
/// their own files because their source hashes must not enter the simulation pack. In a content
/// tree (a directory with a manifest) every file must say; only listed floors are read.
/// A plain directory is all one pack's, so its bare declarations are whoever asks.
pub(crate) fn read_facet(dir:&Path,facet:Facet)->Result<Vec<FacetFile>> {
    let tree=manifest(dir)?;
    let mut out=Vec::new();
    for path in source_files(dir)? {
        let rel=path.strip_prefix(dir).unwrap_or(&path).to_string_lossy().replace('\\',"/");
        if tree.is_some()&&rel==MANIFEST { continue; }
        if facet!=Facet::Story&&rel.starts_with("rules/story/") { continue; }
        if let Some(tree)=&tree&&let Some(rest)=rel.strip_prefix("floors/") {
            let floor=rest.split('/').next().and_then(|name|name.parse::<u32>().ok()).ok_or_else(||Error::new(format!("{}: a floor's directory is named by its number",path.display())))?;
            if !tree.floors.contains(&floor) { continue; }
        }
        let parsed=parse_source(&path)?;
        if facet==Facet::Story&&tree.is_some()&&rel.starts_with("rules/story/") {
            let owner=parsed.nodes.first().filter(|source|source.category()=="pack").and_then(|source|string(&source.node,0));
            if owner!=Some("story") { return Err(Error::new(format!("{}: files under rules/story start with `pack \"story\"`",path.display()))); }
        }
        let mut whole:Option<Facet>=None;
        let mut nodes=Vec::new();
        let (mut has_story,mut has_other)=(false,false);
        for (index,source) in parsed.nodes.into_iter().enumerate() {
            let block=Facet::named(source.category()).filter(|_|source.node.entries().is_empty());
            if source.category()=="pack" {
                if index!=0 { return Err(source.error("`pack` is the first line of a file or absent")); }
                let owner=Facet::named(source.name()?).ok_or_else(||source.error("a file belongs to world, battle, text, story, codex or telling"))?;
                has_story|=owner==Facet::Story;
                has_other|=owner!=Facet::Story;
                whole=Some(owner);
            } else if let Some(block)=block {
                if block==Facet::Story { return Err(source.error("story declarations use a file starting with `pack \"story\"` and cannot be placed in facet blocks")); }
                if block==Facet::Codex { return Err(source.error("codex declarations use a file starting with `pack \"codex\"` and cannot be placed in facet blocks")); }
                if block==Facet::Telling { return Err(source.error("telling declarations use a file starting with `pack \"telling\"` and cannot be placed in facet blocks")); }
                has_other=true;
                if block!=facet { continue; }
                for child in source.node.children().unwrap_or_default() {
                    nodes.push(SourceNode {node:child.clone(),path:source.path.clone(),line:child.line()});
                }
            } else {
                match whole {
                    Some(owner)=>{
                        has_story|=owner==Facet::Story;
                        has_other|=owner!=Facet::Story;
                        if owner==facet { nodes.push(source); }
                    },
                    None if tree.is_some()=>return Err(source.error("say which pack this belongs to: start the file with `pack \"world\"`, `pack \"battle\"`, `pack \"text\"`, `pack \"story\"` or `pack \"codex\"`, or put it in a facet block")),
                    None=>{ has_story|=facet==Facet::Story; has_other|=facet!=Facet::Story; nodes.push(source); },
                }
            }
        }
        if has_story&&has_other { return Err(Error::new(format!("{}: story declarations must be in a file of their own so their edits cannot change another pack fingerprint",path.display()))); }
        if !nodes.is_empty() { out.push(FacetFile {path:rel,blake3:parsed.blake3,text:parsed.text,nodes}); }
    }
    Ok(out)
}

/// Reads an overlay for one pack. Unmarked overlays remain world overlays; story
/// overlays must name their facet so the world compiler can exclude their source hash.
pub(crate) fn read_overlay(path:&Path,facet:Facet)->Result<Option<FacetFile>> {
    let parsed=parse_source(path)?;
    let mut whole=None;
    let mut nodes=Vec::new();
    for (index,source) in parsed.nodes.into_iter().enumerate() {
        if source.category()=="pack" {
            if index!=0 { return Err(source.error("`pack` is the first line of an overlay or absent")); }
            whole=Some(Facet::named(source.name()?).filter(|owner|!matches!(*owner,Facet::Codex|Facet::Telling)).ok_or_else(||source.error("an overlay belongs to world, battle, text or story"))?);
            continue;
        }
        if Facet::named(source.category()).is_some_and(|_|source.node.entries().is_empty()) {
            return Err(source.error("an overlay uses one `pack` declaration, not facet blocks"));
        }
        let owner=whole.unwrap_or(Facet::World);
        if owner==Facet::Story&&source.category()!="storylet" {
            return Err(source.error("a story overlay contains only observer patterns"));
        }
        if owner==Facet::Story&&source.category()=="storylet"&&text(&source.node,"kind").as_deref()!=Some("observe") {
            return Err(source.error("the story facet accepts only observe patterns"));
        }
        if owner==Facet::World&&whole.is_none()&&source.category()=="storylet"&&text(&source.node,"kind").as_deref()==Some("observe") {
            return Err(source.error("observer patterns must be in an overlay starting with `pack \"story\"`"));
        }
        if owner==facet { nodes.push(source); }
    }
    if nodes.is_empty() { return Ok(None); }
    Ok(Some(FacetFile {
        path:format!("overlay/{}",path.file_name().unwrap_or_default().to_string_lossy()),
        blake3:parsed.blake3,
        text:parsed.text,
        nodes,
    }))
}

/// One declaration of a content tree: the file it is written in by its path from the
/// root, the pack it is for, its category, and the name it declares (empty where its
/// category has none).
pub struct Declared { pub path:String, pub facet:&'static str, pub category:String, pub name:String }

/// Everything a content tree declares, in the order each pack reads it. A tool that
/// writes some of a tree's files uses this to tell what those files brought from what
/// was there without them.
pub fn declarations(tree:&Path)->Result<Vec<Declared>> {
    let mut out=Vec::new();
    for facet in Facet::ALL {
        for file in read_facet(tree,facet)? {
            for source in &file.nodes {
                out.push(Declared {path:file.path.clone(),facet:facet.name(),category:source.category().to_owned(),name:string(&source.node,0).unwrap_or_default().to_owned()});
            }
        }
    }
    Ok(out)
}

/// The ways between places a content tree's world pack declares, each as the name it is
/// declared under and the two places it joins. The compiled pack knows a way by its
/// number; a tool that writes a declaration naming one needs the name.
pub fn ways(tree:&Path)->Result<Vec<(String,String,String)>> {
    let mut out=Vec::new();
    for file in read_facet(tree,Facet::World)? {
        for source in file.nodes.iter().filter(|source|source.category()=="edge") {
            let end=|field:&str|text(&source.node,field).ok_or_else(||source.error(format!("missing string {field}")));
            out.push((source.name()?.to_owned(),end("from")?,end("to")?));
        }
    }
    Ok(out)
}

/// Writes one pack's part of a content tree as a plain directory of that pack alone:
/// the same files at the same paths, each holding only that pack's declarations. What
/// compiles from the result is what compiles from the tree, which lets a test or a tool
/// change one pack without carrying the other two.
pub fn export_facet(tree:&Path,facet:&str,into:&Path)->Result<()> {
    let facet=Facet::named(facet).ok_or_else(||Error::new(format!("a pack is world, battle, text, story, codex or telling, not {facet}")))?;
    for file in read_facet(tree,facet)? {
        let to=into.join(&file.path);
        if let Some(parent)=to.parent() { std::fs::create_dir_all(parent)?; }
        // Each declaration as it was written, so what a test looks for in the text is there.
        let text:String=file.nodes.iter().map(|source|format!("{}\n",&file.text[source.node.span()])).collect();
        std::fs::write(&to,text).map_err(|error|Error::from(error).context(format!("writing {}",to.display())))?;
    }
    Ok(())
}

// Source traversal assigns IDs; this index only resolves names. Retired names stay
// ordered because their traversal contributes to the compiled pack.
pub(crate) struct Ids { pub values:HashMap<(String,String),u16>, pub retired:BTreeSet<(String,String)> }
// Dense IDs make every table directly indexable after authored content is deleted.
pub(crate) fn assign_dense_ids(nodes:&[SourceNode],categories:&[&str])->Result<(Ids,String)> {
    let mut ids=Ids {values:HashMap::new(),retired:BTreeSet::new()};
    let mut next=vec![0u16;categories.len()];
    let mut lock=String::from("// generated by cardinal; dense IDs follow source order\n");
    for source in nodes {
        let Some(category)=categories.iter().position(|category|*category==source.category()) else {continue;};
        let key=(source.category().to_owned(),source.name()?.to_owned());
        let cursor=&mut next[category];let id=*cursor;
        *cursor=cursor.checked_add(1).ok_or_else(||source.error("content ID capacity exhausted"))?;
        if ids.values.insert(key.clone(),id).is_some() {return Err(source.error("duplicate entity"));}
        lock.push_str(&format!("{} {:?} {}\n",key.0,key.1,id));
    }
    Ok((ids,lock))
}

/// Replaces the lock only when it changed, through a rename so readers never see half a file.
pub(crate) fn write_lock(lock_path:&Path,lock:&str)->Result<()> {
    let previous=if lock_path.exists() {std::fs::read_to_string(lock_path)?} else {String::new()};
    if previous!=lock {
        static NEXT_LOCK:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
        let temporary=lock_path.with_extension(format!("lock.{}.{}.tmp",std::process::id(),NEXT_LOCK.fetch_add(1,std::sync::atomic::Ordering::Relaxed)));
        std::fs::write(&temporary,lock).map_err(|error|Error::from(error).context(format!("writing {}",temporary.display())))?;
        std::fs::rename(&temporary,lock_path).map_err(|error|Error::from(error).context(format!("replacing {}",lock_path.display())))?;
    }
    Ok(())
}

/// Rejects any child or property a category does not declare.
pub(crate) fn check_fields(source:&SourceNode,node:&Node,children_allowed:&[&str],properties_allowed:&[&str])->Result<()> {
    for child in children(node) { if !children_allowed.contains(&child.name()) {return Err(source.error(format!("unknown field {}",child.name())));} }
    for entry in node.entries() { if let Some(name)=entry.name() && !properties_allowed.contains(&name) {return Err(source.error(format!("unknown property {}",name)));} }
    Ok(())
}

pub(crate) fn string(node:&Node,index:usize)->Option<&str> {node.arg(index).and_then(|value|value.as_string())}
pub(crate) fn integer(node:&Node,index:usize)->Option<i64> {node.arg(index).and_then(|value|value.as_integer())}
pub(crate) fn children(node:&Node)->&[Node] {node.children().unwrap_or_default()}
pub(crate) fn field<'a>(node:&'a Node,name:&str)->Option<&'a Node> {children(node).iter().find(|child|child.name()==name)}
pub(crate) fn text(node:&Node,name:&str)->Option<String> {field(node,name).and_then(|child|string(child,0)).map(str::to_owned)}
pub(crate) fn number(node:&Node,name:&str)->Option<i64> {field(node,name).and_then(|child|integer(child,0))}

/// A child path within a declaration. Repeated children have a zero-based ordinal
/// among children with that name; unique children have no ordinal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumericField { pub name:String, pub ordinal:Option<usize> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumericSlot { Argument(usize), Property(String) }

/// One authored integer in the active world facet. Byte spans refer to the source
/// file with CRLF normalized to LF, just as the compiler fingerprints it. A patch
/// replaces the immediate child containing the number; declaration-header integers
/// have no such child. This inventory does not infer whether a number is structural.
#[derive(Clone, Debug)]
pub struct NumericDeclared {
    pub path:String, pub category:String, pub name:String,
    pub fields:Vec<NumericField>, pub slot:NumericSlot, pub value:i64,
    pub line:usize, pub value_span:std::ops::Range<usize>,
    pub patch_field_span:Option<std::ops::Range<usize>>,
}

/// Enumerates positional integers and integer properties using the same active
/// floors, facet selection and parser as compilation. Strings containing digits
/// are strings and never appear in the inventory.
pub fn numeric_declarations(tree:&Path)->Result<Vec<NumericDeclared>> {
    fn visit(node:&Node, source:&SourceNode, fields:&[NumericField], patch_span:Option<std::ops::Range<usize>>, out:&mut Vec<NumericDeclared>)->Result<()> {
        let mut argument=0;
        for entry in node.entries() {
            let slot=if let Some(name)=entry.name() {NumericSlot::Property(name.to_owned())} else {let slot=NumericSlot::Argument(argument);argument+=1;slot};
            if matches!(entry.value(),kdl::Value::UnsignedInteger(_)) {return Err(source.error("authored integer is outside the signed integer range"));}
            if let Some(value)=entry.value().as_integer() {
                out.push(NumericDeclared {path:source.path.clone(),category:source.category().to_owned(),name:string(&source.node,0).unwrap_or_default().to_owned(),fields:fields.to_vec(),slot,value,line:node.line(),value_span:entry.value_span(),patch_field_span:patch_span.clone()});
            }
        }
        let siblings=children(node);
        for (index,child) in siblings.iter().enumerate() {
            let ordinal=(siblings.iter().filter(|other|other.name()==child.name()).count()>1).then(||siblings[..index].iter().filter(|other|other.name()==child.name()).count());
            let mut path=fields.to_vec();path.push(NumericField {name:child.name().to_owned(),ordinal});
            visit(child,source,&path,patch_span.clone().or_else(||Some(child.span())),out)?;
        }
        Ok(())
    }
    let mut out=Vec::new();
    for file in read_facet(tree,Facet::World)? {
        for mut source in file.nodes {source.path=file.path.clone();visit(&source.node,&source,&[],None,&mut out)?;}
    }
    Ok(out)
}

#[cfg(test)]
mod numeric_tests {
    use super::*;
    #[test]
    fn numeric_inventory_rejects_unsigned_values_outside_its_signed_domain() {
        let root=std::env::temp_dir().join(format!("a2-numeric-unsigned-{}",std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("rules.kdl"),"pack \"world\"\r\nmedicine \"rules\" { fee 9223372036854775808; }\r\n").unwrap();
        let error=numeric_declarations(&root).unwrap_err().to_string();
        assert!(error.contains("rules.kdl:2")&&error.contains("outside the signed integer range"),"{error}");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_normalization_keeps_unicode_integer_spans_and_hashes() {
        let root=std::env::temp_dir().join(format!("a2-numeric-normalized-{}",std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let text="pack \"world\"\r\nmedicine \"é\" { fee -9223372036854775808; }\r\n";
        let path=root.join("rules.kdl");
        std::fs::write(&path,text).unwrap();
        let crlf=parse_source(&path).unwrap();
        let numbers=numeric_declarations(&root).unwrap();
        assert_eq!(numbers[0].value,i64::MIN);
        assert_eq!(&crlf.text[numbers[0].value_span.clone()],"-9223372036854775808");
        std::fs::write(&path,text.replace("\r\n","\n")).unwrap();
        let lf=parse_source(&path).unwrap();
        assert_eq!(crlf.blake3,lf.blake3);
        assert_eq!(crlf.text,lf.text);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn numeric_inventory_has_exact_normalized_value_spans() {
        let root=std::env::temp_dir().join(format!("a2-numeric-sources-{}",std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let text="pack \"world\"\r\nmedicine \"rules\" {\r\n    fee 12 tax=-3\r\n    vector 0 10 20\r\n    label \"123\"\r\n    row -2 50\r\n    row -1 120\r\n}\r\n";
        std::fs::write(root.join("rules.kdl"),text).unwrap();
        let numbers=numeric_declarations(&root).unwrap();
        assert_eq!(numbers.iter().map(|number|number.value).collect::<Vec<_>>(),vec![12,-3,0,10,20,-2,50,-1,120]);
        let normalized=text.replace("\r\n","\n");
        for number in &numbers {assert_eq!(normalized[number.value_span.clone()].parse::<i64>().unwrap(),number.value);assert!(normalized[number.patch_field_span.clone().unwrap()].starts_with(&number.fields[0].name));}
        assert_eq!(numbers[1].slot,NumericSlot::Property("tax".into()));
        assert_eq!(numbers[4].slot,NumericSlot::Argument(2));
        assert_eq!(numbers[5].fields[0].ordinal,Some(0));assert_eq!(numbers[7].fields[0].ordinal,Some(1));
        std::fs::remove_dir_all(root).unwrap();
    }
}

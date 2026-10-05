//! What every Cardinal compile target shares: reading KDL into source-located nodes,
//! assigning dense ids in source order, and replacing an id lock atomically. Each
//! target supplies its own category list, field allow-lists and lock path.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use kdl::{KdlDocument, KdlNode};
use miette::{IntoDiagnostic, Result, WrapErr, miette};

#[derive(Clone)]
pub(crate) struct SourceNode { pub node:KdlNode, pub path:String, pub line:usize }
impl SourceNode {
    pub fn error(&self, message:impl std::fmt::Display)->miette::Report {
        miette!("{}:{}: {}",self.path,self.line,message)
    }
    pub fn category(&self)->&str { self.node.name().value() }
    pub fn name(&self)->Result<&str> { string(&self.node,0).filter(|name|!name.is_empty()).ok_or_else(||self.error("expected a nonempty entity name")) }
}

/// One parsed source file: its normalized text hash and its top-level nodes.
pub(crate) struct SourceText { pub blake3:[u8;32], pub nodes:Vec<SourceNode> }

/// Parses a KDL file. Line endings are normalized first so a checkout's newline
/// convention never changes a fingerprint.
pub(crate) fn parse_source(path:&Path)->Result<SourceText> {
    let text=std::fs::read_to_string(path).into_diagnostic().wrap_err_with(||format!("reading {}",path.display()))?.replace("\r\n","\n");
    let doc:KdlDocument=text.parse().map_err(|error:kdl::KdlError|miette::Report::new(error).with_source_code(text.clone())).wrap_err_with(||format!("parsing {}",path.display()))?;
    let nodes=doc.nodes().iter().map(|node|SourceNode {node:node.clone(),path:path.display().to_string(),line:line_of(&text,node)}).collect();
    Ok(SourceText {blake3:*blake3::hash(text.as_bytes()).as_bytes(),nodes})
}

pub(crate) fn line_of(text:&str,node:&KdlNode)->usize { text[..node.span().offset()].bytes().filter(|byte|*byte==b'\n').count()+1 }

/// The `.kdl` files of a pack directory and of every directory under it, ordered by
/// their path from the pack's root. Source order is ID order, so a pack's layout is
/// part of what it compiles to.
pub(crate) fn source_files(dir:&Path)->Result<Vec<std::path::PathBuf>> {
    fn walk(dir:&Path,files:&mut Vec<std::path::PathBuf>)->Result<()> {
        for entry in std::fs::read_dir(dir).into_diagnostic().wrap_err_with(||format!("reading {}",dir.display()))? {
            let path=entry.into_diagnostic()?.path();
            if path.is_dir() { walk(&path,files)?; }
            else if path.extension().is_some_and(|extension|extension=="kdl") { files.push(path); }
        }
        Ok(())
    }
    let mut files=Vec::new();
    walk(dir,&mut files)?;
    // A directory named by a number sorts as that number, so floor 2 comes before floor 10.
    files.sort_by_key(|path|path.strip_prefix(dir).unwrap_or(path).components().map(|part|{
        let name=part.as_os_str().to_string_lossy().into_owned();
        (name.parse::<u32>().ok(),name)
    }).collect::<Vec<_>>());
    Ok(files)
}

/// Which pack a declaration belongs to. One content tree feeds all three: a creature's
/// file says what it is to the world, how it fights and what it is called, side by side.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum Facet { World, Battle, Text }
impl Facet {
    pub const ALL:[Facet;3]=[Facet::World,Facet::Battle,Facet::Text];
    pub fn name(self)->&'static str { match self {Facet::World=>"world",Facet::Battle=>"battle",Facet::Text=>"text"} }
    fn named(name:&str)->Option<Facet> { Facet::ALL.into_iter().find(|facet|facet.name()==name) }
}

/// The file at a content tree's root that says what the tree is.
pub(crate) const MANIFEST:&str="pack.kdl";

/// What a content tree's manifest says: the packs' name and the floors they are built from.
pub(crate) struct Manifest { pub name:String, pub floors:Vec<u32> }

/// The manifest of a content tree, or nothing for a plain directory of one pack's files.
pub(crate) fn manifest(dir:&Path)->Result<Option<Manifest>> {
    let path=dir.join(MANIFEST);
    if !path.is_file() { return Ok(None); }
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
    if found.name.is_empty()||found.floors.is_empty() { return Err(miette!("{}: a manifest names the packs and lists at least one floor",path.display())); }
    Ok(Some(found))
}

/// What a pack is called: what its tree's manifest says, or else its directory's name.
pub(crate) fn pack_name(dir:&Path)->Result<String> {
    Ok(match manifest(dir)? {Some(found)=>found.name,None=>dir.file_name().map(|name|name.to_string_lossy().into_owned()).unwrap_or_default()})
}

/// Where a facet's id lock lives. A content tree keeps all three at its root; a plain
/// directory keeps its own (the world's beside the directory, as it always has).
pub(crate) fn lock_path(dir:&Path,facet:Facet)->Result<std::path::PathBuf> {
    Ok(match (manifest(dir)?.is_some(),facet) {
        (true,Facet::World)=>dir.join("ids.lock"),
        (true,other)=>dir.join(format!("{}.ids.lock",other.name())),
        (false,Facet::World)=>dir.parent().unwrap_or(dir).join("ids.lock"),
        (false,_)=>dir.join("ids.lock"),
    })
}

/// One source file's share of a facet: its path from the root, its hash, its declarations.
pub(crate) struct FacetFile { pub path:String, pub blake3:[u8;32], pub nodes:Vec<SourceNode> }

/// Reads one facet out of a directory, in path order.
///
/// A file says which pack its declarations belong to in one of two ways: a first line
/// `pack "<facet>"` for a file that is all one pack's, or blocks `world { }`,
/// `battle { }` and `text { }` holding each pack's part. In a content tree (a directory
/// with a manifest) every file must say; only the floors the manifest lists are read.
/// A plain directory is all one pack's, so its bare declarations are whoever asks.
pub(crate) fn read_facet(dir:&Path,facet:Facet)->Result<Vec<FacetFile>> {
    let tree=manifest(dir)?;
    let mut out=Vec::new();
    for path in source_files(dir)? {
        let rel=path.strip_prefix(dir).unwrap_or(&path).to_string_lossy().replace('\\',"/");
        if tree.is_some()&&rel==MANIFEST { continue; }
        if let Some(tree)=&tree&&let Some(rest)=rel.strip_prefix("floors/") {
            let floor=rest.split('/').next().and_then(|name|name.parse::<u32>().ok()).ok_or_else(||miette!("{}: a floor's directory is named by its number",path.display()))?;
            if !tree.floors.contains(&floor) { continue; }
        }
        let parsed=parse_source(&path)?;
        let text=std::fs::read_to_string(&path).into_diagnostic()?.replace("\r\n","\n");
        let mut whole:Option<Facet>=None;
        let mut nodes=Vec::new();
        for (index,source) in parsed.nodes.into_iter().enumerate() {
            let block=Facet::named(source.category()).filter(|_|source.node.entries().is_empty());
            if source.category()=="pack" {
                if index!=0 { return Err(source.error("`pack` is the first line of a file or absent")); }
                whole=Some(Facet::named(source.name()?).ok_or_else(||source.error("a file belongs to world, battle or text"))?);
            } else if let Some(block)=block {
                if block!=facet { continue; }
                for child in source.node.children().map(|children|children.nodes()).unwrap_or_default() {
                    nodes.push(SourceNode {node:child.clone(),path:source.path.clone(),line:line_of(&text,child)});
                }
            } else {
                match whole {
                    Some(owner)=>if owner==facet { nodes.push(source); },
                    None if tree.is_some()=>return Err(source.error("say which pack this belongs to: start the file with `pack \"world\"`, `pack \"battle\"` or `pack \"text\"`, or put it in a `world { }`, `battle { }` or `text { }` block")),
                    None=>nodes.push(source),
                }
            }
        }
        if !nodes.is_empty() { out.push(FacetFile {path:rel,blake3:parsed.blake3,nodes}); }
    }
    Ok(out)
}

/// Writes one pack's part of a content tree as a plain directory of that pack alone:
/// the same files at the same paths, each holding only that pack's declarations. What
/// compiles from the result is what compiles from the tree, which lets a test or a tool
/// change one pack without carrying the other two.
pub fn export_facet(tree:&Path,facet:&str,into:&Path)->Result<()> {
    let facet=Facet::named(facet).ok_or_else(||miette!("a pack is world, battle or text, not {facet}"))?;
    for file in read_facet(tree,facet)? {
        let to=into.join(&file.path);
        if let Some(parent)=to.parent() { std::fs::create_dir_all(parent).into_diagnostic()?; }
        let text:String=file.nodes.iter().map(|source|source.node.to_string()).collect();
        std::fs::write(&to,text.trim_start()).into_diagnostic().wrap_err_with(||format!("writing {}",to.display()))?;
    }
    Ok(())
}

pub(crate) struct Ids { pub values:BTreeMap<(String,String),u16>, pub retired:BTreeSet<(String,String)> }
// Dense IDs make every table directly indexable after authored content is deleted.
pub(crate) fn assign_dense_ids(nodes:&[SourceNode],categories:&[&str])->Result<(Ids,String)> {
    let mut ids=Ids {values:BTreeMap::new(),retired:BTreeSet::new()};
    let mut next=BTreeMap::<String,u16>::new();
    let mut lock=String::from("// generated by cardinal; dense IDs follow source order\n");
    for source in nodes.iter().filter(|source|categories.contains(&source.category())) {
        let key=(source.category().to_owned(),source.name()?.to_owned());
        let cursor=next.entry(key.0.clone()).or_default();let id=*cursor;
        *cursor=cursor.checked_add(1).ok_or_else(||source.error("content ID capacity exhausted"))?;
        if ids.values.insert(key.clone(),id).is_some() {return Err(source.error("duplicate entity"));}
        lock.push_str(&format!("{} {:?} {}\n",key.0,key.1,id));
    }
    Ok((ids,lock))
}

/// Replaces the lock only when it changed, through a rename so readers never see half a file.
pub(crate) fn write_lock(lock_path:&Path,lock:&str)->Result<()> {
    let previous=if lock_path.exists() {std::fs::read_to_string(lock_path).into_diagnostic()?} else {String::new()};
    if previous!=lock {
        static NEXT_LOCK:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
        let temporary=lock_path.with_extension(format!("lock.{}.{}.tmp",std::process::id(),NEXT_LOCK.fetch_add(1,std::sync::atomic::Ordering::Relaxed)));
        std::fs::write(&temporary,lock).into_diagnostic().wrap_err_with(||format!("writing {}",temporary.display()))?;
        std::fs::rename(&temporary,lock_path).into_diagnostic().wrap_err_with(||format!("replacing {}",lock_path.display()))?;
    }
    Ok(())
}

/// Rejects any child or property a category does not declare.
pub(crate) fn check_fields(source:&SourceNode,node:&KdlNode,children_allowed:&[&str],properties_allowed:&[&str])->Result<()> {
    for child in children(node) { if !children_allowed.contains(&child.name().value()) {return Err(source.error(format!("unknown field {}",child.name().value())));} }
    for entry in node.entries() { if let Some(name)=entry.name() && !properties_allowed.contains(&name.value()) {return Err(source.error(format!("unknown property {}",name.value())));} }
    Ok(())
}

pub(crate) fn string(node:&KdlNode,index:usize)->Option<&str> {node.get(index).and_then(|value|value.as_string())}
pub(crate) fn integer(node:&KdlNode,index:usize)->Option<i128> {node.get(index).and_then(|value|value.as_integer())}
pub(crate) fn children(node:&KdlNode)->&[KdlNode] {node.children().map_or(&[],|doc|doc.nodes())}
pub(crate) fn field<'a>(node:&'a KdlNode,name:&str)->Option<&'a KdlNode> {children(node).iter().find(|child|child.name().value()==name)}
pub(crate) fn text(node:&KdlNode,name:&str)->Option<String> {field(node,name).and_then(|child|string(child,0)).map(str::to_owned)}
pub(crate) fn number(node:&KdlNode,name:&str)->Option<i128> {field(node,name).and_then(|child|integer(child,0))}

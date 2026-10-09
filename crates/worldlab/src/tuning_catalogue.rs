//! Authored numbers, their compiled destinations, and evidence of native readers.
use std::collections::BTreeSet;
use hashbrown::{HashMap,HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use a2_content::Content;
use crate::Result;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Number {
    pub selector: String,
    pub value: i64,
    pub authored_path: String,
    pub authored_line: usize,
    pub category: String,
    pub entity: String,
    pub compiled: Vec<CompiledField>,
    pub readers: Vec<ReadSite>,
    pub mapping: Mapping,
    pub variants: Vec<Variant>,
    #[serde(skip)]
    source: Option<SourceNumber>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledField { pub pointer: String, pub owner: String, pub field: String }

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ReadSite {
    pub path: String, pub line: usize, pub function: String,
    pub owner: String, pub field: String, pub expression: String,
    pub evidence: ReadEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadEvidence { TypedChain, TypedAlias, UniqueFieldName, AmbiguousFieldOwner }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", content = "reason", rename_all = "kebab-case")]
pub enum Mapping { Mapped, Unread, Uncertain, Unmapped(String) }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Variant { pub value: i64, pub outcome: VariantOutcome }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum VariantOutcome {
    Valid { overlay: PathBuf },
    Invalid { reason: String },
    SourceEdit { pack: PathBuf, reason: String },
    Unsupported { reason: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Catalogue {
    pub numbers: Vec<Number>,
    pub scope: String,
    pub source_fingerprint: String,
    pub compiler_fingerprint: Option<String>,
    pub source_files: Option<Vec<a2_content::SourceFile>>,
}

#[derive(Clone, Debug)]
struct SourceNumber {
    text: String, file: PathBuf, span: Range<usize>,
    child_span: Option<Range<usize>>, patch_header: String,
}

/// Discovery copies the active world facet into a new scratch directory. No authored
/// file is changed. Every numeric entry in shared rule declarations and every boss
/// declaration is included, even when it cannot be patched or has no proven reader.
/// The caller owns scratch and may retain it with the sweep results.
pub fn discover(tree: &Path, repository: &Path, scratch: &Path) -> Result<Catalogue> {
    discover_with_progress(tree,repository,scratch,|_,_,_|{})
}

/// Reports each completed parameter so long catalogue jobs can expose progress and
/// checkpoint evidence without library-owned output or hidden partial results.
pub fn discover_with_progress(tree: &Path, repository: &Path, scratch: &Path, mut progress: impl FnMut(usize,usize,&Number)) -> Result<Catalogue> {
    if scratch.exists() { return Err(format!("catalogue scratch already exists: {}", scratch.display()).into()); }
    std::fs::create_dir_all(scratch)?;
    let copied = scratch.join("world");
    copy_active_tree(tree, &copied)?;
    let base = a2_cardinal::compile(&copied)?;
    let fingerprint = base.fingerprint().iter().map(|byte|format!("{byte:02x}")).collect();
    let compiler_fingerprint=Some(compiler_fingerprint(repository)?);
    let mut source_files=base.meta.sources.clone();
    if copied.join("pack.kdl").is_file() {source_files.push(a2_content::SourceFile {path:"pack.kdl".into(),blake3:source_hash(&copied.join("pack.kdl"))?});}
    let baseline = comparable(&base)?;
    let types = Types::load(repository)?;
    let reads = types.read_sites(repository)?;
    let mut numbers = authored(&copied)?;
    let overlays = scratch.join("overlays");
    std::fs::create_dir(&overlays)?;
    let total=numbers.len();
    for (index, number) in numbers.iter_mut().enumerate() {
        let source = number.source.as_ref().ok_or("number has no source target")?;
        let mut mapped = false;
        let mut failures = Vec::new();
        for (direction, value) in perturbations(number.value)?.into_iter().enumerate() {
            let overlay = overlays.join(format!("{index:05}-{direction}.kdl"));
            let (outcome, paths) = probe(&copied, &baseline, source, value, &overlay, &[])?;
            if let Some(paths) = paths {
                mapped = true;
                for pointer in paths {
                    if let Some((owner, field)) = types.destination(&pointer) {
                        let compiled = CompiledField { pointer, owner, field };
                        if !number.compiled.contains(&compiled) { number.compiled.push(compiled); }
                    } else { failures.push(format!("cannot resolve Rust type for {pointer}")); }
                }
            }
            if let VariantOutcome::Invalid { reason } = &outcome { failures.push(reason.clone()); }
            number.variants.push(Variant { value, outcome });
        }
        for field in &number.compiled {
            for read in reads.iter().filter(|read| read.owner == field.owner && read.field == field.field) {
                if !number.readers.contains(read) { number.readers.push(read.clone()); }
            }
        }
        number.mapping = if !mapped { Mapping::Unmapped(failures.join("; ")) }
            else if number.compiled.is_empty() || !failures.iter().all(|reason| !reason.starts_with("cannot resolve")) { Mapping::Uncertain }
            else if number.readers.is_empty() { Mapping::Unread }
            else if number.readers.iter().any(|read| matches!(read.evidence, ReadEvidence::TypedChain | ReadEvidence::TypedAlias)) { Mapping::Mapped }
            else { Mapping::Uncertain };
        progress(index+1,total,number);
    }
    Ok(Catalogue { numbers, source_fingerprint: fingerprint, compiler_fingerprint, source_files:Some(source_files),
        scope: "Every numeric argument/property in active world declarations authored under rules/, plus every active boss declaration. Compiler perturbation proves source-to-field destinations. Native read evidence covers sim/content/base production source and is type-level evidence, not proof that a particular entity reaches a reader; unique-field and ambiguous-owner matches are uncertain, and absence of a match means no discovered reader, not a proof of runtime unreachability. Cross-subsystem state effects and battle-local numbers are not statically inferred.".into() })
}

fn source_hash(path: &Path) -> Result<[u8;32]> {Ok(*blake3::hash(std::fs::read_to_string(path)?.replace("\r\n","\n").as_bytes()).as_bytes())}

/// The compiler and typed pack representation must stay fixed when reusing proof
/// that an authored numeric edit changed particular compiled fields.
pub fn compiler_fingerprint(repository: &Path) -> Result<String> {
    let mut paths=Vec::new();
    for relative in ["crates/cardinal","crates/content","crates/base"] {
        paths.extend(rust_files(&repository.join(relative).join("src"))?);
        paths.push(repository.join(relative).join("Cargo.toml"));
        if repository.join(relative).join("build.rs").is_file() {paths.push(repository.join(relative).join("build.rs"));}
    }
    for relative in ["Cargo.toml","Cargo.lock","rust-toolchain.toml"] {paths.push(repository.join(relative));}
    paths.sort();
    let mut hash=blake3::Hasher::new();
    for path in paths {
        let relative=path.strip_prefix(repository)?.to_string_lossy().replace('\\',"/");
        hash.update(&(relative.len() as u64).to_le_bytes());hash.update(relative.as_bytes());hash.update(&source_hash(&path)?);
    }
    Ok(hash.finalize().to_hex().to_string())
}

/// Refreshes native read evidence while retaining expensive compiler perturbation
/// proofs. Changed compiler code, manifest, source files or active file set are an
/// error. Older evidence without captured identity is deliberately not trusted.
pub fn refresh_read_sites(catalogue: &mut Catalogue, repository: &Path) -> Result<()> {
    let expected=catalogue.compiler_fingerprint.as_ref().ok_or("catalogue has no captured compiler identity")?;
    if &compiler_fingerprint(repository)?!=expected {return Err("catalogue compiler fingerprint changed; regenerate compiled mappings".into());}
    let tree=repository.join("content");
    let expected=catalogue.source_files.as_ref().ok_or("catalogue has no captured source identity")?;
    let mut actual:BTreeSet<_>=a2_cardinal::declarations(&tree)?.into_iter().filter(|declaration|declaration.facet=="world").map(|declaration|declaration.path).collect();
    if tree.join("pack.kdl").is_file() {actual.insert("pack.kdl".into());}
    if actual!=expected.iter().map(|source|source.path.clone()).collect() {return Err("catalogue active content file set changed; regenerate compiled mappings".into());}
    for source in expected {if source_hash(&tree.join(&source.path))?!=source.blake3 {return Err(format!("catalogue authored source changed: {}; regenerate compiled mappings",source.path).into());}}
    let types=Types::load(repository)?;let readers=types.read_sites(repository)?;
    let mut refreshed=Vec::new();
    for number in &catalogue.numbers {
        for field in &number.compiled {if types.destination(&field.pointer)!=Some((field.owner.clone(),field.field.clone())) {return Err(format!("catalogue compiled field type changed at {}",field.pointer).into());}}
        let mut sites=BTreeSet::new();
        for field in &number.compiled {sites.extend(readers.iter().filter(|read|read.owner==field.owner && read.field==field.field).cloned());}
        refreshed.push(sites.into_iter().collect::<Vec<_>>());
    }
    for (number,readers) in catalogue.numbers.iter_mut().zip(refreshed) {
        number.readers=readers;
        // Uncertain mappings can also mean an unresolved compiled destination;
        // refreshed readers alone do not establish that missing compiler proof.
        if matches!(number.mapping,Mapping::Mapped|Mapping::Unread) {
            number.mapping=if number.readers.is_empty() {Mapping::Unread} else if number.readers.iter().any(|read|matches!(read.evidence,ReadEvidence::TypedChain|ReadEvidence::TypedAlias)) {Mapping::Mapped} else {Mapping::Uncertain};
        }
    }
    Ok(())
}

/// Two integer changes of at least one point. A zero has a single meaningful variant.
pub fn perturbations(value: i64) -> Result<Vec<i64>> {
    if value == 0 { return Ok(vec![1]); }
    let delta = value.checked_abs().ok_or("parameter magnitude overflows")? / 10;
    let delta = delta.max(1);
    Ok(vec![value.checked_sub(delta).ok_or("lower variant overflows")?, value.checked_add(delta).ok_or("upper variant overflows")?])
}

/// A cheap authored inventory without scalar probes or native reader analysis.
pub fn parameters(tree: &Path) -> Result<Vec<Number>> {authored(tree)}

/// Full selectors are always accepted. Scalar argument zero also has its generated
/// field-path and final field-name shorthand, provided the name is unambiguous.
pub fn resolve_parameter(tree: &Path, name: &str) -> Result<Number> {
    let numbers=parameters(tree)?;
    if let Some(number)=numbers.iter().find(|number|number.selector==name) {return Ok(number.clone());}
    let mut matches=numbers.iter().filter(|number|number.selector.strip_suffix(".arg[0]").is_some_and(|path| {
        if path!=name && path.rsplit('.').next()!=Some(name) {return false;}
        numbers.iter().filter(|other|other.selector.strip_prefix(path).is_some_and(|tail|tail.starts_with(".arg[") || tail.starts_with(".prop["))).count()==1
    })).cloned().collect::<Vec<_>>();
    match matches.len() {
        0=>Err(format!("unknown parameter {name}").into()),
        1=>Ok(matches.remove(0)),
        _=>Err(format!("ambiguous parameter {name}: {}",matches.iter().map(|number|number.selector.as_str()).collect::<Vec<_>>().join(", ")).into()),
    }
}

#[derive(Debug)]
/// Rejected scalar values and unsupported scalar targets are reportable point
/// outcomes. Setup includes IO, unknown selectors and an invalid baseline; it must
/// abort the experiment instead of being recorded as a failed numeric perturbation.
pub enum ParameterError {
    Invalid { selector:String, value:i64, reason:String },
    Unsupported { selector:String, value:i64, reason:String },
    Setup(Box<dyn std::error::Error + Send + Sync>),
}
impl std::fmt::Display for ParameterError {
    fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self {
        Self::Invalid {selector,value,reason}|Self::Unsupported {selector,value,reason}=>write!(out,"{selector}={value}: {reason}"),
        Self::Setup(error)=>write!(out,"{error}"),
    }}
}
impl std::error::Error for ParameterError {
    fn source(&self)->Option<&(dyn std::error::Error+'static)> {match self {Self::Setup(error)=>Some(error.as_ref()),_=>None}}
}

/// Compiles an arbitrary integer sweep point and proves its patch replaces exactly
/// the same compiled fields as changing that one authored token. Repeated numeric
/// keys use exact source compilation when a patch would append a new row.
pub fn compile_variant(tree: &Path, scratch: &Path, selector: &str, value: i64) -> std::result::Result<Content,ParameterError> {
    compile_variant_with_overlays(tree,scratch,selector,value,&[])
}

/// Original sources and baseline overlays are frozen in scratch. A baseline overlay
/// that masks the authored scalar, or is overwritten by its field patch, is an
/// explicit unsupported point. IO/setup failures are separate from invalid values.
pub fn compile_variant_with_overlays(tree: &Path, scratch: &Path, selector: &str, value: i64, overlays: &[PathBuf]) -> std::result::Result<Content,ParameterError> {
    struct Prepared {number:Number,tree:PathBuf,overlays:Vec<PathBuf>,baseline:Content}
    let prepared=(||->Result<Prepared> {
        if scratch.exists() {return Err(format!("variant scratch already exists: {}",scratch.display()).into());}
        std::fs::create_dir_all(scratch)?;
        let copied=scratch.join("world");copy_active_tree(tree,&copied)?;
        let number=resolve_parameter(&copied,selector)?;
        let mut frozen=Vec::new();
        for (index,path) in overlays.iter().enumerate() {
            let target=scratch.join("baseline-overlays").join(index.to_string()).join(path.file_name().ok_or("baseline overlay has no filename")?);
            std::fs::create_dir_all(target.parent().ok_or("baseline overlay has no parent")?)?;
            std::fs::write(&target,std::fs::read_to_string(path)?.replace("\r\n","\n"))?;frozen.push(target);
        }
        let baseline=a2_cardinal::compile_with_overlays(&copied,&frozen)?;
        Ok(Prepared {number,tree:copied,overlays:frozen,baseline})
    })().map_err(ParameterError::Setup)?;
    if value==prepared.number.value && prepared.overlays.is_empty() {return Ok(prepared.baseline);}
    let source=prepared.number.source.as_ref().ok_or_else(||ParameterError::Unsupported {selector:prepared.number.selector.clone(),value,reason:"parameter has no source target".into()})?;
    let baseline=comparable(&prepared.baseline).map_err(ParameterError::Setup)?;
    let overlay=scratch.join("parameter.kdl");
    let (outcome,_)=probe(&prepared.tree,&baseline,source,value,&overlay,&prepared.overlays).map_err(ParameterError::Setup)?;
    match outcome {
        VariantOutcome::Valid {overlay}=>{
            if value==prepared.number.value {return Ok(prepared.baseline);}
            let mut overlays=prepared.overlays;overlays.push(overlay);
            a2_cardinal::compile_with_overlays(&prepared.tree,&overlays).map_err(|error|ParameterError::Setup(Box::new(error)))
        },
        VariantOutcome::SourceEdit {pack,..}=>{
            if value==prepared.number.value {return Ok(prepared.baseline);}
            Content::from_bytes(&std::fs::read(pack).map_err(|error|ParameterError::Setup(Box::new(error)))?).map_err(|error|ParameterError::Setup(format!("loading compiled source variant: {error:?}").into()))
        },
        VariantOutcome::Invalid {reason}=>Err(ParameterError::Invalid {selector:prepared.number.selector,value,reason}),
        VariantOutcome::Unsupported {reason}=>Err(ParameterError::Unsupported {selector:prepared.number.selector,value,reason}),
    }
}

fn comparable(content: &Content) -> Result<Value> {
    let mut value = serde_json::to_value(content)?;
    value.as_object_mut().ok_or("content must serialize as an object")?.remove("meta");
    Ok(value)
}

fn differences(before: &Value, after: &Value, at: &str, out: &mut Vec<String>) {
    if before == after { return; }
    match (before, after) {
        (Value::Object(a), Value::Object(b)) if a.keys().eq(b.keys()) => for (key, value) in a { differences(value, &b[key], &format!("{at}/{}", key.replace('~', "~0").replace('/', "~1")), out); },
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => for (index, (a, b)) in a.iter().zip(b).enumerate() { differences(a, b, &format!("{at}/{index}"), out); },
        _ => out.push(at.to_owned()),
    }
}

fn probe(tree: &Path, baseline: &Value, source: &SourceNumber, value: i64, overlay: &Path, baseline_overlays: &[PathBuf]) -> Result<(VariantOutcome, Option<Vec<String>>)> {
    let mut text = source.text.clone();
    text.replace_range(source.span.clone(), &value.to_string());
    std::fs::write(&source.file, &text)?;
    let changed = a2_cardinal::compile_with_overlays(tree,baseline_overlays);
    // Restore before propagating compiler errors, so each point has the same baseline.
    std::fs::write(&source.file, &source.text)?;
    let changed_content = match changed {Ok(content)=>content,Err(error) if error.is_io()=>return Err(error.into()),Err(error)=>return Ok((VariantOutcome::Invalid {reason:error.to_string()},None))};
    let changed = comparable(&changed_content)?;
    let source_pack=overlay.with_extension("a2pack");
    let mut paths = Vec::new();
    differences(baseline, &changed, "", &mut paths);
    let unchanged=value==source.text[source.span.clone()].parse::<i64>()?;
    if paths.is_empty() && !unchanged {return Ok((VariantOutcome::Unsupported {reason:if baseline_overlays.is_empty() {"changing this authored integer changes no serialized world field".into()} else {"baseline overlays mask this authored scalar, or it changes no serialized world field".into()}},Some(paths)));}
    let Some(child_span)=&source.child_span else {std::fs::write(&source_pack,changed_content.to_bytes())?;return Ok((VariantOutcome::SourceEdit {pack:source_pack,reason:"declaration-header integer has no patchable child field".into()},Some(paths)));};
    let local = source.span.start - child_span.start..source.span.end - child_span.start;
    let mut field = source.text[child_span.clone()].to_owned();
    field.replace_range(local, &value.to_string());
    std::fs::write(overlay, format!("{} {{\n{}\n}}\n", source.patch_header, field))?;
    let mut overlays=baseline_overlays.to_vec();overlays.push(overlay.to_path_buf());
    match a2_cardinal::compile_with_overlays(tree, &overlays) {
        Err(error) if error.is_io()=>Err(error.into()),
        Err(error) => {if unchanged {return Ok((VariantOutcome::Unsupported {reason:format!("baseline scalar cannot be verified through its authored field: {error}")},Some(paths)));}std::fs::write(&source_pack,changed_content.to_bytes())?;Ok((VariantOutcome::SourceEdit {pack:source_pack,reason:format!("source change compiles; equivalent overlay fails: {error}")},Some(paths)))},
        Ok(content) => {
            let patched = comparable(&content)?;
            if patched != changed {
                if unchanged {return Ok((VariantOutcome::Unsupported {reason:"baseline overlay masks the authored scalar or changes another value in the same patch field".into()},Some(paths)));}
                let mut unwanted = Vec::new();
                differences(&changed, &patched, "", &mut unwanted);
                std::fs::write(&source_pack,changed_content.to_bytes())?;
                return Ok((VariantOutcome::SourceEdit {pack:source_pack,reason:format!("overlay does not replace exactly the authored scalar (repeated/structural key or ambiguous target): {}", unwanted.join(", "))},Some(paths)));
            }
            Ok((VariantOutcome::Valid { overlay: overlay.to_path_buf() }, Some(paths)))
        }
    }
}

fn copy_active_tree(tree: &Path, into: &Path) -> Result<()> {
    std::fs::create_dir_all(into)?;
    let mut paths: BTreeSet<_> = a2_cardinal::declarations(tree)?.into_iter().map(|declaration|declaration.path).collect();
    if tree.join("pack.kdl").is_file() {paths.insert("pack.kdl".into());}
    for path in paths {
        let target=into.join(&path);
        if let Some(parent)=target.parent() {std::fs::create_dir_all(parent)?;}
        std::fs::write(target,std::fs::read_to_string(tree.join(path))?.replace("\r\n","\n"))?;
    }
    Ok(())
}

fn authored(tree: &Path) -> Result<Vec<Number>> {
    let mut out = Vec::new();
    for declaration in a2_cardinal::numeric_declarations(tree)? {
        if !declaration.path.starts_with("rules/") && declaration.category != "boss" {continue;}
        let file=tree.join(&declaration.path);
        let text=std::fs::read_to_string(&file)?.replace("\r\n","\n");
        let named=!declaration.name.is_empty();
        let mut selector=if named {format!("{}[{}]",declaration.category,serde_json::to_string(&declaration.name)?)} else {declaration.category.clone()};
        for field in &declaration.fields {selector.push_str(&format!(".{}{}",field.name,field.ordinal.map(|ordinal|format!("[{ordinal}]")).unwrap_or_default()));}
        selector.push_str(&match declaration.slot {a2_cardinal::NumericSlot::Argument(index)=>format!(".arg[{index}]"),a2_cardinal::NumericSlot::Property(name)=>format!(".prop[{name}]")});
        let value=i64::try_from(declaration.value).map_err(|_|format!("integer at {}:{} exceeds catalogue range",declaration.path,declaration.line))?;
        let patch_header=if named {format!("patch {:?} {}",declaration.category,serde_json::to_string(&declaration.name)?)} else {format!("patch {:?}",declaration.category)};
        let source=Some(SourceNumber {text,file,span:declaration.value_span,child_span:declaration.patch_field_span,patch_header});
        out.push(Number {selector,value,authored_path:declaration.path,authored_line:declaration.line,category:declaration.category,entity:declaration.name,compiled:Vec::new(),readers:Vec::new(),mapping:Mapping::Unmapped("not compiled yet".into()),variants:Vec::new(),source});
    }
    out.sort_by(|a,b|a.selector.cmp(&b.selector).then(a.authored_path.cmp(&b.authored_path)));
    for adjacent in out.windows(2) {if adjacent[0].selector==adjacent[1].selector {return Err(format!("ambiguous parameter selector {} in {} and {}",adjacent[0].selector,adjacent[0].authored_path,adjacent[1].authored_path).into());}}
    Ok(out)
}

#[derive(Clone, Debug)]
struct Token { text: String, span: Range<usize>, line: usize }

// Strings and comments cannot provide read evidence or authored integer locations.
fn tokenize(text: &str, offset: usize) -> Vec<Token> {
    let bytes = text.as_bytes();
    let mut out = Vec::new(); let mut at = 0; let mut line = 1;
    while at < bytes.len() {
        if bytes[at].is_ascii_whitespace() { if bytes[at]==b'\n' { line+=1; } at+=1; continue; }
        if bytes[at..].starts_with(b"//") { while at<bytes.len() && bytes[at]!=b'\n' { at+=1; } continue; }
        if bytes[at..].starts_with(b"/*") { at+=2; let mut depth=1; while at<bytes.len() && depth>0 { if bytes[at..].starts_with(b"/*") {depth+=1;at+=2;} else if bytes[at..].starts_with(b"*/") {depth-=1;at+=2;} else {if bytes[at]==b'\n' {line+=1;}at+=1;} } continue; }
        if bytes[at]==b'"' { at+=1; while at<bytes.len() { if bytes[at]==b'\\' {at=(at+2).min(bytes.len());} else if bytes[at]==b'"' {at+=1;break;} else {if bytes[at]==b'\n' {line+=1;}at+=1;} } continue; }
        let start=at;
        if bytes[at].is_ascii_alphanumeric() || bytes[at]==b'_' || (bytes[at]==b'-' && bytes.get(at+1).is_some_and(u8::is_ascii_digit)) {
            at+=1; while at<bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at]==b'_') {at+=1;}
        } else {at+=1;}
        // Non-ASCII bytes only occur in ignored string/comment text in these sources.
        if text.is_char_boundary(start) && text.is_char_boundary(at) { out.push(Token {text:text[start..at].to_owned(),span:offset+start..offset+at,line}); }
    }
    out
}

#[derive(Default)]
struct Types { fields: HashMap<String, HashMap<String, String>> }

fn rust_files(root: &Path) -> Result<Vec<PathBuf>> {
    fn walk(root: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        for entry in std::fs::read_dir(root)? {let path=entry?.path();if path.is_dir() {walk(&path,out)?;} else if path.extension().is_some_and(|extension|extension=="rs") {out.push(path);}}
        Ok(())
    }
    let mut out=Vec::new();walk(root,&mut out)?;out.sort();Ok(out)
}

fn production_rust_files(root: &Path) -> Result<Vec<PathBuf>> {
    let files=rust_files(root)?;let mut excluded=HashSet::new();
    for file in &files {
        let tokens=tokenize(&std::fs::read_to_string(file)?,0);
        for index in 0..tokens.len().saturating_sub(7) {
            if !tokens[index..index+7].iter().map(|token|token.text.as_str()).eq(["#","[","cfg","(","test",")","]"]) {continue;}
            let end=(index+7..tokens.len()).find(|&at|matches!(tokens[at].text.as_str(),"{"|";")).unwrap_or(tokens.len());
            if end>=tokens.len() || tokens[end].text!=";" {continue;}
            let Some(module)=(index+7..end).find(|&at|tokens[at].text=="mod") else {continue;};
            let Some(name)=tokens.get(module+1) else {continue;};
            let parent=file.parent().ok_or("source file has no parent")?;
            let directory=if file.file_name().is_some_and(|name|matches!(name.to_str(),Some("lib.rs"|"main.rs"|"mod.rs"))) {parent.to_path_buf()} else {parent.join(file.file_stem().ok_or("source file has no stem")?)};
            excluded.insert(directory.join(format!("{}.rs",name.text)));excluded.insert(directory.join(&name.text));
        }
    }
    Ok(files.into_iter().filter(|file|!excluded.iter().any(|module|file.starts_with(module))).collect())
}

fn matching(tokens: &[Token], start: usize, open: &str, close: &str) -> Option<usize> {
    let mut depth=0;
    for (index,token) in tokens.iter().enumerate().skip(start) {
        if token.text==open {depth+=1;} else if token.text==close {depth-=1;if depth==0 {return Some(index);}}
    }
    None
}

fn strip_test_items(tokens: &mut Vec<Token>) {
    let mut index=0;
    while index+7<tokens.len() {
        if tokens[index..index+7].iter().map(|token|token.text.as_str()).eq(["#","[","cfg","(","test",")","]"]) {
            let mut end=index+7;
            while end<tokens.len() && tokens[end].text!="{" && tokens[end].text!=";" {end+=1;}
            if end<tokens.len() {let end=if tokens[end].text=="{" {matching(tokens,end,"{","}").unwrap_or(end)} else {end};tokens.drain(index..=end);continue;}
        }
        index+=1;
    }
}

impl Types {
    fn load(repository: &Path) -> Result<Self> {
        let mut out=Self::default();
        for relative in ["crates/content/src","crates/sim/src","crates/base/src"] {
            for path in production_rust_files(&repository.join(relative))? {
                let mut tokens=tokenize(&std::fs::read_to_string(path)?,0);strip_test_items(&mut tokens);
                out.add_definitions(&tokens);
            }
        }
        Ok(out)
    }

    fn add_definitions(&mut self, tokens: &[Token]) {
        let macro_ranges:Vec<_>=(0..tokens.len().saturating_sub(2)).filter(|&at|tokens[at].text=="definition" && tokens[at+1].text=="!" && tokens[at+2].text=="(").filter_map(|at|matching(tokens,at+2,"(",")").map(|end|at+2..end)).collect();
        for index in 0..tokens.len().saturating_sub(1) {
            let name=&tokens[index].text;
            let declared=index>0 && tokens[index-1].text=="struct" || macro_ranges.iter().any(|range|range.contains(&index));
            if !declared || !name.starts_with(|character:char|character.is_ascii_uppercase()) || tokens[index+1].text!="{" {continue;}
            let Some(end)=matching(tokens,index+1,"{","}") else {continue;};
            let mut fields=HashMap::new();let mut at=index+2;
            while at+1<end {
                while at<end && tokens[at].text=="#" && tokens.get(at+1).is_some_and(|token|token.text=="[") {if let Some(close)=matching(tokens,at+1,"[","]") {at=close+1;} else {break;}}
                if at+1>=end {break;}
                if tokens[at].text=="pub" {at+=1;if tokens.get(at).is_some_and(|token|token.text=="(") {if let Some(close)=matching(tokens,at,"(",")") {at=close+1;}}}
                if tokens[at+1].text!=":" {break;}
                let field=tokens[at].text.clone();at+=2;
                let start=at;let mut depth=0;
                while at<end {
                    match tokens[at].text.as_str() {"<"|"["|"("=>depth+=1,">"|"]"|")"=>depth-=1,"," if depth==0=>break,_=>{}}
                    at+=1;
                }
                let ty=tokens[start..at].iter().find(|token|token.text.starts_with(|character:char|character.is_ascii_uppercase()) && !matches!(token.text.as_str(),"Vec"|"Option"|"Box"|"BTreeMap"|"BTreeSet"|"HashMap"|"HashSet"|"SmallVec"|"Arc")).map(|token|token.text.clone()).unwrap_or_default();
                fields.insert(field,ty);at+=1;
            }
            if !fields.is_empty() {self.fields.insert(name.clone(),fields);}
        }
    }

    fn destination(&self, pointer: &str) -> Option<(String,String)> {
        let mut owner="Content".to_owned();let mut destination=None;
        for part in pointer.split('/').filter(|part|!part.is_empty()) {
            if part.parse::<usize>().is_ok() {continue;}
            let fields=self.fields.get(&owner)?;
            let ty=fields.get(part)?;
            destination=Some((owner.clone(),part.to_owned()));
            if !ty.is_empty() {owner=ty.clone();}
        }
        destination
    }

    fn expression_type(&self, tokens: &[Token], at: usize, aliases: &HashMap<String,String>, functions: &HashMap<String,String>) -> Option<String> {
        let mut owner=aliases.get(&tokens.get(at)?.text).cloned().or_else(||functions.get(&tokens[at].text).cloned())?;
        let mut position=at+1;
        if tokens.get(position).is_some_and(|token|token.text=="(") {position=matching(tokens,position,"(",")")?+1;}
        loop {
            if tokens.get(position).is_some_and(|token|token.text=="[") {position=matching(tokens,position,"[","]")?+1;continue;}
            if !tokens.get(position).is_some_and(|token|token.text==".") {break;}
            let field=&tokens.get(position+1)?.text;
            if tokens.get(position+2).is_some_and(|token|token.text=="(") {
                if !matches!(field.as_str(),"as_ref"|"as_mut"|"unwrap"|"expect"|"iter"|"into_iter"|"get") {break;}
                position=matching(tokens,position+2,"(",")")?+1;continue;
            }
            let ty=self.fields.get(&owner)?.get(field)?;
            if ty.is_empty() {return None;}
            owner=ty.clone();position+=2;
        }
        Some(owner)
    }

    fn impl_owner(&self, tokens: &[Token], function: usize) -> Option<String> {
        for implementation in (0..function).rev().filter(|&at|tokens[at].text=="impl") {
            let mut start=implementation+1;
            if tokens.get(start).is_some_and(|token|token.text=="<") {start=matching(tokens,start,"<",">")?+1;}
            let body=(start..tokens.len()).find(|&at|matches!(tokens[at].text.as_str(),"{"|";"))?;
            if tokens[body].text!="{" {continue;}
            let end=matching(tokens,body,"{","}")?;
            if function<=body || function>=end {continue;}
            let mut nesting=0;
            for token in &tokens[body+1..function] {match token.text.as_str() {"{"=>nesting+=1,"}"=>nesting-=1,_=>{}}}
            if nesting!=0 {return None;}
            let mut depth=0;let mut owner=start;
            for (offset,token) in tokens[start..body].iter().enumerate() {
                match token.text.as_str() {"<"=>depth+=1,">"=>depth-=1,"for" if depth==0=>owner=start+offset+1,"where" if depth==0=>break,_=>{}}
            }
            // Read the implemented type itself, including a qualified path. Types
            // appearing in trait arguments, bounds or earlier methods are irrelevant.
            while owner+3<body && tokens[owner+1].text==":" && tokens[owner+2].text==":" {owner+=3;}
            return self.fields.contains_key(&tokens[owner].text).then(||tokens[owner].text.clone());
        }
        None
    }

    fn read_sites(&self, repository: &Path) -> Result<Vec<ReadSite>> {
        let mut sources=Vec::new();let mut functions=HashMap::new();
        for relative in ["crates/sim/src","crates/content/src","crates/base/src"] {
            for path in production_rust_files(&repository.join(relative))? {
                let text=std::fs::read_to_string(&path)?;
                let mut tokens=tokenize(&text,0);
                strip_test_items(&mut tokens);
                for index in 0..tokens.len().saturating_sub(2) {
                    if tokens[index].text!="fn" {continue;}
                    let mut at=index+2;while at<tokens.len() && tokens[at].text!="{" && tokens[at].text!=";" {at+=1;}
                    if let Some(arrow)=tokens[index+2..at].windows(2).position(|pair|pair[0].text=="-" && pair[1].text==">") {
                        if let Some(ty)=tokens[index+4+arrow..at].iter().find(|token|self.fields.contains_key(&token.text)) {functions.insert(tokens[index+1].text.clone(),ty.text.clone());}
                    }
                }
                sources.push((path.strip_prefix(repository).unwrap_or(&path).to_string_lossy().replace('\\',"/"),text,tokens));
            }
        }
        let mut unique=HashMap::<String,Vec<String>>::new();
        for (owner,fields) in &self.fields {for field in fields.keys() {unique.entry(field.clone()).or_default().push(owner.clone());}}
        let mut out=BTreeSet::new();
        for (path,text,tokens) in sources {
            for index in 0..tokens.len().saturating_sub(2) {
                if tokens[index].text!="fn" {continue;}
                let function=tokens[index+1].text.clone();
                let mut body=index+2;while body<tokens.len() && tokens[body].text!="{" && tokens[body].text!=";" {body+=1;}
                if body>=tokens.len() || tokens[body].text!="{" {continue;}
                let Some(end)=matching(&tokens,body,"{","}") else {continue;};
                let mut aliases=HashMap::new();
                // Only a direct method of a known, enclosing implementation supplies self.
                if let Some(owner)=self.impl_owner(&tokens,index) {aliases.insert("self".into(),owner);}
                for at in index+2..body.saturating_sub(1) {
                    if tokens[at+1].text==":" {
                        let stop=(at+2..body).find(|&end|matches!(tokens[end].text.as_str(),","|")")).unwrap_or(body);
                        if let Some(ty)=tokens[at+2..stop].iter().find(|token|self.fields.contains_key(&token.text)) {aliases.insert(tokens[at].text.clone(),ty.text.clone());}
                    }
                }
                // A name used for different content types is not evidence of one owner.
                let mut conflicted=HashSet::new();
                let mut dependencies=HashMap::new();
                // Resolve chains of local aliases and borrowed collection elements.
                for _ in 0..4 {
                    let previous=aliases.len();
                    for at in body+1..end.saturating_sub(2) {
                        if !matches!(tokens[at].text.as_str(),"let"|"for") {continue;}
                        let mut name=at+1;if tokens[name].text=="mut" {name+=1;}
                        let mut separator=name+1;
                        if tokens[name].text=="Some" && tokens.get(name+1).is_some_and(|token|token.text=="(") {name+=2;separator=name+2;}
                        if tokens.get(separator).is_none_or(|token|!matches!(token.text.as_str(),"="|"in")) {continue;}
                        let mut expression=separator+1;while expression<end && matches!(tokens[expression].text.as_str(),"&"|"mut") {expression+=1;}
                        if let Some(ty)=self.expression_type(&tokens,expression,&aliases,&functions) {
                            let name=tokens[name].text.clone();
                            dependencies.insert(name.clone(),tokens[expression].text.clone());
                            if aliases.get(&name).is_some_and(|previous|previous!=&ty) {aliases.remove(&name);conflicted.insert(name.clone());}
                            if !conflicted.contains(&name) {aliases.insert(name,ty);}
                        }
                    }
                    if aliases.len()==previous {break;}
                }
                loop {let previous=conflicted.len();for (alias,root) in &dependencies {if conflicted.contains(root) {conflicted.insert(alias.clone());}}if conflicted.len()==previous {break;}}
                for name in conflicted {aliases.remove(&name);}
                for at in body+1..end.saturating_sub(1) {
                    if tokens[at].text!="." {continue;}
                    let field=&tokens[at+1].text;
                    if tokens.get(at+2).is_some_and(|token|matches!(token.text.as_str(),"="|"(")) {continue;}
                    let mut resolved=None;
                    // Search backward through an indexed/access chain, bounded by this function.
                    let start=(body+1).max(at.saturating_sub(100));
                    for root in start..at {
                        if let Some(mut owner)=aliases.get(&tokens[root].text).cloned() {
                            let mut position=root+1;
                            while position<at {
                                if tokens[position].text=="[" {if let Some(close)=matching(&tokens,position,"[","]") {position=close+1;continue;}}
                                if tokens[position].text!="." {break;}
                                let Some(next)=tokens.get(position+1) else {break;};
                                if let Some(ty)=self.fields.get(&owner).and_then(|fields|fields.get(&next.text)) {if ty.is_empty() {break;}owner=ty.clone();position+=2;} else {break;}
                            }
                            if position==at && self.fields.get(&owner).is_some_and(|fields|fields.contains_key(field)) {
                                let evidence=if tokens[root].text=="content" {ReadEvidence::TypedChain} else {ReadEvidence::TypedAlias};
                                resolved=Some((owner,evidence,root));break;
                            }
                        }
                    }
                    if resolved.is_none() {if let Some(owners)=unique.get(field) {if owners.len()==1 {resolved=Some((owners[0].clone(),ReadEvidence::UniqueFieldName,at.saturating_sub(1)));} else {for owner in owners {let site=ReadSite {path:path.clone(),line:tokens[at+1].line,function:function.clone(),owner:owner.clone(),field:field.clone(),expression:text[tokens[at-1].span.start..tokens[at+1].span.end].to_owned(),evidence:ReadEvidence::AmbiguousFieldOwner};out.insert(site);}}}}
                    if let Some((owner,evidence,root))=resolved {
                        let site=ReadSite {path:path.clone(),line:tokens[at+1].line,function:function.clone(),owner,field:field.clone(),expression:text[tokens[root].span.start..tokens[at+1].span.end].to_owned(),evidence};
                        out.insert(site);
                    }
                }
            }
        }
        Ok(out.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn repository() -> PathBuf {Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()}
    fn scratch(name: &str) -> PathBuf {std::env::temp_dir().join(format!("a2-catalogue-{name}-{}",std::process::id()))}

    #[test]
    fn hash_collections_do_not_hide_the_domain_type_of_a_field() {
        let mut types=Types::default();
        types.add_definitions(&tokenize("struct Content { fields: HashMap<usize, Field>, kinds: HashSet<Kind>, }",0));
        assert_eq!(types.fields["Content"]["fields"],"Field");
        assert_eq!(types.fields["Content"]["kinds"],"Kind");
    }

    #[test]
    #[ignore = "compiles every authored scalar perturbation; retained evidence job"]
    fn generate_complete_catalogue() {
        let root=repository();let scratch=scratch("complete");
        let catalogue=discover_with_progress(&root.join("content"),&root,&scratch,|done,total,number| {if done==1 || done%100==0 || done==total {println!("{done}/{total} {} {:?}",number.selector,number.mapping);}}).unwrap();
        let json=serde_json::to_vec_pretty(&catalogue).unwrap();std::fs::write(scratch.join("catalogue.json"),&json).unwrap();
        println!("complete: {} numbers; {} JSON bytes; {}",catalogue.numbers.len(),json.len(),scratch.display());
    }

    #[test]
    fn integer_perturbations_include_small_and_zero_values() {
        assert_eq!(perturbations(0).unwrap(),vec![1]);
        assert_eq!(perturbations(2).unwrap(),vec![1,3]);
        assert_eq!(perturbations(100).unwrap(),vec![90,110]);
        assert_eq!(perturbations(-20).unwrap(),vec![-22,-18]);
        assert!(perturbations(i64::MIN).is_err());
    }

    #[test]
    fn added_fields_and_aliases_are_discovered_from_types() {
        let root=scratch("types");std::fs::create_dir_all(root.join("crates/content/src")).unwrap();std::fs::create_dir_all(root.join("crates/sim/src")).unwrap();std::fs::create_dir_all(root.join("crates/base/src")).unwrap();
        std::fs::write(root.join("crates/content/src/lib.rs"),"pub struct Content {pub tuning:TuningDef, pub bosses:Vec<BossDef>} definition!(TuningDef {new_coefficient:u16}); definition!(BossDef {local_ask:u16}); #[cfg(test)] mod fixtures {pub struct Content {pub wrong:u16}}").unwrap();
        std::fs::write(root.join("crates/sim/src/lib.rs"),"fn decide(content:&Content) { let first=&content.tuning; let second=first; let answer=second.new_coefficient; let boss=&content.bosses[0]; let ask=boss.local_ask; } #[cfg(test)] mod tests {fn fake(content:&Content) {let noise=content.tuning.new_coefficient;}} #[cfg(test)] mod external_fixture;").unwrap();
        std::fs::write(root.join("crates/sim/src/external_fixture.rs"),"fn external_fake(content:&Content) {let noise=content.tuning.new_coefficient;}").unwrap();
        let types=Types::load(&root).unwrap();let reads=types.read_sites(&root).unwrap();
        assert_eq!(types.destination("/tuning/new_coefficient"),Some(("TuningDef".into(),"new_coefficient".into())));
        assert!(reads.iter().any(|read|read.owner=="TuningDef" && read.field=="new_coefficient" && read.evidence==ReadEvidence::TypedAlias && read.expression=="second.new_coefficient"));
        assert!(reads.iter().any(|read|read.owner=="BossDef" && read.field=="local_ask" && read.evidence==ReadEvidence::TypedAlias));
        assert!(!reads.iter().any(|read|read.function=="fake" || read.function=="external_fake"));std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn self_owner_requires_the_exact_enclosing_implementation() {
        let mut types=Types::default();types.add_definitions(&tokenize("pub struct Content {pub tuning:TuningDef} definition!(TuningDef {new_coefficient:u16});",0));
        let tokens=tokenize("impl Content { fn known(&self) {let n=self.tuning.new_coefficient;} } fn free() {} impl UnknownWorld { fn earlier(&self,content:&Content) {} fn unknown(&self) {let n=self.tuning.new_coefficient;} } impl Foreign<Content> for OtherWorld {fn trait_method(&self) {}}",0);
        for index in 0..tokens.len().saturating_sub(1) {
            if tokens[index].text!="fn" {continue;}
            let expected=if tokens[index+1].text=="known" {Some("Content".to_owned())} else {None};
            assert_eq!(types.impl_owner(&tokens,index),expected,"{}",tokens[index+1].text);
        }
        let root=scratch("self-owner");
        for relative in ["crates/content/src","crates/sim/src","crates/base/src"] {std::fs::create_dir_all(root.join(relative)).unwrap();}
        std::fs::write(root.join("crates/content/src/lib.rs"),"pub struct Content {pub tuning:TuningDef} definition!(TuningDef {new_coefficient:u16}); impl Content {fn known(&self) {let n=self.tuning.new_coefficient;} } fn free() {}").unwrap();
        std::fs::write(root.join("crates/sim/src/lib.rs"),"impl UnknownWorld {fn earlier(&self,content:&Content) {} fn unknown(&self) {let n=self.tuning.new_coefficient;}}").unwrap();
        let reads=Types::load(&root).unwrap().read_sites(&root).unwrap();
        assert!(reads.iter().any(|read|read.function=="known" && read.field=="new_coefficient" && read.evidence==ReadEvidence::TypedAlias));
        assert!(!reads.iter().any(|read|read.function=="unknown" && matches!(read.evidence,ReadEvidence::TypedChain|ReadEvidence::TypedAlias)));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refreshing_readers_requires_unchanged_compiler_and_authored_sources() {
        let root=scratch("refresh");
        for relative in ["crates/content/src","crates/sim/src","crates/base/src","crates/cardinal/src","content/rules/world"] {std::fs::create_dir_all(root.join(relative)).unwrap();}
        for relative in ["Cargo.toml","Cargo.lock","rust-toolchain.toml","crates/cardinal/Cargo.toml","crates/content/Cargo.toml","crates/base/Cargo.toml"] {std::fs::write(root.join(relative),"").unwrap();}
        std::fs::write(root.join("crates/content/src/lib.rs"),"pub struct Content {pub tuning:TuningDef} definition!(TuningDef {new_coefficient:u16});").unwrap();
        std::fs::write(root.join("crates/sim/src/lib.rs"),"fn new_reader(content:&Content) {let x=content.tuning.new_coefficient;}").unwrap();
        let source_path=root.join("content/rules/world/numbers.kdl");std::fs::write(&source_path,"tuning {new-coefficient 10}").unwrap();
        let mut number=authored(&root.join("content")).unwrap().remove(0);
        number.compiled.push(CompiledField {pointer:"/tuning/new_coefficient".into(),owner:"TuningDef".into(),field:"new_coefficient".into()});number.mapping=Mapping::Unread;
        let mut catalogue=Catalogue {numbers:vec![number],scope:"fixture".into(),source_fingerprint:"fixture".into(),compiler_fingerprint:Some(compiler_fingerprint(&root).unwrap()),source_files:Some(vec![a2_content::SourceFile {path:"rules/world/numbers.kdl".into(),blake3:source_hash(&source_path).unwrap()}])};
        refresh_read_sites(&mut catalogue,&root).unwrap();
        assert!(matches!(catalogue.numbers[0].mapping,Mapping::Mapped));assert!(catalogue.numbers[0].readers.iter().any(|read|read.function=="new_reader"));
        std::fs::write(&source_path,"tuning {new-coefficient 11}").unwrap();
        assert!(refresh_read_sites(&mut catalogue,&root).unwrap_err().to_string().contains("authored source changed"));
        std::fs::write(&source_path,"tuning {new-coefficient 10}").unwrap();
        std::fs::write(root.join("crates/cardinal/src/lib.rs"),"fn changed() {}").unwrap();
        assert!(refresh_read_sites(&mut catalogue,&root).unwrap_err().to_string().contains("compiler fingerprint changed"));
        catalogue.compiler_fingerprint=None;assert!(refresh_read_sites(&mut catalogue,&root).unwrap_err().to_string().contains("no captured compiler identity"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn inventory_includes_vectors_and_entity_local_numbers() {
        let root=repository();let numbers=authored(&root.join("content")).unwrap();
        assert!(numbers.iter().any(|number|number.selector=="tuning.party-xp.arg[5]"));
        assert!(numbers.iter().any(|number|number.selector=="tuning.xp-danger[0].arg[0]" && number.value==-3));
        assert!(numbers.iter().any(|number|number.category=="medicine"));
        assert!(numbers.iter().any(|number|number.category=="crafting"));
        assert!(numbers.iter().any(|number|number.category=="boss" && number.selector.contains("raid-min-size")));
        assert_eq!(resolve_parameter(&root.join("content"),"hp-base").unwrap().selector,"tuning.hp-base.arg[0]");
        assert_eq!(resolve_parameter(&root.join("content"),"tuning.party-xp.arg[5]").unwrap().value,i64::from(a2_cardinal::compile(&root.join("content")).unwrap().tuning.party_xp[5]));
        assert!(resolve_parameter(&root.join("content"),"party-xp").is_err());
        assert!(resolve_parameter(&root.join("content"),"raid-min-size").unwrap_err().to_string().contains("ambiguous"));
        let types=Types::load(&root).unwrap();
        assert_eq!(types.destination("/tuning/hp_base"),Some(("TuningDef".into(),"hp_base".into())),"content {:?}; tuning {:?}",types.fields.get("Content"),types.fields.get("TuningDef"));
        assert_eq!(types.destination("/bosses/0/phases/0/hp"),Some(("BossPhaseDef".into(),"hp".into())));
        let readers=types.read_sites(&root).unwrap();
        assert!(readers.iter().any(|reader|reader.owner=="TuningDef" && reader.field=="xp_danger" && reader.function=="danger_share"));
    }

    #[test]
    fn overlay_context_is_preserved_and_masked_points_are_explicit() {
        let repository=repository();let root=scratch("overlay-context");std::fs::create_dir_all(&root).unwrap();
        let context=root.join("context.kdl");std::fs::write(&context,"patch tuning {npc-upgrade-fee 333}").unwrap();
        let changed=compile_variant_with_overlays(&repository.join("content"),&root.join("changed"),"hp-base",220,&[context.clone()]).unwrap();
        assert_eq!(changed.tuning.hp_base,220);assert_eq!(changed.tuning.npc_upgrade_fee,333);
        // A variant at the value the tree authors is the baseline under the same overlays.
        let authored=resolve_parameter(&repository.join("content"),"hp-base").unwrap().value;assert_ne!(authored,220);
        let unchanged=compile_variant_with_overlays(&repository.join("content"),&root.join("unchanged"),"hp-base",authored,&[context.clone()]).unwrap();
        let baseline=a2_cardinal::compile_with_overlays(&root.join("changed/world"),&[root.join("changed/baseline-overlays/0/context.kdl")]).unwrap();
        assert_eq!(unchanged.fingerprint(),baseline.fingerprint());
        let masking=root.join("mask.kdl");std::fs::write(&masking,"patch tuning {hp-base 250}").unwrap();
        for (index,value) in [200,220].into_iter().enumerate() {
            let error=compile_variant_with_overlays(&repository.join("content"),&root.join(format!("masked-{index}")),"hp-base",value,&[masking.clone()]).unwrap_err();
            assert!(matches!(error,ParameterError::Unsupported {..}));assert!(error.to_string().contains("mask"));
        }
        let invalid=compile_variant(&repository.join("content"),&root.join("invalid"),"hp-base",65536).unwrap_err();assert!(matches!(invalid,ParameterError::Invalid {..}));
        let missing=compile_variant_with_overlays(&repository.join("content"),&root.join("missing"),"hp-base",220,&[root.join("absent.kdl")]).unwrap_err();assert!(matches!(missing,ParameterError::Setup(_)));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_ranges_fail_and_numeric_keys_use_exact_source_variants() {
        let root=repository();let scratch=scratch("variants");std::fs::create_dir_all(&scratch).unwrap();let tree=scratch.join("world");copy_active_tree(&root.join("content"),&tree).unwrap();
        let baseline=comparable(&a2_cardinal::compile(&tree).unwrap()).unwrap();let numbers=authored(&tree).unwrap();
        let hp=numbers.iter().find(|number|number.selector=="tuning.hp-base.arg[0]").unwrap();
        let (invalid,_)=probe(&tree,&baseline,hp.source.as_ref().unwrap(),65536,&scratch.join("invalid.kdl"),&[]).unwrap();
        assert!(matches!(invalid,VariantOutcome::Invalid {..}));
        let (valid,_)=probe(&tree,&baseline,hp.source.as_ref().unwrap(),220,&scratch.join("valid.kdl"),&[]).unwrap();
        assert!(matches!(valid,VariantOutcome::Valid {..}));
        let threshold=numbers.iter().find(|number|number.selector=="tuning.xp-danger[0].arg[0]").unwrap();
        let (variant,_)=probe(&tree,&baseline,threshold.source.as_ref().unwrap(),-4,&scratch.join("key.kdl"),&[]).unwrap();
        let VariantOutcome::SourceEdit {pack,..}=variant else {panic!("numeric key must not append an overlay row");};
        let changed=Content::from_bytes(&std::fs::read(pack).unwrap()).unwrap();assert_eq!(changed.tuning.xp_danger.len(),7);assert_eq!(changed.tuning.xp_danger[0].0,-4);
        std::fs::remove_dir_all(scratch).unwrap();
    }
}

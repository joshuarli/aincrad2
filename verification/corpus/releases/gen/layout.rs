use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Debug, Eq, PartialEq)]
enum Ty {
    U8,
    Bool,
    Var(usize),
    Str,
    Vec(Box<Ty>),
    Opt(Box<Ty>),
    Array(usize, Box<Ty>),
    Tuple(Vec<Ty>),
    Enum(Vec<Vec<Ty>>),
    Record(Vec<Ty>),
    Named(String),
    Ref(String),
}

impl Ty {
    fn lean(&self) -> String {
        match self {
            Self::U8 => "u8".into(),
            Self::Bool => "bool".into(),
            Self::Var(width) => format!("(var {width})"),
            Self::Str => "str".into(),
            Self::Vec(inner) => format!("(vec {})", inner.lean()),
            Self::Opt(inner) => format!("(opt {})", inner.lean()),
            Self::Array(length, inner) => format!("(arr {length} {})", inner.lean()),
            Self::Tuple(items) => format!("(tup [{}])", join(items.iter().map(Ty::lean))),
            Self::Enum(variants) => format!(
                "(enum [{}])",
                join(variants.iter().map(|items| format!("[{}]", join(items.iter().map(Ty::lean)))))
            ),
            Self::Record(fields) => format!("(record [{}])", join(fields.iter().map(Ty::lean))),
            Self::Named(name) => name.clone(),
            Self::Ref(name) => format!("(ref \"{name}\")"),
        }
    }
}

fn join(items: impl IntoIterator<Item = String>) -> String {
    items.into_iter().collect::<Vec<_>>().join(", ")
}

#[derive(Clone)]
struct Source {
    relative: String,
    tokens: Vec<String>,
}

fn lex(source: &str) -> Result<Vec<String>, String> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if depth != 0 {
                return Err("unterminated block comment".into());
            }
            continue;
        }
        if bytes[i] == b'r' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] == b'#' {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'"' {
                let hashes = j - i - 1;
                j += 1;
                loop {
                    if j >= bytes.len() {
                        return Err("unterminated raw string".into());
                    }
                    if bytes[j] == b'"' {
                        let end = j + 1 + hashes;
                        if bytes.get(j + 1..end).is_some_and(|tail| tail.iter().all(|b| *b == b'#')) {
                            i = end;
                            break;
                        }
                    }
                    j += 1;
                }
                tokens.push("\0literal".into());
                continue;
            }
        }
        if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' => i = (i + 2).min(bytes.len()),
                    b'"' => {
                        i += 1;
                        break;
                    }
                    _ => i += 1,
                }
            }
            tokens.push("\0literal".into());
            continue;
        }
        if bytes[i] == b'\'' {
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b'\\' {
                j = (j + 2).min(bytes.len());
            } else if j < bytes.len() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'\'' {
                i = j + 1;
                tokens.push("\0literal".into());
                continue;
            }
        }
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            tokens.push(source[start..i].into());
            continue;
        }
        if bytes[i..].starts_with(b"::") || bytes[i..].starts_with(b"=>") || bytes[i..].starts_with(b"->") {
            tokens.push(source[i..i + 2].into());
            i += 2;
            continue;
        }
        let ch = source[i..].chars().next().expect("valid UTF-8 source");
        tokens.push(ch.to_string());
        i += ch.len_utf8();
    }
    Ok(tokens)
}

fn group_end(tokens: &[String], open: usize, left: &str, right: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        if token == left {
            depth += 1;
        } else if token == right {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn split_top(tokens: &[String]) -> Vec<Vec<String>> {
    let mut pieces = Vec::new();
    let mut stack: Vec<&str> = Vec::new();
    let mut start = 0;
    for (i, token) in tokens.iter().enumerate() {
        match token.as_str() {
            "<" => stack.push(">"),
            "(" => stack.push(")"),
            "[" => stack.push("]"),
            "{" => stack.push("}"),
            ">" | ")" | "]" | "}" => {
                if stack.last() == Some(&token.as_str()) {
                    stack.pop();
                }
            }
            "," if stack.is_empty() => {
                pieces.push(tokens[start..i].to_vec());
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < tokens.len() {
        pieces.push(tokens[start..].to_vec());
    }
    pieces
}

fn strip_attributes(tokens: &[String]) -> (Vec<String>, bool) {
    let mut out = Vec::new();
    let mut skip = false;
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i] == "#" && tokens.get(i + 1).is_some_and(|token| token == "[") {
            if let Some(end) = group_end(tokens, i + 1, "[", "]") {
                let attr = &tokens[i + 2..end];
                skip |= attr.windows(2).any(|pair| pair[0] == "serde" && pair[1] == "(")
                    && attr.iter().any(|token| token == "skip");
                i = end + 1;
                continue;
            }
        }
        out.push(tokens[i].clone());
        i += 1;
    }
    (out, skip)
}

fn type_of_field(tokens: &[String], resolver: &mut Resolver<'_>) -> Result<Option<Ty>, String> {
    let (tokens, skip) = strip_attributes(tokens);
    if skip {
        return Ok(None);
    }
    let mut i = 0;
    if tokens.get(i).is_some_and(|token| token == "pub") {
        i += 1;
        if tokens.get(i).is_some_and(|token| token == "(") {
            i = group_end(&tokens, i, "(", ")").ok_or("unclosed field visibility")? + 1;
        }
    }
    let colon = tokens[i..].iter().position(|token| token == ":").map(|at| at + i).ok_or_else(|| {
        format!("could not find field type in `{}`", tokens.join(" "))
    })?;
    resolver.ty(&tokens[colon + 1..]).map(Some)
}

struct Resolver<'a> {
    sources: &'a [Source],
    aliases: BTreeMap<String, Vec<String>>,
    ids: BTreeMap<String, String>,
    emitted: BTreeMap<String, Option<Ty>>,
    order: Vec<(String, Ty)>,
}

impl<'a> Resolver<'a> {
    fn new(root: &Path) -> Result<(Vec<Source>, Resolver<'static>), String> {
        let mut paths = Vec::new();
        for crate_name in ["base", "content", "battle", "story"] {
            collect_rs(&root.join("crates").join(crate_name).join("src"), &mut paths)?;
        }
        paths.sort();
        let mut sources = Vec::new();
        for path in paths {
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let tokens = lex(&text).map_err(|error| format!("{}: {error}", path.display()))?;
            let relative = path
                .strip_prefix(root)
                .map_err(|error| error.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            sources.push(Source { relative, tokens });
        }
        let mut aliases = BTreeMap::new();
        let mut ids = BTreeMap::new();
        for source in &sources {
            let tokens = &source.tokens;
            for i in 0..tokens.len() {
                if tokens.get(i..i + 6).is_some_and(|slice| {
                    slice[0] == "define_id" && slice[1] == "!" && slice[2] == "(" && slice[4] == "("
                }) {
                    if let (Some(name), Some(width)) = (tokens.get(i + 3), tokens.get(i + 5)) {
                        ids.insert(name.clone(), width.clone());
                    }
                }
                if tokens.get(i..i + 6).is_some_and(|slice| {
                    slice[0] == "pub" && slice[1] == "struct" && slice[3] == "(" && slice[4] == "pub"
                }) {
                    if let (Some(name), Some(width)) = (tokens.get(i + 2), tokens.get(i + 5)) {
                        ids.entry(name.clone()).or_insert_with(|| width.clone());
                    }
                }
                if tokens.get(i..i + 4).is_some_and(|slice| {
                    slice[0] == "pub" && slice[1] == "type" && slice[3] == "="
                }) {
                    let name = tokens[i + 2].clone();
                    if let Some(end) = tokens[i + 4..].iter().position(|token| token == ";") {
                        aliases.insert(name, tokens[i + 4..i + 4 + end].to_vec());
                    }
                }
            }
        }
        let resolver: Resolver<'static> = Resolver {
            sources: &[],
            aliases,
            ids,
            emitted: BTreeMap::new(),
            order: Vec::new(),
        };
        Ok((sources, resolver))
    }

    fn with_sources<'s>(self, sources: &'s [Source]) -> Resolver<'s> {
        Resolver {
            sources,
            aliases: self.aliases,
            ids: self.ids,
            emitted: self.emitted,
            order: self.order,
        }
    }

    fn source_tokens(&self, name: &str) -> Vec<&'a [String]> {
        let hint = match name {
            "Phase" => Some("crates/battle/src/work.rs"),
            "PatternDef" | "CastDef" => Some("crates/content/src/definitions.rs"),
            "Op" => Some("crates/battle/src/expr.rs"),
            _ => None,
        };
        self.sources
            .iter()
            .filter(|source| hint.is_none_or(|path| source.relative == path))
            .map(|source| source.tokens.as_slice())
            .collect()
    }

    fn struct_fields(&self, name: &str) -> Result<Option<Vec<Vec<String>>>, String> {
        for tokens in self.source_tokens(name) {
            for i in 0..tokens.len() {
                let open = if tokens.get(i..i + 4).is_some_and(|slice| {
                    slice[0] == "pub" && slice[1] == "struct" && slice[2] == name && slice[3] == "{"
                }) {
                    Some(i + 3)
                } else if tokens.get(i..i + 3).is_some_and(|slice| {
                    slice[0] == "pub" && slice[1] == "struct" && slice[2] == name
                }) {
                    tokens[i + 3..].iter().position(|token| token == "{").map(|at| i + 3 + at)
                } else if tokens.get(i..i + 3).is_some_and(|slice| {
                    slice[0] == "definition" && slice[1] == "!" && slice[2] == "("
                }) {
                    let end = group_end(tokens, i + 2, "(", ")").ok_or("unclosed definition! macro")?;
                    (i + 3..end).find(|&at| tokens[at] == name && tokens.get(at + 1).is_some_and(|token| token == "{"))
                        .map(|at| at + 1)
                } else {
                    None
                };
                if let Some(open) = open {
                    let end = group_end(tokens, open, "{", "}").ok_or_else(|| format!("unclosed struct {name}"))?;
                    return Ok(Some(split_top(&tokens[open + 1..end])));
                }
            }
        }
        Ok(None)
    }

    fn enum_variants(&self, name: &str) -> Result<Option<Vec<Vec<String>>>, String> {
        for tokens in self.source_tokens(name) {
            for i in 0..tokens.len() {
                if tokens.get(i..i + 3).is_some_and(|slice| {
                    (slice[0] == "spelled" || slice[0] == "listed") && slice[1] == "!" && slice[2] == "("
                }) {
                    let end = group_end(tokens, i + 2, "(", ")").ok_or("unclosed enum macro")?;
                    if let Some(at) = (i + 3..end).find(|&at| tokens[at] == name && tokens.get(at + 1).is_some_and(|token| token == "{")) {
                        let open = at + 1;
                        let close = group_end(tokens, open, "{", "}").ok_or("unclosed enum macro body")?;
                        let count = tokens[open + 1..close].iter().filter(|token| *token == "=>").count();
                        return Ok(Some(vec![Vec::new(); count]));
                    }
                }
                if tokens.get(i..i + 4).is_some_and(|slice| {
                    slice[0] == "pub" && slice[1] == "enum" && slice[2] == name && slice[3] == "{"
                }) {
                    let open = i + 3;
                    let close = group_end(tokens, open, "{", "}").ok_or_else(|| format!("unclosed enum {name}"))?;
                    return Ok(Some(split_top(&tokens[open + 1..close])));
                }
            }
        }
        Ok(None)
    }

    fn ty(&mut self, tokens: &[String]) -> Result<Ty, String> {
        if tokens.is_empty() {
            return Err("empty type".into());
        }
        if tokens[0] == "Box" && tokens.get(1).is_some_and(|token| token == "<") && tokens.last().is_some_and(|token| token == ">") {
            return self.ty(&tokens[2..tokens.len() - 1]);
        }
        if tokens[0] == "[" && tokens.last().is_some_and(|token| token == "]") {
            let inner = &tokens[1..tokens.len() - 1];
            let semi = inner.iter().position(|token| token == ";").ok_or("array type has no length")?;
            let length = inner[semi + 1..].join("").parse::<usize>().map_err(|_| "array length is not a literal")?;
            return Ok(Ty::Array(length, Box::new(self.ty(&inner[..semi])?)));
        }
        if tokens[0] == "(" && tokens.last().is_some_and(|token| token == ")") {
            let inner = &tokens[1..tokens.len() - 1];
            return Ok(Ty::Tuple(split_top(inner).iter().map(|part| self.ty(part)).collect::<Result<_, _>>()?));
        }
        if tokens[0] == "&" || tokens[0] == "*" {
            return Err(format!("unsupported borrowed or pointer type `{}`", tokens.join(" ")));
        }
        let generic = tokens.iter().position(|token| token == "<");
        let name_end = generic.unwrap_or(tokens.len());
        let name = tokens[..name_end]
            .iter()
            .rev()
            .find(|token| token.as_bytes().first().is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_'))
            .ok_or_else(|| format!("no type name in `{}`", tokens.join(" ")))?.clone();
        if let Some(open) = generic {
            if !tokens.last().is_some_and(|token| token == ">") {
                return Err(format!("unclosed generic type `{}`", tokens.join(" ")));
            }
            let args = split_top(&tokens[open + 1..tokens.len() - 1]);
            if name == "Vec" && args.len() == 1 {
                return Ok(Ty::Vec(Box::new(self.ty(&args[0])?)));
            }
            if name == "Option" && args.len() == 1 {
                return Ok(Ty::Opt(Box::new(self.ty(&args[0])?)));
            }
            return Err(format!("unsupported generic type `{}`", tokens.join(" ")));
        }
        match name.as_str() {
            "u8" | "i8" => return Ok(Ty::U8),
            "bool" => return Ok(Ty::Bool),
            "u16" | "i16" | "Permille" | "Signed" => return Ok(Ty::Var(16)),
            "u32" | "i32" => return Ok(Ty::Var(32)),
            "u64" | "i64" | "usize" => return Ok(Ty::Var(64)),
            "String" => return Ok(Ty::Str),
            _ => {}
        }
        if let Some(alias) = self.aliases.get(&name).cloned() {
            return self.ty(&alias);
        }
        if let Some(width) = self.ids.get(&name) {
            let bits = width.trim_start_matches(|ch: char| !ch.is_ascii_digit()).parse::<usize>()
                .map_err(|_| format!("unknown ID width `{width}` for {name}"))?;
            return Ok(if bits == 8 { Ty::U8 } else { Ty::Var(bits) });
        }
        if let Some(emitted) = self.emitted.get(&name) {
            return Ok(if emitted.is_some() { Ty::Named(name) } else { Ty::Ref(name) });
        }
        if let Some(variants) = self.enum_variants(&name)? {
            self.emitted.insert(name.clone(), None);
            let mut parsed = Vec::new();
            for variant in variants {
                let (tokens, _) = strip_attributes(&variant);
                if let Some(open) = tokens.iter().position(|token| token == "(") {
                    let close = group_end(&tokens, open, "(", ")").ok_or("unclosed tuple enum variant")?;
                    let mut fields = Vec::new();
                    for part in split_top(&tokens[open + 1..close]) {
                        fields.push(self.ty(&part)?);
                    }
                    parsed.push(fields);
                } else if let Some(open) = tokens.iter().position(|token| token == "{") {
                    let close = group_end(&tokens, open, "{", "}").ok_or("unclosed struct enum variant")?;
                    let mut fields = Vec::new();
                    for field in split_top(&tokens[open + 1..close]) {
                        if let Some(field) = type_of_field(&field, self)? {
                            fields.push(field);
                        }
                    }
                    parsed.push(fields);
                } else {
                    parsed.push(Vec::new());
                }
            }
            let ty = Ty::Enum(parsed);
            self.emitted.insert(name.clone(), Some(ty.clone()));
            self.order.push((name.clone(), ty));
            return Ok(Ty::Named(name));
        }
        if let Some(fields) = self.struct_fields(&name)? {
            self.emitted.insert(name.clone(), None);
            let mut parsed = Vec::new();
            for field in fields {
                if let Some(field) = type_of_field(&field, self)? {
                    parsed.push(field);
                }
            }
            let ty = Ty::Record(parsed);
            self.emitted.insert(name.clone(), Some(ty.clone()));
            self.order.push((name.clone(), ty));
            return Ok(Ty::Named(name));
        }
        Err(format!("unknown type {name}"))
    }
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|error| format!("cannot read {}: {error}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            collect_rs(&path, out)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn generate(root: &Path) -> Result<String, String> {
    let (sources, resolver) = Resolver::new(root)?;
    let mut resolver = resolver.with_sources(&sources);
    for name in [
        "TuningDef",
        "AgentScoring",
        "WorldPhysics",
        "PopulationDef",
        "MonsterDef",
        "EncounterTableDef",
        "PatternDef",
        "BossDef",
        "FloorDef",
        "ItemKindDef",
        "BattlePack",
    ] {
        resolver.ty(&[name.into()])?;
    }
    let mut out = String::new();
    out.push_str("-- Generated by verification/corpus/releases/gen/layout.rs from the Rust type definitions.\n");
    out.push_str("-- Layouts only: field order and encoding kinds. Do not edit by hand.\n");
    out.push_str("import Aincrad.Content.Ty\nnamespace Aincrad.Content.Layout\nopen Ty\n\n");
    for (name, ty) in &resolver.order {
        out.push_str(&format!("def {name} : Ty := {}\n", ty.lean()));
    }
    out.push_str("def env : String → Option Ty\n");
    for (name, _) in &resolver.order {
        out.push_str(&format!("  | \"{name}\" => some {name}\n"));
    }
    out.push_str("  | _ => none\nend Aincrad.Content.Layout\n");
    Ok(out)
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let root = args.next().ok_or("usage: a2-layout <repo-root> [--check <layout.lean>]")?;
    let mode = args.next();
    let generated = generate(Path::new(&root))?;
    match mode.as_deref() {
        None => {
            if args.next().is_some() {
                return Err("unexpected argument after repo root".into());
            }
            print!("{generated}");
        }
        Some("--check") => {
            let path = args.next().ok_or("--check requires a Lean layout path")?;
            if args.next().is_some() {
                return Err("unexpected argument after layout path".into());
            }
            let expected = fs::read_to_string(&path).map_err(|error| format!("cannot read {path}: {error}"))?;
            if generated != expected {
                return Err(format!("generated layout differs from {path}"));
            }
            println!("layout: generated Rust layout matches {path}");
        }
        Some(other) => return Err(format!("unknown option {other}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("a2-layout: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::generate;
    use std::path::Path;

    #[test]
    fn generated_layout_matches_committed_layout() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let generated = generate(&repo).expect("Rust layout generator succeeds");
        assert_eq!(generated, include_str!("../../../lean/Aincrad/Content/Layout.lean"));
    }
}

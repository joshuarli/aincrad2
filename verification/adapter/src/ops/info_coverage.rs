//! Field-level coverage of the surface register (`verification/surfaces.json`).
//!
//! Every controller-visible type in the register is read from its Rust definition and
//! its fields and variants are compared with the register's: a field the source has and
//! the register lacks is unclassified, a field the register lists and the source lacks is
//! stale, and every classified field needs a class from the closed set and a provenance,
//! precision and ordering rule. A new field or variant therefore fails this check until a
//! reviewer classifies it. The headline types are additionally destructured exhaustively
//! in `info_fields`, so a new field there fails to compile.
//!
//! The reader is a small structural scanner, not a Rust parser: it handles the item forms
//! the protocol and model crates use (named, tuple and unit structs; enums whose variants
//! are unit, tuple or struct-like) and reports a type it cannot read as a gap.

use std::collections::BTreeSet;
use std::path::Path;

/// The classes of the register's `class` member.
pub const CLASSES: &[&str] = &[
    "public-rules",
    "own-state",
    "authorized-perception",
    "remembered-observation",
    "sourced-belief",
    "explicitly-shared",
    "consequence-disclosure",
    "privileged-diagnostic",
];

#[derive(Debug, PartialEq, Eq)]
pub enum Gap {
    TypeNotFound { surface: String, ty: String, path: String },
    Unclassified { surface: String, ty: String, field: String },
    Stale { surface: String, ty: String, field: String },
    BadClass { surface: String, ty: String, field: String, class: String },
    MissingRule { surface: String, ty: String, field: String, rule: &'static str },
}

impl std::fmt::Display for Gap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Gap::TypeNotFound { surface, ty, path } => {
                write!(f, "{surface}/{ty}: definition not found in {path}")
            }
            Gap::Unclassified { surface, ty, field } => {
                write!(f, "{surface}/{ty}.{field}: field in the source is not classified")
            }
            Gap::Stale { surface, ty, field } => {
                write!(f, "{surface}/{ty}.{field}: classified but not in the source")
            }
            Gap::BadClass { surface, ty, field, class } => {
                write!(f, "{surface}/{ty}.{field}: `{class}` is not a class")
            }
            Gap::MissingRule { surface, ty, field, rule } => {
                write!(f, "{surface}/{ty}.{field}: no {rule}")
            }
        }
    }
}

/// Removes comments and attributes, keeping everything else (including string contents,
/// which type definitions do not hold) so item text can be scanned structurally.
fn strip(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < b.len() {
        match (b[i], b.get(i + 1)) {
            ('/', Some('/')) => {
                while i < b.len() && b[i] != '\n' {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
            }
            ('#', Some('[' | '!')) => {
                // An attribute: skip to the matching bracket.
                while i < b.len() && b[i] != '[' {
                    i += 1;
                }
                let mut depth = 0;
                while i < b.len() {
                    match b[i] {
                        '[' => depth += 1,
                        ']' => {
                            depth -= 1;
                            if depth == 0 {
                                i += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The text after `struct NAME` / `enum NAME` (generics skipped), or `None`.
fn find_item<'s>(src: &'s str, name: &str) -> Option<(bool, &'s str)> {
    // `choices!(Name {A, B})`: an enum of unit variants declared by a local macro.
    let macro_needle = format!("!({name} {{");
    if let Some(at) = src.find(&macro_needle) {
        return Some((true, &src[at + macro_needle.len() - 2..]));
    }
    for keyword in ["struct", "enum"] {
        let needle = format!("{keyword} {name}");
        let mut from = 0;
        while let Some(at) = src[from..].find(&needle) {
            let start = from + at;
            let end = start + needle.len();
            let before_ok = src[..start].chars().next_back().is_none_or(|c| !is_ident(c));
            let after_ok = src[end..].chars().next().is_none_or(|c| !is_ident(c));
            if before_ok && after_ok {
                return Some((keyword == "enum", &src[end..]));
            }
            from = end;
        }
    }
    None
}

/// Index just past the matching closer of the opener at `at`.
fn matching(s: &str, at: usize) -> usize {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut i = at;
    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    bytes.len()
}

/// Splits at top-level commas, tracking every bracket kind and `<>`.
fn split_top(body: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut last = 0;
    let bytes = body.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        match c {
            b'{' | b'(' | b'[' | b'<' => depth += 1,
            b'}' | b')' | b']' => depth -= 1,
            b'>' if i == 0 || bytes[i - 1] != b'-' => depth -= 1,
            b',' if depth == 0 => {
                parts.push(&body[last..i]);
                last = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[last..]);
    parts.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}

fn leading_ident(s: &str) -> &str {
    let end = s.find(|c: char| !is_ident(c)).unwrap_or(s.len());
    &s[..end]
}

fn skip_visibility(s: &str) -> &str {
    let s = s.trim_start();
    let Some(rest) = s.strip_prefix("pub") else { return s };
    if rest.chars().next().is_some_and(is_ident) {
        return s;
    }
    let rest = rest.trim_start();
    if rest.starts_with('(') {
        let end = matching(rest, 0);
        return rest[end..].trim_start();
    }
    rest
}

/// Field names of one struct body or tuple: `a`, or `_0`, `_1` for a tuple.
fn named_fields(body: &str) -> Vec<String> {
    split_top(body)
        .into_iter()
        .filter_map(|seg| {
            let seg = skip_visibility(seg);
            let name = leading_ident(seg);
            (!name.is_empty() && seg[name.len()..].trim_start().starts_with(':')).then(|| name.to_string())
        })
        .collect()
}

fn tuple_fields(body: &str) -> Vec<String> {
    (0..split_top(body).len()).map(|i| format!("_{i}")).collect()
}

/// The register's field names of the type `name` defined in `source`: a struct's fields,
/// or for an enum `Variant`, `Variant._0` and `Variant.field`.
pub fn fields_of(source: &str, name: &str) -> Option<Vec<String>> {
    let src = strip(source);
    let (is_enum, rest) = find_item(&src, name)?;
    // Skip generics and a where clause up to the body opener.
    let open = rest.find(['{', '(', ';'])?;
    let opener = rest.as_bytes()[open];
    let body_end = if opener == b';' { open } else { matching(rest, open) };
    let body = &rest[open + 1..body_end.saturating_sub(1).max(open + 1)];
    if !is_enum {
        return Some(match opener {
            b'{' => named_fields(body),
            b'(' => tuple_fields(body),
            _ => Vec::new(),
        });
    }
    let mut out = Vec::new();
    for variant in split_top(body) {
        let variant = skip_visibility(variant);
        let v = leading_ident(variant);
        if v.is_empty() {
            continue;
        }
        let tail = variant[v.len()..].trim_start();
        match tail.chars().next() {
            Some('(') => {
                let end = matching(tail, 0);
                for f in tuple_fields(&tail[1..end - 1]) {
                    out.push(format!("{v}.{f}"));
                }
            }
            Some('{') => {
                let end = matching(tail, 0);
                let fields = named_fields(&tail[1..end - 1]);
                if fields.is_empty() {
                    out.push(v.to_string());
                }
                for f in fields {
                    out.push(format!("{v}.{f}"));
                }
            }
            _ => out.push(v.to_string()),
        }
    }
    Some(out)
}

/// Types whose Rust definition is generated by a macro from a schema the compiler owns.
/// A chronicle receipt carries its name, its actors and one payload slot of each kind the
/// content schema defines, so the slots are read from `ChronicleFieldSlot`.
fn macro_defined(root: &Path, ty: &str, file: &str) -> Option<Vec<String>> {
    if ty != "Receipt" || file != "crates/sim/src/receipt.rs" {
        return None;
    }
    let source = std::fs::read_to_string(root.join("crates/content/src/definitions.rs")).ok()?;
    let slots = fields_of(&source, "ChronicleFieldSlot")?;
    let snake = |v: &str| {
        let mut out = String::new();
        for (i, c) in v.chars().enumerate() {
            if c.is_uppercase() && i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        }
        out
    };
    Some(["name".to_string(), "actors".to_string()].into_iter().chain(slots.iter().map(|v| snake(v))).collect())
}

/// Checks the whole register against the sources under `root`. Returns every gap.
pub fn check(root: &Path, surfaces: &serde_json::Value) -> Result<(Vec<Gap>, usize, usize), String> {
    let list = surfaces["surfaces"].as_array().ok_or("surfaces.json has no `surfaces` array")?;
    let mut gaps = Vec::new();
    let mut types = 0;
    let mut fields = 0;
    for entry in list {
        let text = |k: &str| entry[k].as_str().unwrap_or("").to_string();
        let (surface, ty, path) = (text("surface"), text("type"), text("path"));
        let file = path.split(':').next().unwrap_or("");
        let source = std::fs::read_to_string(root.join(file))
            .map_err(|e| format!("{file}: {e}"))?;
        types += 1;
        let found = macro_defined(root, &ty, file).or_else(|| fields_of(&source, &ty));
        let Some(found) = found else {
            gaps.push(Gap::TypeNotFound { surface, ty, path });
            continue;
        };
        let registered = entry["fields"].as_array().ok_or("entry without fields")?;
        let mut names = BTreeSet::new();
        for f in registered {
            let name = f["name"].as_str().unwrap_or("").to_string();
            fields += 1;
            let class = f["class"].as_str().unwrap_or("");
            if !CLASSES.contains(&class) {
                gaps.push(Gap::BadClass {
                    surface: surface.clone(),
                    ty: ty.clone(),
                    field: name.clone(),
                    class: class.to_string(),
                });
            }
            for (key, rule) in [("provenance", "provenance"), ("precision", "precision"), ("ordering", "ordering rule")] {
                if f[key].as_str().is_none_or(str::is_empty) {
                    gaps.push(Gap::MissingRule { surface: surface.clone(), ty: ty.clone(), field: name.clone(), rule });
                }
            }
            names.insert(name);
        }
        let source_names: BTreeSet<_> = found.into_iter().collect();
        for f in source_names.difference(&names) {
            gaps.push(Gap::Unclassified { surface: surface.clone(), ty: ty.clone(), field: f.clone() });
        }
        for f in names.difference(&source_names) {
            gaps.push(Gap::Stale { surface: surface.clone(), ty: ty.clone(), field: f.clone() });
        }
    }
    Ok((gaps, types, fields))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_tuple_unit_and_struct_variants_are_read() {
        let src = r#"
            /// docs
            #[derive(Clone)]
            pub struct A<'a, T: Clone> where T: Clone {
                pub x: u8, // note
                pub(crate) y: Vec<(u8, u8)>,
                z: std::collections::BTreeMap<u8, Vec<u8>>,
            }
            pub enum E { U, T(u8, u8), #[serde(skip)] S { a: u8, b: Option<u8> }, D = 3 }
            pub struct Unit;
            pub struct Tup(pub u8, pub Vec<u8>);
        "#;
        assert_eq!(fields_of(src, "A").unwrap(), ["x", "y", "z"]);
        assert_eq!(fields_of(src, "E").unwrap(), ["U", "T._0", "T._1", "S.a", "S.b", "D"]);
        assert_eq!(fields_of(src, "Unit").unwrap(), Vec::<String>::new());
        assert_eq!(fields_of(src, "Tup").unwrap(), ["_0", "_1"]);
        assert!(fields_of(src, "Missing").is_none());
    }

    /// The register in the tree classifies every field of every type it lists; a field added to
    /// one of those types without a class fails here.
    #[test]
    fn the_surface_register_has_no_unclassified_field() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join("verification/surfaces.json")).unwrap();
        let register: serde_json::Value = serde_json::from_str(&text).unwrap();
        let (gaps, types, fields) = check(&root, &register).unwrap();
        assert!(types > 200 && fields > 1500, "the register shrank: {types} types, {fields} fields");
        assert!(gaps.is_empty(), "{}", gaps.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"));
    }

    /// A field the source has and the register lacks fails, and so does a class that is not one.
    #[test]
    fn a_field_the_register_lacks_and_a_bad_class_are_gaps() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let entry = |name: &str, class: &str| {
            serde_json::json!({"name": name, "class": class, "provenance": "p", "precision": "exact",
                "ordering": "none", "notes": ""})
        };
        let register = serde_json::json!({"surfaces": [{"surface": "t", "type": "Presumed",
            "path": "crates/protocol/src/minds.rs:25", "audience": "",
            "fields": [entry("what", "sourced-belief"), entry("ghost", "open")]}]});
        let (gaps, _, _) = check(&root, &register).unwrap();
        let text: Vec<String> = gaps.iter().map(ToString::to_string).collect();
        assert!(text.contains(&"t/Presumed.when: field in the source is not classified".to_string()), "{text:?}");
        assert!(text.contains(&"t/Presumed.ghost: classified but not in the source".to_string()), "{text:?}");
        assert!(text.contains(&"t/Presumed.ghost: `open` is not a class".to_string()), "{text:?}");
    }

    #[test]
    fn a_name_that_is_a_prefix_of_another_is_not_found() {
        assert!(fields_of("pub struct ObservationExtra { a: u8 }", "Observation").is_none());
    }
}

//! Source and paired-case checks for content reads used by native decisions.
//!
//! The source check follows direct reads from typed `Content` and `BattlePack` parameters
//! through the agent and battle decision sources. Exact declarations close a selected set
//! of information-sensitive paths; everything else remains explicitly unmapped. This is
//! not a whole-program effect proof; indirect world reads and compiler behavior remain out
//! of scope.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const INVENTORY: &str = "verification/corpus/paired/content-access.json";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ReadSite {
    source: String,
    function: String,
    receiver: String,
    root: String,
    member: Option<String>,
}

#[derive(Debug, Clone)]
struct Token {
    text: String,
    line: usize,
}

#[derive(Debug)]
struct Function {
    name: String,
    start: usize,
    end: usize,
    params: Vec<(String, String)>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventory {
    schema: String,
    fixtures: Vec<FixtureCase>,
    reads: Vec<ReadPolicy>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureCase {
    id: String,
    test: String,
    scope: String,
    result: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadPolicy {
    id: String,
    classification: String,
    reason: String,
    sites: Vec<SitePolicy>,
    cases: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SitePolicy {
    source: String,
    function: String,
    root: String,
    member: Option<String>,
    occurrences: usize,
}

/// Audits the declared content reads and emits the bounded source and fixture report.
/// The caller owns report-path I/O so tests can exercise the decision logic in memory.
pub fn check(root: &Path) -> Result<Value, String> {
    let inventory_path = root.join(INVENTORY);
    let inventory_text = fs::read_to_string(&inventory_path)
        .map_err(|error| format!("{}: {error}", inventory_path.display()))?;
    let inventory: Inventory = serde_json::from_str(&inventory_text)
        .map_err(|error| format!("{}: {error}", inventory_path.display()))?;
    let errors = validate_inventory(&inventory);
    if !errors.is_empty() {
        return Err(errors.join("; "));
    }

    let content_definition = fs::read_to_string(root.join("crates/content/src/lib.rs"))
        .map_err(|error| format!("crates/content/src/lib.rs: {error}"))?;
    let content_fields = super::info_coverage::fields_of(&content_definition, "Content")
        .ok_or("cannot read a2-content::Content fields")?;
    let battle_definition = fs::read_to_string(root.join("crates/battle/src/pack.rs"))
        .map_err(|error| format!("crates/battle/src/pack.rs: {error}"))?;
    let battle_fields = super::info_coverage::fields_of(&battle_definition, "BattlePack")
        .ok_or("cannot read a2-battle::BattlePack fields")?;

    let (actual_content, actual_battle) = scan_sources(root, &content_fields, &battle_fields)?;
    let mut errors = Vec::new();
    compare_declared_sites(&inventory.reads, &actual_content, &mut errors);
    let content_roots = root_counts(&actual_content);
    let battle_roots = root_counts(&actual_battle);
    let relevant = actual_content.iter().filter(|site| is_sensitive(site)).count();
    let mapped = actual_content.iter().filter(|site| is_sensitive(site) && declared_site(&inventory.reads, site)).count();

    let report = json!({
        "schema": "a2-verification-info-content/1",
        "status": if errors.is_empty() { "inconclusive" } else { "fail" },
        "source_inventory": if errors.is_empty() { "consistent" } else { "inconsistent" },
        "scope": {
            "content": "typed Content receivers in crates/agent/src/agent/** and crates/model/src/view.rs",
            "battle": "typed BattlePack receivers in decision/perception sources and Battle::{build_view,legal,submit}; summarized separately from INF-03 Content reads",
            "battle_engine_exclusions": "resolver/admission functions are not treated as decision reads; engine.rs::build_view and Battle::legal are included because they construct controller-visible choices",
            "limitations": [
                "the inventory closes only explicitly listed information-relevant paths; all other direct Content field expressions remain unmapped and are counted below",
                "the source scanner is lexical, not a Rust compiler AST; it follows direct fields and one-hop aliases, not helper effects, closure parameter projections, or arbitrary aliases",
                "world truth is unavailable to a2-agent through its dependency boundary; indirect effects outside the scanned sources are not proved here",
                "a consistent bounded source inventory is not a proof of the universal INF-03 statement"
            ]
        },
        "counts": {
            "direct_content_field_expressions": actual_content.len(),
            "identified_information_relevant_expressions": relevant,
            "mapped_information_relevant_expressions": mapped,
            "unmapped_information_relevant_expressions": relevant.saturating_sub(mapped),
            "unmapped_other_direct_content_expressions": actual_content.len().saturating_sub(relevant),
            "unmapped_total_direct_content_expressions": actual_content.len().saturating_sub(mapped),
            "direct_battlepack_field_expressions": actual_battle.len()
        },
        "content_root_expression_counts": content_roots,
        "battlepack_root_expression_counts": battle_roots,
        "fixtures": inventory.fixtures.iter().map(|fixture| json!({
            "id": fixture.id,
            "test": fixture.test,
            "scope": fixture.scope,
            "result": fixture.result
        })).collect::<Vec<_>>(),
        "reads": inventory.reads.iter().map(|read| json!({
            "id": read.id,
            "classification": read.classification,
            "sites": read.sites,
            "cases": read.cases
        })).collect::<Vec<_>>(),
        "errors": errors
    });
    Ok(report)
}

fn validate_inventory(inventory: &Inventory) -> Vec<String> {
    let mut errors = Vec::new();
    if inventory.schema != "a2-info-content-access/1" {
        errors.push(format!("unsupported inventory schema {}", inventory.schema));
    }
    let mut fixture_ids = BTreeSet::new();
    for fixture in &inventory.fixtures {
        if fixture.id.trim().is_empty() || fixture.test.trim().is_empty() || fixture.scope.trim().is_empty() || fixture.result.trim().is_empty() {
            errors.push("fixture lacks an id, test, scope, or result".to_string());
        }
        if fixture.id.contains('*') || fixture.test.contains('*') || !fixture_ids.insert(fixture.id.as_str()) {
            errors.push(format!("fixture {} has a wildcard or duplicate id", fixture.id));
        }
    }
    const CLASSIFICATIONS: &[&str] = &["permitted-static", "belief-gated", "own-location", "policy-question", "observed-divergence", "unmapped"];
    let mut ids = BTreeSet::new();
    for read in &inventory.reads {
        if !ids.insert(read.id.as_str()) {
            errors.push(format!("duplicate content read id {}", read.id));
        }
        if read.classification.trim().is_empty() || read.reason.trim().is_empty() {
            errors.push(format!("{} lacks a classification or reason", read.id));
        }
        if !CLASSIFICATIONS.contains(&read.classification.as_str()) {
            errors.push(format!("{} has unknown classification {}", read.id, read.classification));
        }
        if read.sites.is_empty() {
            errors.push(format!("{} has no source read sites", read.id));
        }
        for site in &read.sites {
            if site.occurrences == 0 || site.source.contains('*') || site.function.contains('*') || site.root.contains('*') {
                errors.push(format!("{} has a wildcard or empty source site", read.id));
            }
        }
        if read.cases.iter().any(|case| case.trim().is_empty() || case.contains('*')) {
            errors.push(format!("{} has an empty or wildcard case id", read.id));
        }
        for case in &read.cases {
            if !fixture_ids.contains(case.as_str()) {
                errors.push(format!("{} names unknown fixture {case}", read.id));
            }
        }
    }
    errors
}

fn root_counts(sites: &[ReadSite]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for site in sites { *counts.entry(site.root.clone()).or_default() += 1; }
    counts
}

fn compare_declared_sites(reads: &[ReadPolicy], content: &[ReadSite], errors: &mut Vec<String>) {
    let mut declarations = BTreeSet::new();
    for read in reads {
        for site in &read.sites {
            if !declarations.insert((site.source.as_str(), site.function.as_str(), site.root.as_str(), site.member.as_deref())) {
                errors.push(format!("{} duplicates a declared source site", read.id));
            }
            let expected = ReadSite {
                source: site.source.clone(),
                function: site.function.clone(),
                receiver: String::new(),
                root: site.root.clone(),
                member: site.member.clone(),
            };
            let actual_count = content.iter().filter(|actual| {
                actual.source == expected.source
                    && actual.function == expected.function
                    && actual.root == expected.root
                    && actual.member == expected.member
            }).count();
            if actual_count != site.occurrences {
                errors.push(format!(
                    "{}: {}::{} reads {}{} {} times, expected {}",
                    read.id,
                    site.source,
                    site.function,
                    site.root,
                    site.member.as_ref().map(|member| format!(".{member}")).unwrap_or_default(),
                    actual_count,
                    site.occurrences
                ));
            }
        }
    }
    let read_sites: Vec<_> = reads.iter().flat_map(|read| read.sites.iter().map(move |site| (read, site))).collect();
    for actual in content.iter().filter(|actual| is_sensitive(actual)) {
        let declared = read_sites.iter().any(|(_, site)| {
            site.source == actual.source
                && site.function == actual.function
                && site.root == actual.root
                && site.member == actual.member
        });
        if !declared {
            errors.push(format!(
                "unclassified information-sensitive read {}::{} {}{}",
                actual.source,
                actual.function,
                actual.root,
                actual.member.as_ref().map(|member| format!(".{member}")).unwrap_or_default()
            ));
        }
    }
}

fn declared_site(reads: &[ReadPolicy], actual: &ReadSite) -> bool {
    reads.iter().flat_map(|read| &read.sites).any(|site| site.source == actual.source
        && site.function == actual.function && site.root == actual.root && site.member == actual.member)
}

fn is_sensitive(site: &ReadSite) -> bool {
    match (site.receiver.as_str(), site.root.as_str(), site.member.as_deref()) {
        ("Content", "bosses", Some("phases" | "raid_min_level" | "location")) => true,
        ("Content", "locations", Some("encounter_table")) => true,
        ("Content", "encounter_tables", Some("groups")) => true,
        ("Content", "runtime", Some("recipes_for_skill" | "book_taught_recipes")) => true,
        ("Content", "books" | "chests" | "waters" | "game", _) => true,
        ("Content", "facts", Some("price" | "news" | "truth" | "secrecy" | "lie_allowed")) => true,
        ("Content", "edges", Some(_)) => true,
        _ => false,
    }
}

fn scan_sources(root: &Path, content_fields: &[String], battle_fields: &[String]) -> Result<(Vec<ReadSite>, Vec<ReadSite>), String> {
    let mut content = Vec::new();
    let agent_dir = root.join("crates/agent/src/agent");
    let mut files = Vec::new();
    source_files(&agent_dir, &mut files)?;
    files.push(root.join("crates/model/src/view.rs"));
    for path in files {
        let relative = relative(root, &path)?;
        let source = fs::read_to_string(&path).map_err(|error| format!("{relative}: {error}"))?;
        let receivers = if relative == "crates/model/src/view.rs" { vec![("content".to_string(), "Content".to_string())] } else { Vec::new() };
        content.extend(scan_file(&relative, &source, receivers, content_fields)?);
    }

    let mut battle = Vec::new();
    for relative in [
        "crates/battle/src/decide.rs",
        "crates/battle/src/perception.rs",
        "crates/battle/src/expr.rs",
        "crates/battle/src/work.rs",
        "crates/battle/src/knowledge.rs",
        "crates/battle/src/contracts.rs",
    ] {
        let source = fs::read_to_string(root.join(relative)).map_err(|error| format!("{relative}: {error}"))?;
        battle.extend(scan_file(relative, &source, Vec::new(), battle_fields)?);
    }
    let engine_path = root.join("crates/battle/src/engine.rs");
    let engine = fs::read_to_string(&engine_path).map_err(|error| format!("crates/battle/src/engine.rs: {error}"))?;
    let mut engine_sites = scan_file("crates/battle/src/engine.rs", &engine, Vec::new(), battle_fields)?;
    engine_sites.retain(|site| matches!(site.function.as_str(), "build_view" | "legal" | "submit"));
    battle.extend(engine_sites);
    content.sort();
    battle.sort();
    Ok((content, battle))
}

fn source_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            source_files(&path, out)?;
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && !path.file_stem().and_then(|stem| stem.to_str()).is_some_and(|stem| stem == "tests" || stem.ends_with("_tests"))
            && !path.file_stem().and_then(|stem| stem.to_str()).is_some_and(|stem| stem == "fixtures")
        {
            out.push(path);
        }
    }
    out.sort();
    Ok(())
}

fn relative(root: &Path, path: &Path) -> Result<String, String> {
    path.strip_prefix(root)
        .map_err(|error| error.to_string())?
        .to_str()
        .map(str::to_string)
        .ok_or_else(|| format!("non-UTF-8 source path {}", path.display()))
}

fn scan_file(path: &str, source: &str, extra_receivers: Vec<(String, String)>, fields: &[String]) -> Result<Vec<ReadSite>, String> {
    let tokens = lex(source);
    let hidden = test_item_ranges(&tokens);
    let function_list = functions(&tokens, &hidden);
    let known: BTreeSet<&str> = fields.iter().map(String::as_str).collect();
    let mut sites = Vec::new();
    for function in function_list {
        let mut receivers = extra_receivers.clone();
        for (name, ty) in function.params {
            if ty == "Content" || ty == "BattlePack" {
                receivers.push((name, ty));
            }
        }
        receivers.sort();
        receivers.dedup();
        let body = &tokens[function.start..function.end];
        let mut aliases = BTreeMap::<String, (String, String)>::new();
        for i in 0..body.len().saturating_sub(5) {
            if body[i].text != "let" { continue; }
            let name_at = if body.get(i + 1).is_some_and(|token| token.text == "mut") { i + 2 } else { i + 1 };
            let Some(name) = body.get(name_at).map(|token| token.text.as_str()) else { continue };
            if body.get(name_at + 1).is_none_or(|token| token.text != "=") { continue; }
            let mut value_at = name_at + 2;
            while body.get(value_at).is_some_and(|token| token.text == "&" || token.text == "mut") { value_at += 1; }
            let Some(receiver) = body.get(value_at).map(|token| token.text.as_str()) else { continue };
            let Some((_, domain)) = receivers.iter().find(|(known, _)| known == receiver) else { continue };
            if body.get(value_at + 1).is_some_and(|token| token.text == ".") {
                if let Some(field) = body.get(value_at + 2).map(|token| token.text.as_str()) {
                    aliases.insert(name.to_string(), (domain.clone(), field.to_string()));
                }
            }
        }
        for i in 0..body.len().saturating_sub(2) {
            let receiver = body[i].text.as_str();
            let Some((_, domain)) = receivers.iter().find(|(name, _)| name == receiver) else { continue };
            if body[i + 1].text != "." { continue; }
            let field = body[i + 2].text.as_str();
            if !known.contains(field) {
                // Content helpers are audited at their field reads, not confused with fields.
                if body.get(i + 3).is_some_and(|token| token.text == "(") { continue; }
                return Err(format!("{path}:{}::{}: unknown {domain} field read {field}", body[i].line, function.name));
            }
            let member = first_member(body, i + 2);
            sites.push(ReadSite {
                source: path.to_string(),
                function: function.name.clone(),
                receiver: domain.clone(),
                root: field.to_string(),
                member,
            });
        }
        for i in 0..body.len().saturating_sub(2) {
            let alias = body[i].text.as_str();
            let Some((domain, root)) = aliases.get(alias) else { continue };
            if body[i + 1].text != "." { continue; }
            let member = body[i + 2].text.as_str();
            sites.push(ReadSite {
                source: path.to_string(),
                function: function.name.clone(),
                receiver: domain.clone(),
                root: root.clone(),
                member: Some(member.to_string()),
            });
        }
    }
    // The decision sources also use the pack as `self.pack`; the owner type is local to these files.
    if path.starts_with("crates/battle/src/") {
        for function in functions(&tokens, &hidden) {
            let body = &tokens[function.start..function.end];
            for i in 0..body.len().saturating_sub(4) {
                if body[i].text == "self" && body[i + 1].text == "." && body[i + 2].text == "pack" && body[i + 3].text == "." {
                    let field = body[i + 4].text.as_str();
                    if !known.contains(field) {
                        if body.get(i + 5).is_some_and(|token| token.text == "(") { continue; }
                        return Err(format!("{path}:{}::{}: unknown BattlePack field read {field}", body[i].line, function.name));
                    }
                    sites.push(ReadSite {
                        source: path.to_string(),
                        function: function.name.clone(),
                        receiver: "BattlePack".into(),
                        root: field.to_string(),
                        member: None,
                    });
                }
            }
        }
    }
    Ok(sites)
}

fn first_member(tokens: &[Token], root_at: usize) -> Option<String> {
    let mut at = root_at + 1;
    while tokens.get(at).is_some_and(|token| token.text == "[" || token.text == "(") {
        let open = tokens[at].text.as_str();
        let close = if open == "[" { "]" } else { ")" };
        at = matching_token(tokens, at, open, close).unwrap_or(at + 1);
    }
    if tokens.get(at).is_some_and(|token| token.text == ".") {
        tokens.get(at + 1).map(|token| token.text.clone())
    } else {
        None
    }
}

fn lex(source: &str) -> Vec<Token> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let (mut i, mut line) = (0, 1usize);
    while i < bytes.len() {
        if bytes[i] == b'\n' { line += 1; i += 1; continue; }
        if bytes[i].is_ascii_whitespace() { i += 1; continue; }
        if bytes.get(i..i + 2) == Some(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            continue;
        }
        if bytes.get(i..i + 2) == Some(b"/*") {
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes.get(i..i + 2) == Some(b"/*") { depth += 1; i += 2; }
                else if bytes.get(i..i + 2) == Some(b"*/") { depth -= 1; i += 2; }
                else { if bytes[i] == b'\n' { line += 1; } i += 1; }
            }
            continue;
        }
        if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' => i = (i + 2).min(bytes.len()),
                    b'"' => { i += 1; break; }
                    b'\n' => { line += 1; i += 1; }
                    _ => i += 1,
                }
            }
            continue;
        }
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
            out.push(Token { text: source[start..i].to_string(), line });
            continue;
        }
        if bytes.get(i..i + 2) == Some(b"::") || bytes.get(i..i + 2) == Some(b"->") {
            out.push(Token { text: source[i..i + 2].to_string(), line });
            i += 2;
            continue;
        }
        out.push(Token { text: (bytes[i] as char).to_string(), line });
        i += 1;
    }
    out
}

fn test_item_ranges(tokens: &[Token]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut i = 0;
    while i + 5 < tokens.len() {
        if tokens[i].text != "#" || tokens[i + 1].text != "[" { i += 1; continue; }
        let Some(attr_end) = matching_token(tokens, i + 1, "[", "]") else { i += 1; continue; };
        let attr = &tokens[i + 2..attr_end - 1];
        if !attr.iter().any(|token| token.text == "cfg") || !attr.iter().any(|token| token.text == "test") { i = attr_end; continue; }
        let mut end = attr_end;
        while end < tokens.len() && tokens[end].text == "#" && tokens.get(end + 1).is_some_and(|token| token.text == "[") {
            end = matching_token(tokens, end + 1, "[", "]").unwrap_or(end + 2);
        }
        let mut brace = end;
        while brace < tokens.len() && tokens[brace].text != "{" && tokens[brace].text != ";" { brace += 1; }
        if brace < tokens.len() {
            let after = if tokens[brace].text == "{" { matching_token(tokens, brace, "{", "}").unwrap_or(brace + 1) } else { brace + 1 };
            ranges.push((i, after));
            i = after;
        } else { i = end; }
    }
    ranges
}

fn functions(tokens: &[Token], hidden: &[(usize, usize)]) -> Vec<Function> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < tokens.len() {
        if hidden.iter().any(|(start, end)| i >= *start && i < *end) { i += 1; continue; }
        if tokens[i].text != "fn" { i += 1; continue; }
        let name = tokens[i + 1].text.clone();
        let Some(open) = (i + 2..tokens.len()).find(|&at| tokens[at].text == "(") else { i += 2; continue; };
        let Some(close) = matching_token(tokens, open, "(", ")") else { i = open + 1; continue; };
        let params = split_params(&tokens[open + 1..close - 1]);
        let body_open = (close..tokens.len()).take_while(|&at| tokens[at].text != ";").find(|&at| tokens[at].text == "{");
        let Some(body_open) = body_open else { i = close; continue };
        let Some(body_close) = matching_token(tokens, body_open, "{", "}") else { i = body_open + 1; continue };
        if !hidden.iter().any(|(start, end)| i >= *start && i < *end) {
            out.push(Function { name, start: body_open + 1, end: body_close - 1, params });
        }
        i = body_close;
    }
    out
}

fn split_params(tokens: &[Token]) -> Vec<(String, String)> {
    let mut params = Vec::new();
    let mut start = 0;
    let mut depth = 0i32;
    for i in 0..=tokens.len() {
        let boundary = i == tokens.len() || (tokens[i].text == "," && depth == 0);
        if boundary {
            let part = &tokens[start..i];
            if let Some(colon) = part.iter().position(|token| token.text == ":") {
                let name = part[..colon].iter().find(|token| token.text.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')).map(|token| token.text.clone());
                if let Some(ty) = part[colon + 1..].iter().find(|token| token.text == "Content" || token.text == "BattlePack") {
                    if let Some(name) = name { params.push((name, ty.text.clone())); }
                }
            }
            start = i + 1;
            continue;
        }
        match tokens[i].text.as_str() {
            "(" | "[" | "{" | "<" => depth += 1,
            ")" | "]" | "}" | ">" => depth -= 1,
            _ => {}
        }
    }
    params
}

fn matching_token(tokens: &[Token], start: usize, open: &str, close: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (at, token) in tokens.iter().enumerate().skip(start) {
        if token.text == open { depth += 1; }
        else if token.text == close {
            depth -= 1;
            if depth == 0 { return Some(at + 1); }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille, SimTime, ids::*};
    use a2_content::runtime::{CommitmentName, FactName};
    use a2_protocol::{Act, BeliefSource, BeliefStatus, CommitmentStatus, CommitmentState, EvidenceStatus, FactRef, Observation, ObligationStatus, OfferedItem, Proposal, RaidStatus, Window};
    use a2_sim::World;
    use std::sync::Arc;

    fn fields() -> Vec<String> { vec!["bosses".into(), "recipes".into(), "tuning".into()] }

    #[test]
    fn content_reads_are_found_in_typed_helpers_and_one_hop_aliases() {
        let source = r#"
            fn decide(content: &a2_content::Content) {
                let boss = &content.bosses[0];
                let _ = boss.phases.len();
                let _ = content.tuning.assumption_confidence;
            }
        "#;
        let found = scan_file("crates/agent/src/agent/example.rs", source, Vec::new(), &fields()).unwrap();
        assert!(found.iter().any(|site| site.root == "bosses" && site.member.as_deref() == Some("phases")));
        assert!(found.iter().any(|site| site.root == "tuning" && site.member.as_deref() == Some("assumption_confidence")));
    }

    #[test]
    fn comments_strings_and_test_only_reads_do_not_become_source_reads() {
        let source = r#"
            // content.secret_truth
            const TEXT: &str = "content.secret_truth";
            fn decide(content: &Content) { let _ = content.tuning; }
            #[cfg(test)] mod tests { fn only(content: &Content) { let _ = content.bosses; } }
        "#;
        let found = scan_file("crates/agent/src/agent/example.rs", source, Vec::new(), &fields()).unwrap();
        assert_eq!(found.iter().filter(|site| site.root == "tuning").count(), 1);
        assert!(!found.iter().any(|site| site.root == "bosses"));
    }

    #[test]
    fn an_unclassified_or_unknown_content_field_fails_closed() {
        let source = "fn decide(content: &Content) { let _ = content.secret_truth; }";
        let error = scan_file("crates/agent/src/agent/example.rs", source, Vec::new(), &fields()).unwrap_err();
        assert!(error.contains("unknown Content field read secret_truth"));
    }

    #[test]
    fn content_access_report_keeps_the_unmapped_gap_explicit() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
        let report = check(root).expect("the exact inventory matches current decision sources");
        assert_eq!(report["status"], "inconclusive");
        assert_eq!(report["source_inventory"], "consistent");
        assert!(report["counts"]["unmapped_other_direct_content_expressions"].as_u64().unwrap() > 0);
        assert!(report["counts"]["unmapped_total_direct_content_expressions"].as_u64().unwrap()
            > report["counts"]["mapped_information_relevant_expressions"].as_u64().unwrap());
        assert!(report["reads"].as_array().unwrap().iter().any(|read| read["id"] == "field-encounter-composition"));
    }

    #[test]
    fn inventory_rejects_wildcard_and_zero_count_sites() {
        let inventory = Inventory {
            schema: "a2-info-content-access/1".into(),
            fixtures: Vec::new(),
            reads: vec![ReadPolicy {
                id: "bosses".into(),
                classification: "permitted-static".into(),
                reason: "authored rule".into(),
                sites: vec![SitePolicy {
                    source: "crates/agent/src/agent/*.rs".into(),
                    function: "*".into(),
                    root: "bosses".into(),
                    member: None,
                    occurrences: 0,
                }],
                cases: Vec::new(),
            }],
        };
        assert!(validate_inventory(&inventory).iter().any(|error| error.contains("wildcard or empty source site")));
    }

    fn real_town_world() -> World {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf();
        let directory = root.join("content");
        let mut content = a2_cardinal::compile(&directory).expect("the checked-in pack compiles");
        content.population.count = 8;
        content.population.cast = false;
        content.resolve_runtime().expect("runtime tables resolve");
        let battle = a2_cardinal::battle::compile_battle(&directory).expect("the checked-in battle pack compiles");
        let mut world = World::new(&content, &battle, 71);
        let town = content.locations.iter().find(|location| location.kind == a2_content::LocationKind::Town).unwrap().id;
        for person in &mut world.players {
            person.body.location = town;
            person.beliefs.clear();
            person.activity = None;
        }
        world.validate_invariants().expect("town fixture is a valid World");
        world
    }

    fn briefing_view(mut view: Observation, content: &a2_content::Content, actor: PlayerId, other: PlayerId, boss: BossId, phase: u32) -> Observation {
        view.me.raid = Some(RaidStatus { id: RaidId(0), boss, leader: actor, members: vec![actor, other], next_action: None });
        let signup = content.runtime.commitment(CommitmentName::RaidSignUp).expect("the pack defines raid signups");
        let grace = u32::from(content.commitment_kinds[signup].grace_minutes);
        view.time.minute_of_day = a2_base::time::T0_MINUTE_OF_DAY + grace;
        view.commitments = vec![CommitmentStatus {
            id: CommitmentId(0),
            proposer: actor,
            recipient: other,
            proposal: Proposal::RaidSignup { boss },
            state: CommitmentState::Active,
            obligations: Vec::<ObligationStatus>::new(),
            offered_items: Vec::<OfferedItem>::new(),
            window: Some(Window { start: SimTime(0), end: SimTime(720) }),
            location: Some(view.me.location),
        }];
        if phase > 0 {
            let kind = content.runtime.fact(FactName::BossPattern).expect("the pack defines boss patterns");
            view.beliefs.push(BeliefStatus {
                retained_confidence: Permille::new(1000),
                evidence: EvidenceStatus::default(),
                fact: FactRef { kind, a: u32::from(boss.0), b: phase },
                value: 1,
                confidence: Permille::new(1000),
                source: BeliefSource::Observed,
                learned: SimTime(0),
                last_confirmed: SimTime(0),
                hops: 0,
            });
        }
        view
    }

    #[test]
    fn phase_count_can_drop_a_held_pattern_from_a_planner_view() {
        let world = real_town_world();
        let actor = PlayerId(2);
        let base = world.observe(actor);
        let other = base.here.players.first().expect("another person shares the town").player;
        let (boss, phase_count) = world.content.bosses.iter().find(|boss| boss.phases.len() >= 2)
            .map(|boss| (boss.id, u32::try_from(boss.phases.len()).unwrap())).expect("the pack has a multi-phase boss");

        let mut fewer_phases = world.clone();
        Arc::make_mut(&mut fewer_phases.content).bosses[boss.index()].phases.pop();
        fewer_phases.bosses[boss.index()].hp = fewer_phases.content.bosses[boss.index()].phases.iter().map(|phase| phase.hp).sum();
        world.validate_invariants().expect("the source World is valid");
        fewer_phases.validate_invariants().expect("the paired World keeps boss vitality within its authored phases");

        // The World is validated, then the raid and held belief are added only to projected
        // observations. This isolates planner consumption; it is not a whole-world raid fixture.
        let held_last = |observation: Observation, content: &a2_content::Content| briefing_view(observation, content, actor, other, boss, phase_count);
        let full_view = held_last(world.observe(actor), &world.content);
        let short_view = held_last(fewer_phases.observe(actor), &fewer_phases.content);
        assert_eq!(serde_json::to_value(&full_view).unwrap(), serde_json::to_value(&short_view).unwrap());
        let full_turn = a2_agent::agent::decide(&full_view, &world.content);
        let short_turn = a2_agent::agent::decide(&short_view, &fewer_phases.content);
        let tells_last = |turn: &a2_protocol::Turn| turn.acts.iter().any(|act| matches!(act, Act::Tell { facts, .. } if facts.iter().any(|fact| fact.fact.b == phase_count)));
        assert!(tells_last(&full_turn), "a held pattern for the last phase is briefed in the full pack: {full_turn:?}");
        assert!(!tells_last(&short_turn), "the same held pattern is filtered by the shorter phase count: {short_turn:?}");

        // An own-knowledge control stays inside both phase ranges and therefore remains equal.
        let known_in_both = |observation, content: &a2_content::Content| briefing_view(observation, content, actor, other, boss, 1);
        let full_control = a2_agent::agent::decide(&known_in_both(world.observe(actor), &world.content), &world.content);
        let short_control = a2_agent::agent::decide(&known_in_both(fewer_phases.observe(actor), &fewer_phases.content), &fewer_phases.content);
        assert_eq!(full_control, short_control);
    }
}

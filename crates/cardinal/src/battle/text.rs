//! The battle-text compile target: phrasebook, verb tables, display terms and weights,
//! checked against the battle pack they describe.

use std::path::Path;

use a2_battle::pack::{BattlePack, GuardKind};
use a2_battle::record::{Condition, Degree, EVENT_KEYS};
use a2_battle_text::pack::*;
use miette::{Result, miette};

use super::{At, PackNames, read_pack};
use crate::source::{SourceNode, write_lock};

const CATEGORIES: &[&str] = &["verbs"];
const SINGLETONS: &[&str] = &["settings", "weight", "term", "phrase"];
/// Phrase keys that are not event kinds: moments the composer itself recognizes.
const COMPOSED_KEYS: &[&str] = &["exchange-run", "toll"];

fn truth(at: At<'_>, value: &str) -> Result<bool> {
    match value { "true" | "yes" => Ok(true), "false" | "no" => Ok(false), other => Err(at.error(format!("expected true or false, found {other}"))) }
}

fn conditions(at: At<'_>, names: &PackNames<'_>, text: &str) -> Result<Vec<Cond>> {
    let mut conds = Vec::new();
    for pair in text.split_whitespace() {
        let (key, value) = pair.split_once('=').ok_or_else(|| at.error(format!("condition `{pair}` is not key=value")))?;
        conds.push(match key {
            "channel" => Cond::Channel(a2_battle::ChannelId(names.pack.channels.iter().position(|channel| channel.name == value).ok_or_else(|| at.error(format!("unknown channel {value}")))? as u8)),
            "family" => Cond::Family(names.family(at, value)?),
            "ability-tag" => Cond::AbilityTag(names.tag(at, value)?),
            "ability" => Cond::Ability(names.ability(at, value)?),
            "part-tag" => Cond::PartTag(names.tag(at, value)?),
            "degree" => Cond::Degree(match value { "miss" => Degree::Miss, "graze" => Degree::Graze, "hit" => Degree::Hit, "precise" => Degree::Precise, other => return Err(at.error(format!("unknown degree {other}"))) }),
            "severity" => Cond::Severity(match value { "none" => 0, "light" => 1, "serious" | "deep" => 2, "grave" => 3, other => return Err(at.error(format!("unknown severity {other}"))) }),
            "wound" => Cond::Wound(names.wound(at, value)?),
            "status" => Cond::Status(a2_battle::StatusId(names.pack.statuses.iter().position(|status| status.name == value).ok_or_else(|| at.error(format!("unknown status {value}")))? as u16)),
            "condition" => Cond::Condition(match value { "wounded" => Condition::Wounded, "crippled" => Condition::Crippled, "gone" => Condition::Gone, other => return Err(at.error(format!("unknown condition {other}"))) }),
            "guard" => Cond::Guard(match value { "block" => GuardKind::Block, "parry" => GuardKind::Parry, other => return Err(at.error(format!("unknown guard {other}"))) }),
            "held" => Cond::Held(truth(at, value)?),
            "stopped" => Cond::Stopped(truth(at, value)?),
            "finisher" => Cond::Finisher(truth(at, value)?),
            "severed" => Cond::Severed(truth(at, value)?),
            "knows" => Cond::Knows(truth(at, value)?),
            "person" => Cond::Person(truth(at, value)?),
            "participant" => Cond::Participant(truth(at, value)?),
            "count-at-least" => Cond::CountAtLeast(value.parse().map_err(|_| at.error("count-at-least needs a number"))?),
            "duel" => Cond::Duel(truth(at, value)?),
            "species" => Cond::Species(names.species(at, value)?),
            "desperate" => Cond::Desperate(truth(at, value)?),
            "killed" => Cond::Killed(truth(at, value)?),
            "dropped" => Cond::Dropped(truth(at, value)?),
            "ending" => Cond::Ending(match value { "killed" => Ending::Killed, "routed" => Ending::Routed, "yielded" => Ending::Yielded, "spared" => Ending::Spared, "stalemate" => Ending::Stalemate, other => return Err(at.error(format!("unknown ending {other}"))) }),
            other => return Err(at.error(format!("unknown condition {other}"))),
        });
    }
    Ok(conds)
}

fn template(at: At<'_>, key: &str, text: &str) -> Result<Template> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        if open > 0 { pieces.push(Piece::Text(rest[..open].to_owned())); }
        let close = rest[open..].find('}').ok_or_else(|| at.error(format!("unclosed hole in `{text}`")))? + open;
        let inner = &rest[open + 1..close];
        let (name, form) = inner.split_once('.').map_or((inner, None), |(name, form)| (name, Some(form)));
        let hole = match roles(key).iter().find(|(alias, _)| *alias == name) {
            Some((_, role)) => Hole::Person(*role, match form {
                None => Form::Name,
                Some("they") => Form::They, Some("them") => Form::Them, Some("their") => Form::Their, Some("theirs") => Form::Theirs, Some("themself") => Form::Themself, Some("possessive") => Form::Possessive,
                Some(other) => return Err(at.error(format!("unknown form .{other} in `{text}`"))),
            }),
            None => {
                if form.is_some() { return Err(at.error(format!("`{{{inner}}}`: only people take a form, and `{name}` is not a role of {key}"))); }
                match name {
                    "part" => Hole::Part, "weapon" => Hole::Weapon, "item" => Hole::Item, "armor" => Hole::Armor, "ability" => Hole::Ability, "status" => Hole::Status, "wound" => Hole::Wound,
                    "verb" => Hole::Verb, "cue" => Hole::Cue, "count" => Hole::Count, "parties" => Hole::Parties, "winners" => Hole::Winners, "losers" => Hole::Losers, "gauge" => Hole::Gauge, "fact" => Hole::Fact,
                    other => return Err(at.error(format!("unknown hole {{{other}}} for {key}; roles here: {}", roles(key).iter().map(|(alias, _)| *alias).collect::<Vec<_>>().join(", ")))),
                }
            }
        };
        pieces.push(Piece::Hole(hole));
        rest = &rest[close + 1..];
    }
    if rest.contains('}') { return Err(at.error(format!("stray `}}` in `{text}`"))); }
    if !rest.is_empty() { pieces.push(Piece::Text(rest.to_owned())); }
    if pieces.is_empty() { return Err(at.error("empty template")); }
    Ok(Template { pieces })
}

/// Compiles a narration directory against the battle pack it describes, writing
/// `<dir>/ids.lock` only after validation succeeds.
pub fn compile_text(dir: &Path, pack: &BattlePack) -> Result<NarrationPack> {
    let (text, lock) = compile_text_unlocked(dir, pack)?;
    write_lock(&dir.join("ids.lock"), &lock)?;
    Ok(text)
}

pub fn compile_text_unlocked(dir: &Path, pack: &BattlePack) -> Result<(NarrationPack, String)> {
    let (nodes, sources) = read_pack(dir, CATEGORIES, SINGLETONS)?;
    let names = PackNames { pack };
    let mut text = NarrationPack { name: dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(), sources, battle: pack.fingerprint(), beat_threshold: 400, line_threshold: 100, summary_limit: 12, weights: vec![-1; KINDS], ..NarrationPack::default() };
    let of = |category: &'static str| nodes.iter().filter(move |source| source.category() == category);
    let located = |category: &str| -> miette::Report { nodes.iter().find(|source| source.category() == category).map_or_else(|| miette!("{}: narration pack", dir.display()), |source| source.error("in this pack")) };

    let mut settings = of("settings");
    if let Some(source) = settings.next() {
        let at = At::top(source);
        at.allow(&["beat-threshold", "line-threshold", "summary-limit"], &[])?;
        text.beat_threshold = at.int_or("beat-threshold", 400)?;
        text.line_threshold = at.int_or("line-threshold", 100)?;
        text.summary_limit = at.int_or("summary-limit", 12)?;
        if !(0..=1000).contains(&text.beat_threshold) || !(0..=1000).contains(&text.line_threshold) { return Err(at.error("thresholds are on the 0..=1000 significance scale")); }
    }
    if let Some(second) = settings.next() { return Err(second.error("duplicate settings")); }

    for source in of("weight") {
        let at = At::top(source);
        at.allow(&[], &[])?;
        let key = at.arg_str(0)?;
        let index = EVENT_KEYS.iter().position(|known| *known == key).ok_or_else(|| at.error(format!("unknown event kind {key}")))?;
        if text.weights[index] >= 0 { return Err(at.error(format!("duplicate weight for {key}"))); }
        let weight: i32 = at.arg_int(1)?;
        if !(0..=1000).contains(&weight) { return Err(at.error("weights are on the 0..=1000 significance scale")); }
        text.weights[index] = weight;
    }
    if let Some(missing) = text.weights.iter().position(|weight| *weight < 0) { return Err(miette!("{:?}: every event kind needs a significance weight; `{}` has none", located("weight"), EVENT_KEYS[missing])); }

    for source in of("term") {
        let at = At::top(source);
        at.allow(&["known", "plural"], &[])?;
        let (kind, name) = (at.arg_str(0)?, at.arg_str(1)?);
        let find = |what: &str, position: Option<usize>| position.map(|index| index as u16).ok_or_else(|| at.error(format!("unknown {what} {name}")));
        let (kind, id) = match kind {
            "part" => (TermKind::Part, names.tag(at, name)?.0),
            "equipment" => (TermKind::Equipment, names.equipment(at, name)?.0),
            "ability" => (TermKind::Ability, names.ability(at, name)?.0),
            "species" => (TermKind::Species, names.species(at, name)?.0),
            "status" => (TermKind::Status, find("status", pack.statuses.iter().position(|def| def.name == name))?),
            "wound" => (TermKind::Wound, u16::from(names.wound(at, name)?.0)),
            "channel" => (TermKind::Channel, find("channel", pack.channels.iter().position(|def| def.name == name))?),
            "cue" => (TermKind::Cue, find("cue", pack.cues.iter().position(|def| def.name == name))?),
            "family" => (TermKind::Family, u16::from(names.family(at, name)?.0)),
            "gauge" => (TermKind::Gauge, u16::from(names.gauge(at, name)?.0)),
            "fact" => (TermKind::Fact, names.fact(at, name)?.0),
            "item" => (TermKind::Item, names.item(at, name)?.0),
            other => return Err(at.error(format!("unknown term kind {other}"))),
        };
        if text.terms.iter().any(|term| term.kind == kind && term.id == id) { return Err(at.error("duplicate term")); }
        text.terms.push(Term { kind, id, text: at.arg_str(2)?.to_owned(), known: at.prop_str("known").map(str::to_owned), plural: at.prop_str("plural").map(str::to_owned) });
    }

    let mut lock = String::from("// generated by cardinal; dense IDs follow source order\n");
    for source in of("verbs") {
        let at = At::top(source);
        at.allow(&["family", "channel", "ability"], &["tier", "finisher"])?;
        let split = |name: &str| at.prop_str(name).unwrap_or("").split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let mut table = VerbTable { name: source.name()?.to_owned(), families: Vec::new(), channels: Vec::new(), abilities: Vec::new(), tiers: Default::default(), finishers: Vec::new() };
        for family in split("family") { table.families.push(names.family(at, &family)?); }
        for channel in split("channel") { table.channels.push(a2_battle::ChannelId(pack.channels.iter().position(|def| def.name == channel).ok_or_else(|| at.error(format!("unknown channel {channel}")))? as u8)); }
        for ability in split("ability") { table.abilities.push(names.ability(at, &ability)?); }
        for tier in at.named("tier") {
            let index: usize = tier.arg_int(0)?;
            if index > 3 { return Err(tier.error("tiers run 0 (graze) to 3 (grave)")); }
            table.tiers[index] = tier.node.entries().iter().skip(1).map(|entry| entry.value().as_string().map(str::to_owned).ok_or_else(|| tier.error("tier verbs are strings"))).collect::<Result<_>>()?;
        }
        if let Some(finisher) = at.kid("finisher")? { table.finishers = finisher.args_str()?.into_iter().map(str::to_owned).collect(); }
        if table.tiers.iter().all(Vec::is_empty) { return Err(at.error("a verb table needs at least one tier")); }
        lock.push_str(&format!("verbs {:?} {}\n", table.name, text.verbs.len()));
        text.verbs.push(table);
    }
    if text.verbs.is_empty() { return Err(miette!("{}: at least one verbs table is required", dir.display())); }

    let key_of = |text: &mut NarrationPack, key: &str| -> KeyId {
        let index = text.keys.iter().position(|known| known == key).unwrap_or_else(|| { text.keys.push(key.to_owned()); text.keys.len() - 1 });
        KeyId(index as u16)
    };
    for source in of("phrase") {
        let at = At::top(source);
        at.allow(&["when"], &["text"])?;
        let key = at.arg_str(0)?;
        if !EVENT_KEYS.contains(&key) && !COMPOSED_KEYS.contains(&key) { return Err(at.error(format!("unknown phrase key {key}"))); }
        let when = conditions(at, &names, at.prop_str("when").unwrap_or(""))?;
        let texts = at.named("text").map(|line| template(line, key, line.arg_str(0)?)).collect::<Result<Vec<_>>>()?;
        if texts.is_empty() { return Err(at.error("a phrase needs at least one text")); }
        let key = key_of(&mut text, key);
        text.phrases.push(Phrase { key, when, texts });
    }
    for (index, key) in text.keys.iter().enumerate() { lock.push_str(&format!("key {key:?} {index}\n")); }
    check(&text, &nodes, dir)?;
    Ok((text, lock))
}

/// No event may ever be silent: every kind needs a template that asks nothing of the
/// moment and uses only holes that moment always fills.
fn check(text: &NarrationPack, nodes: &[SourceNode], dir: &Path) -> Result<()> {
    let _ = nodes;
    for key in EVENT_KEYS.iter().chain(COMPOSED_KEYS) {
        let id = text.key(key);
        let has_fallback = id.is_some_and(|id| text.phrases.iter().any(|phrase| phrase.key == id && phrase.when.is_empty() && phrase.texts.iter().any(|template| {
            template.pieces.iter().all(|piece| match piece { Piece::Text(_) => true, Piece::Hole(hole) => guaranteed(key, *hole) })
        })));
        if !has_fallback { return Err(miette!("{}: `{key}` has no fallback template: add a `phrase \"{key}\"` with no `when` whose text uses only holes every such moment can fill", dir.display())); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf() }
    fn battle() -> BattlePack { super::super::compile_battle_unlocked(&root().join("content/battle")).unwrap().0 }

    /// A scratch copy of the shipped narration with one more file.
    fn with_extra(name: &str, extra: &str, drop: Option<&str>) -> (PathBuf, String) {
        let dir = std::env::temp_dir().join(format!("a2-battle-text-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for path in crate::source::source_files(&root().join("content/battle-text")).unwrap() {
            let mut text = std::fs::read_to_string(&path).unwrap();
            if let Some(drop) = drop { text = text.lines().filter(|line| !line.contains(drop)).collect::<Vec<_>>().join("\n"); }
            std::fs::write(dir.join(path.file_name().unwrap()), text).unwrap();
        }
        std::fs::write(dir.join("zz-extra.kdl"), extra).unwrap();
        let result = compile_text_unlocked(&dir, &battle());
        let message = match result { Ok(_) => String::new(), Err(error) => format!("{error:?}") };
        (dir, message)
    }

    #[test]
    fn the_shipped_narration_compiles_roundtrips_and_matches_its_committed_lock() {
        let dir = root().join("content/battle-text");
        let pack = battle();
        let (text, lock) = compile_text_unlocked(&dir, &pack).unwrap();
        assert_eq!(NarrationPack::from_bytes(&text.to_bytes()).unwrap(), text);
        assert_eq!(text.battle, pack.fingerprint());
        assert_eq!(lock, std::fs::read_to_string(dir.join("ids.lock")).unwrap().replace("\r\n", "\n"), "content/battle-text/ids.lock is stale: rebuild the pack and commit it");
        assert_eq!(text.weights.len(), KINDS);
    }

    #[test]
    fn a_narration_pack_must_weigh_and_be_able_to_say_every_event_kind() {
        let (dir, error) = with_extra("weight", "", Some("weight \"died\""));
        assert!(error.contains("`died` has none"), "{error}");
        let _ = std::fs::remove_dir_all(dir);
        // Without its unconditional phrase, a kind could be left with nothing to say.
        let (mut text, _) = compile_text_unlocked(&root().join("content/battle-text"), &battle()).unwrap();
        let fled = text.key("fled").unwrap();
        text.phrases.retain(|phrase| phrase.key != fled || !phrase.when.is_empty());
        let error = format!("{:?}", check(&text, &[], Path::new("content/battle-text")).unwrap_err());
        assert!(error.contains("`fled` has no fallback template"), "{error}");
    }

    #[test]
    fn holes_conditions_and_keys_are_checked_against_the_rules_pack() {
        for (extra, expected) in [
            ("phrase \"died\" {\n    text \"{victim.thee} is gone.\"\n}\n", "unknown form .thee"),
            ("phrase \"died\" {\n    text \"{bystander} wept.\"\n}\n", "unknown hole {bystander}"),
            ("phrase \"died\" when=\"channel=plasma\" {\n    text \"{actor} burned.\"\n}\n", "unknown channel plasma"),
            ("phrase \"sneezed\" {\n    text \"{actor} sneezed.\"\n}\n", "unknown phrase key sneezed"),
            ("phrase \"died\" when=\"mood=grim\" {\n    text \"{actor} died.\"\n}\n", "unknown condition mood"),
            ("term \"equipment\" \"vorpal-blade\" \"vorpal blade\"\n", "unknown equipment vorpal-blade"),
            ("phrase \"died\" {\n    text \"{actor} fell {part.\"\n}\n", "unclosed hole"),
        ] {
            let (dir, error) = with_extra("checks", extra, None);
            assert!(error.contains(expected) && error.contains("zz-extra.kdl:"), "wanted `{expected}` in {error}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

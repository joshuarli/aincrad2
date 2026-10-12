//! KDL reader for the telling pack: the words the world is told in, resolved against a
//! compiled world pack.
//!
//! ```kdl
//! pack "telling"
//!
//! // A sentence for each kind of chronicle event, named by kind. Its tokens are the
//! // roles and fields the kind's schema declares. `stakes` is what the kind puts at risk,
//! // in points, when it happens to someone: a life, a limb, a tie that turned.
//! sentence "death" "{who} died at {loc}." stakes=1500
//!
//! // A named template a teller asks for, with the form used when several are told as one.
//! template "biography-times" {
//!     text "{count} times"
//! }
//! ```
//!
//! The simulation never decides on these words and nothing hashes them, so they are
//! compiled apart from the world pack: rewording a sentence leaves the world pack's
//! fingerprint, and every run saved under it, as it was.

use std::collections::BTreeSet;
use std::path::Path;
use a2_content::{Content, TemplateDef};
use a2_content::telling::{Frame, TellingPack, Words};
use crate::{Error, Result, source::{self, Facet, SourceNode, check_fields, string, text}};

/// Words a sentence may name that no schema declares, because the world fills them from the
/// event itself: the place and reasons, a kind's first number, and the names that
/// leisure, lots, making and wounds put to what an event is about.
use a2_content::telling::EVENT_WORDS;

/// Templates the motive digests ask for by name, so that a pack lacking one is refused when it is compiled and not when a digest is
/// told. The words a digest uses for one trait, memory, fact or bond (`want-trait-<trait>`, `want-memory-<memory>`,
/// `want-belief-<fact>`, `motive-tie-<bond>`, `settled-<kind>`) are optional: a digest that lacks them says what it has the words for.
const MOTIVE_TEMPLATES: &[&str] = &[
    "motive-when-before-day", "motive-when-before-next-day", "motive-when-before-same-day",
    "motive-when-after-day", "motive-when-after-next-day", "motive-when-after-same-day",
    "motive-goal", "motive-chose-goal", "motive-plan-goal", "motive-held", "motive-chose", "motive-chose-though", "motive-plan", "motive-plan-though", "motive-because", "motive-because-though", "motive-acted", "motive-acted-though",
    "motive-asked", "motive-promised",
    "want-trait", "clause-trait-against", "clause-trait-for", "want-memory-sour", "want-memory-warm", "clause-memory-sour", "clause-memory-warm", "clause-trait", "clause-appeal",
    "want-appeal", "want-condition",
    "want-broken-no-show", "want-broken-goods-unavailable", "want-broken-insufficient-col", "want-broken-left-early",
    "alt-clear", "alt-close", "alt-held", "alt-tipped", "alt-career", "alt-promise-lost", "alt-promise-weighed",
    "opportunity-theft-unseen", "opportunity-theft-series", "opportunity-theft-seen", "opportunity-theft-seen-one", "opportunity-accused-short", "opportunity-accused-enough",
    "befell-doing", "motive-misjudged", "motive-misjudged-told",
];

/// Compiles the telling half of a content tree against the world pack compiled from the
/// same tree. Every kind of chronicle event has exactly one sentence, a sentence names only
/// what its kind records, and every offer's presentation template exists.
pub fn compile(tree: &Path, world: &Content) -> Result<TellingPack> {
    let (pack, audit) = read(tree, world)?;
    let problems = audit.problems(world);
    if !problems.is_empty() { return Err(Error::new(problems.join("\n"))); }
    Ok(pack)
}

/// The kinds whose sentences leave a field of their own event unspoken, each with the fields it
/// leaves out, one line apiece: the work still to do. `compile` accepts only the kinds the pack
/// marks `pending` and refuses the rest.
pub fn gaps(tree: &Path, world: &Content) -> Result<Vec<String>> {
    let (_, audit) = read(tree, world)?;
    Ok(audit.gap_lines(world))
}

/// What a sentence leaves unsaid of the kind's event, kind by kind, and which kinds the pack has
/// declared unfinished.
struct Audit {
    /// For each kind in id order, the roles and fields no wording of its sentence names and no
    /// `unsaid=` allowance covers.
    unspoken: Vec<Vec<String>>,
    pending: BTreeSet<usize>,
}

impl Audit {
    fn problems(&self, world: &Content) -> Vec<String> {
        let mut problems = Vec::new();
        for kind in &world.chronicle_kinds {
            let (left, listed) = (&self.unspoken[kind.id.index()], self.pending.contains(&kind.id.index()));
            if !left.is_empty() && !listed {
                problems.push(format!("sentence {} leaves unsaid {}; name each in the sentence or allow it with unsaid=\"{}\"", kind.name, left.join(", "), left.join(",")));
            }
            if left.is_empty() && listed {
                problems.push(format!("kind {} is told in full; delete its `pending` line", kind.name));
            }
            // Leaving the speaker of a claim for later would tell the claim as the act meanwhile.
            let speakers = a2_content::runtime::ChronicleName::parse(&kind.name).map_or(&[][..], a2_content::runtime::ChronicleName::claim_speakers);
            if let Some(silent) = left.iter().find(|name| speakers.contains(&name.as_str())) {
                problems.push(format!("kind {} records a claim: its sentence says who holds it and who said so, and may not leave {silent} unsaid", kind.name));
            }
        }
        problems
    }

    fn gap_lines(&self, world: &Content) -> Vec<String> {
        world.chronicle_kinds.iter().filter(|kind| !self.unspoken[kind.id.index()].is_empty() || self.pending.contains(&kind.id.index()))
            .map(|kind| {
                let (left, listed) = (&self.unspoken[kind.id.index()], self.pending.contains(&kind.id.index()));
                match (left.is_empty(), listed) {
                    (true, _) => format!("{}: told in full; delete its `pending` line", kind.name),
                    (false, true) => format!("{}: leaves unsaid {}", kind.name, left.join(", ")),
                    (false, false) => format!("{}: leaves unsaid {} (not marked pending: compile refuses it)", kind.name, left.join(", ")),
                }
            }).collect()
    }
}

fn read(tree: &Path, world: &Content) -> Result<(TellingPack, Audit)> {
    let nodes: Vec<SourceNode> = source::read_facet(tree, Facet::Telling)?.into_iter().flat_map(|file| file.nodes).collect();
    let mut templates: Vec<TemplateDef> = Vec::new();
    let mut sentences: Vec<Option<String>> = vec![None; world.chronicle_kinds.len()];
    let mut problems: Vec<String> = Vec::new();
    let mut stakes_of: Vec<u16> = vec![0; world.chronicle_kinds.len()];
    let mut families_of: Vec<String> = vec![String::new(); world.chronicle_kinds.len()];
    let mut frames_of: Vec<Option<Frame>> = vec![None; world.chronicle_kinds.len()];
    let mut unsaid_of: Vec<Vec<String>> = vec![Vec::new(); world.chronicle_kinds.len()];
    let mut pending: BTreeSet<usize> = BTreeSet::new();
    let mut wordings: Vec<Vec<String>> = vec![Vec::new(); world.chronicle_kinds.len()];
    for source in &nodes {
        match source.category() {
            "pending" => {
                check_fields(source, &source.node, &[], &[])?;
                let name = source.name()?;
                let kind = world.chronicle_kinds.iter().find(|kind| kind.name == name).ok_or_else(|| source.error(format!("no chronicle kind {name}")))?;
                if !pending.insert(kind.id.index()) { return Err(source.error(format!("kind {name} is pending twice"))); }
            }
            "template" => {
                check_fields(source, &source.node, &["text", "many"], &[])?;
                let name = source.name()?;
                if templates.iter().any(|known| known.name == name) { return Err(source.error(format!("template {name} is declared twice"))); }
                let said = text(&source.node, "text").filter(|said| !said.is_empty()).ok_or_else(|| source.error("a template has nonempty text"))?;
                if let Some(fault) = a2_content::telling::impression_words_fault(name, &said) { return Err(source.error(fault)); }
                templates.push(TemplateDef { name: name.to_owned(), text: said, many: text(&source.node, "many") });
            }
            "sentence" => {
                check_fields(source, &source.node, &[], &["stakes", "family", "unsaid", "frame"])?;
                let name = source.name()?;
                let said = string(&source.node, 1).filter(|said| !said.is_empty()).ok_or_else(|| source.error("a sentence is nonempty text"))?;
                let kind = world.chronicle_kinds.iter().find(|kind| kind.name == name).ok_or_else(|| source.error(format!("no chronicle kind {name}")))?;
                if sentences[kind.id.index()].replace(said.to_owned()).is_some() { return Err(source.error(format!("kind {name} has two sentences"))); }
                if let Some(stakes) = source.node.prop("stakes") {
                    stakes_of[kind.id.index()] = stakes.as_integer().and_then(|points| u16::try_from(points).ok()).ok_or_else(|| source.error("stakes are whole points from 0 to 65535"))?;
                }
                wordings[kind.id.index()].push(said.to_owned());
                if let Some(unsaid) = source.node.prop("unsaid") {
                    let names = unsaid.as_string().filter(|names| !names.is_empty()).ok_or_else(|| source.error("unsaid names the roles and fields left out, separated by commas"))?;
                    for left_out in names.split(',') {
                        if !kind.schema.roles.iter().map(|role| role.name.as_str()).chain(kind.schema.fields.iter().map(|field| field.name.as_str())).any(|known| known == left_out) {
                            return Err(source.error(format!("unsaid names {left_out}, which kind {name} does not record")));
                        }
                        if a2_content::runtime::ChronicleName::parse(name).is_some_and(|native| native.claim_speakers().contains(&left_out)) {
                            return Err(source.error(format!("kind {name} records a claim: its sentence says who holds it and who said so, and may not leave {left_out} unsaid")));
                        }
                        unsaid_of[kind.id.index()].push(left_out.to_owned());
                    }
                }
                if let Some(frame) = source.node.prop("frame") {
                    let frame = frame.as_string().and_then(Frame::parse).ok_or_else(|| source.error(format!("a frame is one of {}", Frame::ALL.map(Frame::name).join(", "))))?;
                    frames_of[kind.id.index()] = Some(frame);
                }
                if let Some(family) = source.node.prop("family") {
                    families_of[kind.id.index()] = family.as_string().filter(|family| !family.is_empty()).ok_or_else(|| source.error("a family is a nonempty name"))?.to_owned();
                }
                if let Err(error) = check_tokens(source, name, said, kind) { problems.push(error.to_string()); }
            }
            other => return Err(source.error(format!("unknown telling declaration `{other}`"))),
        }
    }
    if !problems.is_empty() { return Err(Error::new(problems.join("\n"))); }
    let unspoken = world.chronicle_kinds.iter().map(|kind| unspoken(kind, &wordings[kind.id.index()], &unsaid_of[kind.id.index()])).collect();
    let mut told = Vec::with_capacity(sentences.len());
    for (kind, said) in world.chronicle_kinds.iter().zip(sentences) {
        told.push(said.ok_or_else(|| Error::new(format!("chronicle kind {} has no sentence; every kind is told in words", kind.name)))?);
    }
    // A reason is said in a clause that counted for a choice and one that counted against it, for every consideration there is.
    for consideration in &world.considerations {
        for name in [format!("reason-{}", consideration.name), format!("reason-{}-against", consideration.name)] {
            if !templates.iter().any(|template| template.name == name) { return Err(Error::new(format!("the telling pack has no template {name}: consideration {} must be said both ways", consideration.name))); }
        }
    }
    // A chapter is titled for the people of the roles its title names in the lead event, so a title for a kind may name only that kind's roles.
    for template in &templates {
        let Some(titled) = template.name.strip_prefix("thread-title-").filter(|titled| *titled != "other") else { continue };
        // A kind's title may have variants for what the record shows of the scene (`-many` for a scene with several people in the role,
        // `-field` and `-alone` for a boss that bars only its own ground and for one person alone), so the kind is the longest name it begins with.
        let kind = world.chronicle_kinds.iter().filter(|kind| titled == kind.name || titled.strip_prefix(kind.name.as_str()).is_some_and(|rest| rest.starts_with('-'))).max_by_key(|kind| kind.name.len())
            .ok_or_else(|| Error::new(format!("template {} is the title of no chronicle kind", template.name)))?;
        for token in template.text.split('{').skip(1).filter_map(|rest| rest.split_once('}').map(|(token, _)| token)) {
            if !kind.schema.roles.iter().any(|role| role.name == token) { return Err(Error::new(format!("title {} names {{{token}}}, which is no role of kind {}", template.name, kind.name))); }
        }
    }
    // What an event refers to by id is told in templates of its own: a promise by its terms, a fact by what it is of, and a goal and a career in English.
    for (name, allowed) in referred_templates(world) {
        let template = templates.iter().find(|template| template.name == name).ok_or_else(|| Error::new(format!("the telling pack has no template {name}, which tells what an event refers to by id")))?;
        for token in spoken_names(&template.text) {
            if !allowed.contains(&token) { return Err(Error::new(format!("template {name} names {{{token}}}, which it is not given; it may name {allowed:?}"))); }
        }
    }
    for required in a2_content::telling::REQUIRED_TEMPLATES { if !templates.iter().any(|template| template.name == *required) { return Err(Error::new(format!("the telling pack has no template {required}, which a teller asks for"))); } }
    for required in MOTIVE_TEMPLATES { if !templates.iter().any(|template| template.name == *required) { return Err(Error::new(format!("the telling pack has no template {required}, which a motive digest asks for"))); } }
    for storylet in world.storylets.iter().filter(|def| !world.is_retired(def.id)) {
        if !templates.iter().any(|template| template.name == storylet.present) { return Err(Error::new(format!("storylet {} presents itself as {}, which is no template", storylet.name, storylet.present))); }
    }
    // Every kind says how its events come of their actor, so that a digest never explains one by a cause it does not have.
    let missing: Vec<&str> = world.chronicle_kinds.iter().filter(|kind| frames_of[kind.id.index()].is_none()).map(|kind| kind.name.as_str()).collect();
    if !missing.is_empty() { return Err(Error::new(format!("chronicle kinds with no frame (frame=\"chose|acted|answered|reacted|befell|settled\" on the sentence): {}", missing.join(", ")))); }
    let frames: Vec<Frame> = frames_of.into_iter().map(|frame| frame.expect("checked")).collect();
    let pack = TellingPack::new(world.fingerprint(), Words { templates, sentences: told, stakes: stakes_of, families: families_of, frames });
    Ok((pack, Audit { unspoken, pending }))
}

/// The templates a world's ids are told in, each with the tokens it may name: a promise for each
/// kind of proposal, a fact for each kind of fact, a goal and a career.
fn referred_templates(world: &Content) -> Vec<(String, &'static [&'static str])> {
    let mut named: Vec<(String, &'static [&'static str])> = Vec::new();
    for (kind, tokens) in a2_content::telling::PROMISE_TERMS { named.push((format!("promise-{kind}"), tokens)); }
    for fact in &world.facts { named.push((format!("fact-{}", fact.name), &a2_content::telling::FACT_TERMS[..fact.args.len()])); }
    for goal in &world.goals { named.push((format!("goal-{}", goal.name), &[])); }
    for career in &world.careers { named.push((format!("career-{}", career.name), &[])); }
    // What a nerve gave way to is a plain thing a person is left with, and what a drunk person let slip is a kind of fact said in words.
    for entry in &world.nerve_entries { named.push((format!("nerve-entry-{}", entry.name), &[])); }
    for fact in &world.facts { named.push((format!("secret-{}", fact.name), &[])); }
    named
}

/// The roles and fields of a kind that some wording of its sentence leaves unsaid, other than
/// those the sentence allows to stay unsaid. A reader of the page is told everything the event
/// recorded, or the pack says why not.
fn unspoken(kind: &a2_content::ChronicleKindDef, wordings: &[String], allowed: &[String]) -> Vec<String> {
    use a2_content::ChronicleFieldSlot as Slot;
    // The words other than a field's own name that say it: the world fills these from the event's
    // first number or its item.
    let says_item = |token: &str| matches!(token, "item" | "held" | "made");
    let says_value = |token: &str| EVENT_WORDS.contains(&token) && !matches!(token, "loc" | "reasons") && !says_item(token);
    let mut left: Vec<String> = Vec::new();
    for said in wordings {
        let spoken = spoken_names(said);
        let roles = kind.schema.roles.iter().map(|role| (role.name.as_str(), None));
        let fields = kind.schema.fields.iter().map(|field| (field.name.as_str(), Some(field.slot)));
        for (name, slot) in roles.chain(fields) {
            let by_another_word = spoken.iter().any(|token| match slot {
                Some(Slot::Value) => says_value(token),
                Some(Slot::Item | Slot::ItemKind) => says_item(token),
                // A laying-down's weather and a batch's fault are told in the words the world builds from the second number.
                Some(Slot::Second) => matches!(*token, "vintage" | "fault"),
                _ => false,
            });
            // An item field also records its kind (`piece-kind`); saying the piece says the kind.
            let by_its_piece = name.strip_suffix("-kind").is_some_and(|piece| spoken.contains(piece));
            if !spoken.contains(name) && !by_its_piece && !by_another_word && !allowed.iter().any(|left_out| left_out == name) && !left.iter().any(|known| known == name) { left.push(name.to_owned()); }
        }
    }
    left
}

/// The names a sentence's tokens refer to: plain tokens, and the field a conditional or counted
/// clause is about.
fn spoken_names(said: &str) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    let mut rest = said;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(end) = after.find(['{', '}']) else { break };
        let token = &after[..end];
        // A clause kept for the want of a field says nothing of it.
        if !token.starts_with('!') {
            names.insert(match token.strip_prefix(['?', '#', '<', '>', '+']) { Some(clause) => a2_content::telling::clause_name(clause), None => token });
        }
        rest = &after[end..];
    }
    names
}

/// A sentence's `{tokens}` are the kind's roles and fields, the counted and optional forms
/// of those fields, and the few words every event can say. A clause holds tokens of its own,
/// so each token is read up to the next brace of either kind.
fn check_tokens(source: &SourceNode, name: &str, said: &str, kind: &a2_content::ChronicleKindDef) -> Result<()> {
    let known: BTreeSet<&str> = kind.schema.roles.iter().map(|role| role.name.as_str())
        .chain(kind.schema.fields.iter().map(|field| field.name.as_str()))
        .chain(EVENT_WORDS.iter().copied()).collect();
    let mut rest = said;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let end = after.find(['{', '}']).ok_or_else(|| source.error(format!("sentence {name} has an unclosed brace")))?;
        let token = &after[..end];
        let token = match token.strip_prefix(['?', '#', '!', '<', '>', '+']) { Some(clause) => a2_content::telling::clause_name(clause), None => token };
        if !known.contains(token) { return Err(source.error(format!("sentence {name} names {{{token}}}, which kind {name} does not record"))); }
        rest = &after[end..];
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content") }

    /// A plain directory holding one telling file, which is all one pack's.
    fn only(name: &str, text: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("a2-telling-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("words.kdl"), text).unwrap();
        dir
    }

    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let path = entry.unwrap().path();
            let target = to.join(path.file_name().unwrap());
            if path.is_dir() { copy(&path, &target); } else { std::fs::copy(&path, &target).unwrap(); }
        }
    }

    #[test]
    fn the_shipped_tree_tells_every_kind_and_every_offer() {
        let world = crate::compile(&shipped()).unwrap();
        let pack = compile(&shipped(), &world).unwrap();
        assert_eq!(pack.words.sentences.len(), world.chronicle_kinds.len());
        assert!(pack.words.sentences.iter().all(|said| !said.is_empty()));
        assert!(world.storylets.iter().all(|storylet| pack.template(&storylet.present).is_some()));
        assert!(pack.check_world(&world.fingerprint()).is_ok());
    }

    /// A kind with several wordings tells them as templates that a reading chooses from the record (who fell, who was refused, how
    /// the trap hurt); a numbered `sentence "kind-2"` would be chosen by the event's number, which tells nothing about it.
    #[test]
    fn a_numbered_wording_of_a_kind_is_refused() {
        let world = crate::compile(&shipped()).unwrap();
        let numbered = every(&world, "none", None, "sentence \"death-2\" \"{who} was lost at {loc}.\" frame=\"befell\"\n");
        let refused = compile(&only("numbered", &numbered), &world).unwrap_err().to_string();
        assert!(refused.contains("no chronicle kind death-2"), "{refused}");
    }

    /// A whole telling file in which every kind names everything it records, except as `death` and
    /// `extra` say otherwise; `extra` is appended as it stands.
    fn every(world: &Content, except: &str, death: Option<&str>, extra: &str) -> String {
        let mut text = String::from("pack \"telling\"\n");
        for kind in world.chronicle_kinds.iter().filter(|kind| kind.name != except) {
            let said = match (kind.name.as_str(), death) {
                ("death", Some(death)) => death.to_owned(),
                _ => {
                    let names = kind.schema.roles.iter().map(|role| &role.name).chain(kind.schema.fields.iter().map(|field| &field.name));
                    format!("Something happened at {{loc}}{}.", names.map(|name| format!(" {{{name}}}")).collect::<String>())
                }
            };
            text.push_str(&format!("sentence {:?} {:?} frame=\"befell\"\n", kind.name, said));
        }
        for storylet in &world.storylets { text.push_str(&format!("template {:?} {{ text \"offer\" }}\n", storylet.present)); }
        // The words for an impression's reason are held to a shape of their own.
        let words = |name: &str| a2_content::telling::IMPRESSION_WORDS.iter().find(|(known, _)| *known == name).map_or_else(|| "words".to_owned(), |(_, opening)| format!("{opening}{{other}} to be {{impression}}"));
        for name in a2_content::telling::REQUIRED_TEMPLATES.iter().chain(MOTIVE_TEMPLATES) { text.push_str(&format!("template {name:?} {{ text {:?} }}\n", words(name))); }
        for (name, _) in referred_templates(world) { text.push_str(&format!("template {name:?} {{ text \"words\" }}\n")); }
        for consideration in &world.considerations { for name in [format!("reason-{}", consideration.name), format!("reason-{}-against", consideration.name)] { text.push_str(&format!("template {name:?} {{ text \"words\" }}\n")); } }
        text.push_str(extra);
        text
    }

    #[test]
    fn a_kind_without_a_sentence_or_with_a_stray_token_is_refused() {
        let world = crate::compile(&shipped()).unwrap();
        let missing = compile(&only("missing", &every(&world, "death", Some("unused"), "")), &world).unwrap_err().to_string();
        assert!(missing.contains("death") && missing.contains("no sentence"), "{missing}");
        let stray = compile(&only("stray", &every(&world, "none", Some("{who} died of {nothing}."), "")), &world).unwrap_err().to_string();
        assert!(stray.contains("{nothing}") && stray.contains("death"), "{stray}");
        compile(&only("fine", &every(&world, "none", None, "")), &world).unwrap();
    }

    #[test]
    fn a_kind_without_a_frame_or_with_an_unknown_one_is_refused() {
        let world = crate::compile(&shipped()).unwrap();
        let whole = every(&world, "none", None, "");
        let bare = whole.replacen(" frame=\"befell\"", "", 1);
        let refused = compile(&only("frameless", &bare), &world).unwrap_err().to_string();
        assert!(refused.contains("no frame") && refused.contains(&world.chronicle_kinds[0].name), "{refused}");
        let unknown = whole.replacen("frame=\"befell\"", "frame=\"wondered\"", 1);
        let refused = compile(&only("frame-unknown", &unknown), &world).unwrap_err().to_string();
        assert!(refused.contains("a frame is one of chose, acted, answered, reacted, befell, settled"), "{refused}");
        let pack = compile(&only("frames", &whole), &world).unwrap();
        assert_eq!(pack.frame(world.chronicle_kinds[0].id), Some(Frame::Befell));
    }

    #[test]
    fn a_sentence_that_leaves_a_recorded_field_unsaid_is_refused_unless_it_allows_it_or_is_pending() {
        let world = crate::compile(&shipped()).unwrap();
        let brief = "{who} died at {loc}.";
        let refused = compile(&only("unsaid", &every(&world, "none", Some(brief), "")), &world).unwrap_err().to_string();
        assert!(refused.contains("sentence death leaves unsaid") && refused.contains("cause"), "{refused}");
        // A kind listed as pending is accepted and is listed by `gaps`.
        let pending = every(&world, "none", Some(brief), "pending \"death\"\n");
        compile(&only("pending", &pending), &world).unwrap();
        let listed = gaps(&only("listed", &pending), &world).unwrap();
        assert!(listed.iter().any(|line| line.starts_with("death: leaves unsaid") && line.contains("cause")), "{listed:?}");
        // Allowing exactly the fields it leaves out is accepted, and a pending line is then stale.
        let death = world.chronicle_kinds.iter().find(|kind| kind.name == "death").unwrap();
        let left_out: Vec<&str> = death.schema.roles.iter().map(|role| role.name.as_str()).chain(death.schema.fields.iter().map(|field| field.name.as_str())).filter(|name| *name != "who").collect();
        let allowed = every(&world, "death", None, &format!("sentence \"death\" {brief:?} unsaid={:?} frame=\"befell\"\n", left_out.join(",")));
        compile(&only("allowed", &allowed), &world).unwrap();
        let stale = compile(&only("stale", &format!("{allowed}pending \"death\"\n")), &world).unwrap_err().to_string();
        assert!(stale.contains("death") && stale.contains("delete its `pending` line"), "{stale}");
        let unknown = compile(&only("unknown", &every(&world, "death", None, "sentence \"death\" \"{who} died.\" unsaid=\"nothing\" frame=\"befell\"\n")), &world).unwrap_err().to_string();
        assert!(unknown.contains("unsaid names nothing"), "{unknown}");
    }

    #[test]
    fn a_chapter_title_naming_a_role_its_kind_does_not_have_is_refused() {
        let root = std::env::temp_dir().join(format!("a2-telling-title-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        copy(&shipped(), &root);
        let world = crate::compile(&root).unwrap();
        let file = root.join("rules/telling/threads.kdl");
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, text.replacen("\"The loss of {who}\"", "\"The loss of {survivor}\"", 1)).unwrap();
        let refused = compile(&root, &world).unwrap_err().to_string();
        assert!(refused.contains("thread-title-death") && refused.contains("{survivor}"), "{refused}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_an_event_refers_to_by_id_must_be_told_in_tokens_it_is_given() {
        let world = crate::compile(&shipped()).unwrap();
        let whole = every(&world, "none", None, "");
        // A promise template may name only what its proposal holds.
        let stray = whole.replacen("template \"promise-meet\" { text \"words\" }", "template \"promise-meet\" { text \"a meeting with {whom}\" }", 1);
        let refused = compile(&only("promise-stray", &stray), &world).unwrap_err().to_string();
        assert!(refused.contains("promise-meet") && refused.contains("{whom}"), "{refused}");
        // Every kind of fact, goal and career has its words.
        let first_fact = format!("template \"fact-{}\" {{ text \"words\" }}\n", world.facts[0].name);
        assert!(whole.contains(&first_fact));
        let refused = compile(&only("fact-missing", &whole.replacen(&first_fact, "", 1)), &world).unwrap_err().to_string();
        assert!(refused.contains(&format!("fact-{}", world.facts[0].name)), "{refused}");
        let refused = compile(&only("fact-stray", &whole.replacen(&first_fact, &format!("template \"fact-{}\" {{ text \"{{b}}\" }}\n", world.facts[0].name), 1)), &world);
        assert_eq!(world.facts[0].args.len() == 1, refused.is_err(), "the second argument is named only where the fact has one");
    }

    #[test]
    fn rewording_a_sentence_leaves_the_world_pack_as_it_was() {
        let root = std::env::temp_dir().join(format!("a2-telling-reword-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        copy(&shipped(), &root);
        let before = crate::compile(&root).unwrap();
        let told_before = compile(&root, &before).unwrap();
        let file = root.join("rules/telling/chronicle.kdl");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("sentence \"death\""));
        std::fs::write(&file, text.replacen("sentence \"death\" \"", "sentence \"death\" \"By morning, ", 1)).unwrap();
        let after = crate::compile(&root).unwrap();
        let told_after = compile(&root, &after).unwrap();
        assert_eq!(before.fingerprint(), after.fingerprint(), "a reworded sentence is not a different world");
        assert_ne!(told_before.fingerprint(), told_after.fingerprint());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_sentence_for_a_learned_incident_says_who_holds_it_and_who_said_so_and_cannot_leave_them_unsaid() {
        let world = crate::compile(&shipped()).unwrap();
        let kind = world.chronicle_kinds.iter().find(|kind| kind.name == "incident-learned").expect("the pack has the kind");
        assert_eq!(a2_content::runtime::ChronicleName::IncidentLearned.claim_speakers(), ["holder", "teller"]);
        // As shipped it names both, and the act only as what is said of its doer.
        let told = compile(&shipped(), &world).unwrap();
        let said = told.sentence(kind.id).expect("the kind has a sentence");
        assert!(said.contains("{holder}") && said.contains("{teller}") && said.contains("{doer}") && said.contains("{incident}"), "{said}");
        let (_, audit) = read(&shipped(), &world).unwrap();
        assert!(audit.unspoken[kind.id.index()].is_empty() && !audit.pending.contains(&kind.id.index()));
        // A sentence that tells the claim as the act is refused whether it allows the gap or puts it off.
        for left_out in ["holder", "teller"] {
            let rest: Vec<&str> = ["holder", "teller"].into_iter().filter(|name| *name != left_out).collect();
            let bare = format!("{{doer}} did {{incident}} to {{target}} at {{loc}}, {{hops}} {{{}}}.", rest[0]);
            let allowed = every(&world, "incident-learned", None, &format!("sentence \"incident-learned\" {bare:?} unsaid={left_out:?} frame=\"befell\"\n"));
            let refused = compile(&only(&format!("claim-unsaid-{left_out}"), &allowed), &world).unwrap_err().to_string();
            assert!(refused.contains(&format!("kind incident-learned records a claim: its sentence says who holds it and who said so, and may not leave {left_out} unsaid")), "{refused}");
            let put_off = every(&world, "incident-learned", None, &format!("sentence \"incident-learned\" {bare:?} frame=\"befell\"\npending \"incident-learned\"\n"));
            let refused = compile(&only(&format!("claim-pending-{left_out}"), &put_off), &world).unwrap_err().to_string();
            assert!(refused.contains("records a claim") && refused.contains(left_out), "{refused}");
        }
        // Other kinds may still leave a person unsaid.
        let death = world.chronicle_kinds.iter().find(|kind| kind.name == "conversation").unwrap();
        assert!(a2_content::runtime::ChronicleName::parse(&death.name).unwrap().claim_speakers().is_empty());
    }

    #[test]
    fn the_words_for_an_impressions_reason_say_what_the_holder_held_and_cannot_tell_it_as_the_others_doing() {
        let world = crate::compile(&shipped()).unwrap();
        let told = compile(&shipped(), &world).unwrap();
        // As shipped, both say that the holder held the other to be what the impression says.
        for (name, opening) in a2_content::telling::IMPRESSION_WORDS {
            let said = &told.template(name).unwrap_or_else(|| panic!("the pack has {name}")).text;
            assert!(said.starts_with(&format!("{opening}{{other}}")) && said.contains("{impression}"), "{name}: {said}");
            assert_eq!(a2_content::telling::impression_words_fault(name, said), None);
        }
        // What every shipped impression says reads as the holder's own reading, in the holder's "they" and "them".
        assert!(!world.impressions.is_empty());
        for impression in &world.impressions { assert!(impression.says.starts_with("someone "), "{}: {}", impression.name, impression.says); }
        // Words that tell the reading as the other's doing, or leave the holder or the other out, are refused.
        let file = "rules/telling/reasons.kdl";
        let shipped_text = std::fs::read_to_string(shipped().join(file)).unwrap();
        let line = "template \"reason-impression\" { text \"they held {other} to be {impression}\" }";
        assert!(shipped_text.contains(line));
        for (at, wrong) in ["{other} was {impression}", "they knew {other} had done it: {impression}", "they held to {impression}", "they held {other} in low regard"].into_iter().enumerate() {
            let root = std::env::temp_dir().join(format!("a2-telling-impression-{}-{at}", std::process::id()));
            copy(&shipped(), &root);
            std::fs::write(root.join(file), shipped_text.replace(line, &format!("template \"reason-impression\" {{ text {wrong:?} }}"))).unwrap();
            let refused = compile(&root, &world).unwrap_err().to_string();
            std::fs::remove_dir_all(&root).unwrap();
            assert!(refused.contains("template reason-impression says what its holder holds, never what the other did"), "{wrong}: {refused}");
        }
        assert!(a2_content::telling::impression_words_fault("want-impression", "had been wronged by {other}: {impression}").is_some());
        assert_eq!(a2_content::telling::impression_words_fault("reason-memory", "anything at all"), None);
        assert!(a2_content::telling::REQUIRED_TEMPLATES.contains(&a2_content::telling::IMPRESSION_REASON));
    }

    #[test]
    fn the_words_for_a_vintage_and_a_fault_say_the_second_number_they_are_built_from() {
        let world = crate::compile(&shipped()).unwrap();
        let (_, audit) = read(&shipped(), &world).unwrap();
        for name in ["vintage-laid", "batch-spoiled"] {
            let kind = world.chronicle_kinds.iter().find(|kind| kind.name == name).expect("the pack has the kind");
            assert!(audit.unspoken[kind.id.index()].is_empty(), "{name} leaves {:?} unsaid", audit.unspoken[kind.id.index()]);
        }
    }
}

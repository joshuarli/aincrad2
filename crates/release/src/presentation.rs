//! Checks decoded presentation data before any renderer can index its tables.
use std::collections::BTreeSet;
use a2_battle::BattlePack;
use a2_battle::record::EVENT_KEYS;
use a2_battle_text::pack::*;
use a2_battle_text::storylet::{Pattern, Require, RoleSource, MAX_ROLES, anchor_slots};
use a2_content::Content;
use a2_content::codex::{CodexPack, Eaten, Recipe};
use a2_content::telling::TellingPack;
use a2_story::StoryPack;

pub(crate) fn validate_presentation(world: &Content, battle: &BattlePack, narration: &NarrationPack, story: &StoryPack, codex: &CodexPack, telling: &TellingPack) -> Result<(), String> {
    if narration.battle != battle.fingerprint() { return Err("narration battle fingerprint mismatch".into()); }
    let fingerprint = world.fingerprint();
    story.check_world(&fingerprint).map_err(|error| error.to_string())?;
    codex.check_world(&fingerprint).map_err(|error| error.to_string())?;
    telling.check_world(&fingerprint).map_err(|error| error.to_string())?;
    story.program().map_err(|error| format!("story program: {error}"))?;
    validate_narration(battle, narration)?;
    validate_codex(world, codex)?;
    validate_telling(world, telling)
}

fn index(label: &str, id: usize, len: usize) -> Result<(), String> {
    if id < len { Ok(()) } else { Err(format!("{label}: id {id} is outside table of length {len}")) }
}
fn unique<'a>(label: &str, names: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for name in names { if name.is_empty() || !seen.insert(name) { return Err(format!("{label}: empty or duplicate name {name:?}")); } }
    Ok(())
}
fn sorted_ids(label: &str, ids: impl IntoIterator<Item = usize>, len: usize) -> Result<(), String> {
    let mut previous = None;
    for id in ids {
        index(label, id, len)?;
        if previous.is_some_and(|prior| prior >= id) { return Err(format!("{label}: ids must be sorted and unique")); }
        previous = Some(id);
    }
    Ok(())
}

fn pattern(battle: &BattlePack, pattern: Pattern) -> Result<(), String> {
    index("narration event kind", usize::from(pattern.kind), EVENT_KEYS.len())?;
    if pattern.qualifier.is_some_and(|qualifier| qualifier.kind() != EVENT_KEYS[usize::from(pattern.kind)]) { return Err("narration qualifier does not apply to event kind".into()); }
    if let Some(tag) = pattern.tagged { index("narration pattern tag", tag.index(), battle.tags.len())?; }
    Ok(())
}

const COMPOSED_KEYS: &[&str] = &["fight-shape", "reaction", "exchange-run", "toll", "meanwhile", "held", "recall-saved-by", "recall-friend", "recall-maker", "recall-mender", "recall-scarred", "recall-wound", "recall-survivor"];

fn validate_narration(battle: &BattlePack, text: &NarrationPack) -> Result<(), String> {
    if text.weights.len() != KINDS || text.weights.iter().any(|weight| !(0..=1000).contains(weight)) || !(0..=1000).contains(&text.line_threshold) || !(0..=1000).contains(&text.promote_threshold) { return Err("narration weights/thresholds must cover all event kinds on the 0..=1000 scale".into()); }
    if text.keys.len() > usize::from(u16::MAX) + 1 || text.storylets.len() > usize::from(u16::MAX) + 1 { return Err("narration key/storylet table exceeds u16 identity space".into()); }
    unique("narration keys", text.keys.iter().map(String::as_str))?;
    unique("narration storylets", text.storylets.iter().map(|def| def.name.as_str()))?;
    unique("narration verbs", text.verbs.iter().map(|def| def.name.as_str()))?;
    for tag in [text.ranks.basic, text.ranks.skill, text.ranks.heavy, text.ranks.ultimate].into_iter().flatten() { index("narration rank tag", tag.index(), battle.tags.len())?; }
    let mut terms = BTreeSet::new();
    for term in &text.terms {
        if !terms.insert((term.kind, term.id)) { return Err("narration duplicate term".into()); }
        let len = match term.kind {
            TermKind::Part => battle.tags.len(), TermKind::Equipment => battle.equipment.len(), TermKind::Ability => battle.abilities.len(), TermKind::Species => battle.species.len(), TermKind::Status => battle.statuses.len(), TermKind::Wound => battle.wounds.len(), TermKind::Channel => battle.channels.len(), TermKind::Cue => battle.cues.len(), TermKind::Family => battle.families.len(), TermKind::Gauge => battle.gauges.len(), TermKind::Fact => battle.facts.len(), TermKind::Item => battle.items.len(), TermKind::Degree => 4, TermKind::Guard => 2,
        };
        index("narration term", usize::from(term.id), len)?;
    }
    // Part words use the part's name tag, rather than its body-local position.
    for species in &battle.species { index("narration species body", species.body.index(), battle.bodies.len())?; }
    for body in &battle.bodies { for part in &body.parts { index("narration body part name tag", part.name_tag.index(), battle.tags.len())?; } }
    if text.verbs.is_empty() { return Err("narration needs a verb table".into()); }
    for verbs in &text.verbs {
        if verbs.tiers.iter().all(Vec::is_empty) { return Err("narration verb table needs a tier".into()); }
        for id in &verbs.families { index("narration verb family", id.index(), battle.families.len())?; }
        for id in &verbs.channels { index("narration verb channel", id.index(), battle.channels.len())?; }
        for id in &verbs.abilities { index("narration verb ability", id.index(), battle.abilities.len())?; }
    }
    for phrase in &text.phrases {
        index("narration phrase key", usize::from(phrase.key.0), text.keys.len())?;
        if phrase.texts.is_empty() || phrase.texts.iter().any(|template| template.pieces.is_empty()) { return Err("narration phrase needs nonempty templates".into()); }
        let key = &text.keys[usize::from(phrase.key.0)];
        if !EVENT_KEYS.contains(&key.as_str()) && !COMPOSED_KEYS.contains(&key.as_str()) && !CLAUSE_KEYS.contains(&key.as_str()) && !text.storylets.iter().any(|storylet| storylet.present == phrase.key) { return Err(format!("narration unknown phrase key {key}")); }
        for template in &phrase.texts {
            for piece in &template.pieces {
                if let Piece::Hole(hole) = piece {
                    if !offered(key, *hole) { return Err(format!("narration hole {hole:?} unavailable for {key}")); }
                    if let Hole::Person(role, _) = hole {
                        let available = match text.storylets.iter().find(|storylet| storylet.present == phrase.key) {
                            Some(storylet) => Role::SLOTS.iter().position(|slot| slot == role).is_some_and(|at| at < storylet.roles.len()),
                            None => roles(key).iter().any(|(_, offered)| offered == role),
                        };
                        if !available { return Err(format!("narration {key} names an unavailable person role")); }
                    }
                }
            }
        }
        for cond in &phrase.when {
            let reference = match *cond {
                Cond::Channel(id) => Some((id.index(), battle.channels.len())), Cond::Family(id) => Some((id.index(), battle.families.len())), Cond::AbilityTag(id) | Cond::PartTag(id) => Some((id.index(), battle.tags.len())), Cond::Ability(id) => Some((id.index(), battle.abilities.len())), Cond::Wound(id) => Some((id.index(), battle.wounds.len())), Cond::Status(id) => Some((id.index(), battle.statuses.len())), Cond::Species(id) => Some((id.index(), battle.species.len())),
                Cond::Severity(value) if value > 3 => return Err("narration severity exceeds grave".into()), _ => None,
            };
            if let Some((id, len)) = reference { index("narration phrase condition", id, len)?; }
        }
    }
    for (at, storylet) in text.storylets.iter().enumerate() {
        pattern(battle, storylet.anchor)?;
        index("narration storylet present", usize::from(storylet.present.0), text.keys.len())?;
        if storylet.roles.len() > MAX_ROLES || !(0..=1000).contains(&storylet.weight) { return Err("narration storylet exceeds role/weight limits".into()); }
        unique("narration storylet roles", storylet.roles.iter().map(|role| role.name.as_str()))?;
        for other in text.storylets.iter().filter(|other| other.present == storylet.present) {
            if !other.roles.iter().map(|role| &role.name).eq(storylet.roles.iter().map(|role| &role.name)) { return Err("narration shared present key has inconsistent casts".into()); }
        }
        let slots = anchor_slots(EVENT_KEYS[usize::from(storylet.anchor.kind)]);
        for (role_at, role) in storylet.roles.iter().enumerate() {
            match role.from {
                RoleSource::AllyOf(id) | RoleSource::EnemyOf(id) => index("narration earlier cast role", usize::from(id), role_at)?,
                RoleSource::EventActor if !slots[0] => return Err("narration anchor has no actor".into()),
                RoleSource::EventTarget if !slots[1] => return Err("narration anchor has no target".into()),
                RoleSource::EventOther if !slots[2] => return Err("narration anchor has no other".into()), _ => {},
            }
        }
        for required in &storylet.requires {
            let role = match *required {
                Require::FirstOfKind | Require::Degree(..) | Require::SwitchFinish(_) | Require::TurnsAtLeast(_) | Require::Shape(_) => None,
                Require::SameSide(a,b) | Require::DifferentSide(a,b) | Require::Distinct(a,b) | Require::Trailed(a,b,_) | Require::LargestLift(a,b) | Require::CoveredToEnd(a,b) => Some(a.max(b)),
                Require::Desperate(role) | Require::LastStanding(role) | Require::Outnumbered(role) | Require::OutOfFight(role) | Require::SideWon(role) | Require::SideLost(role) | Require::Surprised(role) | Require::HadDrop(role) | Require::NeverRecovered(role) | Require::FirstStrike(role) | Require::SustainedTurn(role) | Require::HeartenedBlow(role) | Require::WasExultant(role) | Require::CorneredReturned(role) | Require::NerveFirst(role) | Require::WasEndangered(role) | Require::Survived(role) | Require::Fell(role) | Require::Knew(role) | Require::Tagged(role, _) => Some(role),
            };
            if let Some(role) = role { index("narration required role", usize::from(role), storylet.roles.len())?; }
            if let Require::Tagged(_,tag) = required { index("narration required tag", tag.index(), battle.tags.len())?; }
        }
        for temporal in &storylet.temporal {
            pattern(battle, temporal.pattern)?;
            for role in [temporal.on, temporal.by].into_iter().flatten() { index("narration temporal role", usize::from(role), storylet.roles.len())?; }
        }
        for replaced in &storylet.supersedes {
            index("narration superseded storylet", usize::from(*replaced), text.storylets.len())?;
            if usize::from(*replaced) == at || text.storylets[usize::from(*replaced)].anchor.kind != storylet.anchor.kind { return Err("narration invalid superseded storylet".into()); }
        }
        if !fallback(text, storylet.present, |hole| match hole { Hole::Parties => true, Hole::Person(role,_) => Role::SLOTS.iter().position(|slot| *slot == role).is_some_and(|slot| slot < storylet.roles.len()), _ => false }) { return Err(format!("narration storylet {} has no cast-only fallback", storylet.name)); }
    }
    for key in EVENT_KEYS.iter().chain(COMPOSED_KEYS) {
        if !text.key(key).is_some_and(|id| fallback(text, id, |hole| guaranteed(key,hole))) { return Err(format!("narration {key} has no guaranteed fallback")); }
    }
    for key in ["attack-resolved"].into_iter().chain(CLAUSE_KEYS) {
        let owed = owed(key);
        for chosen in 0..1usize << owed.len() {
            let wanted: Vec<_> = owed.iter().enumerate().filter(|(bit,_)| chosen & (1 << bit) != 0).map(|(_,hole)| *hole).collect();
            if wanted.is_empty() && matches!(key,"sweep"|"left"|"spent") { continue; }
            if !text.key(key).is_some_and(|id| text.phrases.iter().filter(|phrase| phrase.key == id && phrase.when.is_empty()).flat_map(|phrase| &phrase.texts).any(|template| template.pieces.iter().all(|piece| match piece { Piece::Text(_) => true, Piece::Hole(hole) => wanted.contains(hole) || (!owed.contains(hole) && guaranteed(key,*hole)) }) && wanted.iter().all(|hole| template.pieces.contains(&Piece::Hole(*hole))))) { return Err(format!("narration {key} lacks owed-hole combination {chosen}")); }
        }
    }
    Ok(())
}
fn fallback(text: &NarrationPack, id: KeyId, accepts: impl Fn(Hole) -> bool) -> bool {
    text.phrases.iter().any(|phrase| phrase.key == id && phrase.when.is_empty() && phrase.texts.iter().any(|template| template.pieces.iter().all(|piece| match piece { Piece::Text(_) => true, Piece::Hole(hole) => accepts(*hole) })))
}

fn validate_codex(world: &Content, codex: &CodexPack) -> Result<(), String> {
    let lore = &codex.lore;
    sorted_ids("codex items", lore.items.iter().map(|(id,_)| id.index()), world.items.len())?;
    sorted_ids("codex places", lore.places.iter().map(|(id,_)| id.index()), world.locations.len())?;
    sorted_ids("codex creatures", lore.creatures.iter().map(|def| def.monster.index()), world.monsters.len())?;
    unique("codex fodder", lore.fodder.iter().map(|def| def.name.as_str()))?;
    let mut descriptions = BTreeSet::new();
    for description in lore.items.iter().map(|(_,text)| text).chain(lore.places.iter().map(|(_,text)| text)).chain(lore.fodder.iter().map(|def| &def.says)).chain(lore.creatures.iter().flat_map(|def| std::iter::once(&def.says).chain(def.sign.iter()))) {
        if description.trim().is_empty() || !descriptions.insert(description.trim()) { return Err("codex descriptions must be nonempty and unique".into()); }
    }
    for fodder in &lore.fodder {
        if world.items.iter().any(|def| def.name == fodder.name) || world.monsters.iter().any(|def| def.name == fodder.name) { return Err("codex fodder shadows world item or creature".into()); }
    }
    for creature in &lore.creatures {
        if creature.eats_nothing && !creature.eats.is_empty() { return Err("codex creature eats nothing and something".into()); }
        let mut previous = None;
        for prey in &creature.eats {
            if previous.is_some_and(|prior| prior >= *prey) { return Err("codex prey must be sorted and unique".into()); }
            previous = Some(*prey);
            match *prey {
                Eaten::Creature(id) => { index("codex prey creature", id.index(), world.monsters.len())?; if id == creature.monster { return Err("codex creature eats itself".into()); } },
                Eaten::Item(id) => index("codex prey item", id.index(), world.items.len())?,
                Eaten::Fodder(id) => index("codex prey fodder", usize::from(id), lore.fodder.len())?,
            }
        }
    }
    let icons = &lore.icons;
    if icons.shapes.len() > usize::from(u16::MAX) + 1 || icons.materials.len() > usize::from(u16::MAX) + 1 || lore.fodder.len() > usize::from(u16::MAX) + 1 { return Err("codex tables exceed u16 identity space".into()); }
    unique("codex icon materials", icons.materials.iter().map(|def| def.name.as_str()))?;
    unique("codex icon shapes", icons.shapes.iter().map(|def| def.name.as_str()))?;
    for shape in &icons.shapes { if shape.view == 0 || shape.slots & !7 != 0 || shape.markup.is_empty() { return Err("codex icon shape has invalid view, slots or empty markup".into()); } }
    sorted_ids("codex item icons", icons.items.iter().map(|(id,_)| id.index()), world.items.len())?;
    sorted_ids("codex creature icons", icons.creatures.iter().map(|(id,_)| id.index()), world.monsters.len())?;
    for recipe in icons.items.iter().map(|(_,recipe)| recipe).chain(icons.creatures.iter().map(|(_,recipe)| recipe)) { validate_recipe(recipe, icons)?; }
    Ok(())
}
fn validate_recipe(recipe: &Recipe, icons: &a2_content::codex::Icons) -> Result<(), String> {
    index("codex icon shape", usize::from(recipe.shape), icons.shapes.len())?;
    let shape = &icons.shapes[usize::from(recipe.shape)];
    for (at, material) in recipe.slots.iter().enumerate() {
        if material.is_some() != (shape.slots & (1 << at) != 0) { return Err("codex icon material slots do not match shape".into()); }
        if let Some(id) = material { index("codex icon material", usize::from(*id), icons.materials.len())?; }
    }
    Ok(())
}

// These are the event-derived words the sentence interpreter supplies in addition to schema fields.
const EVENT_WORDS: &[&str] = &["loc", "reasons", "value", "item", "injury", "fish", "trap", "room", "recipe", "gear-grade", "fare-grade", "trait", "thing", "made", "lot", "held", "finest", "finest-grade", "vintage", "fault"];
fn validate_telling(world: &Content, telling: &TellingPack) -> Result<(), String> {
    let words = &telling.words;
    let count = world.chronicle_kinds.len();
    if [words.sentences.len(), words.stakes.len(), words.families.len(), words.variants.len()].iter().any(|len| *len != count) { return Err("telling parallel tables must match chronicle kinds".into()); }
    unique("telling templates", words.templates.iter().map(|def| def.name.as_str()))?;
    if words.templates.iter().any(|def| def.text.is_empty()) { return Err("telling template has empty text".into()); }
    for kind in &world.chronicle_kinds {
        index("telling chronicle kind", kind.id.index(), count)?;
        let known: BTreeSet<_> = kind.schema.roles.iter().map(|role| role.name.as_str()).chain(kind.schema.fields.iter().map(|field| field.name.as_str())).chain(EVENT_WORDS.iter().copied()).collect();
        for said in std::iter::once(&words.sentences[kind.id.index()]).chain(&words.variants[kind.id.index()]) {
            if said.is_empty() { return Err(format!("telling {} has an empty sentence", kind.name)); }
            // Keep the interpreter's existing clause token contract; this is not a new grammar.
            let mut rest = said.as_str();
            while let Some(open) = rest.find('{') {
                let after = &rest[open + 1..];
                let end = after.find(['{','}']).ok_or_else(|| format!("telling {} has an unclosed brace",kind.name))?;
                let token = &after[..end];
                let token = match token.strip_prefix(['?','#']) { Some(clause) => clause.split([' ', ',']).next().unwrap_or(clause), None => token };
                if !known.contains(token) { return Err(format!("telling {} names unrecorded token {{{token}}}",kind.name)); }
                rest = &after[end..];
            }
        }
    }
    let required = |name: &str| -> Result<(), String> {
        if telling.template(name).is_some() { Ok(()) } else { Err(format!("telling missing required template {name}")) }
    };
    for name in a2_content::telling::REQUIRED_TEMPLATES { required(name)?; }
    for consideration in &world.considerations { required(&format!("reason-{}",consideration.name))?; required(&format!("reason-{}-against",consideration.name))?; }
    for storylet in world.storylets.iter().filter(|def| !world.is_retired(def.id)) { required(&storylet.present)?; }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{ItemKindId, MonsterId};
    use a2_content::codex::{CreatureLore, Icons, Lore, ShapeDef};

    #[test]
    fn pack_relationships_and_story_rebuild_are_checked() {
        let world = Content::empty("test");
        let battle = BattlePack::default();
        let mut narration = NarrationPack::default();
        let mut story = StoryPack { world_fingerprint: world.fingerprint(), definition: a2_story::ProgramDef::default() };
        let codex = CodexPack { world_fingerprint: world.fingerprint(), lore: Lore::default() };
        let telling = TellingPack { world_fingerprint: world.fingerprint(), ..TellingPack::default() };
        assert!(validate_presentation(&world,&battle,&narration,&story,&codex,&telling).unwrap_err().contains("narration battle fingerprint"));
        narration.battle = battle.fingerprint();
        story.world_fingerprint = [1;32];
        assert!(validate_presentation(&world,&battle,&narration,&story,&codex,&telling).unwrap_err().contains("story pack"));
        story.world_fingerprint = world.fingerprint();
        story.definition.domains = vec!["duplicate".into(),"duplicate".into()];
        assert!(validate_presentation(&world,&battle,&narration,&story,&codex,&telling).unwrap_err().contains("story program"));
    }

    #[test]
    fn malformed_codex_ids_fodder_and_icons_are_refused() {
        let mut world = Content::empty("test");
        let mut codex = CodexPack { world_fingerprint: world.fingerprint(), lore: Lore::default() };
        validate_codex(&world, &codex).unwrap();
        codex.lore.items.push((ItemKindId(0), "item".into()));
        assert!(validate_codex(&world, &codex).unwrap_err().contains("codex items"));
        codex.lore.items.clear();
        codex.lore.creatures.push(CreatureLore { monster: MonsterId(0), says: "creature".into(), sign: None, eats: vec![Eaten::Fodder(0)], eats_nothing: false });
        assert!(validate_codex(&world, &codex).is_err());
        world.monsters.push(a2_content::MonsterDef { id: MonsterId(0), name: "creature".into(), level: 1, col_min: 0, col_max: 0, drops: Vec::new() });
        assert!(validate_codex(&world, &codex).unwrap_err().contains("prey fodder"));
        codex.lore.creatures[0].eats.clear();
        validate_codex(&world, &codex).unwrap();
        codex.lore.creatures[0].eats.push(Eaten::Creature(MonsterId(0)));
        assert!(validate_codex(&world, &codex).unwrap_err().contains("eats itself"));
        let icons = Icons { shapes: vec![ShapeDef { name: "shape".into(), view: 16, slots: 1, markup: "<path/>".into() }], ..Icons::default() };
        assert!(validate_recipe(&Recipe { shape: 0, slots: [None;3] }, &icons).unwrap_err().contains("slots"));
        assert!(validate_recipe(&Recipe { shape: 0, slots: [Some(0),None,None] }, &icons).unwrap_err().contains("material"));
        assert!(validate_recipe(&Recipe { shape: 1, slots: [None;3] }, &icons).unwrap_err().contains("shape"));
    }

    #[test]
    fn sorted_lookup_contract_rejects_duplicates_and_descending_ids() {
        sorted_ids("table", [0,2], 3).unwrap();
        assert!(sorted_ids("table", [1,1], 3).is_err());
        assert!(sorted_ids("table", [2,1], 3).is_err());
    }

    #[test]
    fn narration_invalid_references_fail_before_fallback_checks() {
        let battle = BattlePack::default();
        let mut text = NarrationPack { weights: vec![0;KINDS], ..NarrationPack::default() };
        text.ranks.basic = Some(a2_battle::TagId(0));
        assert!(validate_narration(&battle,&text).unwrap_err().contains("rank tag"));
        text.ranks.basic = None;
        text.terms.push(Term { note: None, claims: Vec::new(), kind: TermKind::Species, id: 0, text: "species".into(), known: None, plural: None });
        assert!(validate_narration(&battle,&text).unwrap_err().contains("term"));
        assert!(pattern(&battle,Pattern { kind: u8::MAX, qualifier: None, tagged: None }).unwrap_err().contains("event kind"));
    }

    #[test]
    fn telling_shape_and_required_templates_are_checked() {
        let world = Content::empty("test");
        let mut telling = TellingPack::default();
        telling.words.stakes.push(1);
        assert!(validate_telling(&world,&telling).unwrap_err().contains("parallel"));
        telling.words.stakes.clear();
        assert!(validate_telling(&world,&telling).unwrap_err().contains("required template"));
        telling.words.templates = a2_content::telling::REQUIRED_TEMPLATES.iter().map(|name| a2_content::TemplateDef { name: (*name).into(), text: "Words.".into(), many: None }).collect();
        validate_telling(&world,&telling).unwrap();
        telling.words.templates.push(telling.words.templates[0].clone());
        assert!(validate_telling(&world,&telling).unwrap_err().contains("duplicate"));
    }
}

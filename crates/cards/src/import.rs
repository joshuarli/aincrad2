//! Turns content cards into the content tree's own files.
//!
//! A card says what a thing is; the tree says how the packs are to hold it. Importing
//! writes one file per weapon type (its techniques and tells, a plain weapon of the
//! kind, and the words for all of it), and the statuses and body plans a pack brings.
//! Where a card says something the engine has no word for, the import says what it did
//! instead in its notes rather than guessing silently. The files it writes are ordinary
//! source: they are meant to be read, tuned and kept.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::cards::{BodyPlanCard, Card, Channel, Inventory, Kind, ModifierKind, MoveCard, MoveEffect, MoveKind, PackPart, Reach, StatusCard, WeaponTypeCard};

/// The first line of every imported file. While it stands, importing again replaces
/// the file; remove it to keep a file that has been taken over by hand.
pub const MARK: &str = "// Imported from content cards.";

/// One file to write, by its path from the content tree's root.
pub struct Written {
    pub path: String,
    pub text: String,
}

/// What an import produced: the files, and what it left out or changed and why.
pub struct Imported {
    pub files: Vec<Written>,
    pub notes: Vec<String>,
    /// Ways between places that the tree keeps by hand and that what is written
    /// replaces, by the names they are declared under: each is taken out of its file.
    pub removes: Vec<String>,
}

/// The tag a move carries for what kind of move it is, which is what a doctrine's `tag:` rules ask for.
pub(crate) fn place(card: &MoveCard, kind: &WeaponTypeCard) -> &'static str {
    if card.kind == MoveKind::Basic && card.id != kind.basic_move && card.aimable { return "aimed"; }
    match card.kind { MoveKind::Basic => "basic", MoveKind::Skill | MoveKind::Ultimate => "skill", MoveKind::Heavy => "heavy", MoveKind::Area => "area", MoveKind::Defensive => "counter", MoveKind::Mobility => "movement", MoveKind::Utility => "utility" }
}

/// Names the engine already has that cards do not list by kind.
pub struct Engine {
    pub slots: Vec<String>,
    /// For each body plan the engine has, the slots its parts carry.
    pub bodies: Vec<(String, Vec<String>)>,
}

impl Engine {
    /// What a compiled battle pack already has.
    pub fn of(pack: &a2_battle::BattlePack) -> Engine {
        let bodies = pack.bodies.iter().map(|body| (body.name.clone(), body.parts.iter().flat_map(|part| part.slots.iter().map(|slot| pack.slots[usize::from(slot.0)].clone())).collect())).collect();
        Engine { slots: pack.slots.clone(), bodies }
    }

    /// The engine's names without what the named declarations brought, as
    /// `Inventory::without` is for everything else.
    pub fn without(mut self, declared: &[(String, String, String)]) -> Engine {
        for (facet, category, name) in declared {
            match (facet.as_str(), category.as_str()) {
                ("battle", "slot") => self.slots.retain(|slot| slot != name),
                ("battle", "body-plan") => self.bodies.retain(|(body, _)| body != name),
                _ => {}
            }
        }
        self
    }
}

pub(crate) fn channel(channel: Channel) -> &'static str {
    match channel { Channel::Slash => "slash", Channel::Pierce => "pierce", Channel::Blunt => "blunt", Channel::Fire => "fire" }
}

/// The tag a technique carries for the kind of harm it does, as doctrines and phrases know it.
fn harm(channel: Channel) -> &'static str {
    match channel { Channel::Slash => "edged", Channel::Pierce => "pointed", Channel::Blunt => "blunt", Channel::Fire => "fire" }
}

/// What an ultimate costs in momentum beside its stamina: about two blows landed running.
const ULTIMATE_MOMENTUM: u16 = 12;

/// Whether a weapon type is something held and practised: one of its techniques asks for skill.
pub(crate) fn held(kind: &WeaponTypeCard, moves: &[&MoveCard]) -> bool {
    moves.iter().any(|card| card.user == kind.id && card.min_proficiency > 0)
}

pub(crate) struct Importer<'a> {
    pub(crate) have: &'a Inventory,
    pub(crate) engine: &'a Engine,
    pub(crate) moves: Vec<&'a MoveCard>,
    pub(crate) statuses: Vec<&'a StatusCard>,
    /// Cues already given a definition in this import.
    pub(crate) cues: BTreeSet<String>,
    pub(crate) notes: Vec<String>,
    /// Ways kept by hand that what is written replaces, by name.
    pub(crate) removes: Vec<String>,
}

impl Importer<'_> {
    pub(crate) fn reviewed_word(&mut self,id:&str,word:&str)->String {
        let replacement=match (id,word) {
            ("greatsword-hewing-cut","two-handed hewing cut")=>Some("hewing cut"),
            ("greatsword-placed-hew","placed two-handed cut")=>Some("placed cut"),
            ("greataxe-hew","two-handed axe hew")=>Some("axe hew"),
            ("rooted-thrust","two-hand body thrust")=>Some("body thrust"),
            ("katana-cut","clean two-handed cut")=>Some("clean cut"),
            ("katana-placed-cut","placed two-handed cut")=>Some("placed cut"),
            ("greatsword-overhead-set","both hands raising the sword straight overhead")=>Some("the sword rising straight overhead"),
            ("rooted-thrust-drive","the back foot stamping as both hands extend")=>Some("the back foot stamping as the staff extends"),
            ("greatsword-giving-ground","the two-handed sword giving ground behind its guard")=>Some("the sword giving ground behind its guard"),
            ("greataxe-giving-ground","the two-handed axe giving ground behind its guard")=>Some("the axe giving ground behind its guard"),
            ("head-drover-grips-yoke-bar","both hands closing on the broken yoke bar")=>Some("hands closing on the broken yoke bar"),
            _=>None,
        };
        if let Some(replacement)=replacement {self.notes.push(format!("{id}: reviewed wording {word:?} became {replacement:?}; the action does not declare two-grip allocation"));replacement.to_owned()}else{word.to_owned()}
    }
    fn controls(&self, status: &str) -> bool {
        self.statuses.iter().any(|card| card.id == status && card.control) || matches!(status, "stunned" | "netted")
    }

    /// One technique as the battle pack writes it.
    pub(crate) fn ability(&mut self, card: &MoveCard, kind: &WeaponTypeCard, natural: bool, patterns: &[String], out: &mut String) {
        let weapon = kind.channels.first().copied();
        let place = place(card, kind);
        let mut tags = vec!["melee", place];
        if let Some(channel) = card.channel.or(weapon) { tags.push(harm(channel)); }
        if card.area && place != "area" { tags.push("area"); }
        if card.kind == MoveKind::Ultimate { tags.push("ultimate"); }
        if natural { tags.push("natural"); }
        tags.extend(patterns.iter().map(String::as_str));
        let _ = writeln!(out, "    // {}", card.description);
        let _ = writeln!(out, "    ability {:?} tags={:?} {{", card.id, tags.join(" "));
        let control = card.effects.iter().any(|effect| matches!(effect, MoveEffect::ApplyStatus { status, on_self: false, .. } if self.controls(status)));
        // A technique that does no harm but does something to others is aimed at them all the same.
        let afflicts = card.damage == 0 && card.effects.iter().any(|effect| !matches!(effect, MoveEffect::ApplyStatus { on_self: true, .. } | MoveEffect::Summon { .. } | MoveEffect::Heal { .. }));
        let intents = if afflicts { format!("\"control\" {}", if card.area { "\"area\"" } else { "\"single\"" }) } else if card.damage == 0 { "\"defense\"".to_owned() } else { format!("\"damage\"{} {}", if control { " \"control\"" } else { "" }, if card.area { "\"area\"" } else { "\"single\"" }) };
        let _ = writeln!(out, "        intent {intents}");
        // A parting blow is thrown at whoever turns to leave: it has no wind-up of its own.
        let parting = card.kind == MoveKind::Defensive && card.damage > 0;
        if !parting { let _ = writeln!(out, "        phases startup={} resolve={} recovery={}", card.startup, card.active.max(1), card.recovery); }
        let focus = if place == "aimed" && !natural { " focus=15" } else { "" };
        let momentum = if card.kind == MoveKind::Ultimate { format!(" momentum={ULTIMATE_MOMENTUM}") } else { String::new() };
        let _ = writeln!(out, "        cost stamina={}{focus}{momentum}", if parting { card.stamina.min(4) } else { card.stamina });
        if place == "basic" { let _ = writeln!(out, "        overdraw"); }
        if card.damage > 0 || afflicts { let _ = writeln!(out, "        selector \"enemy\"{}", if card.area { " shape=\"row(front)\"" } else { "" }); }
        let mut on_hit = String::new();
        let mut after = String::new();
        for effect in &card.effects {
            match effect {
                MoveEffect::ApplyStatus { status, ticks, on_self, chance } => {
                    // The engine applies a status or does not; a chance becomes that share of its time.
                    let lasts = (u32::from(*ticks) * u32::from(*chance) / 1000).max(1);
                    if *chance < 1000 { self.notes.push(format!("move {}: {status} at {chance}‰ for {ticks} ticks became {lasts} ticks every time it lands", card.id)); }
                    if *on_self { let _ = writeln!(after, "        effect \"apply-status\" {status:?} ticks={lasts} who=\"actor\""); }
                    else { let _ = writeln!(on_hit, "                effect \"apply-status\" {status:?} ticks={lasts}"); }
                }
                MoveEffect::Drain { gauge, amount } => {
                    // Pain is a gauge that fills; taking from it would be a kindness.
                    let verb = if gauge == "shock" { "restore" } else { "drain" };
                    let _ = writeln!(on_hit, "                effect {verb:?} gauge={gauge:?} amount={amount}");
                }
                MoveEffect::Push { bands } => { let _ = writeln!(on_hit, "                effect \"push\" bands={bands}"); }
                MoveEffect::Summon { monster, count } => { let _ = writeln!(after, "        effect \"summon\" species={monster:?} count={count}"); }
                MoveEffect::Heal { amount } => { let _ = writeln!(after, "        effect \"heal\" share={amount} who=\"actor\""); }
            }
        }
        if card.damage > 0 {
            let other = card.channel.filter(|channel| Some(*channel) != weapon || natural).map(|channel| format!(" channel={:?}", self::channel(channel))).unwrap_or_default();
            let accuracy = if card.accuracy != 0 { format!(" accuracy={}", card.accuracy) } else { String::new() };
            if on_hit.is_empty() { let _ = writeln!(out, "        effect \"damage\" scale={}{accuracy}{other}", card.damage); }
            else { let _ = write!(out, "        effect \"damage\" scale={}{accuracy}{other} {{\n            on-hit {{\n{on_hit}            }}\n        }}\n", card.damage); }
        } else if afflicts {
            // With no blow to carry them, its effects land of themselves.
            for line in on_hit.lines() { let _ = writeln!(out, "        {}", line.trim_start()); }
        } else if card.kind == MoveKind::Defensive {
            let _ = writeln!(out, "        effect \"apply-status\" \"guarding\" ticks={} who=\"actor\"", card.active.max(1));
        }
        out.push_str(&after);
        if parting { let _ = writeln!(out, "        reaction on=\"leaves-reach\" delay=6"); }
        else {
            for tell in &card.tells { let _ = writeln!(out, "        telegraph at={} cue={:?} specificity={}", tell.at, tell.cue, tell.specificity); }
            if card.interruptible { let _ = writeln!(out, "        interrupt by=\"stagger\""); }
        }
        // A creature's heavy blow with no rest between would be its only blow.
        let rest = if card.cooldown == 0 && natural && matches!(card.kind, MoveKind::Heavy | MoveKind::Area) { 300 + u16::from(card.kind == MoveKind::Heavy) * 100 } else { card.cooldown };
        if rest != card.cooldown { self.notes.push(format!("move {}: given a cooldown of {rest} ticks; the card had none", card.id)); }
        if rest > 0 && !parting { let _ = writeln!(out, "        cooldown {rest}"); }
        if card.min_proficiency > 0 { let _ = writeln!(out, "        proficiency {}", card.min_proficiency); }
        if card.kind == MoveKind::Ultimate { let _ = writeln!(out, "        charges 1"); }
        if card.aimable && !parting { let _ = writeln!(out, "        aimable"); }
        let _ = writeln!(out, "    }}");
    }

    /// One weapon type: its file, or nothing if every technique of it is missing.
    fn weapon_type(&mut self, kind: &WeaponTypeCard) -> Option<Written> {
        let moves: Vec<&MoveCard> = kind.moves.iter().filter_map(|id| self.moves.iter().copied().find(|card| card.id == *id)).collect();
        if moves.is_empty() { self.notes.push(format!("weapon type {}: none of its moves are in the pack; left out", kind.id)); return None; }
        let natural = !held(kind, &moves);
        let first = kind.channels.first().copied().unwrap_or(Channel::Blunt);
        let mut battle = String::new();
        let mut terms = String::new();
        for card in &moves {
            if card.kind == MoveKind::Defensive && card.damage > 0 && !card.tells.is_empty() { self.notes.push(format!("move {}: a parting blow has no wind-up to read, so its tells are not used", card.id)); continue; }
            for tell in &card.tells {
                if self.have.has(Kind::Cue, &tell.cue) || !self.cues.insert(tell.cue.clone()) { continue; }
                let _ = writeln!(battle, "    cue {:?}", tell.cue);
                let wording=self.reviewed_word(&tell.cue,&tell.looks_like);
                let _ = writeln!(terms, "    term \"cue\" {:?} {:?}", tell.cue, wording);
            }
        }
        if !battle.is_empty() { battle.push('\n'); }
        let _ = writeln!(battle, "    // {}", kind.identity);
        let _ = writeln!(battle, "    family {:?} {{", kind.id);
        // The plain attack comes first: it is what "a basic attack" means for this weapon.
        let mut ordered: Vec<&MoveCard> = moves.iter().copied().filter(|card| card.id == kind.basic_move).collect();
        ordered.extend(moves.iter().copied().filter(|card| card.id != kind.basic_move));
        for card in &ordered { let _ = writeln!(battle, "        ability {:?}", card.id); }
        let _ = writeln!(battle, "    }}");
        for card in &ordered {
            battle.push('\n');
            self.ability(card, kind, natural, &[], &mut battle);
        }
        let mut text = String::new();
        let claims=if kind.hands>=2 {" claims=\"two-handed\""}else{""};
        let _ = writeln!(text, "    term \"family\" {:?} {:?}{claims}", kind.id, kind.name);
        if !natural {
            // A plain weapon of the kind, so the type can be held before any named piece exists.
            // Its numbers follow from how the basic attack is timed and are a place to start.
            let power = crate::import_floors::stock_power(kind, &ordered);
            let penetration = match first { Channel::Pierce => 300, Channel::Blunt => 100, Channel::Slash | Channel::Fire => 0 };
            let (reach, block) = match kind.reach { Reach::Short => (0, 4), Reach::Medium => (0, 7), Reach::Long => (1, 5) };
            let _ = write!(battle, "\n    // The plain {}: numbers derived from the timing of its basic attack.\n    equipment {:?} slot=\"main-hand\" integrity={} encumbrance={} {{\n        weapon family={:?} power={power} channel={:?} penetration={penetration} reach={reach} hands={} block={block}\n    }}\n",
                kind.name, kind.id, if kind.hands == 2 { 140 } else { 120 }, if kind.hands == 2 { 15 } else { 5 }, kind.id, channel(first), kind.hands);
            let _ = writeln!(text, "    term \"equipment\" {:?} {:?}{claims}", kind.id, kind.name);
        }
        for card in &ordered {
            let wording=self.reviewed_word(&card.id,&card.name);
            match &card.known_as { Some(known) => { let _ = writeln!(text, "    term \"ability\" {:?} {:?} known={known:?}", card.id, wording); } None => { let _ = writeln!(text, "    term \"ability\" {:?} {:?}", card.id, wording); } }
        }
        text.push_str(&terms);
        // Words for a blow landing: the weapon's own for most, and each technique's for itself.
        let quote = |verbs: &[String]| verbs.iter().map(|verb| format!("{verb:?}")).collect::<Vec<_>>().join(" ");
        let (graze, finish) = match first {
            Channel::Slash => ("\"nicked\" \"grazed\" \"scored\"", "\"cut down\" \"felled\""),
            Channel::Pierce => ("\"pricked\" \"grazed\"", "\"ran through\" \"felled\""),
            Channel::Blunt => ("\"clipped\" \"glanced off\"", "\"struck down\" \"felled\""),
            Channel::Fire => ("\"singed\" \"licked\"", "\"burned down\" \"felled\""),
        };
        let strongest = ordered.iter().copied().filter(|card| card.damage > 0 && card.kind != MoveKind::Ultimate).max_by_key(|card| card.damage).unwrap_or(ordered[0]);
        let _ = write!(text, "    verbs {:?} family={:?} {{\n        tier 0 {graze}\n        tier 1 {}\n        tier 2 {}\n        tier 3 {}\n        finisher {finish}\n    }}\n", kind.id, kind.id, quote(&ordered[0].verbs), quote(&ordered[0].verbs), quote(&strongest.verbs));
        for card in ordered.iter().skip(1).filter(|card| card.damage > 0 && !card.verbs.is_empty()) {
            let _ = write!(text, "    verbs {:?} ability={:?} {{\n        tier 1 {}\n        tier 2 {}\n        tier 3 {}\n    }}\n", card.id, card.id, quote(&card.verbs), quote(&card.verbs), quote(&card.verbs));
        }
        let path = if natural { format!("arsenal/natural/{}.kdl", kind.id) } else { format!("arsenal/{}.kdl", kind.id) };
        let what = if natural { format!("The {}, a weapon creatures are born with: its techniques, how they look coming, and the words for them.", kind.name) } else { format!("The {}: the techniques it grants and how they look coming, the plain weapon of the kind, and the words for it.", kind.name) };
        // A world weapon says which type it is, so a type that can be held is the world's too.
        let mut title = kind.name.clone();
        if let Some(first) = title.get_mut(..1) { first.make_ascii_uppercase(); }
        let world = if natural || self.have.weapon_types.contains(&kind.id) { String::new() } else { format!("world {{\n    weapon-type {:?} {{\n        title {title:?}\n    }}\n}}\n\n", kind.id) };
        Some(Written { path, text: format!("{MARK}\n// {what}\n\n{world}battle {{\n{battle}}}\n\ntext {{\n{text}}}\n") })
    }

    /// One status as the two packs write it.
    pub(crate) fn status(&mut self, card: &StatusCard, battle: &mut String, text: &mut String) {
        if !battle.is_empty() { battle.push('\n'); }
        let _ = writeln!(battle, "    status {:?} tags={:?} {{\n        duration {}", card.id, card.tags.join(" "), card.duration);
        let category = card.tags.first().map_or("state", String::as_str);
        for modifier in &card.modifiers {
            let kind = match modifier.kind { ModifierKind::Flat => "flat", ModifierKind::Permille => "permille", ModifierKind::Stage => "stage" };
            let _ = writeln!(battle, "        modifier stat={:?} kind={kind:?} amount={} category={category:?}", modifier.stat, modifier.amount);
        }
        if card.damage_over_time > 0 { let _ = write!(battle, "        every 20 {{\n            effect \"damage\" power={} channel=\"blunt\" unavoidable=#true\n        }}\n", card.damage_over_time); }
        if card.control { let _ = writeln!(battle, "        control immunity={}", card.immunity); }
        else if card.immunity > 0 { self.notes.push(format!("status {}: only a control status has an immunity window; its {} ticks are not used", card.id, card.immunity)); }
        let _ = writeln!(battle, "    }}");
        let _ = writeln!(text, "    term \"status\" {:?} {:?}", card.id, card.seen_as);
    }

    fn statuses(&mut self, shared: &BTreeSet<&str>) -> Vec<Written> {
        let mut files = Vec::new();
        for card in self.statuses.clone() {
            if !shared.contains(card.id.as_str()) || self.have.has(Kind::Status, &card.id) { continue; }
            let (mut battle, mut text) = (String::new(), String::new());
            self.status(card, &mut battle, &mut text);
            files.push(Written { path: format!("rules/statuses/{}.kdl", card.id), text: format!("{MARK}\n// A state a pack of cards brought: {}.\n\nbattle {{\n{battle}}}\n\ntext {{\n{text}}}\n", card.seen_as) });
        }
        files
    }

    fn bodies(&mut self, plans: &[&BodyPlanCard]) -> Vec<Written> {
        let mut declared: BTreeSet<&str> = BTreeSet::new();
        let mut files = Vec::new();
        for plan in plans.iter().filter(|plan| !self.engine.bodies.iter().any(|(known, _)| *known == plan.id)) {
            let tagged = |tag: &str| -> Vec<usize> { plan.parts.iter().enumerate().filter(|(_, part)| part.tags.iter().any(|known| known == tag)).map(|(index, _)| index).collect() };
            let root = plan.parts.iter().position(|part| part.parent.is_none()).unwrap_or(0);
            // What carries it about: legs if it has them, wings beside them, and failing both whatever limbs it has.
            let mut movers = tagged("leg");
            movers.extend(tagged("wing"));
            if movers.is_empty() { movers = tagged("tail"); }
            if movers.is_empty() { movers = tagged("limb"); }
            if movers.is_empty() { movers = vec![root]; }
            let stance = if tagged("leg").is_empty() { movers.clone() } else { tagged("leg") };
            let (eyes, arms) = (tagged("sense"), tagged("arm"));
            // A unique head is the imported template's physical main-clock controller.
            // Source binding does not invent tissue or an additional clock.
            let heads=tagged("head");let controller=if heads.len()==1 {heads.first().copied()}else{None};
            let share = |parts: &[usize], index: usize| if parts.contains(&index) { 1000 / parts.len().max(1) } else { 0 };
            // Where its weapons sit: the first part of each kind carries the slot for it.
            let mount = |tag: &str, slot: &'static str| tagged(tag).first().map(|&index| (index, slot));
            let mounts: Vec<(usize, &'static str)> = [mount("head", "jaws"), mount("horn", "horns"), mount("tail", "tail"), mount("wing", "wings"), mount("leg", "claws"), Some((root, "natural")), Some((root, "hide"))].into_iter().flatten().collect();
            let mut slots: BTreeSet<&str> = BTreeSet::new();
            let mut battle = String::new();
            let _ = writeln!(battle, "// {}", plan.notes);
            let _ = writeln!(battle, "body-plan {:?} engage={} {{", plan.id, (plan.parts.len() / 2).clamp(2, 4));
            for (index, part) in plan.parts.iter().enumerate() {
                let controller=if controller==Some(index) {" source=0"}else{""};
                let parent = part.parent.as_ref().map(|parent| format!(" parent={parent:?}")).unwrap_or_default();
                let side = if part.id.starts_with("left-") { " side=\"left\"" } else if part.id.starts_with("right-") { " side=\"right\"" } else { "" };
                let _ = writeln!(battle, "    part {:?}{controller}{parent} weight={} integrity={} tags={:?}{} vital-share={}{side} {{", part.id, part.weight, part.integrity, part.tags.join(" "), if part.severable { " severable=#true" } else { "" }, part.vital_share);
                if index == root { let _ = writeln!(battle, "        capacity \"breath\" 1000"); }
                for (name, amount) in [("vision", share(&eyes, index)), ("mobility", share(&movers, index)), ("balance", share(&stance, index)), ("grip", share(&arms, index))] {
                    if amount > 0 { let _ = writeln!(battle, "        capacity {name:?} {amount}"); }
                }
                for (_, slot) in mounts.iter().filter(|(at, _)| *at == index) {
                    let _ = writeln!(battle, "        slot {slot:?}");
                    if !self.engine.slots.iter().any(|known| known == slot) && declared.insert(slot) { slots.insert(slot); }
                }
                let _ = writeln!(battle, "    }}");
            }
            let _ = writeln!(battle, "}}");
            let defined: String = slots.iter().map(|slot| format!("slot {slot:?}\n")).collect();
            files.push(Written { path: format!("rules/battle/body-plans/{}.kdl", plan.id), text: format!("pack \"battle\"\n\n{MARK}\n\n{defined}{}{battle}", if defined.is_empty() { "" } else { "\n" }) });
        }
        files
    }
}

/// The statuses a set of techniques puts on anyone.
fn applied<'a>(moves: impl Iterator<Item = &'a MoveCard>) -> BTreeSet<&'a str> {
    moves.flat_map(|card| &card.effects).filter_map(|effect| match effect { MoveEffect::ApplyStatus { status, .. } => Some(status.as_str()), _ => None }).collect()
}

/// The files a pack becomes: its shared weapon types, statuses and body plans, and one
/// directory for each floor it describes beyond those the tree already has by hand.
pub fn import(parts: &[PackPart], have: &Inventory, engine: &Engine) -> Imported { import_with(parts, &[], &crate::import_frontier::Rewrites::none(), have, engine) }

/// The files an arsenal pack becomes with the frontier pack read beside it: the arsenal
/// pack's floors as that pack leaves them, and what it alone brings. `frontier` is its
/// parts and `rewrites` the same by floor, with what the import has to know of the tree.
pub fn import_with(parts: &[PackPart], frontier: &[crate::frontier::Part], rewrites: &crate::import_frontier::Rewrites<'_>, have: &Inventory, engine: &Engine) -> Imported {
    let merged = crate::frontier::merge(parts, frontier);
    let parts = &merged[..];
    let cards = || parts.iter().flat_map(|part| &part.cards);
    let mut importer = Importer {
        have, engine,
        moves: cards().filter_map(|card| match card { Card::Move(card) => Some(card), _ => None }).collect(),
        statuses: cards().filter_map(|card| match card { Card::Status(card) => Some(card), _ => None }).collect(),
        cues: BTreeSet::new(), notes: Vec::new(), removes: Vec::new(),
    };
    for species in frontier.iter().flat_map(|part| &part.cards).filter_map(|card| match card { crate::frontier::Card::GameSpecies(species) => Some(species), _ => None }) {
        importer.notes.push(format!("game species {}: kept as a noncombat catalog identity; no harvest record is written", species.name));
    }
    // A technique of a floor the arsenal pack does not describe whole is in no part of it.
    for card in rewrites.floors.values().flat_map(|floor| floor.moves.iter().copied()) { if !importer.moves.iter().any(|known| known.id == card.id) { importer.moves.push(card); } }
    let mut files = Vec::new();
    let types: Vec<&WeaponTypeCard> = cards().filter_map(|card| match card { Card::WeaponType(card) => Some(card), _ => None }).collect();
    for kind in &types { files.extend(importer.weapon_type(kind)); }
    let owned: BTreeSet<&str> = types.iter().flat_map(|kind| kind.moves.iter().map(String::as_str)).collect();
    let shared = applied(importer.moves.iter().copied().filter(|card| owned.contains(card.id.as_str())));
    files.extend(importer.statuses(&shared));
    let plans: Vec<&BodyPlanCard> = cards().filter_map(|card| match card { Card::BodyPlan(card) => Some(card), _ => None }).collect();
    files.extend(importer.bodies(&plans));
    crate::import_floors::floors(parts, rewrites, &mut importer, &types, &plans, &owned, &shared, &mut files);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Imported { files, notes: importer.notes, removes: importer.removes }
}

/// Imports an arsenal pack into a content tree, with the frontier pack read beside it if
/// there is one, and returns what was written and noted and the files kept because
/// somebody had taken them over. `deepen` names the floors kept by hand whose field
/// boss, creatures and levels are to be written all the same.
///
/// The cards are read against the tree without what an earlier arsenal import wrote
/// into it: that is the pack's own, to be written again.
pub fn into(tree: &std::path::Path, parts: &[PackPart], frontier: &[crate::frontier::Part], deepen: &[u8], dry_run: bool) -> crate::Result<(Imported, Vec<String>)> {
    let saying = crate::frontier::saying_resistance(frontier);
    if !saying.is_empty() { return Err(format!("{}:\n{}", crate::frontier::NO_RESISTANCE, saying.join("\n")).into()); }
    let imported = if frontier.is_empty() {
        let (inventory, engine) = authored(tree, owns)?;
        import(parts, &inventory, &engine)
    } else {
        let reading = Reading::of(tree, &manifest_floors(tree)?)?;
        let (mut inventory, engine) = authored(reading.path(), owns)?;
        add_unbuilt_names(tree, owns, &mut inventory)?;
        let world = a2_cardinal::compile(reading.path())?;
        let rewrites = crate::import_frontier::Rewrites { floors: crate::frontier::by_floor(frontier), deepen: deepen.iter().copied().collect(), world: Some(&world), ways: a2_cardinal::ways(tree)? };
        import_with(parts, frontier, &rewrites, &inventory, &engine)
    };
    let kept = if dry_run { Vec::new() } else { apply(tree, &imported, owns)? };
    Ok((imported, kept))
}

/// Whether a file of the tree, by its path from the root, is one an arsenal pack
/// writes: any imported file that is not a life pack's.
pub fn owns(path: &str) -> bool { !crate::import_life::owns(path) }

fn manifest_floors(tree: &std::path::Path) -> crate::Result<BTreeSet<u8>> {
    let manifest = match std::fs::read_to_string(tree.join("pack.kdl")) {
        Ok(manifest) => manifest,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(error) => return Err(error.into()),
    };
    Ok(manifest.lines().filter(|line| says(line) == Some("floors")).flat_map(str::split_whitespace).filter_map(|word| word.parse().ok()).collect())
}

fn add_unbuilt_names(tree: &std::path::Path, owns: fn(&str) -> bool, inventory: &mut Inventory) -> crate::Result<()> {
    let reading = if tree.join("pack.kdl").is_file() { Some(Reading::copy(tree, &floors_held(tree)?)?) } else { None };
    let source = reading.as_ref().map_or(tree, Reading::path);
    for declaration in a2_cardinal::declarations(source)? {
        if declaration.facet != "world" || owns(&declaration.path) && marked(&tree.join(&declaration.path)) { continue; }
        let kind = match declaration.category.as_str() {
            "location" => Kind::Zone,
            "monster" => Kind::Monster,
            "boss" => Kind::Boss,
            "item" => Kind::Item,
            "vendor" => Kind::Vendor,
            "quest" => Kind::Quest,
            _ => continue,
        };
        let id = crate::cards::slug(&declaration.name);
        let entries = inventory.entries.entry(kind).or_default();
        if !entries.iter().any(|(known, _)| known == &id) { entries.push((id, declaration.name)); }
    }
    Ok(())
}

/// Whether a file still carries the import's mark: it was written by an import and
/// nobody has taken it over since.
fn marked(path: &std::path::Path) -> bool {
    std::fs::read_to_string(path).is_ok_and(|text| text.lines().take(4).any(|line| line == MARK))
}

/// What an earlier import of one kind of pack brought into a tree: every declaration,
/// as its pack, category and name, of the files `owns` says are that kind of pack's and
/// that still carry the mark. A directory that is not a content tree was written by
/// nobody's import and brings nothing.
pub fn brought(tree: &std::path::Path, owns: fn(&str) -> bool) -> crate::Result<Vec<(String, String, String)>> { declared_in(tree, owns, true) }

/// What a tree keeps by hand in the files `owns` says are one kind of pack's: every
/// declaration, as its pack, category and name, of those files that do not carry the
/// mark. An import leaves such a file as it is, so a card that describes one of these
/// things no longer says what the tree holds: it is superseded, and a check that holds
/// the card to the tree names the difference as that rather than as a mistake.
pub fn taken_over(tree: &std::path::Path, owns: fn(&str) -> bool) -> crate::Result<Vec<(String, String, String)>> { declared_in(tree, owns, false) }

/// The declarations of the files `owns` says are one kind of pack's, of those that carry
/// the import's mark or of those that do not, as `marked_as` asks.
fn declared_in(tree: &std::path::Path, owns: fn(&str) -> bool, marked_as: bool) -> crate::Result<Vec<(String, String, String)>> {
    if !tree.join("pack.kdl").is_file() { return Ok(Vec::new()); }
    let mut files: hashbrown::HashMap<String, bool> = hashbrown::HashMap::new();
    let mut out = Vec::new();
    for declared in a2_cardinal::declarations(tree)? {
        let wanted = *files.entry(declared.path.clone()).or_insert_with(|| owns(&declared.path) && marked(&tree.join(&declared.path)) == marked_as);
        if wanted { out.push((declared.facet.to_owned(), declared.category, declared.name)); }
    }
    Ok(out)
}

/// Every path of a tree: whatever kind of pack may have written a file, one without the
/// mark is kept by hand.
pub fn any_path(_: &str) -> bool { true }

/// What a tree holds apart from what an earlier import of this kind of pack wrote into
/// it. A pack is read against this: its own things, written by an earlier import, are
/// its to write again and not things that exist. The whole tree is compiled to find
/// out, since what people wrote may by now lean on what an import brought.
pub fn authored(tree: &std::path::Path, owns: fn(&str) -> bool) -> crate::Result<(Inventory, Engine)> {
    // The locks are left alone: they describe the tree as it stands.
    let battle = a2_cardinal::battle::compile_battle_unlocked(tree)?.0;
    let world = a2_cardinal::compile(tree)?;
    let own = brought(tree, owns)?;
    Ok((Inventory::of(&world, &battle).without(&own), Engine::of(&battle).without(&own)))
}

/// The first word of a line of a manifest, which says what the line is.
fn says(line: &str) -> Option<&str> { line.split_whitespace().next() }

/// The floors a content tree holds a directory for.
fn floors_held(tree: &std::path::Path) -> crate::Result<BTreeSet<u8>> {
    let Ok(entries) = std::fs::read_dir(tree.join("floors")) else { return Ok(BTreeSet::new()); };
    let mut floors = BTreeSet::new();
    for entry in entries { if let Some(floor) = entry?.file_name().to_str().and_then(|name| name.parse().ok()) { floors.insert(floor); } }
    Ok(floors)
}

/// A content tree as whatever describes its floors has to read it.
///
/// A tree builds the floors its manifest lists and may hold others unbuilt. Cards that
/// say how such a floor is lived on name its zones, creatures and shops all the same,
/// so they are read against the tree with that floor built too. Where nothing more
/// needs building this is the tree itself. Otherwise it is a copy of the tree's source
/// files in a scratch directory, under a manifest that lists the further floors as
/// well, and the copy is removed when this is dropped.
pub struct Reading {
    path: std::path::PathBuf,
    scratch: Option<std::path::PathBuf>,
}

impl Reading {
    /// The tree with those of `floors` built that it holds a directory for and does not build.
    pub fn of(tree: &std::path::Path, floors: &BTreeSet<u8>) -> crate::Result<Reading> {
        let as_it_is = || Reading { path: tree.to_owned(), scratch: None };
        // A directory with no manifest is one pack's files, and builds whatever it holds.
        let Ok(manifest) = std::fs::read_to_string(tree.join("pack.kdl")) else { return Ok(as_it_is()); };
        let built: BTreeSet<u8> = manifest.lines().filter(|line| says(line) == Some("floors")).flat_map(str::split_whitespace).filter_map(|word| word.parse().ok()).collect();
        let more: BTreeSet<u8> = floors.iter().copied().filter(|floor| !built.contains(floor) && tree.join(format!("floors/{floor}")).is_dir()).collect();
        if more.is_empty() { return Ok(as_it_is()); }
        Ok(Reading::copy(tree, &built.union(&more).copied().collect())?)
    }

    /// The tree with every floor built that it holds a directory for.
    pub fn whole(tree: &std::path::Path) -> crate::Result<Reading> { Reading::of(tree, &floors_held(tree)?) }

    fn copy(tree: &std::path::Path, floors: &BTreeSet<u8>) -> crate::Result<Reading> {
        static COPIES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let manifest = std::fs::read_to_string(tree.join("pack.kdl"))?;
        let scratch = std::env::temp_dir().join(format!("a2-reading-{}-{}", std::process::id(), COPIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let reading = Reading { path: scratch.join("content"), scratch: Some(scratch) };
        copy_sources(tree, &reading.path)?;
        let listed = floors.iter().map(u8::to_string).collect::<Vec<_>>().join(" ");
        let rewritten: String = manifest.lines().map(|line| if says(line) == Some("floors") { format!("floors {listed}\n") } else { format!("{line}\n") }).collect();
        std::fs::write(reading.path.join("pack.kdl"), rewritten)?;
        Ok(reading)
    }

    pub fn path(&self) -> &std::path::Path { &self.path }

    /// Whether this builds floors the tree itself does not.
    pub fn widened(&self) -> bool { self.scratch.is_some() }
}

impl Drop for Reading {
    fn drop(&mut self) { if let Some(scratch) = &self.scratch { let _ = std::fs::remove_dir_all(scratch); } }
}

/// Copies the source files of a content tree, and nothing else, to another place.
pub(crate) fn copy_sources(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (path, target) = (entry.path(), to.join(entry.file_name()));
        if path.is_dir() { copy_sources(&path, &target)?; }
        else if path.extension().is_some_and(|extension| extension == "kdl") { std::fs::create_dir_all(to)?; std::fs::copy(&path, target)?; }
    }
    Ok(())
}

/// Builds a tree as all three packs and holds them to one another.
fn builds(tree: &std::path::Path) -> crate::Result<()> {
    let world = a2_cardinal::compile(tree)?;
    let battle = a2_cardinal::battle::compile_battle(tree)?;
    a2_cardinal::battle::text::compile_text(tree, &battle)?;
    a2_cardinal::battle::check_bridge(&world, &battle)?;
    Ok(())
}

/// Puts an import into a content tree: the files an earlier import of the same kind of
/// pack left are cleared, the new ones written, and the tree built so that its locks
/// say what it now holds. All of that is done to a copy first, and the tree itself is
/// touched only if the copy builds, so an import that would not build leaves the tree
/// as it was. The copy has to build twice over: as the tree's manifest builds it, and
/// with every floor the tree holds, since a floor nobody builds would otherwise stop
/// building without anyone learning of it. Returns the files kept because somebody had
/// taken them over.
pub fn apply(tree: &std::path::Path, imported: &Imported, owns: fn(&str) -> bool) -> crate::Result<Vec<String>> {
    static TRIALS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let trial = std::env::temp_dir().join(format!("a2-import-trial-{}-{}", std::process::id(), TRIALS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let copy = trial.join("content");
    let tried = (|| -> crate::Result<()> {
        copy_sources(tree, &copy)?;
        clear(&copy, owns)?;
        write(&copy, imported)?;
        take_out(&copy, &imported.removes)?;
        builds(&copy)?;
        let whole = Reading::whole(&copy)?;
        if whole.widened() { builds(whole.path()).map_err(|error| format!("with every floor the tree holds built: {error}"))?; }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&trial);
    tried.map_err(|error| format!("what the import writes does not build, and the tree is left as it was: {error}"))?;
    clear(tree, owns)?;
    let kept = write(tree, imported)?;
    take_out(tree, &imported.removes)?;
    builds(tree)?;
    Ok(kept)
}

/// Takes ways between places out of the files that declare them. This is the one thing
/// an import does to a file kept by hand, and only where it was asked to deepen a floor
/// kept by hand: a way between two places of its climb (two levels the floor had, or its
/// last level and the boss room) cannot stand beside the levels that now lie between them.
fn take_out(tree: &std::path::Path, ways: &[String]) -> crate::Result<()> {
    if ways.is_empty() { return Ok(()); }
    let declared = a2_cardinal::declarations(tree)?;
    for name in ways {
        // One that is not declared was taken out before.
        let Some(found) = declared.iter().find(|found| found.facet == "world" && found.category == "edge" && found.name == *name) else { continue; };
        let path = tree.join(&found.path);
        let text = std::fs::read_to_string(&path)?;
        let start = text.find(&format!("edge {name:?} {{\n")).ok_or_else(|| format!("{}: the way {name} is not written as a block of its own", path.display()))?;
        let mut end = start + text[start..].find("\n}\n").ok_or_else(|| format!("{}: the way {name} does not end", path.display()))? + 3;
        if text[end..].starts_with('\n') { end += 1; }
        std::fs::write(&path, format!("{}{}", &text[..start], &text[end..]))?;
    }
    Ok(())
}

/// Removes every file of a content tree that an earlier import of the same kind of
/// pack wrote and nobody has taken over, so that importing again leaves nothing behind
/// that the pack no longer has. `owns` says, by a file's path from the root, whether
/// it is this kind of pack's; another pack's files are never touched.
pub fn clear(tree: &std::path::Path, owns: fn(&str) -> bool) -> Result<usize, String> {
    fn walk(tree: &std::path::Path, dir: &std::path::Path, owns: fn(&str) -> bool, removed: &mut usize) -> Result<(), String> {
        for entry in std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_dir() { walk(tree, &path, owns, removed)?; continue; }
            if path.extension().is_none_or(|extension| extension != "kdl") { continue; }
            let from_root = path.strip_prefix(tree).map_err(|error| format!("{}: {error}", path.display()))?.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
            if !owns(&from_root) { continue; }
            if marked(&path) { std::fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?; *removed += 1; }
        }
        Ok(())
    }
    let mut removed = 0;
    walk(tree, tree, owns, &mut removed)?;
    Ok(removed)
}

/// Writes an import into a content tree. A file already there is replaced only if it
/// still carries the import's mark; anything else is somebody's work and is left alone.
pub fn write(tree: &std::path::Path, imported: &Imported) -> Result<Vec<String>, String> {
    let mut kept = Vec::new();
    for file in &imported.files {
        let path = tree.join(&file.path);
        if let Ok(existing) = std::fs::read_to_string(&path) && !existing.contains(MARK) { kept.push(file.path.clone()); continue; }
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?; }
        std::fs::write(&path, &file.text).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(kept)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    pub(crate) fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

    #[test]
    fn reviewed_cue_wording_drops_an_unsupported_two_grip_claim() {
        let have=Inventory::default();
        let engine=Engine {slots:Vec::new(),bodies:Vec::new()};
        let mut importer=Importer {have:&have,engine:&engine,moves:Vec::new(),statuses:Vec::new(),cues:BTreeSet::new(),notes:Vec::new(),removes:Vec::new()};
        assert_eq!(importer.reviewed_word("head-drover-grips-yoke-bar","both hands closing on the broken yoke bar"),"hands closing on the broken yoke bar");
        assert_eq!(importer.notes,["head-drover-grips-yoke-bar: reviewed wording \"both hands closing on the broken yoke bar\" became \"hands closing on the broken yoke bar\"; the action does not declare two-grip allocation"]);
    }

    pub(crate) fn check_imported_armor_slots(name:&str,file:Written,expected:&[(String,a2_content::ArmorSlot)]) {
        let dir=tree(name);
        std::fs::write(dir.join("arsenal/imported-armor-test.kdl"),file.text).unwrap();
        let content=a2_cardinal::compile(&dir).unwrap();
        let loaded=a2_content::Content::from_bytes(&content.to_bytes()).unwrap();
        for (name,slot) in expected {
            assert_eq!(loaded.items.iter().find(|item|&item.name==name).unwrap().armor_slot,Some(*slot));
        }
        let battle=a2_cardinal::battle::compile_battle_unlocked(&dir).unwrap().0;
        a2_cardinal::battle::check_bridge(&loaded,&battle).unwrap();
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    /// A scratch copy of the shipped content tree's source files, without the card packs and
    /// without the floors above the tenth, which the fixtures of those floors write for themselves.
    pub(crate) fn tree(name: &str) -> PathBuf {
        let dir = shipped_tree(name);
        for entry in std::fs::read_dir(dir.join("floors")).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().and_then(|name| name.to_str()).and_then(|name| name.parse::<u8>().ok()).is_some_and(|floor| floor > 10) { std::fs::remove_dir_all(path).unwrap(); }
        }
        drop_pieces_only_upper_floors_use(&dir);
        dir
    }

    /// The statuses, body plans and natural weapons the shared parts of the upper floors
    /// brought, imported or written by hand beside them, go with the floors when no kept file names them.
    fn drop_pieces_only_upper_floors_use(dir: &Path) {
        let mut pieces: Vec<PathBuf> = ["arsenal/natural", "rules/statuses", "rules/battle/body-plans"].iter()
            .flat_map(|place| std::fs::read_dir(dir.join(place)).into_iter().flatten().map(|entry| entry.unwrap().path()))
            .filter(|path| path.extension().is_some_and(|extension| extension == "kdl")).collect();
        let mut kept: Vec<String> = sources(dir).into_iter().filter(|(path, _)| !pieces.iter().any(|piece| piece.ends_with(path))).map(|(_, text)| text).collect();
        loop {
            let (named, unnamed): (Vec<PathBuf>, Vec<PathBuf>) = pieces.into_iter().partition(|piece| {
                let quoted = format!("\"{}\"", piece.file_stem().unwrap().to_str().unwrap());
                kept.iter().any(|text| text.contains(&quoted))
            });
            pieces = unnamed;
            if named.is_empty() { break; }
            kept.extend(named.iter().map(|piece| std::fs::read_to_string(piece).unwrap()));
        }
        for piece in pieces { std::fs::remove_file(piece).unwrap(); }
    }

    fn shipped_tree(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("a2-import-{name}-{}", std::process::id())).join("content");
        let _ = std::fs::remove_dir_all(&dir);
        copy_sources(&root().join("content"), &dir).unwrap();
        dir
    }

    pub(crate) fn alone(name: &str) -> (PathBuf, Vec<PackPart>, Vec<crate::frontier::Part>) {
        let dir = tree(name);
        std::fs::create_dir_all(dir.join("floors/11")).unwrap();
        std::fs::copy(root().join("tests/cards/alone/town.kdl"), dir.join("floors/11/town.kdl")).unwrap();
        let mut files = Vec::new();
        for place in ["content/cards/pack-01", "content/cards/pack-04/corrected", "content/cards/pack-05/corrected", "tests/cards/alone"] {
            for path in crate::cards::files(&root().join(place)).unwrap() { files.push((path.display().to_string(), std::fs::read_to_string(&path).unwrap())); }
        }
        files.push(("shared.json".to_owned(), std::fs::read_to_string(root().join("docs/content/prompt-example/shared.json")).unwrap()));
        let crate::pack::Pack::Arsenal(parts, frontier) = crate::pack::parse(&files).unwrap() else { panic!("the shipped packs are an arsenal pack") };
        (dir, parts, frontier)
    }

    #[test]
    fn frontier_import_builds_hand_references_to_generated_country_zones() {
        let (dir, parts, frontier) = alone("frontier-country-zone");
        let dungeon = dir.join("floors/11/dungeon.kdl");
        let edge = |from: &str| format!("pack \"world\"\n\nedge \"hand-country-road\" {{\n    from {from:?}\n    to \"Quillmere\"\n    minutes 60\n    hidden #false\n    encounter-rate 0\n}}\n");
        std::fs::write(&dungeon, edge("Tallow Heath")).unwrap();
        let (mut inventory, _) = authored(&dir, owns).unwrap();
        add_unbuilt_names(&dir, owns, &mut inventory).unwrap();
        assert!(inventory.entries.get(&Kind::Item).is_some_and(|entries| entries.iter().any(|(_, name)| name == "Elk Antler")));
        let preview = match into(&dir, &parts, &frontier, &[], true) { Ok((imported, _)) => imported, Err(error) => panic!("dry-run reads the manifest before country zones are generated: {error}") };
        let elk = preview.files.iter().find(|file| file.path == "floors/11/bestiary/trembling-elk.kdl").unwrap();
        assert!(elk.text.contains("drop \"Elk Antler\""), "{}", elk.text);
        into(&dir, &parts, &frontier, &[], false).unwrap();
        let reading = Reading::whole(&dir).unwrap();
        let world = a2_cardinal::compile(reading.path()).unwrap();
        assert!(world.locations.iter().any(|location| location.name == "Tallow Heath"));
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());

        let (dir, parts, frontier) = alone("frontier-missing-country-zone");
        let dungeon = dir.join("floors/11/dungeon.kdl");
        std::fs::write(&dungeon, edge("Unwritten Heath")).unwrap();
        let before = sources(&dir);
        let error = match into(&dir, &parts, &frontier, &[], false) { Ok(_) => panic!("the whole-tree validation rejects an unresolved held-floor reference"), Err(error) => error.to_string() };
        assert!(error.contains("unknown location Unwritten Heath"), "{error}");
        assert_eq!(sources(&dir), before, "a failed whole-tree validation leaves the live source unchanged");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    /// A scratch tree whose upper-floor encounters and rewards are still owned by the
    /// arsenal import, so a replacement pack can replace them with its own definitions.
    pub(crate) fn replaceable_tree(name: &str) -> PathBuf {
        let dir = tree(name);
        for (path, text) in sources(&dir) {
            let Some(rest) = path.strip_prefix("floors/") else { continue; };
            let Some((floor, file)) = rest.split_once('/') else { continue; };
            if floor == "1" || !(file.starts_with("bestiary/") || matches!(file, "world.kdl" | "boss.kdl" | "field-boss.kdl")) { continue; }
            if !marked(&dir.join(&path)) { std::fs::write(dir.join(path), format!("{MARK}\n{text}")).unwrap(); }
        }
        dir
    }

    /// Makes a tree build the named floors and no others, whatever its manifest listed.
    pub(crate) fn lists(dir: &Path, floors: &str) {
        let manifest = std::fs::read_to_string(dir.join("pack.kdl")).unwrap();
        assert_eq!(manifest.lines().filter(|line| says(line) == Some("floors")).count(), 1, "a manifest lists its floors on one line");
        let rewritten: String = manifest.lines().map(|line| if says(line) == Some("floors") { format!("floors {floors}\n") } else { format!("{line}\n") }).collect();
        std::fs::write(dir.join("pack.kdl"), rewritten).unwrap();
    }

    /// Builds the named floors of a tree as all three packs and checks them against one another.
    pub(crate) fn builds(dir: &Path, floors: &str) {
        lists(dir, floors);
        let world = a2_cardinal::compile(dir).unwrap_or_else(|error| panic!("the world pack compiles: {error:?}"));
        let battle = a2_cardinal::battle::compile_battle(dir).unwrap_or_else(|error| panic!("the battle pack compiles: {error:?}"));
        a2_cardinal::battle::text::compile_text(dir, &battle).unwrap_or_else(|error| panic!("the narration pack compiles: {error:?}"));
        a2_cardinal::battle::check_bridge(&world, &battle).unwrap_or_else(|error| panic!("every world thing has its battle counterpart: {error:?}"));
    }

    #[test]
    fn a_checked_pack_becomes_source_that_compiles_as_all_three_packs() {
        let dir = replaceable_tree("sample");
        // The sample is a small pack that brings a second floor to a tree that builds its
        // first alone, so that is what this copy builds, whatever the shipped tree does.
        lists(&dir, "1");
        // What a life pack wrote is not an arsenal pack's to remove, and the world pack
        // would not build without it.
        let lives = ["rules/world/scales.kdl", "rules/world/habits.kdl"].map(|path| std::fs::read_to_string(dir.join(path)).unwrap());
        assert!(lives.iter().all(|text| text.contains(MARK)), "the shipped scales and habits are imported files");
        for entry in std::fs::read_dir(dir.join("arsenal/natural")).unwrap() {
            let path = entry.unwrap().path();
            std::fs::write(&path, std::fs::read_to_string(&path).unwrap().replace(MARK, "// Kept by hand.")).unwrap();
        }
        // So are the further places to live the earlier pack gave the first floor, which this
        // pack does not describe: the gardens kept by hand are dug behind some of them.
        let lodgings = dir.join("floors/1/lodgings.kdl");
        std::fs::write(&lodgings, std::fs::read_to_string(&lodgings).unwrap().replace(MARK, "// Kept by hand.")).unwrap();
        // How the floors above the first are lived on is written against the zones and
        // creatures the earlier pack gave them. This pack replaces those floors, so their
        // life goes with them; left in place it would name things that are gone, and the
        // import would be refused for it. Everything else of those floors that is kept by
        // hand (their labyrinths, traps, hidden rooms, moments and codex) is written against
        // the same zones and creatures, and goes the same way.
        for path in sources(&dir).into_keys().filter(|path| path.starts_with("floors/") && !path.starts_with("floors/1/") && (crate::import_life::owns(path) || !marked(&dir.join(path)))) { std::fs::remove_file(dir.join(path)).unwrap(); }
        let (have, engine) = authored(&dir, owns).unwrap();
        let parts = crate::cards::read(&root().join("tests/cards/sample")).unwrap();
        assert_eq!(crate::cards::check(&parts, &have), Vec::<String>::new());
        let imported = import(&parts, &have, &engine);
        let paths: Vec<&str> = imported.files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["arsenal/estoc.kdl", "arsenal/natural/antler.kdl", "floors/2/bestiary/trembling-elk.kdl", "floors/2/boss.kdl", "floors/2/items.kdl", "floors/2/quests.kdl", "floors/2/world.kdl", "rules/battle/body-plans/elk.kdl", "rules/statuses/example-chilled.kdl"]);
        assert!(imported.files.iter().all(|file| file.text.lines().take(4).any(|line| line == MARK)));
        // Putting it in clears what the earlier import left, and its floors, and leaves a life pack's files as they were.
        assert_eq!(apply(&dir, &imported, owns).unwrap(), Vec::<String>::new());
        assert!(!dir.join("floors/3/world.kdl").exists() && !dir.join("floors/2/bestiary/windwasp.kdl").exists(), "what the earlier import wrote is gone");
        assert_eq!(["rules/world/scales.kdl", "rules/world/habits.kdl"].map(|path| std::fs::read_to_string(dir.join(path)).unwrap()), lives);
        builds(&dir, "1 2");
        let battle = a2_cardinal::battle::compile_battle_unlocked(&dir).unwrap().0;
        assert!(battle.statuses.iter().any(|status| status.name == "example-chilled") && battle.bodies.iter().any(|body| body.name == "elk"), "the status and the body plan the pack brings are in the tree");
        assert!(dir.join("rules/statuses.kdl").exists() && dir.join("rules/battle/body-plans.kdl").exists(), "the statuses and body plans kept by hand are left alone");
        let star = battle.abilities.iter().find(|ability| ability.name == "star-lunge").unwrap();
        assert!(battle.tag("ultimate").is_some_and(|ultimate| star.tags.contains(&ultimate)), "an ultimate card is the weapon's ultimate technique");
        assert!(star.costs.iter().any(|&(gauge, amount)| Some(gauge) == battle.core.momentum && amount == i32::from(ULTIMATE_MOMENTUM)) && star.charges == 1 && star.proficiency == 900, "it is paid for in momentum, used once a fight and asks for the top of the weapon's skill");
        let once = sources(&dir);
        assert_eq!(apply(&dir, &imported, owns).unwrap(), Vec::<String>::new());
        assert_eq!(sources(&dir), once, "importing again replaces the files it wrote and nothing else");
        // An import that would not build changes nothing: here one whose only file breaks the battle pack.
        let before = std::fs::read_to_string(dir.join("arsenal/estoc.kdl")).unwrap();
        let broken = Imported { files: vec![Written { path: "arsenal/estoc.kdl".to_owned(), text: format!("{MARK}\n\nbattle {{\n    family \"estoc\" {{\n        ability \"no-such-technique\"\n    }}\n}}\n") }], notes: Vec::new(), removes: Vec::new() };
        let error = apply(&dir, &broken, owns).expect_err("an import that does not build is refused").to_string();
        assert!(error.contains("the tree is left as it was"), "{error}");
        assert_eq!(std::fs::read_to_string(dir.join("arsenal/estoc.kdl")).unwrap(), before);
        assert!(dir.join("floors/2/world.kdl").exists());
        // A creature's entry holds all three of its sides, and a file somebody took over is kept.
        let entry = std::fs::read_to_string(dir.join("floors/2/bestiary/trembling-elk.kdl")).unwrap();
        for part in ["world {", "monster \"Trembling Elk\"", "battle {", "species \"trembling-elk\"", "mirrors-monster=\"Trembling Elk\"", "text {", "term \"species\" \"trembling-elk\""] { assert!(entry.contains(part), "the entry has {part}"); }
        let estoc = dir.join("arsenal/estoc.kdl");
        std::fs::write(&estoc, std::fs::read_to_string(&estoc).unwrap().replace(MARK, "// Mine now.")).unwrap();
        assert_eq!(write(&dir, &imported).unwrap(), ["arsenal/estoc.kdl"]);
        assert_eq!(clear(&dir, owns).unwrap(), imported.files.len() - 1);
        assert!(estoc.exists());
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    /// Every source file of a tree by its path from the root.
    fn sources(dir: &Path) -> std::collections::BTreeMap<String, String> {
        fn walk(root: &Path, dir: &Path, out: &mut std::collections::BTreeMap<String, String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() { walk(root, &path, out); } else if path.extension().is_some_and(|extension| extension == "kdl") { out.insert(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&path).unwrap()); }
            }
        }
        let mut out = std::collections::BTreeMap::new();
        walk(dir, dir, &mut out);
        out
    }

    #[test]
    fn the_shipped_arsenal_pack_goes_into_the_shipped_tree_and_changes_nothing() {
        let dir = shipped_tree("arsenal");
        let before = sources(&dir);
        // What an earlier import of a pack brought is that pack's own, to be written again,
        // and is found with the earlier import still in place: what people wrote since
        // leans on it, so the tree would not build with it gone. What somebody has taken
        // over by hand is theirs and exists, and so is what the other kind of pack brought.
        let whole = Inventory::of(&a2_cardinal::compile(&dir).unwrap(), &a2_cardinal::battle::compile_battle_unlocked(&dir).unwrap().0);
        let (have, _) = authored(&dir, owns).unwrap();
        assert!(whole.has(Kind::WeaponType, "horn") && !have.has(Kind::WeaponType, "horn"), "a weapon type an earlier import brought is the pack's own");
        assert!(have.has(Kind::WeaponType, "rapier") && have.has(Kind::WeaponType, "sword"), "a weapon type kept by hand exists");
        let has = |inventory: &Inventory, id: &str| inventory.goods.iter().any(|good| good.id == id);
        assert!(has(&whole, "trout-rod") && has(&have, "trout-rod"), "what a life pack brought is not an arsenal pack's to forget");
        let (life, _) = authored(&dir, crate::import_life::owns).unwrap();
        assert!(!has(&life, "trout-rod") && has(&life, "herbal-draught") && life.has(Kind::WeaponType, "horn"), "a life pack forgets what a life pack brought, and nothing else");
        // The towns' files are kept by hand, so what they put on a vendor's shelf stays. Were the
        // first floor's still an import's, its shelves would be the import's to forget.
        let selling = |inventory: &Inventory| inventory.shops.iter().any(|shop| shop.id == "tolbana-smith" && !shop.sells.is_empty());
        assert!(selling(&whole) && selling(&life), "what a file kept by hand put on a vendor's shelf is kept");
        let imported_town = tree("arsenal-shelf");
        let town = imported_town.join("floors/1/town.kdl");
        let text = std::fs::read_to_string(&town).unwrap();
        let header = text.lines().nth(2).unwrap().to_owned();
        assert!(header.starts_with("// Maintained by hand:"), "the first floor's town file is kept by hand: {header}");
        std::fs::write(&town, text.replacen(&header, MARK, 1)).unwrap();
        let (life_of_imported_town, _) = authored(&imported_town, crate::import_life::owns).unwrap();
        assert!(life_of_imported_town.shops.iter().any(|shop| shop.id == "tolbana-smith" && shop.sells.is_empty()), "what an import put on a vendor's shelf is the import's");
        let _ = std::fs::remove_dir_all(imported_town.parent().unwrap());
        // The arsenal and both frontier rewrites are read together so every floor keeps
        // the creatures and levels its life references.
        let life_or_superseded = ["pack-02", "pack-03", "pack-04", "pack-05", "whimsy"];
        let mut packs = vec![root().join("content/cards/pack-04/corrected"), root().join("content/cards/pack-05/corrected")];
        for entry in std::fs::read_dir(root().join("content/cards")).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() && !life_or_superseded.contains(&path.file_name().unwrap().to_str().unwrap()) { packs.push(path); }
        }
        packs.sort();
        let crate::pack::Pack::Arsenal(parts, frontier) = crate::pack::read(&packs).unwrap() else { panic!("the shipped arsenal packs are an arsenal pack") };
        let (_, kept) = into(&dir, &parts, &frontier, &[], false).unwrap_or_else(|error| panic!("the import lands: {error}"));
        assert!(kept.iter().any(|path| path == "arsenal/rapier.kdl"), "a weapon type tuned by hand is kept: {kept:?}");
        let after=sources(&dir);
        let changed:Vec<&str>=before.keys().filter(|path|after.get(*path)!=before.get(*path)).map(String::as_str).chain(after.keys().filter(|path|!before.contains_key(*path)).map(String::as_str)).collect();
        assert!(changed.is_empty(), "the import changed {changed:?}");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    /// The authoring guide teaches by example, and an example that no longer compiles
    /// teaches the wrong thing: each `kdl path=<file>` block of it is written into a copy
    /// of the tree and all three packs are built.
    #[test]
    fn the_authoring_guide_examples_compile() {
        let guide = std::fs::read_to_string(root().join("docs/battle/AUTHORING.md")).unwrap();
        let dir = tree("guide");
        let mut written = 0;
        for block in guide.split("```kdl path=").skip(1) {
            let (path, rest) = block.split_once('\n').expect("a path, then the example");
            let text = rest.split("\n```").next().expect("the example ends");
            let to = dir.join(path.trim());
            assert!(!to.exists(), "{path} is already in the tree; an example adds a file");
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
            written += 1;
        }
        assert!(written >= 3, "the guide has its examples: found {written}");
        builds(&dir, "1");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn every_floor_in_the_tree_compiles_whichever_of_them_are_built() {
        let dir = tree("floors");
        let mut floors: Vec<u32> = std::fs::read_dir(dir.join("floors")).unwrap().filter_map(|entry| entry.unwrap().file_name().to_string_lossy().parse().ok()).collect();
        floors.sort();
        assert!(floors.len() > 1, "the tree holds floors beyond the first: {floors:?}");
        builds(&dir, &floors.iter().map(u32::to_string).collect::<Vec<_>>().join(" "));
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }
}

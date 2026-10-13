//! Cards: a recognised episode told as of a moment, and the one ranked list of them a tab chooses from.
//!
//! A match says what was recognised and is saved with the run. A card is that match with everything
//! attached as of the moment being told (the setup found backwards, the repeats folded in so far, the
//! ending reached, the reasons that can be given), so a tab told at an earlier moment gets the card as it
//! stood then. A card is never saved and is not part of any match's identity.
//!
//! The list is ranked once, here, in integers. Each surface takes a prefix and says nothing of its own
//! about what counts, so what no surface showed, and why, can be listed.

use std::collections::BTreeMap;
use a2_base::{calibration::storytelling as tuning, fixed::mul_div, ids::{EventId, PlayerId}};
use a2_content::{ChronicleDomain, Content};
use a2_sim::World;
use a2_story::{CardSegs, Facts, Form, Program, Seg, Standing, StoryError, StoryMatch, Value, WhyKind};
use crate::{history, notability::{self, Reckoning}, stories::{Reader, Teller}, told::Told};

/// Where a card stands in the list: the top few lead the front page and have chapters, the next have chapters, the next
/// are a line each in what else was said, and the rest are told only in lives and the people index.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Tier { A, B, C, D }

impl Tier {
    pub fn letter(self) -> char { match self { Tier::A => 'A', Tier::B => 'B', Tier::C => 'C', Tier::D => 'D' } }
}

/// What a card is worth, in integers, and from what.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Score {
    /// What its events were worth, the core twice, the best twelve only.
    pub events: i64,
    /// The storylet's weight and stakes, kept as far as episodes of it are rare in this world.
    pub rarity: i64,
    /// How many of the turn, resolution, aftermath and feeling phases were found.
    pub phases: i64,
    pub explained: bool,
    pub total: i64,
}

/// A reason given for a card, with the event it rests on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CardWhy { pub kind: WhyKind, pub event: EventId, pub told: Told }

/// A stage told as a stage.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CardBeat { pub stage: usize, pub event: EventId, pub told: Told }

#[derive(Clone, Debug)]
pub struct Card {
    /// Where the match is among the matches the cards were made from.
    pub index: usize,
    pub pattern: u16,
    pub storylet: String,
    pub form: Form,
    /// What the storylet belongs to, for the limit on how many of one family a surface tells.
    pub family: String,
    /// The event that completed the episode's core; ties end in its ascending id.
    pub core: EventId,
    pub identity: Vec<Value>,
    pub title: Told,
    pub lead: Told,
    pub dek: Option<Told>,
    pub beats: Vec<CardBeat>,
    pub feels: Vec<CardBeat>,
    pub whys: Vec<CardWhy>,
    pub outcome: Option<Told>,
    /// Whether what the card awaits after its core had come, was still awaited within its horizon, or had not come in time.
    pub standing: Standing,
    /// What the record lacks to say why, when no reason was given.
    pub gap: Option<String>,
    pub people: Vec<PlayerId>,
    /// The people it is about, not counting a roster of those who heard or mourned.
    pub principals: Vec<PlayerId>,
    /// Every event the card rests on that had happened, in id order.
    pub events: Vec<EventId>,
    pub score: Score,
}

/// Why a card is not on the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cut {
    /// Another episode of the same storylet and identity stands for it; its core is named.
    Merged(EventId),
    /// Every surface that had room already tells two of its family.
    FamilyCap,
    /// Every surface was full of better cards.
    Budget,
}

#[derive(Clone, Debug)]
pub struct Placed { pub card: Card, pub tier: Option<Tier>, pub cut: Option<Cut> }

/// The cards of one moment: first those with a tier, best first, and then those merged into another.
#[derive(Clone, Debug, Default)]
pub struct Ranked { pub placed: Vec<Placed> }

impl Ranked {
    /// The cards of a tier, best first.
    pub fn tier(&self, tier: Tier) -> impl Iterator<Item = &Card> {
        self.placed.iter().filter(move |placed| placed.tier == Some(tier)).map(|placed| &placed.card)
    }
    pub fn len(&self) -> usize { self.placed.len() }
    pub fn is_empty(&self) -> bool { self.placed.is_empty() }
}

/// What ranking needs of a card; separate from the card so that the order can be checked without a world.
#[derive(Clone, Debug)]
pub struct Entry { pub core: EventId, pub pattern: u16, pub identity: Vec<Value>, pub family: String, pub total: i64 }

/// Where an entry stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placement {
    Tier(Tier),
    /// Not on a surface of the page: the tier D that is left, and why no better one was open.
    Left(Cut),
    Merged(EventId),
}

/// Places entries. Of those with one storylet and identity the best stands and the rest are merged into it. The best of what remains
/// takes the places of the chapters and then of the lines, each surface telling at most `family_limit` of a family; a card that
/// a surface turned away for its family goes on to the next, and what no surface took is tier D. Best is the higher total, ties
/// ending in the ascending id of the core.
pub fn place(entries: &[Entry], family_limit: usize) -> Vec<Placement> {
    let order = |a: &usize, b: &usize| entries[*b].total.cmp(&entries[*a].total).then(entries[*a].core.cmp(&entries[*b].core));
    let mut by_strength: Vec<usize> = (0..entries.len()).collect();
    by_strength.sort_by(order);
    let mut out: Vec<Option<Placement>> = vec![None; entries.len()];
    let mut standing = BTreeMap::<(u16, &[Value]), usize>::new();
    // The chapters take the top cards, then the lines; the first few of the chapters lead.
    let mut surfaces = [(tuning::CARDS_LEAD + tuning::CARDS_CHAPTER, BTreeMap::<&str, usize>::new(), 0usize), (tuning::CARDS_ALSO, BTreeMap::new(), 0)];
    for at in by_strength {
        let entry = &entries[at];
        if let Some(stands) = standing.get(&(entry.pattern, entry.identity.as_slice())) { out[at] = Some(Placement::Merged(entries[*stands].core)); continue; }
        standing.insert((entry.pattern, entry.identity.as_slice()), at);
        let mut capped = false;
        let mut placement = None;
        for (surface, (room, families, taken)) in surfaces.iter_mut().enumerate() {
            if *taken >= *room { continue; }
            let told = families.entry(entry.family.as_str()).or_default();
            if *told >= family_limit { capped = true; continue; }
            *told += 1;
            placement = Some(Placement::Tier(if surface == 1 { Tier::C } else if *taken < tuning::CARDS_LEAD { Tier::A } else { Tier::B }));
            *taken += 1;
            break;
        }
        out[at] = Some(placement.unwrap_or(Placement::Left(if capped { Cut::FamilyCap } else { Cut::Budget })));
    }
    out.into_iter().map(|placed| placed.expect("every entry is placed")).collect()
}

/// Segments told in the teller's own way: people and places as links, a sentence as the chronicle says it, a motive as the digest gives it.
fn told(teller: &Teller<'_>, segs: &[Seg], motive: &dyn Fn(EventId) -> Option<Told>) -> Option<Told> {
    let mut told = Told::default();
    for seg in segs {
        match seg {
            Seg::Text(text) => told.push(text.as_str()),
            Seg::Value(value) => told.push(teller.value(value)),
            // The people and the place the event names stay links, so that a dead one is told by the name as everywhere else.
            Seg::Sentence(event) => {
                let recorded = &teller.world.chronicle[event.index()];
                let mut names: Vec<(String, crate::told::Entity)> = recorded.actors.iter().map(|who| (history::player_name(teller.world, teller.content, *who).to_owned(), crate::told::Entity::Player(*who))).collect();
                names.push((teller.content.locations[recorded.location.index()].name.clone(), crate::told::Entity::Location(recorded.location)));
                told.push(crate::motive::link_names(history::sentence(teller.world, recorded, &[]), names));
            },
            Seg::Reasons(event) => told.push(motive(*event)?),
        }
    }
    Some(told)
}

fn card_of(teller: &Teller<'_>, reader: &Reader<'_>, reckoning: &Reckoning, index: usize, matched: &StoryMatch, motive: &dyn Fn(EventId) -> Option<Told>) -> Card {
    let program = teller.program;
    let world = teller.world;
    let facts = Facts::new(program, matched.pattern, matched, reader, u32::try_from(world.chronicle.len()).expect("a chronicle fits its ids"), world.time);
    let segs: CardSegs = facts.card();
    // A card is open only while what it awaits can still come; one told open past its horizon is a bug in the reading, not a page to print.
    assert!(segs.standing != Standing::Open || facts.awaited_until().is_some_and(|until| world.time <= until), "card of event {} is open past its horizon", matched.completed.0);
    let say = |segs: &[Seg]| told(teller, segs, motive);
    let whys: Vec<CardWhy> = segs.whys.iter().filter_map(|why| Some(CardWhy { kind: why.kind, event: why.event, told: say(&why.segs)? })).collect();
    let pattern = &program.definition.patterns[usize::from(matched.pattern)];
    let events = facts.events();
    let people: Vec<PlayerId> = facts.cast().into_iter().filter_map(|value| match value { Value::Entity(named) if named.domain.0 == ChronicleDomain::Person as u16 => Some(PlayerId(named.id)), _ => None }).collect();
    let principals: Vec<PlayerId> = facts.principals().into_iter().filter_map(|value| match value { Value::Entity(named) if named.domain.0 == ChronicleDomain::Person as u16 => Some(PlayerId(named.id)), _ => None }).collect();
    let phases = i64::try_from(segs.phases.iter().filter(|phase| phase.closes()).count()).expect("a few phases");
    let explained = !whys.is_empty();
    let gap = if whys.is_empty() { segs.gap.clone() } else { None };
    let mut worth: Vec<i64> = events.iter().map(|event| reckoning.parts(event.index()).total()).chain(std::iter::once(reckoning.parts(matched.completed.index()).total())).collect();
    worth.sort_unstable_by(|a, b| b.cmp(a));
    let beat = |beats: &[a2_story::CardBeat]| beats.iter().filter_map(|beat| Some(CardBeat { stage: beat.stage, event: beat.event, told: say(&beat.segs)? })).collect::<Vec<_>>();
    Card {
        index, pattern: matched.pattern, storylet: pattern.name.clone(), form: program.form(matched.pattern),
        family: pattern.family.clone().unwrap_or_else(|| pattern.name.clone()),
        core: matched.completed, identity: matched.cast.clone(),
        title: say(&segs.title).unwrap_or_default(), lead: say(&segs.lead).unwrap_or_default(),
        dek: segs.dek.as_deref().and_then(say),
        beats: beat(&segs.beats), feels: beat(&segs.feels), whys,
        outcome: segs.outcome.as_deref().and_then(say), standing: segs.standing, gap,
        people, principals, events,
        score: Score { events: worth.iter().take(12).sum(), rarity: 0, phases, explained, total: 0 },
    }
}

/// The cards of a world as it stands, ranked. `matches` are those recognised in it; a match whose events had not all happened
/// is not told. `motive` gives the reasons recorded for an event, or nothing where it records none.
pub fn rank(program: &Program, world: &World, content: &Content, reckoning: &Reckoning, matches: &[StoryMatch], motive: &dyn Fn(EventId) -> Option<Told>) -> Result<Ranked, StoryError> {
    let teller = Teller { program, world, content };
    let reader = Reader::new(world, content, program)?;
    let mut cards: Vec<Card> = matches.iter().enumerate()
        .filter(|(_, matched)| !matched.repeat && program.has_card(matched.pattern) && program.form(matched.pattern) != Form::Habit && matched.completed.index() < world.chronicle.len())
        .map(|(index, matched)| card_of(&teller, &reader, reckoning, index, matched, motive)).collect();
    // How common an episode of this storylet is in this world decides how much its authored weight is worth.
    let limit = notability::rare_limit(world.players.len());
    let mut times = BTreeMap::<u16, i64>::new();
    for card in &cards { *times.entry(card.pattern).or_default() += 1; }
    for card in &mut cards {
        let pattern = &program.definition.patterns[usize::from(card.pattern)];
        card.score.rarity = notability::kept(i64::from(pattern.weight) + i64::from(pattern.stakes), times[&card.pattern], limit);
        let permille = 1000 + 100 * card.score.phases + if card.score.explained { 100 } else { 0 };
        card.score.total = mul_div(card.score.events + card.score.rarity, permille, 1000);
    }
    let entries: Vec<Entry> = cards.iter().map(|card| Entry { core: card.core, pattern: card.pattern, identity: card.identity.clone(), family: card.family.clone(), total: card.score.total }).collect();
    let placement = place(&entries, tuning::STORIES_A_FAMILY);
    let mut placed: Vec<Placed> = placement.into_iter().zip(cards).map(|(placement, card)| match placement {
        Placement::Tier(tier) => Placed { card, tier: Some(tier), cut: None },
        Placement::Left(cut) => Placed { card, tier: Some(Tier::D), cut: Some(cut) },
        Placement::Merged(into) => Placed { card, tier: None, cut: Some(Cut::Merged(into)) },
    }).collect();
    // Best first within a tier, and the merged last.
    placed.sort_by_key(|placed| (placed.tier.is_none(), placed.tier, std::cmp::Reverse(placed.card.score.total), placed.card.core));
    Ok(Ranked { placed })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(core: u32, pattern: u16, identity: u32, family: &str, total: i64) -> Entry {
        Entry { core: EventId(core), pattern, identity: vec![Value::Number(identity as i32)], family: family.into(), total }
    }

    #[test]
    fn the_better_episode_of_one_identity_stands_and_the_other_is_merged_into_it() {
        let entries = [entry(10, 0, 1, "crime", 500), entry(20, 0, 1, "crime", 900), entry(30, 0, 2, "crime", 100)];
        assert_eq!(place(&entries, 2), [Placement::Merged(EventId(20)), Placement::Tier(Tier::A), Placement::Tier(Tier::A)]);
    }

    #[test]
    fn ties_end_in_the_ascending_id_of_the_core() {
        // Four cards of one worth are taken in the order of their cores, so the highest core is the first to miss the lead.
        let entries = [entry(40, 0, 1, "a", 700), entry(30, 1, 1, "b", 700), entry(10, 2, 1, "c", 700), entry(20, 3, 1, "d", 700)];
        assert_eq!(place(&entries, 2), [Placement::Tier(Tier::B), Placement::Tier(Tier::A), Placement::Tier(Tier::A), Placement::Tier(Tier::A)]);
    }

    #[test]
    fn a_family_is_told_at_most_twice_on_a_surface_and_the_third_goes_on_to_the_next() {
        let entries = [entry(1, 0, 1, "love", 900), entry(2, 1, 1, "love", 800), entry(3, 2, 1, "love", 700), entry(4, 3, 1, "work", 100)];
        assert_eq!(place(&entries, 2), [Placement::Tier(Tier::A), Placement::Tier(Tier::A), Placement::Tier(Tier::C), Placement::Tier(Tier::A)]);
    }

    #[test]
    fn what_no_surface_has_room_or_family_room_for_is_tier_d_and_says_why() {
        // Two families fill the chapters and the lines at two each on each surface, and the rest are left for their family.
        let entries: Vec<Entry> = (0..26).map(|at| entry(at, at as u16, 1, if at % 2 == 0 { "love" } else { "work" }, 1000 - i64::from(at))).collect();
        let placed = place(&entries, 2);
        assert_eq!(placed.iter().filter(|placement| matches!(placement, Placement::Tier(_))).count(), 8);
        assert!(placed.iter().skip(8).all(|placement| *placement == Placement::Left(Cut::FamilyCap)));
        // Many families fill the places and the rest are left for want of room.
        let entries: Vec<Entry> = (0..26).map(|at| entry(at, at as u16, 1, &format!("family {at}"), 1000 - i64::from(at))).collect();
        let placed = place(&entries, 2);
        assert_eq!(placed.iter().filter(|placement| matches!(placement, Placement::Tier(_))).count(), 20);
        assert!(placed[20..].iter().all(|placement| *placement == Placement::Left(Cut::Budget)));
    }
    #[test]
    fn a_sentence_segment_keeps_the_people_it_names_as_mentions() {
        let (content, world) = crate::test_run::twelve_days();
        let program = Program::build(a2_story::ProgramDef::default()).expect("an empty program builds");
        let teller = Teller { program: &program, world, content };
        let (event, who) = world.chronicle.iter().find_map(|event| {
            let first = *event.actors.first()?;
            history::sentence(world, event, &[]).contains(history::player_name(world, content, first)).then_some((event.id, first))
        }).expect("some event of the run names its first actor");
        let told = told(&teller, &[Seg::Sentence(event)], &|_| None).expect("a sentence is told");
        assert!(told.mentions.iter().any(|mention| mention.entity == crate::told::Entity::Player(who)), "{told:?}");
    }
}

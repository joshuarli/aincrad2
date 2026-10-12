//! `worldlab stories RUN --cards` and `--cut`: the cards of a run as they read, and what no surface showed and why.
//!
//! The surfaces here are the ones the ranked list names for a whole run: the cards of tiers A and B have a chapter,
//! tier C a line each in what else was said, tier D live only in lives and the people index. A storylet with no
//! card keeps its one line, said of the best of its matches. Reach is counted for the world tab, which tells the whole run.

use std::collections::{BTreeMap, BTreeSet};
use a2_analysis::{biography::BiographyIndex, cards::{self, Cut, Ranked, Tier}, motive::{CauseIndex, CauseIndexParts, Motive, Slot}, notability::Reckoning, ties::Ties, told::Told, why::Decisions};
use a2_base::ids::EventId;
use a2_story::{Form, Standing, StoryMatch};
use crate::{Result, storage::SavedRun};

/// How many lines a tab tells of the stories no card took in.
const LINES_OF_UNCARDED_STORIES: usize = 12;

/// Gives the reasons recorded for an event, from the same digest the pages use. Decisions are regenerated only where a run kept them.
struct Digests<'a> { saved: &'a SavedRun, decisions: Decisions, ties: std::rc::Rc<Ties>, index: CauseIndex<'a>, reckoning: &'a Reckoning }

impl<'a> Digests<'a> {
    fn new(saved: &'a SavedRun, reckoning: &'a Reckoning, causes: &CauseIndexParts) -> Self {
        Self { saved, decisions: Decisions::new(saved.world.players.len(), &saved.decisions), ties: a2_analysis::frozen::ties(&saved.world, &saved.content), index: CauseIndex::over(&saved.world, causes), reckoning }
    }
    fn reasons(&self, event: EventId) -> Option<Told> {
        let digest = Motive::new(&self.saved.world, &self.decisions, &self.ties, self.reckoning, &self.index).digest(&self.saved.world.chronicle[event.index()]);
        // What drove the act: what it followed and what moved them, not the opportunity or what came of it.
        let reasons: Vec<Told> = digest.lines.iter().filter(|line| matches!(line.slot, Slot::Trigger | Slot::Want | Slot::Alternatives)).map(|line| line.told.clone()).collect();
        if reasons.is_empty() { None } else { Some(Told::join(reasons, " ")) }
    }
}

/// The ranked cards of a run as it stands in `saved.world`, with the reasons the pages give.
pub fn ranked(saved: &SavedRun, reckoning: &Reckoning) -> Result<Ranked> { ranked_among(saved, reckoning, &saved.recognised.matches, &CauseIndexParts::of(&saved.world)) }

/// As `ranked`, of some of the run's matches: a tab ranks the ones that completed in the stretch it tells.
pub fn ranked_among(saved: &SavedRun, reckoning: &Reckoning, matches: &[StoryMatch], causes: &CauseIndexParts) -> Result<Ranked> {
    let digests = Digests::new(saved, reckoning, causes);
    Ok(cards::rank(&saved.story_program, &saved.world, &saved.content, reckoning, matches, &|event| digests.reasons(event))?)
}

fn reason(cut: Cut) -> String {
    match cut {
        Cut::Merged(into) => format!("merged into #{}", into.0),
        Cut::FamilyCap => "family cap".to_owned(),
        Cut::Budget => "budget".to_owned(),
    }
}

fn day(saved: &SavedRun, event: EventId) -> u32 { saved.world.chronicle[event.index()].time.day() }

/// Prints each card of the run, best first: its tier, score and words.
pub fn print_cards(saved: &SavedRun, storylet: Option<&str>) -> Result<()> {
    let reckoning = Reckoning::new(&saved.world, &saved.content);
    let ranked = ranked(saved, &reckoning)?;
    for placed in ranked.placed.iter().filter(|placed| storylet.is_none_or(|wanted| placed.card.storylet == wanted)) {
        let card = &placed.card;
        let place = match (placed.tier, placed.cut) {
            (Some(tier), None) => format!("tier {}", tier.letter()),
            (Some(tier), Some(cut)) => format!("tier {}: {}", tier.letter(), reason(cut)),
            (None, Some(cut)) => format!("cut: {}", reason(cut)),
            (None, None) => unreachable!("a card is placed or cut"),
        };
        println!("[{place}] {} #{}, day {}  score {} (events {}, rarity {}, phases {}, explained {})", card.storylet, card.core.0, day(saved, card.core), card.score.total, card.score.events, card.score.rarity, card.score.phases, card.score.explained);
        println!("  {}", card.title.text);
        println!("  {}", card.lead.text);
        if let Some(dek) = &card.dek { println!("  {}", dek.text); }
        for beat in &card.beats { println!("    day {}: {}", day(saved, beat.event), beat.told.text); }
        for why in &card.whys { println!("  why ({}): {}", why.kind.name(), why.told.text); }
        if let Some(gap) = &card.gap { println!("  why: [gap] {gap}"); }
        for feel in &card.feels { println!("    felt: {}", feel.told.text); }
        if let Some(outcome) = &card.outcome {
            let standing = match card.standing { Standing::Settled => "ended", Standing::Open => "still open", Standing::Lapsed => "lapsed" };
            println!("  {standing}: {}", outcome.text);
        }
        println!("  rests on {} events; {} people", card.events.len(), card.people.len());
    }
    Ok(())
}

/// What happened to the matches of one storylet.
#[derive(Default)]
struct Row { matches: usize, reached: usize, reasons: BTreeMap<String, usize> }

/// Prints how many of the run's matches and told lines reach some surface, and for those that do not, why.
pub fn print_cut(saved: &SavedRun) -> Result<()> {
    let program = &saved.story_program;
    let (world, content) = (&saved.world, &saved.content);
    let reckoning = Reckoning::new(world, content);
    let ranked = ranked(saved, &reckoning)?;
    let matches = &saved.recognised.matches;
    let name = |pattern: u16| saved.story.definition.patterns[usize::from(pattern)].name.as_str();

    // The page tells a dozen lines of what no thread took: the best match of each storylet that has no card, and each card of a tier that has
    // a place, all weighed against one another. A card of tier D, and one merged into another, has none. `fate` says why a match has no line.
    let weight = |matched: &StoryMatch| matched.evidence.iter().take(8).map(|id| reckoning.parts(id.index()).total()).sum::<i64>();
    let mut fate = BTreeMap::<usize, String>::new();
    let mut lines: Vec<(i64, usize, bool)> = Vec::new();
    // The cards of tiers A and B are chapters (the first few lead the front page) and are on the page whatever the lines do.
    let mut chapters = BTreeSet::<usize>::new();
    for placed in &ranked.placed {
        match (placed.tier, placed.cut) {
            (Some(Tier::D), Some(cut)) => { fate.insert(placed.card.index, format!("tier D, {} (lives only)", reason(cut))); }
            (Some(Tier::A | Tier::B), _) => { chapters.insert(placed.card.index); }
            (Some(_), _) => lines.push((placed.card.score.total, placed.card.index, true)),
            (None, Some(cut)) => { fate.insert(placed.card.index, reason(cut)); }
            (None, None) => unreachable!("a card is placed or cut"),
        }
    }
    for (index, matched) in matches.iter().enumerate().filter(|(_, matched)| !matched.repeat && !program.has_card(matched.pattern)) {
        fate.insert(index, if program.history(matched.pattern).is_empty() { "no line for the page (lives only)".to_owned() } else { "outweighed (one line for each storylet)".to_owned() });
    }
    for pattern in 0..saved.story.definition.patterns.len() {
        let pattern = u16::try_from(pattern).expect("a story pack's storylets fit their index");
        if program.has_card(pattern) || program.history(pattern).is_empty() { continue; }
        if let Some((index, matched)) = matches.iter().enumerate().filter(|(_, matched)| matched.pattern == pattern && !matched.repeat).min_by_key(|(_, matched)| (std::cmp::Reverse(weight(matched)), matched.completed, matched.cast.clone())) { lines.push((weight(matched), index, false)); }
    }
    lines.sort_by_key(|(worth, index, _)| (std::cmp::Reverse(*worth), matches[*index].completed));
    let mut on_page = chapters.clone();
    for (at, (_, index, _)) in lines.iter().enumerate() {
        if at < LINES_OF_UNCARDED_STORIES { on_page.insert(*index); fate.remove(index); }
        else { fate.insert(*index, "budget (the tab tells a dozen such lines)".to_owned()); }
    }

    // A told line reaches a life when that person's life story holds a line resting on the same events.
    let lives = BiographyIndex::with(world, content, &reckoning.scores(), &saved.recognised.lines, &[]);
    let told_lines = saved.recognised.lines.len();
    let mut in_a_life = 0usize;
    let mut lived = BTreeSet::<usize>::new();
    for line in &saved.recognised.lines {
        if lives.lines(line.player).iter().any(|held| held.evidence == line.evidence) {
            in_a_life += 1;
            lived.extend(matches.iter().enumerate().filter(|(_, matched)| matched.pattern == line.pattern && line.evidence.iter().all(|event| matched.evidence.contains(event))).map(|(index, _)| index));
        }
    }

    let mut rows = BTreeMap::<&str, Row>::new();
    for (index, matched) in matches.iter().enumerate().filter(|(_, matched)| !matched.repeat) {
        let row = rows.entry(name(matched.pattern)).or_default();
        row.matches += 1;
        if on_page.contains(&index) || lived.contains(&index) { row.reached += 1; }
        else if let Some(why) = fate.get(&index) { *row.reasons.entry(why.clone()).or_default() += 1; }
    }
    let counted = matches.iter().filter(|matched| !matched.repeat).count();
    let carded = matches.iter().filter(|matched| !matched.repeat && program.has_card(matched.pattern) && program.form(matched.pattern) != Form::Habit).count();
    println!("{} players, {} days; {} matches, {} that are not repeats ({} with a card, {} without)", world.players.len(), world.time.day(), matches.len(), counted, carded, counted - carded);
    let merged = ranked.placed.iter().filter(|placed| placed.tier.is_none()).count();
    let standing = |wanted: Standing| ranked.placed.iter().filter(|placed| placed.tier.is_some() && placed.card.standing == wanted).count();
    println!("cards that await something after their core: {} open within their horizon, {} lapsed, {} settled or awaiting nothing", standing(Standing::Open), standing(Standing::Lapsed), standing(Standing::Settled));
    let tiers: Vec<String> = [Tier::A, Tier::B, Tier::C, Tier::D].iter().map(|tier| format!("{} {}", tier.letter(), ranked.tier(*tier).count())).collect();
    println!("cards: {} episodes told ({}); {merged} merged into another of the same storylet and identity", ranked.len(), tiers.join(", "));
    let only_in_a_life = lived.difference(&on_page).filter(|index| !matches[**index].repeat).count();
    let page_cards = chapters.len() + lines.iter().take(LINES_OF_UNCARDED_STORIES).filter(|(_, _, card)| *card).count();
    let behind: usize = chapters.iter().map(|index| ranked.placed.iter().find(|placed| placed.card.index == *index).map_or(0, |placed| placed.card.events.len())).sum::<usize>()
        + lines.iter().take(LINES_OF_UNCARDED_STORIES).map(|(_, index, card)| if *card { ranked.placed.iter().find(|placed| placed.card.index == *index).map_or(0, |placed| placed.card.events.len()) } else { matches[*index].evidence.len() }).sum::<usize>();
    println!("matches that reach some surface: {} of {counted} ({} on the page, {page_cards} of them cards and {} of those chapters, {only_in_a_life} more only in a life story)", on_page.len() + only_in_a_life, on_page.len(), chapters.len());
    println!("events the page's lines rest on: {behind}");
    println!("told lines: {told_lines}; in some life story: {in_a_life} ({}%)", if told_lines == 0 { 0 } else { in_a_life * 100 / told_lines });
    println!();
    println!("{:<52} {:>7} {:>7}  why the rest were cut", "storylet", "matches", "reach");
    for (storylet, row) in &rows {
        let reasons: Vec<String> = row.reasons.iter().map(|(reason, count)| format!("{count} {reason}")).collect();
        println!("{storylet:<52} {:>7} {:>7}  {}", row.matches, row.reached, reasons.join("; "));
    }
    Ok(())
}

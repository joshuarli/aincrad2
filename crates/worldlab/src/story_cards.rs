//! `worldlab stories RUN --cards` and `--cut`: the cards of a run as they read, and what no surface showed and why.
//!
//! The surfaces here are the ones the ranked list names for a whole run: the cards of tiers A and B have a chapter,
//! tier C a line each in what else was said, tier D live only in lives and the people index. A storylet with no
//! card keeps its one line, said of the best of its matches. Reach is counted for the world tab, which tells the whole run.

use std::collections::{BTreeMap, BTreeSet};
use a2_analysis::{biography::BiographyIndex, cards::{self, Cut, Ranked, Tier}, motive::{CauseIndex, Motive, Slot}, notability::Reckoning, ties::Ties, told::Told, why::Decisions};
use a2_base::ids::EventId;
use a2_story::{Form, StoryMatch};
use crate::{Result, storage::SavedRun};

/// How many lines a tab tells of the stories no card took in.
const LINES_OF_UNCARDED_STORIES: usize = 12;

/// Gives the reasons recorded for an event, from the same digest the pages use. Decisions are regenerated only where a run kept them.
struct Digests<'a> { saved: &'a SavedRun, decisions: Decisions, ties: Ties, index: CauseIndex<'a>, reckoning: &'a Reckoning }

impl<'a> Digests<'a> {
    fn new(saved: &'a SavedRun, reckoning: &'a Reckoning) -> Self {
        Self { saved, decisions: Decisions::new(saved.world.players.len(), &saved.decisions), ties: Ties::new(&saved.world, &saved.content), index: CauseIndex::new(&saved.world), reckoning }
    }
    fn reasons(&self, event: EventId) -> Option<Told> {
        let digest = Motive::new(&self.saved.world, &self.decisions, &self.ties, self.reckoning, &self.index).digest(&self.saved.world.chronicle[event.index()]);
        // What drove the act: what it followed and what moved them, not the opportunity or what came of it.
        let reasons: Vec<Told> = digest.lines.iter().filter(|line| matches!(line.slot, Slot::Trigger | Slot::Want | Slot::Alternatives)).map(|line| line.told.clone()).collect();
        if reasons.is_empty() { None } else { Some(Told::join(reasons, " ")) }
    }
}

/// The ranked cards of a run as it stands in `saved.world`, with the reasons the pages give.
pub fn ranked(saved: &SavedRun, reckoning: &Reckoning) -> Result<Ranked> {
    let digests = Digests::new(saved, reckoning);
    Ok(cards::rank(&saved.story_program, &saved.world, &saved.content, reckoning, &saved.recognised.matches, &|event| digests.reasons(event))?)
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
        if let Some(outcome) = &card.outcome { println!("  ended: {}", outcome.text); }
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
    let mut rows = BTreeMap::<&str, Row>::new();
    let mut on_page = BTreeSet::<usize>::new();

    // A card of tier A, B or C is told on a chapter or a line of its own; one of tier D, and one cut, is not.
    for placed in &ranked.placed {
        let row = rows.entry(name(placed.card.pattern)).or_default();
        row.matches += 1;
        match (placed.tier, placed.cut) {
            (Some(Tier::D), Some(cut)) => *row.reasons.entry(format!("tier D, {} (lives and the people index only)", reason(cut))).or_default() += 1,
            (Some(_), _) => { row.reached += 1; on_page.insert(placed.card.index); }
            (None, Some(cut)) => *row.reasons.entry(reason(cut)).or_default() += 1,
            (None, None) => unreachable!("a card is placed or cut"),
        }
    }

    // A storylet with no card keeps one line, said of the best of its matches, and the tab tells so many such lines.
    let weight = |matched: &StoryMatch| matched.evidence.iter().take(8).map(|id| reckoning.parts(id.index()).total()).sum::<i64>();
    let mut best: Vec<(u16, usize)> = Vec::new();
    for pattern in 0..saved.story.definition.patterns.len() {
        let pattern = u16::try_from(pattern).expect("a story pack's storylets fit their index");
        if program.has_card(pattern) || program.history(pattern).is_empty() { continue; }
        if let Some((index, _)) = matches.iter().enumerate().filter(|(_, matched)| matched.pattern == pattern && !matched.repeat).min_by_key(|(_, matched)| (std::cmp::Reverse(weight(matched)), matched.completed, matched.cast.clone())) { best.push((pattern, index)); }
    }
    best.sort_by_key(|(pattern, index)| (std::cmp::Reverse(weight(&matches[*index])), *pattern));
    let shown: BTreeSet<usize> = best.iter().take(LINES_OF_UNCARDED_STORIES).map(|(_, index)| *index).collect();
    for (index, matched) in matches.iter().enumerate().filter(|(_, matched)| !matched.repeat && !program.has_card(matched.pattern)) {
        let row = rows.entry(name(matched.pattern)).or_default();
        row.matches += 1;
        if shown.contains(&index) { row.reached += 1; on_page.insert(index); }
        else if best.iter().any(|(_, kept)| *kept == index) { *row.reasons.entry("budget (the tab tells a dozen such lines)".into()).or_default() += 1; }
        else if program.history(matched.pattern).is_empty() { *row.reasons.entry("no line for the page (lives only)".into()).or_default() += 1; }
        else { *row.reasons.entry("outweighed (one line for each storylet)".into()).or_default() += 1; }
    }

    // A told line reaches a life when that person's life story holds a line resting on the same events.
    let scores = reckoning.scores();
    let lives = BiographyIndex::with(world, content, &scores, &saved.recognised.lines, &[]);
    let told_lines = saved.recognised.lines.len();
    let mut in_a_life = 0usize;
    let mut lived_matches = BTreeSet::<usize>::new();
    for line in &saved.recognised.lines {
        let held = lives.lines(line.player).iter().any(|held| held.evidence == line.evidence);
        if held { in_a_life += 1; }
        if held { for (index, matched) in matches.iter().enumerate() { if matched.pattern == line.pattern && line.evidence.iter().all(|event| matched.evidence.contains(event)) { lived_matches.insert(index); } } }
    }
    for index in &lived_matches {
        if !on_page.contains(index) { rows.entry(name(matches[*index].pattern)).or_default().reached += 1; }
    }

    let counted = matches.iter().filter(|matched| !matched.repeat).count();
    let carded = matches.iter().filter(|matched| !matched.repeat && program.has_card(matched.pattern) && program.form(matched.pattern) != Form::Habit).count();
    println!("{} players, {} days; {} matches, {} that are not repeats ({} with a card, {} without)", world.players.len(), world.time.day(), matches.len(), counted, carded, counted - carded);
    let merged = ranked.placed.iter().filter(|placed| placed.tier.is_none()).count();
    let tiers: Vec<String> = [Tier::A, Tier::B, Tier::C, Tier::D].iter().map(|tier| format!("{} {}", tier.letter(), ranked.tier(*tier).count())).collect();
    println!("cards: {} episodes told ({}); {merged} merged into another of the same storylet and identity", ranked.len(), tiers.join(", "));
    let only_in_a_life = lived_matches.difference(&on_page).count();
    println!("matches that reach some surface: {} of {counted} ({} on the page, {only_in_a_life} more only in a life story)", on_page.len() + only_in_a_life, on_page.len());
    println!("told lines: {told_lines}; in some life story: {in_a_life} ({}%)", if told_lines == 0 { 0 } else { in_a_life * 100 / told_lines });
    println!();
    println!("{:<52} {:>7} {:>7}  why the rest were cut", "storylet", "matches", "reach");
    for (storylet, row) in &rows {
        let reasons: Vec<String> = row.reasons.iter().map(|(reason, count)| format!("{count} {reason}")).collect();
        println!("{storylet:<52} {:>7} {:>7}  {}", row.matches, row.reached, reasons.join("; "));
    }
    Ok(())
}

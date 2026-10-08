//! What gives a life a shape: lines joined by the cause the chronicle records, cut into
//! chapters at the real turns, and closed on where the person stands.

use a2_base::ids::PlayerId;
use crate::told::{Entity, Told};
use super::{BiographyLine, Context};

/// The most chapters a life is cut into, and the fewest lines a chapter holds before the next turn may begin another.
pub const MAX_CHAPTERS: usize = 5;
const MIN_CHAPTER: usize = 2;

impl Context<'_> {
    /// Whether `later` rests on something `earlier` rests on: one of its events was caused directly by one of theirs.
    fn caused_by(&self, earlier: &BiographyLine, later: &BiographyLine) -> bool {
        later.evidence.iter().any(|id| self.causes.direct(&self.world.chronicle[id.index()]).iter().any(|cause| earlier.evidence.contains(cause)))
    }

    /// Lines in time order, a line that rests on the one before it told with it as one sentence and its "because".
    /// A turn in either is a turn in both.
    pub(super) fn join_caused(&self, lines: Vec<(BiographyLine, bool)>) -> Vec<(BiographyLine, bool)> {
        let mut out: Vec<(BiographyLine, bool)> = Vec::with_capacity(lines.len());
        for (line, turn) in lines {
            let Some((previous, previous_turn)) = out.last_mut() else { out.push((line, turn)); continue; };
            if previous.evidence.is_empty() || line.evidence.is_empty() || !self.caused_by(previous, &line) { out.push((line, turn)); continue; }
            let earlier = Told { text: previous.text.trim_end_matches('.').to_owned(), mentions: previous.mentions.clone() };
            // A sentence that begins on a name keeps its capital; one that begins on a verb does not.
            let mut later = Told { text: line.text.clone(), mentions: line.mentions.clone() };
            if !later.mentions.iter().any(|mention| mention.range.start == 0) {
                if let Some(first) = later.text.chars().next() {
                    let lower: String = first.to_lowercase().collect();
                    if lower.len() == first.len_utf8() { later.text.replace_range(..first.len_utf8(), &lower); }
                }
            }
            let name = super::shape_name("life-because", previous.evidence[0].0);
            let told = Told::fill(&name, &self.authored(&name).text, &[("{earlier}", earlier), ("{later}", later)]);
            previous.text = told.text;
            previous.mentions = told.mentions;
            previous.to = previous.to.max(line.to);
            for id in line.evidence { if !previous.evidence.contains(&id) { previous.evidence.push(id); } }
            *previous_turn |= turn;
        }
        out
    }

    /// Where someone stands at the end of what is told, for the living: their way of getting by, their level
    /// and what they are still after.
    pub(super) fn closing(&self, player: PlayerId) -> Option<Told> {
        let person = &self.world.players[player.index()];
        if !person.is_alive() { return None; }
        let level = Told::from(person.body.level.to_string().as_str());
        let after = person.mind.goals.iter().next().map(|goal| format!("life-after-{}", self.content.goals[goal.kind.index()].name))
            .filter(|name| self.templates.contains_key(name.as_str()))
            .map_or_else(Told::default, |name| self.template(&name, &[]));
        Some(match person.mind.career {
            Some(career) => self.template("life-now", &[("{career}", Told::naming(&self.content.careers[career.index()].name.replace('-', " "), Entity::Career(career))), ("{level}", level), ("{after}", after)]),
            None => self.template("life-now-unsettled", &[("{level}", level), ("{after}", after)]),
        })
    }
}

/// Where the chapters of a life begin: at each turn that comes after at least two lines, up to the most chapters a life has.
pub fn cut(turns: &[bool]) -> Vec<usize> {
    let mut starts = vec![0];
    for (at, turn) in turns.iter().enumerate().skip(1) {
        if *turn && at - starts[starts.len() - 1] >= MIN_CHAPTER && starts.len() < MAX_CHAPTERS && turns.len() - at >= 1 { starts.push(at); }
    }
    starts
}

//! Where daily life enters a decision. Making, the larder, a home, leisure and the shelf each say
//! what they would have the person do now, and the one that matters most is done.

use a2_content::Content;
use a2_protocol::{Act, Action, MAX_ACTS_PER_TURN};
use super::Deliberation;

mod making;
pub(super) use making::{book_worth, could_hunt, lesson_value, loan_value};
pub(super) mod larder;
pub(in crate::agent) mod water;
mod home;
mod leisure;
mod apothecary;
mod medicine;
pub(super) use apothecary::{pack, wanted_remedy};
pub(super) use medicine::urgent as tend_urgently;
pub(super) use home::{lodging, tenancy_value};

/// Something daily life would have a person do now and how much it matters to them. With
/// no action it is done in passing, and the plan goes on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate { pub score: i32, pub acts: Vec<Act>, pub action: Option<Action> }

/// The candidate that matters most among those whose acts fit in `room`. Between equals
/// the one offered first wins.
fn choose(offered: impl IntoIterator<Item = Candidate>, room: usize) -> Option<Candidate> {
    let mut best: Option<Candidate> = None;
    for candidate in offered {
        if candidate.acts.len() <= room && best.as_ref().is_none_or(|held| candidate.score > held.score) { best = Some(candidate); }
    }
    best
}

/// What daily life adds to a turn: the acts of whatever matters most, and its action if
/// it has one. Each part is asked in a fixed order, which settles ties between them.
pub(super) fn upkeep(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    let offered = making::candidates(view, content).into_iter().chain(larder::candidates(view, content)).chain(water::candidates(view, content)).chain(home::candidates(view, content)).chain(leisure::candidates(view, content)).chain(apothecary::candidates(view, content)).chain(medicine::candidates(view, content));
    let chosen = choose(offered, MAX_ACTS_PER_TURN.saturating_sub(acts.len()))?;
    acts.extend(chosen.acts);
    chosen.action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{pack, subjective, view};
    use crate::agent::Deliberation;

    fn candidate(score: i32, minutes: u16, acts: usize) -> Candidate { Candidate { score, acts: vec![Act::LeaveParty; acts], action: Some(Action::Wait { minutes }) } }

    #[test]
    fn the_candidate_that_matters_most_is_chosen_and_the_first_offered_wins_a_tie() {
        assert_eq!(choose([], 8), None);
        assert_eq!(choose([candidate(3, 1, 0), candidate(9, 2, 0), candidate(9, 3, 0), candidate(-4, 4, 0)], 8), Some(candidate(9, 2, 0)));
        assert_eq!(choose([candidate(9, 1, 3), candidate(5, 2, 2), candidate(2, 3, 0)], 2), Some(candidate(5, 2, 2)), "one whose acts do not fit is passed over");
        assert_eq!(choose([candidate(9, 1, 3)], 2), None);
    }

    #[test]
    fn daily_life_asks_nothing_of_anyone_yet() {
        let mut content = pack();
        let actor = view();
        let mut acts = vec![Act::LeaveParty];
        assert_eq!(upkeep(&Deliberation::new(&subjective(&actor, &mut content), &content), &content, &mut acts), None);
        assert_eq!(acts, [Act::LeaveParty]);
    }
}

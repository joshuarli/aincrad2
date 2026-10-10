//! How an outing went, judged against what it cost, what it took and what was ordinary in
//! this world, in integers. Every verdict names the one beat of the outing that made it
//! that verdict, so a sentence can lead with the verdict and rest on the beat.
//!
//! Inputs are all recorded: who came back, wounds, hit points lost per head, takings per
//! head against the world's middle outing, places first stood in, things found, and how it
//! ended. What the outing was for is read from the leader's last intention before they set out.

use a2_base::ids::{EventId, GoalKindId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::bridge::FightResult;
use a2_sim::expedition::{Ending, Expedition, Mark, Why};
use crate::expeditions::{lines, Line};

/// How an outing went, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict { Triumph, GoodDay, PaidFor, Narrow, Rout, Disaster, Wasted, Uneventful }
impl Verdict {
    pub const ALL: [Verdict; 8] = [Verdict::Triumph, Verdict::GoodDay, Verdict::PaidFor, Verdict::Narrow, Verdict::Rout, Verdict::Disaster, Verdict::Wasted, Verdict::Uneventful];
    pub const fn name(self) -> &'static str {
        match self { Verdict::Triumph => "triumph", Verdict::GoodDay => "good-day", Verdict::PaidFor => "paid-for", Verdict::Narrow => "narrow", Verdict::Rout => "rout", Verdict::Disaster => "disaster", Verdict::Wasted => "wasted", Verdict::Uneventful => "uneventful" }
    }
    /// Worst-to-best order for sorting by how well it went: higher is better.
    pub const fn goodness(self) -> u8 {
        match self { Verdict::Triumph => 7, Verdict::GoodDay => 6, Verdict::PaidFor => 5, Verdict::Uneventful => 4, Verdict::Narrow => 3, Verdict::Wasted => 2, Verdict::Rout => 1, Verdict::Disaster => 0 }
    }
}

/// The one thing that made the verdict what it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    /// The boss went down.
    BossFell,
    /// Someone did not come back; the event is their death where the outing's record holds it.
    Lost(PlayerId),
    /// The fight that cost the most.
    Hardest(a2_base::ids::FightId),
    /// A fight the party ran from.
    Ran(a2_base::ids::FightId),
    /// A chest, a hidden thing or a room found.
    Found,
    /// A trap that turned them.
    Trap,
    /// Why they turned back.
    Turned(Why),
    /// Nothing happened that made it anything.
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Judged { pub verdict: Verdict, pub beat: Beat, pub event: Option<EventId> }

/// What is ordinary in a world: the middle outing's takings and cost for each head.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ordinary { pub col_head: u32, pub harm_head: u32 }

impl Ordinary {
    /// The middle outing that fought at least once and ended, by col and by hit points lost for each person.
    pub fn of(world: &World) -> Self {
        let mut col = Vec::new();
        let mut harm = Vec::new();
        for outing in world.expeditions.iter().filter(|outing| !outing.open() && outing.tally.fights() > 0) {
            let heads = u32::try_from(outing.members.len()).expect("members fit").max(1);
            col.push(outing.tally.col / heads);
            harm.push(outing.tally.harm / heads);
        }
        let middle = |mut values: Vec<u32>| { values.sort_unstable(); values.get(values.len() / 2).copied().unwrap_or(0) };
        Self { col_head: middle(col), harm_head: middle(harm) }
    }
}

/// Judges one ended outing. `None` for one still out.
pub fn judge(world: &World, content: &Content, ordinary: &Ordinary, outing: &Expedition) -> Option<Judged> {
    if outing.open() { return None; }
    let (tally, heads) = (&outing.tally, u32::try_from(outing.members.len()).expect("members fit").max(1));
    let found = u32::from(tally.finds) + u32::from(tally.chests) + u32::from(tally.reached) > 0;
    let rich = tally.col / heads > ordinary.col_head && tally.col > 0;
    let hurt = tally.wounds > 0 || (ordinary.harm_head > 0 && tally.harm / heads > ordinary.harm_head * 2);
    let lost = outing.lost.len();
    let verdict = match outing.ending {
        Ending::BossFell(_) => Verdict::Triumph,
        Ending::WipedOut => Verdict::Disaster,
        _ if lost * 2 >= outing.members.len() => Verdict::Disaster,
        _ if lost > 0 => if rich || found { Verdict::PaidFor } else { Verdict::Disaster },
        Ending::Fled => Verdict::Rout,
        _ if hurt => if rich || found { Verdict::PaidFor } else { Verdict::Narrow },
        Ending::TurnedBack(_) => if rich || found { Verdict::GoodDay } else { Verdict::Wasted },
        Ending::Home => if rich || found { Verdict::GoodDay } else { Verdict::Uneventful },
    };
    // The beat is read from the log where one was kept, and from the tally and ending otherwise.
    let log = lines(world, content, outing);
    let beat_event = |wanted: &[Mark]| log.iter().find_map(|line| match line { Line::Event { mark, event, .. } if wanted.contains(mark) => Some(event.id), _ => None });
    let (beat, event) = match (verdict, outing.ending) {
        (Verdict::Triumph, _) => (Beat::BossFell, beat_event(&[Mark::BossFell])),
        (Verdict::Disaster | Verdict::PaidFor, _) if lost > 0 => (Beat::Lost(outing.lost[0]), beat_event(&[Mark::Death])),
        (Verdict::Rout, _) => match log.iter().find_map(|line| match line { Line::Fight { fight, result: FightResult::Fled, .. } => Some(*fight), _ => None }) { Some(fight) => (Beat::Ran(fight), None), None => (Beat::Nothing, None) },
        (Verdict::Narrow | Verdict::PaidFor | Verdict::Disaster, _) => match log.iter().filter_map(|line| match line { Line::Fight { fight, harm, .. } => Some((*harm, *fight)), _ => None }).max_by_key(|(harm, fight)| (*harm, std::cmp::Reverse(*fight))) { Some((_, fight)) => (Beat::Hardest(fight), None), None => (Beat::Nothing, None) },
        (Verdict::GoodDay, _) => (Beat::Found, beat_event(&[Mark::Chest, Mark::Found, Mark::RoomFound, Mark::Loot])),
        (Verdict::Wasted, Ending::TurnedBack(why)) => if tally.sprung > 0 { (Beat::Trap, beat_event(&[Mark::TrapSprung])) } else { (Beat::Turned(why), None) },
        _ => (Beat::Nothing, None),
    };
    Some(Judged { verdict, beat, event })
}

/// The goal the leader was after when they set out: the goal of the method of their last
/// intention before the outing began, if they had one.
pub fn purpose(world: &World, content: &Content, outing: &Expedition) -> Option<GoalKindId> {
    let kind = content.runtime.chronicle(ChronicleName::IntentionChange)?;
    let before = world.chronicle.partition_point(|event| event.time <= outing.started);
    world.chronicle[..before].iter().rev().take_while(|event| outing.started.0 - event.time.0 <= 2 * 1440)
        .find(|event| event.kind == kind && event.actors.first() == Some(&outing.leader))
        .and_then(|event| event.second).and_then(|method| content.methods.get(usize::try_from(method).ok()?)).map(|method| method.goal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_base::ids::{ExpeditionId, LocationId};
    use a2_sim::expedition::{Band, Tally};

    fn outing(ending: Ending, tally: Tally, members: u32, lost: &[u32]) -> Expedition {
        Expedition {
            id: ExpeditionId(0), started: SimTime(100), ended: Some(SimTime(400)), origin: LocationId(0), deepest: LocationId(0), depth: 0, leader: PlayerId(0), purpose: None,
            company: Band::Party(a2_base::ids::PartyId(0)), members: (0..members).map(PlayerId).collect(), lost: lost.iter().copied().map(PlayerId).collect(),
            ending, tally, nerve: Vec::new(), significance: 0, detail: None,
        }
    }

    /// Every verdict, with a near miss for each that lacked the one thing that decided it.
    #[test]
    fn each_verdict_is_reached_by_what_decides_it_and_missed_without_it() {
        let (content, world) = crate::test_run::twelve_days();
        let ordinary = Ordinary { col_head: 100, harm_head: 50 };
        let rich = Tally { won: 3, col: 900, xp: 100, ..Tally::default() };
        let poor = Tally { won: 1, col: 20, ..Tally::default() };
        let judged = |ending: Ending, tally: Tally, members: u32, lost: &[u32]| judge(world, content, &ordinary, &outing(ending, tally, members, lost)).unwrap().verdict;
        let boss = a2_base::ids::BossId(0);
        assert_eq!(judged(Ending::BossFell(boss), poor, 3, &[]), Verdict::Triumph);
        assert_eq!(judged(Ending::Home, rich, 3, &[]), Verdict::GoodDay);
        assert_eq!(judged(Ending::Home, Tally { finds: 1, ..poor }, 3, &[]), Verdict::GoodDay, "a find is a good day on its own");
        assert_eq!(judged(Ending::Home, poor, 3, &[]), Verdict::Uneventful, "near miss: nothing found, nothing taken above the middle");
        assert_eq!(judged(Ending::Home, Tally { harm: 900, ..rich }, 3, &[]), Verdict::PaidFor, "hurt, but it paid");
        assert_eq!(judged(Ending::Home, Tally { harm: 900, ..poor }, 3, &[]), Verdict::Narrow, "hurt and nothing for it");
        assert_eq!(judged(Ending::Home, Tally { wounds: 1, ..poor }, 3, &[]), Verdict::Narrow, "a lasting wound is a narrow one");
        assert_eq!(judged(Ending::Fled, rich, 3, &[]), Verdict::Rout);
        assert_eq!(judged(Ending::TurnedBack(Why::Hurt), poor, 3, &[]), Verdict::Wasted);
        assert_eq!(judged(Ending::TurnedBack(Why::Hurt), rich, 3, &[]), Verdict::GoodDay, "near miss: turned back, but not empty-handed");
        assert_eq!(judged(Ending::Home, rich, 3, &[2]), Verdict::PaidFor, "someone did not come back, and it paid");
        assert_eq!(judged(Ending::Home, poor, 3, &[2]), Verdict::Disaster, "someone did not come back, for nothing");
        assert_eq!(judged(Ending::WipedOut, rich, 3, &[0, 1, 2]), Verdict::Disaster);
        assert_eq!(judged(Ending::Home, rich, 2, &[1]), Verdict::Disaster, "half the party lost");
        let mut open = outing(Ending::Home, rich, 3, &[]);
        open.ended = None;
        assert!(judge(world, content, &ordinary, &open).is_none(), "an outing still out has no verdict yet");
    }

    #[test]
    fn a_real_run_judges_every_ended_outing_and_names_a_beat_for_the_ones_that_matter() {
        let (content, world) = crate::test_run::twelve_days();
        let ordinary = Ordinary::of(world);
        let mut seen = std::collections::BTreeSet::new();
        for outing in world.expeditions.iter().filter(|outing| !outing.open()) {
            let judged = judge(world, content, &ordinary, outing).expect("an ended outing is judged");
            seen.insert(judged.verdict);
            if judged.verdict == Verdict::Triumph { assert_eq!(judged.beat, Beat::BossFell); }
        }
        assert!(seen.len() >= 2, "a real run's outings are not all alike: {seen:?}");
        assert_eq!(Verdict::ALL.iter().map(|verdict| verdict.goodness()).collect::<std::collections::BTreeSet<_>>().len(), 8);
    }
}

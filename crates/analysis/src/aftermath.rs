//! What followed a death, recognised from the chronicle: who mourned, who was left what they
//! carried and the home they kept, who took the room, and who among those close to the dead
//! changed their way of getting by. Nothing is added to the record; each is an event already in it.

use a2_base::SimTime;
use a2_base::ids::{EventId, ItemId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::state::Life;

/// How long after a death what follows is counted as having followed it.
const DAYS_AFTER: u32 = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aftermath {
    /// Everyone who grieved, with the event that says so.
    pub mourners: Vec<(PlayerId, EventId)>,
    /// Who was left a piece of what the dead carried.
    pub heirs: Vec<(PlayerId, ItemId, EventId)>,
    /// Who was left the home.
    pub home_left_to: Option<(PlayerId, EventId)>,
    /// Who took the place they slept, in the days after.
    pub took_the_room: Vec<(PlayerId, EventId)>,
    /// Those who mourned or inherited and changed their way of getting by within the days after.
    pub changed_course: Vec<(PlayerId, EventId)>,
}
impl Aftermath {
    pub fn is_empty(&self) -> bool { *self == Aftermath::default() }
}

/// The aftermath of one person's death; nothing for one who lives.
pub fn of(world: &World, content: &Content, dead: PlayerId) -> Option<Aftermath> {
    let Life::Dead { at, event } = world.players[dead.index()].life else { return None; };
    let until = SimTime(at.0 + DAYS_AFTER * a2_base::time::MINUTES_PER_DAY);
    let after = world.chronicle.partition_point(|recorded| recorded.time < at);
    let mut out = Aftermath::default();
    for recorded in world.chronicle[after..].iter().take_while(|recorded| recorded.time <= until) {
        if recorded.id <= event { continue; }
        match content.runtime.chronicle_name(recorded.kind) {
            Some(ChronicleName::Grief) if recorded.actors.get(1) == Some(&dead) => out.mourners.push((recorded.actors[0], recorded.id)),
            Some(ChronicleName::LootAfterDeath) if recorded.actors.get(1) == Some(&dead) => if let Some(item) = recorded.item { out.heirs.push((recorded.actors[0], item, recorded.id)); },
            Some(ChronicleName::HomeInherited) if recorded.actors.get(1) == Some(&dead) => out.home_left_to = Some((recorded.actors[0], recorded.id)),
            _ => {}
        }
    }
    // Where they slept, the next to take it.
    if let Some(home) = world.chronicle[..after].iter().rev().find(|recorded| content.runtime.chronicle_name(recorded.kind) == Some(ChronicleName::HomeTaken) && recorded.actors.first() == Some(&dead)) {
        for recorded in world.chronicle[after..].iter().take_while(|recorded| recorded.time <= until) {
            if content.runtime.chronicle_name(recorded.kind) == Some(ChronicleName::HomeTaken) && recorded.value == home.value && recorded.actors.first() != Some(&dead) && recorded.id > event {
                out.took_the_room.push((recorded.actors[0], recorded.id));
            }
        }
    }
    let close: Vec<PlayerId> = out.mourners.iter().map(|(who, _)| *who).chain(out.heirs.iter().map(|(who, _, _)| *who)).collect();
    for recorded in world.chronicle[after..].iter().take_while(|recorded| recorded.time <= until) {
        if content.runtime.chronicle_name(recorded.kind) == Some(ChronicleName::CareerChange) && recorded.actors.first().is_some_and(|who| close.contains(who)) && recorded.id > event {
            out.changed_course.push((recorded.actors[0], recorded.id));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_living_person_has_no_aftermath_and_a_real_runs_dead_have_theirs_from_the_record() {
        let (content, world) = crate::test_run::twelve_days();
        let living = world.players.iter().find(|player| player.is_alive()).unwrap();
        assert!(of(world, content, living.id).is_none());
        for dead in world.players.iter().filter(|player| !player.is_alive()) {
            let aftermath = of(world, content, dead.id).expect("the dead have an aftermath, which may be empty");
            let Life::Dead { event, .. } = dead.life else { unreachable!() };
            for (_, cause) in aftermath.mourners.iter().map(|(who, id)| (who, id)) { assert!(*cause > event, "what followed is later than the death"); }
            assert!(aftermath.mourners.iter().all(|(who, _)| *who != dead.id));
        }
    }
}

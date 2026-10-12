//! What followed a death, recognised from the chronicle: who mourned, who was left what they
//! carried and the home they kept, who took the room, and who among those close to the dead
//! changed their way of getting by. Nothing is added to the record; each is an event already in it.

use a2_base::SimTime;
use a2_base::ids::{EventId, ItemId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::state::Life;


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

/// Where each person took a home, found once for a frozen chronicle: the place someone slept is the last they took before they died,
/// which would otherwise be looked for back through everything that came before the death.
pub struct Homes {
    /// For each person, the positions in the chronicle of the homes they took, ascending.
    taken: Vec<Vec<u32>>,
}
impl Homes {
    pub fn of(world: &World, content: &Content) -> Self {
        let mut taken = vec![Vec::new(); world.players.len()];
        if let Some(home) = content.runtime.chronicle(ChronicleName::HomeTaken) {
            for (position, recorded) in world.chronicle.iter().enumerate().filter(|(_, recorded)| recorded.kind == home) {
                if let Some(who) = recorded.actors.first() { taken[who.index()].push(u32::try_from(position).expect("chronicle fits")); }
            }
        }
        Self { taken }
    }
}

/// The aftermath of one person's death; nothing for one who lives.
pub fn of(world: &World, content: &Content, homes: &Homes, dead: PlayerId) -> Option<Aftermath> {
    let Life::Dead { at, event } = world.players[dead.index()].life else { return None; };
    let until = SimTime(at.0 + a2_base::calibration::storytelling::AFTERMATH_DAYS * a2_base::time::MINUTES_PER_DAY);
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
    let taken = &homes.taken[dead.index()];
    if let Some(home) = taken[..taken.partition_point(|position| (*position as usize) < after)].last().map(|position| &world.chronicle[*position as usize]) {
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
        let homes = Homes::of(world, content);
        assert!(of(world, content, &homes, living.id).is_none());
        for dead in world.players.iter().filter(|player| !player.is_alive()) {
            let aftermath = of(world, content, &homes, dead.id).expect("the dead have an aftermath, which may be empty");
            let Life::Dead { event, .. } = dead.life else { unreachable!() };
            for (_, cause) in aftermath.mourners.iter().map(|(who, id)| (who, id)) { assert!(*cause > event, "what followed is later than the death"); }
            assert!(aftermath.mourners.iter().all(|(who, _)| *who != dead.id));
        }
    }
}

//! How a boss fell, from what the chronicle records of the fight: who struck the last blow, who fell in the room, who ran, and who was
//! on their feet at the end. The record of the clear names everyone who went in with the leader, so it alone cannot say who was still
//! there when the lord fell.
use a2_base::SimTime;
use a2_base::calibration::storytelling as tuning;
use a2_base::ids::{BossId, EventId, ItemKindId, LocationId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fall {
    /// The recorded clear.
    pub event: EventId,
    pub time: SimTime,
    pub place: LocationId,
    pub boss: BossId,
    pub leader: PlayerId,
    /// Everyone the clear names, the leader first: those who went in.
    pub company: Vec<PlayerId>,
    /// The one who struck the last blow, with the event that records it.
    pub struck: Option<(PlayerId, EventId)>,
    /// What kind of thing the last blow took from the lord.
    pub reward: Option<ItemKindId>,
    /// Who died in the room in the fight, in the order they died, with the event that records each death.
    pub fell: Vec<(PlayerId, EventId)>,
    /// Who broke from the fight or left a companion on the ground, ascending.
    pub ran: Vec<PlayerId>,
    /// Who was still there when it fell and had neither run nor died, not counting the one who struck the last blow, in the order the
    /// clear names them.
    pub stood: Vec<PlayerId>,
}

/// Who was left on their feet, given who went in: not the one who struck the last blow, not those who fell and not those who ran.
fn stood_at_the_end(company: &[PlayerId], struck: Option<PlayerId>, fell: &[PlayerId], ran: &[PlayerId]) -> Vec<PlayerId> {
    let mut stood: Vec<PlayerId> = Vec::new();
    for who in company {
        if Some(*who) != struck && !fell.contains(who) && !ran.contains(who) && !stood.contains(who) { stood.push(*who); }
    }
    stood
}

/// How the boss fell that the chronicle records as cleared at `at`, a place in the chronicle.
pub fn fall_at(world: &World, content: &Content, at: usize) -> Option<Fall> {
    let name = |recorded: &a2_sim::state::ChronicleEvent| content.runtime.chronicle_name(recorded.kind);
    let clear = &world.chronicle[at];
    if name(clear) != Some(ChronicleName::BossCleared) { return None; }
    let boss = u16::try_from(clear.value).ok().map(BossId)?;
    let leader = clear.actors.first().copied()?;
    let mut company: Vec<PlayerId> = Vec::new();
    for who in &clear.actors { if !company.contains(who) { company.push(*who); } }
    // What happened in the room in the fight that ended in this clear: at the boss's place, within the window before the clear.
    let since = clear.time.0.saturating_sub(tuning::SCENE_MINUTES);
    let first = world.chronicle.partition_point(|recorded| recorded.time.0 < since).min(at);
    let (mut struck, mut reward) = (None, None);
    let (mut fell, mut ran): (Vec<(PlayerId, EventId)>, Vec<PlayerId>) = (Vec::new(), Vec::new());
    for recorded in world.chronicle.range(first..=at).filter(|recorded| recorded.location == clear.location) {
        match name(recorded) {
            Some(ChronicleName::LastAttack) if u16::try_from(recorded.value).ok().map(BossId) == Some(boss) => { struck = recorded.actors.first().map(|who| (*who, recorded.id)); reward = recorded.item.and_then(|item| world.items.get(item.index())).map(|piece| piece.kind); }
            Some(ChronicleName::Death) => if let Some(dead) = recorded.actors.first().filter(|dead| company.contains(dead)) { if fell.iter().all(|(known, _)| known != dead) { fell.push((*dead, recorded.id)); } },
            // The one who ran is the fugitive, or the deserter of a pair; the other is the one left behind.
            Some(ChronicleName::Flight) => if let Some(runner) = recorded.actors.first().filter(|runner| company.contains(runner)) { ran.push(*runner); },
            Some(ChronicleName::Abandoned) => if let Some(runner) = recorded.actors.get(1).filter(|runner| company.contains(runner)) { ran.push(*runner); },
            _ => {}
        }
    }
    // Whoever fell did not run away from it, and whoever struck the last blow was on their feet.
    ran.sort_unstable();
    ran.dedup();
    ran.retain(|who| !fell.iter().any(|(dead, _)| dead == who) && Some(*who) != struck.map(|(striker, _)| striker));
    let dead: Vec<PlayerId> = fell.iter().map(|(who, _)| *who).collect();
    let stood = stood_at_the_end(&company, struck.map(|(striker, _)| striker), &dead, &ran);
    Some(Fall { event: clear.id, time: clear.time, place: clear.location, boss, leader, company, struck, reward, fell, ran, stood })
}

/// Every boss that fell, in the order they did.
pub fn falls_of(world: &World, content: &Content) -> Vec<Fall> {
    (0..world.chronicle.len()).filter_map(|at| fall_at(world, content, at)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn those_on_their_feet_at_the_end_are_the_company_less_the_striker_the_fallen_and_the_runners() {
        let ids = |list: &[u32]| list.iter().map(|id| PlayerId(*id)).collect::<Vec<_>>();
        // Mito led, Asuna struck the last blow, Shigeru ran and Mito fell; a fourth stayed.
        assert_eq!(stood_at_the_end(&ids(&[1, 2, 3, 4]), Some(PlayerId(2)), &ids(&[1]), &ids(&[3])), ids(&[4]));
        // Alone, the striker stands and nobody else does.
        assert_eq!(stood_at_the_end(&ids(&[5]), Some(PlayerId(5)), &[], &[]), Vec::<PlayerId>::new());
        // No one is named for the last blow: everyone not fallen and not run is there.
        assert_eq!(stood_at_the_end(&ids(&[1, 2, 2, 3]), None, &ids(&[3]), &[]), ids(&[1, 2]));
    }
}

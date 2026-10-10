//! What the whole run holds of each death, read from its final world: the one fact every teller of a death shares, so that
//! the chapter, the Monument, the records and the sheet say the same things and count the same mourners on every tab.
use a2_base::SimTime;
use a2_base::calibration::storytelling as tuning;
use a2_base::ids::{EventId, ItemId, LocationId, PlayerId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::state::Life;

/// The minutes within which a mourner at the place of the death is said to have stood over the dead.
const STOOD_OVER_MINUTES: u32 = 60;

/// The mourner a death names: the one with the strongest tie to the dead, the lowest ID among equals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Witness {
    pub who: PlayerId,
    /// They were at the place within the hour, so "stood over" is true of them.
    pub stood_over: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Death {
    pub dead: PlayerId,
    pub event: EventId,
    pub at: SimTime,
    pub place: LocationId,
    /// Everyone who grieved, once each, ascending.
    pub mourners: Vec<PlayerId>,
    /// Everyone who kept a wake, once each, ascending.
    pub wakes: Vec<PlayerId>,
    /// The last day the counts hold to: the end of the aftermath window, or the last day of the run if it ended first.
    pub counted_to: u32,
    pub witness: Option<Witness>,
    /// The mourners with the strongest ties to the dead, strongest first, three at most: whoever a teller names.
    pub named: Vec<PlayerId>,
    /// The phases the lord changed its fighting form through in the death's own minute, as the events that say so, in order.
    pub surprises: Vec<EventId>,
    /// Who was left a piece of what the dead carried, and what.
    pub heirs: Vec<(PlayerId, ItemId, EventId)>,
    pub home_left_to: Option<(PlayerId, EventId)>,
    pub took_the_room: Vec<(PlayerId, EventId)>,
    pub changed_course: Vec<(PlayerId, EventId)>,
}

fn distinct(mut people: Vec<PlayerId>) -> Vec<PlayerId> {
    people.sort_unstable();
    people.dedup();
    people
}

/// Every death of the world, in the order they came.
pub fn deaths_of(world: &World, content: &Content) -> Vec<Death> {
    let mut found = Vec::new();
    for player in &world.players {
        let Life::Dead { at, event } = player.life else { continue; };
        let place = world.chronicle[event.index()].location;
        let after = crate::aftermath::of(world, content, player.id).expect("the dead have an aftermath");
        let until = SimTime(at.0 + tuning::AFTERMATH_DAYS * a2_base::time::MINUTES_PER_DAY);
        let start = world.chronicle.partition_point(|recorded| recorded.time < at);
        let mut wakes = Vec::new();
        let mut surprises = Vec::new();
        for recorded in world.chronicle[start..].iter().take_while(|recorded| recorded.time <= until) {
            match content.runtime.chronicle_name(recorded.kind) {
                Some(ChronicleName::WakeKept) if recorded.id > event && recorded.actors.get(1) == Some(&player.id) => wakes.push(recorded.actors[0]),
                Some(ChronicleName::BossSurprise) if recorded.location == place && recorded.time == at => surprises.push(recorded.id),
                _ => {}
            }
        }
        let mourners = distinct(after.mourners.iter().map(|(who, _)| *who).collect());
        // The tie a mourner held to the dead, as the final world still holds it.
        let tie = |who: PlayerId| world.players[who.index()].relations.iter().find(|edge| edge.to == player.id).map_or((false, 0, 0), |edge| (edge.friend, i32::from(edge.familiarity.get()), i32::from(edge.affinity.get())));
        let mut ranked = mourners.clone();
        ranked.sort_by_key(|who| (std::cmp::Reverse(tie(*who)), *who));
        let named: Vec<PlayerId> = ranked.iter().copied().take(3).collect();
        let witness = ranked.first().copied().map(|who| {
            let present = after.mourners.iter().any(|(mourner, grief)| {
                let recorded = &world.chronicle[grief.index()];
                *mourner == who && recorded.location == place && recorded.time.0.saturating_sub(at.0) <= STOOD_OVER_MINUTES
            });
            Witness { who, stood_over: present }
        });
        let counted_to = until.day().min(world.time.day());
        found.push(Death { dead: player.id, event, at, place, mourners, wakes: distinct(wakes), counted_to, witness, named, surprises, heirs: after.heirs, home_left_to: after.home_left_to, took_the_room: after.took_the_room, changed_course: after.changed_course });
    }
    found.sort_by_key(|death| (death.at, death.event));
    found
}

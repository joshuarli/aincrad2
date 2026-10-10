//! Events whose wording turns on a fact the event does not hold but the record does.
//!
//! A kind's sentence is chosen by the event alone, so it cannot know who of a company was still
//! alive when the lord fell, whether a mourner was standing where the death happened, or that a
//! member "leaving" a band was a death. A reading that has the whole record can: it picks one of
//! the pack's templates by those facts and says nothing the record does not hold.

use a2_base::ids::{GroupId, LocationId, PlayerId};
use a2_sim::state::{ChronicleEvent, Life};
use a2_sim::World;

/// How close in time a mourner's grief has to be to the death, at the place of the death, for
/// the mourner to have been standing there.
const PRESENT_FOR_MINUTES: u32 = 60;

/// What a token of a retold template stands for, so that a surface which links the people and
/// places it names can fill the same template the plain reading does.
pub enum Named {
    People(Vec<PlayerId>),
    Place(LocationId),
    Band(GroupId),
}

/// The template an event's record calls for, with what each of its tokens names.
pub struct Retelling<'a> {
    pub template: &'a str,
    pub tokens: Vec<(&'static str, Named)>,
}

/// The template an event's record calls for, or `None` where the kind's own sentence is true of every event of it.
pub fn retelling<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    match world.content.chronicle_kinds[event.kind.index()].name.as_str() {
        "boss-cleared" => cleared(world, event),
        "grief" => grief(world, event),
        "group-left" => departed_in_death(world, event),
        _ => None,
    }
}

/// The event told by the template its record calls for, as plain words.
pub fn retold(world: &World, event: &ChronicleEvent) -> Option<String> {
    let retelling = retelling(world, event)?;
    let mut text = retelling.template.to_owned();
    for (token, named) in &retelling.tokens { text = text.replace(&format!("{{{token}}}"), &plain(world, named)); }
    Some(a2_base::prose::agree_articles(&text))
}

fn plain(world: &World, named: &Named) -> String {
    match named {
        Named::People(people) => names(world, people),
        Named::Place(place) => world.content.locations[place.index()].name.clone(),
        Named::Band(group) => world.content.bands.names[world.groups[group.index()].name.index()].clone(),
    }
}

fn template<'a>(world: &'a World, name: &str) -> Option<&'a str> {
    world.telling.template(name).map(|template| template.text.as_str())
}

fn names(world: &World, people: &[PlayerId]) -> String {
    let names: Vec<&str> = people.iter().map(|id| world.player_name(*id)).collect();
    match names.as_slice() {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [first, last] => format!("{first} and {last}"),
        many => format!("{}, and {}", many[..many.len() - 1].join(", "), many[many.len() - 1]),
    }
}

/// Whether a player was dead before the event was recorded.
fn dead_before(world: &World, player: PlayerId, event: &ChronicleEvent) -> bool {
    match world.players[player.index()].life {
        Life::Alive => false,
        Life::Dead { at, event: death } => (at, death) < (event.time, event.id),
    }
}

/// A floor's lord fell to a company that may have lost some of its own on the way: those who
/// went in and were already dead did not stand beside anyone when it fell.
fn cleared<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let (leader, company) = event.actors.split_first()?;
    let (fallen, standing): (Vec<PlayerId>, Vec<PlayerId>) = company.iter().copied().partition(|player| dead_before(world, *player, event));
    let name = match (standing.is_empty(), fallen.is_empty()) {
        (false, true) => "boss-cleared-with",
        (false, false) => "boss-cleared-with-fallen",
        (true, true) => "boss-cleared-alone",
        (true, false) => "boss-cleared-last",
    };
    Some(Retelling { template: template(world, name)?, tokens: vec![("leader", Named::People(vec![*leader])), ("loc", Named::Place(event.location)), ("companions", Named::People(standing)), ("fallen", Named::People(fallen))] })
}

/// Grief at the place of the death, within the hour of it, is a mourner standing over the dead;
/// grief anywhere else or later is a mourner who heard.
fn grief<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [mourner, deceased] = event.actors.as_slice() else { return None; };
    let Life::Dead { event: death, .. } = world.players[deceased.index()].life else { return None; };
    let death = &world.chronicle[death.index()];
    let present = death.location == event.location && event.time.0.abs_diff(death.time.0) <= PRESENT_FOR_MINUTES;
    if !present { return None; }
    Some(Retelling { template: template(world, "grief-present")?, tokens: vec![("mourner", Named::People(vec![*mourner])), ("deceased", Named::People(vec![*deceased]))] })
}

/// A band's member who died is not told as one who left it.
fn departed_in_death<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let death = a2_protocol::GroupLeaveReason::ALL.iter().position(|reason| *reason == a2_protocol::GroupLeaveReason::Death)?;
    if event.second != Some(i32::try_from(death).expect("a departure code fits")) { return None; }
    let member = event.actors.first()?;
    let company = u32::try_from(event.value).ok().filter(|group| (*group as usize) < world.groups.len())?;
    Some(Retelling { template: template(world, "group-left-death")?, tokens: vec![("member", Named::People(vec![*member])), ("company", Named::Band(GroupId(company)))] })
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{EventId, LocationId};
    use a2_base::SimTime;
    use a2_content::Content;

    fn fixture() -> (Content, World) {
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = 8;
        let mut world = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        world.chronicle.clear();
        (content, world)
    }

    fn recorded(content: &Content, id: u32, minute: u32, kind: &str, actors: &[u32], value: i32, second: Option<i32>) -> ChronicleEvent {
        ChronicleEvent {
            id: EventId(id), time: SimTime(minute), kind: content.chronicle_kinds.iter().find(|definition| definition.name == kind).unwrap().id,
            actors: actors.iter().copied().map(PlayerId).collect(), location: LocationId(0), reasons: vec![], item: None, commitment: None, value, expedition: None, fact: None, second,
        }
    }

    fn died(world: &mut World, player: u32, event: &ChronicleEvent) {
        world.players[player as usize].life = Life::Dead { at: event.time, event: event.id };
    }

    #[test]
    fn those_who_fell_before_the_lord_did_not_stand_beside_the_leader() {
        let (content, mut world) = fixture();
        let first = recorded(&content, 0, 400, "death", &[1], 0, None);
        let second = recorded(&content, 1, 410, "death", &[2], 0, None);
        died(&mut world, 1, &first);
        died(&mut world, 2, &second);
        let (leader, lind, mori, kept) = (world.player_name(PlayerId(0)).to_owned(), world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned(), world.player_name(PlayerId(3)).to_owned());
        let clear = |id: u32, companions: &[u32]| { let mut actors = vec![0]; actors.extend_from_slice(companions); recorded(&content, id, 500, "boss-cleared", &actors, 0, None) };

        let told = retold(&world, &clear(2, &[1, 2])).unwrap();
        assert!(told.contains(&leader) && told.contains("the last of the company on their feet"), "{told}");
        assert!(told.contains(&format!("{lind} and {mori} had fallen")), "{told}");
        assert!(!told.contains("stood beside"), "the dead did not stand beside anyone: {told}");

        let told = retold(&world, &clear(3, &[1, 3])).unwrap();
        assert!(told.contains(&format!("{kept} stood beside them")) && told.contains(&format!("{lind} did not live to see it")), "{told}");

        let told = retold(&world, &clear(4, &[3, 4])).unwrap();
        assert!(!told.contains("did not live") && told.contains("stood beside them"), "a company that lost nobody is told as one: {told}");

        let told = retold(&world, &clear(5, &[])).unwrap();
        assert!(told.contains("alone") && !told.contains("company"), "a leader on their own led no company: {told}");
    }

    #[test]
    fn a_mourner_stands_over_the_dead_only_where_and_when_it_happened() {
        let (content, mut world) = fixture();
        let death = recorded(&content, 0, 1000, "death", &[1], 0, None);
        died(&mut world, 1, &death);
        world.chronicle.push(death);
        let near = recorded(&content, 1, 1030, "grief", &[0, 1], 30, None);
        assert!(retold(&world, &near).unwrap().contains("stood over"));
        let mut later = near.clone();
        later.time = SimTime(1000 + 3 * 1440);
        assert_eq!(retold(&world, &later), None, "three days on, the mourner heard of it");
        let mut elsewhere = near.clone();
        elsewhere.location = LocationId(1);
        assert_eq!(retold(&world, &elsewhere), None, "in another town, the mourner heard of it");
        let said = crate::history::sentence(&world, &later, &[]);
        assert!(said.contains("mourned") && !said.contains("stood over"), "{said}");
    }

    #[test]
    fn a_death_in_a_band_is_not_a_departure_from_it() {
        let (content, world) = crate::test_run::twelve_days();
        let company = world.groups.first().expect("twelve days of a hundred people found a band");
        let death = a2_protocol::GroupLeaveReason::ALL.iter().position(|reason| *reason == a2_protocol::GroupLeaveReason::Death).unwrap();
        let member = company.members.first().copied().unwrap_or(PlayerId(0));
        let left = |reason: usize| recorded(content, 0, 10, "group-left", &[member.0], 0, Some(i32::try_from(reason).unwrap()));
        let told = crate::history::sentence(world, &left(death), &[]);
        assert!(told.contains("died") && !told.contains("left"), "{told}");
        let told = crate::history::sentence(world, &left(0), &[]);
        assert!(told.contains("left"), "{told}");
    }
}

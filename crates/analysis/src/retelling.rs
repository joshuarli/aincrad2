//! Events whose wording turns on a fact the event does not hold but the record does.
//!
//! A kind's sentence is chosen by the event alone, so it cannot know who of a company was still
//! alive when the lord fell, whether a mourner was standing where the death happened, or that a
//! member "leaving" a band was a death. A reading that has the whole record can: it picks one of
//! the pack's templates by those facts and says nothing the record does not hold.

use a2_base::ids::{EventId, GroupId, LocationId, PlayerId};
use a2_content::runtime::{ChronicleName, FactName};
use a2_sim::state::{ChronicleEvent, Life};
use a2_sim::World;

/// How close in time a mourner's grief has to be to the death, at the place of the death, for
/// the mourner to have been standing there.
const PRESENT_FOR_MINUTES: u32 = 60;

/// How many links of cause the search for what a claim rests on will follow, and how many events it will look at.
const CAUSE_DEPTH: usize = 8;
const CAUSE_BUDGET: usize = 96;

/// What a token of a retold template stands for, so that a surface which links the people and
/// places it names can fill the same template the plain reading does.
pub enum Named {
    People(Vec<PlayerId>),
    Place(LocationId),
    Band(GroupId),
    /// Words that name nothing a page links: a thing taken, a deed, a number of days.
    Words(String),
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
        "accused" => accused(world, event),
        "wedding" => wedding(world, event),
        "widowed" => widowed(world, event),
        "reconciled" => reconciled(world, event),
        "affair-accused" => told_to_a_spouse(world, event, "affair-accused-by-spouse"),
        "affair-confessed" => told_to_a_spouse(world, event, "affair-confessed-to-spouse"),
        "affair-denied" => told_to_a_spouse(world, event, "affair-denied-to-spouse"),
        "fidelity-breached" => fidelity_breached(world, event),
        "moment-echo" => echo(world, event),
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
        Named::Words(words) => words.clone(),
    }
}

fn template<'a>(world: &'a World, name: &str) -> Option<&'a str> {
    world.telling.template(name).map(|template| template.text.as_str())
}

fn names(world: &World, people: &[PlayerId]) -> String {
    if people.is_empty() { return String::new(); }
    World::people_listed(&people.iter().map(|id| world.player_name(*id)).collect::<Vec<_>>())
}

fn person(who: PlayerId) -> Named { Named::People(vec![who]) }

fn recorded(world: &World, id: EventId) -> Option<&ChronicleEvent> { world.chronicle.get(id.index()).filter(|known| known.id == id) }

fn kind_is(world: &World, event: &ChronicleEvent, name: ChronicleName) -> bool { world.content.runtime.chronicle_name(event.kind) == Some(name) }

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
    Some(Retelling { template: template(world, name)?, tokens: vec![("leader", person(*leader)), ("loc", Named::Place(event.location)), ("companions", Named::People(standing)), ("fallen", Named::People(fallen))] })
}

/// What a mourner was to the dead: a spouse they had married, a friend, or neither.
enum Tie { Spouse, Friend, Other }

fn tie_to(world: &World, mourner: PlayerId, deceased: PlayerId) -> Tie {
    let married = world.marriages.iter().any(|bond| (bond.first_spouse == mourner && bond.second_spouse == deceased) || (bond.first_spouse == deceased && bond.second_spouse == mourner));
    if married { Tie::Spouse }
    else if world.players[mourner.index()].relations.iter().any(|edge| edge.to == deceased && edge.friend) { Tie::Friend }
    else { Tie::Other }
}

/// Grief is told for what the mourner was to the dead and where they were. At the place of the death, within the hour of it, a
/// mourner stood over the dead; anywhere else or later a mourner heard. A friend or a spouse is told as one.
fn grief<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [mourner, deceased] = event.actors.as_slice() else { return None; };
    let Life::Dead { event: death, .. } = world.players[deceased.index()].life else { return None; };
    let death = recorded(world, death)?;
    let present = death.location == event.location && event.time.0.abs_diff(death.time.0) <= PRESENT_FOR_MINUTES;
    let name = match (present, tie_to(world, *mourner, *deceased)) {
        (true, Tie::Spouse) => "grief-present-spouse",
        (true, Tie::Friend) => "grief-present-friend",
        (true, Tie::Other) => "grief-present",
        (false, Tie::Spouse) => "grief-far-spouse",
        (false, Tie::Friend) => "grief-far-friend",
        (false, Tie::Other) => return None,
    };
    Some(Retelling { template: template(world, name)?, tokens: vec![("mourner", person(*mourner)), ("deceased", person(*deceased))] })
}

/// A band's member who died is not told as one who left it.
fn departed_in_death<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let death = a2_protocol::GroupLeaveReason::ALL.iter().position(|reason| *reason == a2_protocol::GroupLeaveReason::Death)?;
    if event.second != Some(i32::try_from(death).expect("a departure code fits")) { return None; }
    let member = event.actors.first()?;
    let company = u32::try_from(event.value).ok().filter(|group| (*group as usize) < world.groups.len())?;
    Some(Retelling { template: template(world, "group-left-death")?, tokens: vec![("member", person(*member)), ("company", Named::Band(GroupId(company)))] })
}

/// The theft an accusation of theft or robbery rests on, found by following what the accuser's knowledge was learned from.
fn theft_behind<'a>(world: &'a World, accusation: &ChronicleEvent, thief: PlayerId) -> Option<&'a ChronicleEvent> {
    use a2_protocol::ReasonRef;
    let mut pending: Vec<(EventId, usize)> = accusation.reasons.iter().filter_map(|reason| match reason.reference { ReasonRef::Event(id) => Some((id, 1)), _ => None }).collect();
    let mut looked = Vec::new();
    while let Some((id, depth)) = pending.pop() {
        if looked.contains(&id) || looked.len() >= CAUSE_BUDGET { continue; }
        looked.push(id);
        let Some(cause) = recorded(world, id) else { continue; };
        if (kind_is(world, cause, ChronicleName::Stole) || kind_is(world, cause, ChronicleName::Robbed)) && cause.actors.first() == Some(&thief) { return Some(cause); }
        if depth < CAUSE_DEPTH {
            pending.extend(cause.reasons.iter().filter_map(|reason| match reason.reference { ReasonRef::Event(id) => Some((id, depth + 1)), _ => None }));
        }
    }
    None
}

/// What a theft took, said as the sentence would say it: the col, the thing, or both.
fn goods_taken(world: &World, theft: &ChronicleEvent) -> String {
    let mut goods = Vec::new();
    if theft.value > 0 { goods.push(format!("{} col", theft.value)); }
    if let Some(item) = theft.item.and_then(|item| world.items.get(item.index())) { goods.push(format!("a {}", world.content.items[item.kind.index()].name)); }
    let goods = match goods.as_slice() { [] => "goods".to_owned(), [one] => one.clone(), [first, second] => format!("{first} and {second}"), many => many.join(", ") };
    a2_base::prose::agree_articles(&goods)
}

/// An accusation of a deed is told for what it accused them of: where the record leads back to the theft or the robbery, who was
/// robbed and of what; otherwise the deed, in the words the pack gives it.
fn accused<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [accuser, accused] = event.actors.as_slice() else { return None; };
    let fact = event.fact?;
    if world.content.runtime.fact(FactName::Deed) != Some(fact.kind) { return None; }
    let tokens = |extra: Vec<(&'static str, Named)>| {
        let mut tokens = vec![("accuser", person(*accuser)), ("accused", person(*accused)), ("loc", Named::Place(event.location))];
        tokens.extend(extra);
        tokens
    };
    if let Some(theft) = theft_behind(world, event, *accused) {
        let goods = Named::Words(goods_taken(world, theft));
        let robbery = kind_is(world, theft, ChronicleName::Robbed);
        // Who was robbed is the accuser themselves, or someone else, or nobody the record names.
        let name = match (robbery, theft.actors.get(1)) {
            (false, Some(victim)) if victim == accuser => "accused-theft-own",
            (false, Some(_)) => "accused-theft",
            (false, None) => "accused-theft-unowned",
            (true, Some(victim)) if victim == accuser => "accused-robbery-own",
            (true, Some(_)) => "accused-robbery",
            (true, None) => return None,
        };
        let victim = theft.actors.get(1).map_or_else(Vec::new, |victim| vec![*victim]);
        return Some(Retelling { template: template(world, name)?, tokens: tokens(vec![("goods", goods), ("victim", Named::People(victim))]) });
    }
    let deed = world.domain_words(a2_content::ChronicleDomain::Deed, i32::try_from(fact.b).ok()?)?;
    Some(Retelling { template: template(world, "accused-deed")?, tokens: tokens(vec![("deed", Named::Words(deed))]) })
}

/// A wedding is told for what the record knows of the two before it: a spouse already lost, or dates already kept together.
fn wedding<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [first, second] = event.actors.as_slice() else { return None; };
    let before = world.chronicle.iter().take_while(|known| (known.time, known.id) < (event.time, event.id));
    let (mut dates, mut widowed) = (0usize, None);
    for known in before {
        if kind_is(world, known, ChronicleName::DateKept) && known.actors.len() == 2 && known.actors.contains(first) && known.actors.contains(second) { dates += 1; }
        if kind_is(world, known, ChronicleName::Widowed) && widowed.is_none() {
            widowed = known.actors.first().copied().filter(|survivor| survivor == first || survivor == second);
        }
    }
    let tokens = |extra: Vec<(&'static str, Named)>| {
        let mut tokens = vec![("first_spouse", person(*first)), ("second_spouse", person(*second)), ("loc", Named::Place(event.location))];
        tokens.extend(extra);
        tokens
    };
    if let Some(survivor) = widowed {
        let other = if survivor == *first { *second } else { *first };
        return Some(Retelling { template: template(world, "wedding-after-loss")?, tokens: tokens(vec![("survivor", person(survivor)), ("other", person(other))]) });
    }
    match dates {
        0 => None,
        1 => Some(Retelling { template: template(world, "wedding-after-a-date")?, tokens: tokens(Vec::new()) }),
        many => Some(Retelling { template: template(world, "wedding-after-dates")?, tokens: tokens(vec![("dates", Named::Words(many.to_string()))]) }),
    }
}

/// A widowing is told for how long the marriage had lasted when it ended.
fn widowed<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    const BRIEF_DAYS: u32 = 14;
    let [survivor, deceased] = event.actors.as_slice() else { return None; };
    let bond = world.marriages.get(usize::try_from(event.value).ok()?)?;
    let days = event.time.day().checked_sub(bond.began.day())?;
    let name = match days { 0 => "widowed-same-day", 1 => "widowed-next-day", 2..=BRIEF_DAYS => "widowed-brief", _ => "widowed-long" };
    Some(Retelling { template: template(world, name)?, tokens: vec![("survivor", person(*survivor)), ("deceased", person(*deceased)), ("days", Named::Words(days.to_string()))] })
}

/// A reconciliation is told for what it settled, where the record holds the accusation the talk was arranged about.
fn reconciled<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [forgiver, spouse] = event.actors.as_slice() else { return None; };
    let promise = world.standing.commitments.get(event.commitment?.index())?;
    let a2_protocol::Proposal::Reconcile { incident, .. } = &promise.proposal else { return None; };
    let accusation = recorded(world, *incident).filter(|known| kind_is(world, known, ChronicleName::AffairAccused))?;
    let [accuser, _, lover] = accusation.actors.as_slice() else { return None; };
    Some(Retelling { template: template(world, "reconciled-over-accusation")?, tokens: vec![("forgiver", person(*forgiver)), ("spouse", person(*spouse)), ("loc", Named::Place(event.location)), ("accuser", person(*accuser)), ("lover", person(*lover))] })
}

/// Whether two people were married to each other when the event happened: the marriage had begun and had not yet ended.
fn married_when(world: &World, first: PlayerId, second: PlayerId, event: &ChronicleEvent) -> bool {
    world.marriages.iter().any(|bond| {
        let pair = (bond.first_spouse == first && bond.second_spouse == second) || (bond.first_spouse == second && bond.second_spouse == first);
        pair && bond.began <= event.time && bond.ended.is_none_or(|(ended, _)| event.time < ended)
    })
}

/// What is said of an affair to the one it wrongs, or by them, is a spoken word between spouses; said between anyone else it is the
/// kind's own account. The speaker is the first person the event names, the one spoken to is the second, and the lover is the third.
fn told_to_a_spouse<'a>(world: &'a World, event: &ChronicleEvent, name: &str) -> Option<Retelling<'a>> {
    let [speaker, spoken_to, lover] = event.actors.as_slice() else { return None; };
    // An accusation is made to the accused; a confession and a denial are made to the one wronged, who is the speaker's spouse.
    if !married_when(world, *speaker, *spoken_to, event) { return None; }
    let (first, second) = if name == "affair-accused-by-spouse" { ("accuser", "accused") } else if name == "affair-confessed-to-spouse" { ("confessor", "listener") } else { ("denier", "listener") };
    Some(Retelling { template: template(world, name)?, tokens: vec![(first, person(*speaker)), (second, person(*spoken_to)), ("lover", person(*lover))] })
}

/// A breach of faith is told as the wrong it did the spouse, where the marriage is on record.
fn fidelity_breached<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [unfaithful, lover] = event.actors.as_slice() else { return None; };
    let bond = world.marriages.get(usize::try_from(event.value).ok()?)?;
    let spouse = bond.other(*unfaithful)?;
    Some(Retelling { template: template(world, "fidelity-breached-spouse")?, tokens: vec![("unfaithful", person(*unfaithful)), ("spouse", person(spouse)), ("lover", person(*lover))] })
}

/// Another visit to a small wonder is told for who had found it first.
fn echo<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [finder] = event.actors.as_slice() else { return None; };
    let moment = world.content.moments.get(usize::try_from(event.value).ok()?)?;
    let first = world.moments.get(moment.id.index())?.first_finder?;
    let tokens = |extra: Vec<(&'static str, Named)>| {
        let mut tokens = vec![("finder", person(*finder)), ("title", Named::Words(moment.title.clone())), ("loc", Named::Place(event.location))];
        tokens.extend(extra);
        tokens
    };
    if first == *finder { Some(Retelling { template: template(world, "moment-echo-again")?, tokens: tokens(Vec::new()) }) }
    else { Some(Retelling { template: template(world, "moment-echo-after")?, tokens: tokens(vec![("first", person(first))]) }) }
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

    fn marriage(world: &mut World, first: u32, second: u32, began: u32) {
        let id = a2_base::ids::MarriageId(u32::try_from(world.marriages.len()).unwrap());
        world.marriages.push(a2_protocol::MarriageStatus { exclusive: true, id, first_spouse: PlayerId(first), second_spouse: PlayerId(second), began: a2_base::SimTime(began), ended: None });
    }

    #[test]
    fn an_accusation_of_theft_names_whom_it_was_taken_from_and_what() {
        let (content, mut world) = fixture();
        let deed = content.runtime.fact(FactName::Deed).expect("the pack has deeds");
        let thief = content.deeds.iter().find(|deed| deed.name == "thief").expect("a deed of theft").id;
        let cause = |id: u32| a2_protocol::Reason { reference: a2_protocol::ReasonRef::Event(EventId(id)), weight: 1000 };
        let theft = recorded(&content, 0, 100, "stole", &[3, 1], 20, None);
        let mut learned = recorded(&content, 1, 110, "fact-learned", &[2], 0, None);
        learned.reasons = vec![cause(0)];
        let mut accusation = recorded(&content, 2, 120, "accused", &[2, 3], 600, None);
        accusation.fact = Some(a2_sim::state::FactKey { kind: deed, a: 3, b: u32::from(thief.0) });
        accusation.reasons = vec![cause(1)];
        world.chronicle = vec![theft, learned, accusation.clone()];
        let (thief_name, victim, accuser) = (world.player_name(PlayerId(3)).to_owned(), world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned());
        let told = retold(&world, &accusation).expect("a theft stands behind the accusation");
        assert!(told.contains(&format!("{accuser} named {thief_name}")) && told.contains(&format!("taken 20 col from {victim}.")), "{told}");
        // The accuser is the one who was robbed.
        world.chronicle[0].actors = vec![PlayerId(3), PlayerId(2)];
        let told = retold(&world, &accusation).unwrap();
        assert!(told.contains("taken 20 col from them."), "{told}");
        // Nothing behind it that the record holds: the deed, in the pack's words.
        accusation.reasons.clear();
        let told = retold(&world, &accusation).unwrap();
        assert!(told.contains("saying they took another person's goods"), "{told}");
    }

    #[test]
    fn a_wedding_is_told_for_the_dates_and_the_loss_the_record_holds() {
        let (content, mut world) = fixture();
        let wedding = recorded(&content, 3, 500, "wedding", &[0, 1], 0, None);
        world.chronicle = vec![wedding.clone()];
        assert_eq!(retold(&world, &wedding), None, "two strangers' wedding is the kind's own sentence");
        world.chronicle = vec![recorded(&content, 0, 100, "date-kept", &[0, 1], 0, None), recorded(&content, 1, 200, "date-kept", &[1, 0], 0, None), recorded(&content, 2, 250, "date-kept", &[0, 2], 0, None), wedding.clone()];
        let told = retold(&world, &wedding).unwrap();
        assert!(told.contains("after 2 dates together"), "{told}");
        world.chronicle[1].actors = vec![PlayerId(5), PlayerId(6)];
        assert!(retold(&world, &wedding).unwrap().contains("after a date together"));
        world.chronicle.insert(0, recorded(&content, 7, 50, "widowed", &[1, 4], 0, None));
        let told = retold(&world, &wedding).unwrap();
        assert!(told.contains(", who had been widowed before, married"), "{told}");
    }

    #[test]
    fn a_widowing_is_told_for_how_long_the_marriage_had_lasted() {
        let (content, mut world) = fixture();
        marriage(&mut world, 0, 1, 1440);
        let widowed = |minute: u32| recorded(&content, 0, minute, "widowed", &[0, 1], 0, None);
        assert!(retold(&world, &widowed(1440 + 60)).unwrap().contains("on the day they married"));
        assert!(retold(&world, &widowed(2 * 1440)).unwrap().contains("the day after they married"));
        assert!(retold(&world, &widowed(5 * 1440)).unwrap().contains("4 days after they married"));
        assert!(retold(&world, &widowed(30 * 1440)).unwrap().contains("had been married 29 days when"));
    }

    #[test]
    fn grief_for_a_spouse_is_told_as_one_whether_the_mourner_stood_over_them_or_heard() {
        let (content, mut world) = fixture();
        marriage(&mut world, 0, 1, 0);
        let death = recorded(&content, 0, 1000, "death", &[1], 0, None);
        world.players[1].life = Life::Dead { at: death.time, event: death.id };
        world.chronicle.push(death);
        let near = recorded(&content, 1, 1030, "grief", &[0, 1], 30, None);
        assert!(retold(&world, &near).unwrap().contains("whom they had married, and for a while said nothing"));
        let mut later = near.clone();
        later.time = a2_base::SimTime(1000 + 3 * 1440);
        assert!(retold(&world, &later).unwrap().contains("mourned") && retold(&world, &later).unwrap().contains("whom they had married"));
    }

    #[test]
    fn a_reconciliation_is_told_for_the_accusation_it_settled() {
        let (content, mut world) = fixture();
        let accusation = recorded(&content, 0, 100, "affair-accused", &[2, 0, 3], 1, None);
        world.chronicle = vec![accusation];
        let promise = world.standing.commitments.len();
        let window = a2_protocol::Window { start: a2_base::SimTime(0), end: a2_base::SimTime(500) };
        world.standing.commitments.push(a2_sim::state::Commitment { id: a2_base::ids::CommitmentId(u32::try_from(promise).unwrap()), created: a2_base::SimTime(0), created_by: PlayerId(0), recipient: PlayerId(1), proposal: a2_protocol::Proposal::Reconcile { incident: EventId(0), at: LocationId(0), window: window.clone() }, window, location: None, obligations: Vec::new(), phase: a2_sim::state::CPhase::Closed, via: None, receipt: None });
        let mut reconciled = recorded(&content, 1, 300, "reconciled", &[0, 1], 0, None);
        reconciled.commitment = Some(a2_base::ids::CommitmentId(u32::try_from(promise).unwrap()));
        let told = retold(&world, &reconciled).expect("the incident is an accusation of an affair");
        let (accuser, lover) = (world.player_name(PlayerId(2)).to_owned(), world.player_name(PlayerId(3)).to_owned());
        assert!(told.contains(&format!("over {accuser}'s accusation about {lover}")), "{told}");
    }

    #[test]
    fn what_is_said_of_an_affair_to_a_spouse_is_their_own_word_and_to_anyone_else_the_kinds_account() {
        let (content, mut world) = fixture();
        let confessed = recorded(&content, 0, 100, "affair-confessed", &[0, 1, 2], 0, None);
        let denied = recorded(&content, 1, 110, "affair-denied", &[0, 1, 2], 0, None);
        let accused = recorded(&content, 2, 120, "affair-accused", &[1, 0, 2], 1, None);
        for event in [&confessed, &denied, &accused] { assert_eq!(retold(&world, event), None, "strangers' words are the kind's own sentence"); }
        marriage(&mut world, 0, 1, 0);
        world.marriages[0].ended = Some((a2_base::SimTime(500), a2_protocol::MarriageEnd::Death));
        assert!(retold(&world, &confessed).unwrap().contains("\"It is true. I have been with"), "a marriage that later ended was a marriage then");
        let after = recorded(&content, 4, 600, "affair-confessed", &[0, 1, 2], 0, None);
        assert_eq!(retold(&world, &after), None, "and was not one once it had ended");
        assert!(retold(&world, &denied).unwrap().contains("\"It is not true,\""));
        assert!(retold(&world, &accused).unwrap().contains("with it: \"You and"));
        let breach = recorded(&content, 3, 130, "fidelity-breached", &[0, 2], 0, None);
        let (spouse, lover) = (world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned());
        assert!(retold(&world, &breach).unwrap().ends_with(&format!("was unfaithful to {spouse}, with {lover}.")));
    }
}

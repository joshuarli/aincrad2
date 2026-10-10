//! Reading a world into the small types the grouping works on.
use a2_base::ids::EventId;
use a2_content::Content;
use a2_content::runtime::ChronicleName as N;
use a2_sim::World;
use super::{Ev, KindRule, Phase, Quiet, Role, Rules, StoryHit};
use crate::history::Causes;
use crate::notability::Reckoning;

/// Mirror groups: kinds that record one thing from each side.
const DUELS: u8 = 1;
const LIAISON: u8 = 2;
const FRIENDSHIP: u8 = 3;

/// What a kind of event is to a story: the part it plays, where in the telling it stands, and whether it must be told.
fn character(name: N) -> (Role, Phase, Option<u8>, bool) {
    use Phase::*;
    match name {
        N::Death | N::BledOut | N::DiedOfInfection => (Role::Death, Event, None, true),
        N::Grief | N::WakeKept | N::Widowed => (Role::Aftermath, Grief, None, false),
        N::LootAfterDeath => (Role::Aftermath, Cost, None, false),
        N::HomeInherited => (Role::Aftermath, Change, None, false),
        // What a dead reader left lying is part of what the death cost; the owner is the first actor.
        N::BookLost => (Role::Aftermath, Cost, None, false),
        N::Stole | N::Robbed | N::CaughtStealing | N::BribeOffered | N::BribeTaken | N::BribeRefused | N::SilenceBroken | N::Posted | N::PostingFell | N::Marked | N::PenanceDone | N::BountyPosted | N::BountyPaid | N::FalseWitness => (Role::Theft, Event, None, false),
        N::Accused => (Role::Theft, Event, None, true),
        N::IntimacyShared | N::FidelityBreached => (Role::Liaison, Event, Some(LIAISON), false),
        N::AffairDiscovered | N::AffairDenied | N::AffairConfessed => (Role::Liaison, Event, None, false),
        N::AffairAccused => (Role::Liaison, Event, None, true),
        N::Duel | N::DuelLost => (Role::Duel, Event, Some(DUELS), false),
        N::DuelRefused => (Role::Duel, Event, None, false),
        N::BandFounded | N::GroupJoined | N::GuildRegistered | N::GuildStandardChosen | N::GuildAimSet => (Role::Founding, Event, None, false),
        N::RaidFormed => (Role::Raid, Why, None, false),
        N::BossRetreat => (Role::Raid, Event, None, false),
        N::BossAttempt | N::BossSurprise => (Role::Raid, How, None, false),
        N::RaidAnnounced => (Role::Plain, Why, None, false),
        N::LastAttack => (Role::Raid, Event, None, false),
        N::BossCleared => (Role::Raid, Event, None, true),
        N::FriendAdded => (Role::Plain, Event, Some(FRIENDSHIP), false),
        N::CommitmentProposed => (Role::Plain, Why, None, false),
        N::FightFought | N::FightRout | N::FightComeback | N::FightCollapse | N::Flight | N::Retreated | N::Hunt | N::PartyHunt | N::Abandoned | N::TurnedFight | N::RemedyRanOut => (Role::Plain, How, None, false),
        N::LastingInjury | N::LimbTaken | N::LimbTakenBy | N::NearDeath | N::ItemTransferred | N::WealthLoss => (Role::Plain, Cost, None, matches!(name, N::LastingInjury | N::LimbTaken | N::LimbTakenBy)),
        N::Broke | N::NerveBroken => (Role::Plain, Grief, None, true),
        N::Held | N::NerveStrained | N::Heartened | N::Soothed => (Role::Plain, Grief, None, false),
        N::CareerChange | N::HomeTaken | N::GuildSucceeded => (Role::Plain, Change, None, false),
        _ => (Role::Plain, Event, None, false),
    }
}

/// Kinds that are bookkeeping whatever else holds of them: a promise that lapsed with nothing left to keep, a piece changing hands, a
/// plan or a goal changing, a fact learned, a member leaving a roll, the running of a guild. A scene counts them and tells none of them.
fn is_bookkeeping(name: N) -> bool {
    matches!(name, N::CommitmentVoid | N::ItemTransferred | N::NerveRecovered | N::NerveEased | N::FactLearned | N::IntentionChange | N::GoalAdopted | N::GoalAbandoned
        | N::GroupLeft | N::GroupDues | N::GroupDuesBroken | N::GroupPolicyChanged | N::GroupLootChanged | N::GroupLootCarried | N::GroupStored | N::GroupTaken
        | N::TraitDrift | N::Travel | N::TravelArrived | N::Rest | N::LevelReached
        | N::GuildConstitutionChanged | N::GuildPolicySet | N::GuildHallLeased | N::GuildFactPooled | N::GuildPoolConsulted | N::GuildPoolFactRemoved | N::GuildSuccessorNamed
        | N::GuildWorkBuilt | N::GuildWorkDark | N::GuildWorkLit | N::GuildSquadFormed | N::GuildOrderGiven | N::GuildStandardUsed | N::GuildStandingReviewed | N::GuildMeetingCalled | N::GuildVoteCast)
}

/// The rules of a run's kinds. A kind is bookkeeping when nothing is at stake in it, nothing followed from any of its events, no
/// recognised story rests on one, and no promise carries one; a kind that plays a part in a death, a theft, a liaison, a duel, a
/// founding or a march never is.
pub fn rules_of(world: &World, content: &Content, reckoning: &Reckoning, stories: &[StoryHit<'_>]) -> Rules {
    let count = content.chronicle_kinds.len();
    let (mut followed, mut promised, mut told) = (vec![false; count], vec![false; count], vec![false; count]);
    for (at, event) in world.chronicle.iter().enumerate() {
        followed[event.kind.index()] |= reckoning.parts(at).consequence > 0;
        promised[event.kind.index()] |= event.commitment.is_some();
    }
    for story in stories { for id in story.evidence { if let Some(event) = world.chronicle.get(id.index()) { told[event.kind.index()] = true; } } }
    let mut families: Vec<&str> = Vec::new();
    let kinds = content.chronicle_kinds.iter().map(|kind| {
        let name = content.runtime.chronicle_name(kind.id);
        let (role, phase, mirror, must_tell) = name.map_or((Role::Plain, Phase::Event, None, false), character);
        let family = match world.telling.family(kind.id) {
            "" => 0,
            known => { let at = families.iter().position(|seen| *seen == known).unwrap_or_else(|| { families.push(known); families.len() - 1 }); u16::try_from(at + 1).expect("families fit") }
        };
        let quiet_by_kind = name.is_some_and(is_bookkeeping);
        let bookkeeping = matches!(role, Role::Plain) && (quiet_by_kind || world.telling.stakes(kind.id) == 0 && !followed[kind.id.index()] && !told[kind.id.index()] && !promised[kind.id.index()]);
        KindRule { role, phase, family, bookkeeping, mirror, must_tell, by_value: matches!(name, Some(N::BossSurprise)) || names_what_happened(kind), folds_in_story: matches!(name, Some(N::BossSurprise | N::Broke | N::Held)) }
    }).collect();
    Rules { kinds }
}

/// The events of the whole run worth telling, and the bookkeeping, in the order they were recorded.
pub fn events_of(world: &World, reckoning: &Reckoning, rules: &Rules) -> (Vec<Ev>, Vec<Quiet>) {
    let causes = Causes::new(world);
    let (mut told, mut quiet) = (Vec::new(), Vec::new());
    for (at, event) in world.chronicle.iter().enumerate() {
        let score = reckoning.parts(at).total();
        if score <= 0 { continue; }
        if rules.kinds[event.kind.index()].bookkeeping {
            quiet.push(Quiet { id: event.id, time: event.time, place: event.location, kind: event.kind, outing: event.expedition, first: event.actors.first().copied() });
            continue;
        }
        let direct = causes.direct(event);
        let cited = !direct.is_empty();
        let resolved = told_causes(world, &causes, reckoning, rules, event, direct);
        told.push(Ev { id: event.id, time: event.time, place: event.location, kind: event.kind, actors: event.actors.clone(), outing: event.expedition, commitment: event.commitment, value: event.value, second: event.second, causes: resolved, cited, score });
    }
    (told, quiet)
}

/// How many links of bookkeeping a cause may be followed through to reach something told.
const QUIET_LINKS: u8 = 3;

/// The told events an event's record puts it after. A cause that is told is itself; a cause that is bookkeeping (a fight that is only
/// recorded, a fact learned) stands for the told events its own record names, so that a death is after what led to its fight. Only
/// bookkeeping at the same place stands for its causes: a rumour does not carry a scene across the world.
fn told_causes(world: &World, causes: &Causes, reckoning: &Reckoning, rules: &Rules, event: &a2_sim::state::ChronicleEvent, direct: Vec<EventId>) -> Vec<EventId> {
    let told = |position: usize| reckoning.parts(position).total() > 0 && !rules.kinds[world.chronicle[position].kind.index()].bookkeeping;
    let mut found: Vec<EventId> = Vec::new();
    let mut frontier: Vec<(EventId, u8)> = direct.into_iter().map(|id| (id, 0)).collect();
    let mut seen: Vec<EventId> = Vec::new();
    while let Some((id, depth)) = frontier.pop() {
        if seen.contains(&id) { continue; }
        seen.push(id);
        let Some(position) = causes.position_of(id) else { continue; };
        if told(position) { found.push(id); continue; }
        let cause = &world.chronicle[position];
        if depth < QUIET_LINKS && cause.location == event.location { frontier.extend(causes.direct(cause).into_iter().map(|next| (next, depth + 1))); }
    }
    found.sort_unstable();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A told event's causes are told events before it, whether the record cites them directly or through bookkeeping at its place,
    /// and an event that cites something is marked as citing even when everything it cites is bookkeeping.
    #[test]
    fn what_an_event_is_after_is_told_events_before_it_reached_through_bookkeeping_at_its_place() {
        let (content, world) = crate::test_run::twelve_days();
        let reckoning = Reckoning::new(world, content);
        let rules = rules_of(world, content, &reckoning, &[]);
        let (events, _) = events_of(world, &reckoning, &rules);
        let told: std::collections::BTreeMap<EventId, usize> = events.iter().enumerate().map(|(at, event)| (event.id, at)).collect();
        let mut resolved = 0;
        let causes = Causes::new(world);
        for event in &events {
            for cause in &event.causes {
                let at = *told.get(cause).expect("a cause an event is after is a told event");
                assert!((events[at].time, events[at].id) < (event.time, event.id), "a cause comes first");
                resolved += 1;
            }
            assert!(!event.cited || !causes.direct(&world.chronicle[event.id.index()]).is_empty());
        }
        assert!(resolved > 0, "a run's told events cite each other");
    }
}

/// Whether what a kind records in its value or second slot says which thing happened (a last straw, a place, a fact) and not how
/// much: two events that differ there are two moments and not one thing twice.
fn names_what_happened(kind: &a2_content::ChronicleKindDef) -> bool {
    use a2_content::{ChronicleFieldSlot as Slot, ChronicleValueType as Kind};
    kind.schema.fields.iter().any(|field| matches!(field.slot, Slot::Value | Slot::Second) && matches!(field.value_type, Kind::Id(_) | Kind::Fact))
}

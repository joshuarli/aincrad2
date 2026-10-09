//! Keeping a town's tavern, from the keeper's side and from a would-be keeper's: taking
//! on a house nobody keeps, and giving it up when it does not pay. Everything is read
//! from what the person sees of the house where they stand and what they know of the
//! house they keep.

use a2_content::Content;
use a2_content::runtime::TraitName;
use a2_protocol::Act;
use super::{means, Candidate};
use crate::agent::Deliberation;
use super::super::trait_value;

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    if !view.me.alive { return Vec::new(); }
    let physics = content.world_physics;
    let passing = |score: i32, acts: Vec<Act>| Candidate { score, acts, action: None };
    if let Some(kept) = view.me.keeps.as_deref() {
        // A house whose takings fell short of its rent week after week is given up before
        // it eats the purse: the losses already seen are what decide it.
        if physics.keep_loss_weeks > 0 && kept.short_weeks >= physics.keep_loss_weeks {
            return vec![passing(content.agent_scoring.leave_home_priority, vec![Act::LeaveTavern])];
        }
        return Vec::new();
    }
    // A house nobody keeps is taken on by someone sociable who lives in its town and has
    // the weeks of rent in hand beside what their own bed and board need.
    let Some(tavern) = view.here.life.tavern.as_ref() else { return Vec::new(); };
    if tavern.keeper.is_some() { return Vec::new(); }
    let settled = view.me.home.as_deref().is_some_and(|home| content.dwellings[home.dwelling.index()].location == view.me.location);
    if !settled || trait_value(view, content, TraitName::Sociability) < i32::from(physics.keep_sociability) { return Vec::new(); }
    let purse = means(view, content);
    let reserve = u64::from(tavern.rent) * u64::from(physics.keep_reserve_weeks);
    if u64::from(purse.free) < u64::from(purse.keep) + reserve { return Vec::new(); }
    vec![passing(content.agent_scoring.rent_home_priority, vec![Act::KeepTavern])]
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_base::{Permille, SimTime};
    use a2_content::{DwellingDef, DwellingRung, FactKindDef, FactType, LocationKind};
    use a2_protocol::*;
    use crate::agent::fixtures::{pack, subjective, view};

    const SOCIABILITY: TraitId = TraitId(1);

    /// The fixture's two fields made towns with a tavern each, the second ten minutes
    /// further off than the first, and the fact a house's standing is told by.
    fn two_houses() -> (Content, Observation) {
        let mut content = pack();
        for id in [1, 2] { let place = &mut content.locations[id]; place.kind = LocationKind::Town; place.safe = true; place.tavern_sessions = vec![(1140, 1260)]; }
        let kind = FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef { id: kind, name: "tavern-standing".into(), args: vec![FactType::Location], value: FactType::Proficiency, secrecy: Permille::ZERO, news: Permille::new(250), decay_per_day: 20, price: 0, lie_allowed: false, truth: Some("tavern-standing".into()), track: false, floor: 100, cap: 8 });
        (content, view())
    }
    fn standing(content: &Content, location: u32, value: i32) -> BeliefStatus {
        let kind = content.facts.iter().find(|fact| fact.name == "tavern-standing").unwrap().id;
        BeliefStatus { retained_confidence: Permille::ONE, evidence: Default::default(), fact: FactRef { kind, a: location, b: 0 }, value, confidence: Permille::ONE, source: BeliefSource::Observed, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 }
    }
    fn chosen(actor: &Observation, content: &Content) -> Option<LocationId> {
        let mut content = content.clone();
        let subject = subjective(actor, &mut content);
        crate::agent::routes::safe_town(&Deliberation::new(&subject, &content), &content, true)
    }

    #[test]
    fn someone_who_saw_a_house_stand_well_walks_further_for_it_than_for_the_nearer_one() {
        let (content, unknowing) = two_houses();
        assert_eq!(chosen(&unknowing, &content), Some(LocationId(1)), "knowing neither, the nearer house");
        // The same person, differing only in an evening spent at the further house, which
        // stood well that night.
        let mut regular = unknowing.clone();
        regular.beliefs.push(standing(&content, 2, 900));
        assert_eq!(chosen(&regular, &content), Some(LocationId(2)));
        // Or in an evening at the nearer one, which stood badly.
        let mut let_down = unknowing.clone();
        let_down.beliefs.push(standing(&content, 1, 100));
        assert_eq!(chosen(&let_down, &content), Some(LocationId(2)));
        // A small difference does not carry anyone the extra ten minutes.
        let mut barely = unknowing;
        barely.beliefs.push(standing(&content, 2, 450));
        assert_eq!(chosen(&barely, &content), Some(LocationId(1)));
    }

    /// Someone at home in the fixture's town, which has a tavern.
    fn settled(sociability: i32, keeper: Option<PlayerId>) -> (Content, Observation) {
        let mut content = pack();
        content.dwellings.push(DwellingDef { id: DwellingId(0), name: "Loft".into(), location: LocationId(0), rung: DwellingRung::LetRoom, rent_weekly: Some(70), price: None, beds: 1, comfort: 2, features: Vec::new(), furnish_slots: 1, describe: String::new(), drawback: String::new() });
        let mut actor = view();
        actor.me.col = 2000;
        actor.mind.traits.retain(|held| held.kind != SOCIABILITY);
        actor.mind.traits.push(TraitStatus { kind: SOCIABILITY, value: Permille::new(sociability) });
        actor.me.home = Some(HomeStatus { dwelling: DwellingId(0), housemates: Vec::new(), paid_through_day: 6, share: 70, missed: 0, owed: 0, nights_away: 0, comfort: 2, furnishings: Vec::new(), store: Vec::new(), places: 4, places_used: 0 });
        actor.here.life.tavern = Some(TavernHere { keeper, guild: None, rent: 100, standing: 400, rooms: 4, rooms_free: 4, events: Vec::new(), credit: 0, barred: false });
        (content, actor)
    }
    fn offered(actor: &Observation, content: &Content) -> Vec<Act> {
        let mut content = content.clone();
        let subject = subjective(actor, &mut content);
        candidates(&Deliberation::new(&subject, &content), &content).into_iter().flat_map(|candidate| candidate.acts).collect()
    }

    #[test]
    fn someone_sociable_settled_in_a_town_takes_on_its_tavern_when_nobody_keeps_it() {
        let (content, actor) = settled(800, None);
        assert_eq!(offered(&actor, &content), [Act::KeepTavern]);
        let (content, kept) = settled(800, Some(PlayerId(5)));
        assert!(offered(&kept, &content).is_empty(), "a house somebody keeps is not taken");
        let (content, shy) = settled(300, None);
        assert!(offered(&shy, &content).is_empty(), "the unsociable do not keep a tavern");
        let (content, mut poor) = settled(800, None);
        poor.me.col = 200;
        assert!(offered(&poor, &content).is_empty(), "nobody takes on a house they could not carry for a few weeks");
        let (content, mut passing) = settled(800, None);
        passing.me.home = None;
        assert!(offered(&passing, &content).is_empty(), "nobody keeps a house in a town they do not live in");
    }

    #[test]
    fn a_keeper_gives_the_house_up_after_weeks_of_takings_short_of_its_rent_and_not_before() {
        let weeks = pack().world_physics.keep_loss_weeks;
        let keeping = |short_weeks: u8| {
            let (content, mut actor) = settled(800, Some(PlayerId(0)));
            actor.me.keeps = Some(KeptTavern { town: LocationId(0), since: SimTime::ZERO, rent: 100, paid_through_day: 13, takings: [0, 40], short_weeks, credit: Vec::new(), regulars: Vec::new() });
            offered(&actor, &content)
        };
        // Keepers differing only in what the weeks behind them brought in.
        assert_eq!(keeping(weeks), [Act::LeaveTavern]);
        assert!(keeping(0).is_empty());
        assert!(keeping(weeks - 1).is_empty());
    }
}

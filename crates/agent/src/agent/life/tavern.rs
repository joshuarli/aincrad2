//! Keeping a town's tavern, from the keeper's side and from a would-be keeper's: taking
//! on a house nobody keeps, and giving it up when it does not pay. Everything is read
//! from what the person sees of the house where they stand and what they know of the
//! house they keep.

use a2_content::Content;
use a2_content::runtime::TraitName;
use a2_base::Lodging;
use a2_base::ids::PlayerId;
use a2_base::time::MINUTES_PER_HOUR;
use a2_protocol::{Act, Action, KeptTavern};
use super::{hours, means, outweighs, uncommitted_col, Candidate, Hours};
use crate::agent::Deliberation;
use super::super::{known_dead, trait_value};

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
        let trusted = credit_list(view, content, kept);
        let mut offered = if trusted != kept.credit { vec![passing(content.agent_scoring.rent_home_priority, vec![Act::TavernCredit { patrons: trusted }])] } else { Vec::new() };
        offered.extend(keep_the_night(view, content, kept));
        return offered;
    }
    if let Some(tab) = run_tab(view, content) { return vec![tab]; }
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

/// A keeper in the house's town sits in on its session on a night it holds an event, from
/// the hour before it begins: the night is held only with the keeper there, and it is
/// the keeper's work, weighed as a day's work is against what else they meant to do.
fn keep_the_night(view: &Deliberation, content: &Content, kept: &KeptTavern) -> Option<Candidate> {
    if view.me.location != kept.town { return None; }
    let tavern = view.here.life.tavern.as_ref()?;
    let minute = view.time.minute_of_day;
    let sessions = &content.locations[kept.town.index()].tavern_sessions;
    let event = tavern.events.iter().find(|event| sessions.get(usize::from(event.slot)).is_some_and(|&(start, end)| minute + MINUTES_PER_HOUR >= u32::from(start) && minute < u32::from(end)))?;
    let action = Action::HangOut { slot: event.slot };
    let score = i32::from(content.leisure.day.work_urge);
    outweighs(view, content, score, &action).then(|| Candidate { score, acts: Vec::new(), action: Some(action) })
}

/// Whom a keeper lets run a tab: the regulars of the house (`tavern-regular-evenings` or
/// more) the keeper knows and has not been let down by, as far as the keeper knows them: a
/// tie that is not one of distrust, a promise record that is not bad, and no memory of a
/// broken word. Most evenings first, at most `tab-patrons`, ascending as the act asks.
fn credit_list(view: &Deliberation, content: &Content, kept: &KeptTavern) -> Vec<PlayerId> {
    let physics = content.world_physics;
    let trusted = |patron: PlayerId| view.relationships.with(patron).is_some_and(|tie| tie.trust >= 0 && tie.reliability[3] >= 0 && !tie.memories.iter().any(|memory| memory.class.broken || memory.class.betrayal));
    let mut let_run: Vec<PlayerId> = kept.regulars.iter().filter(|regular| regular.evenings >= physics.tavern_regular_evenings && !known_dead(view, regular.patron) && trusted(regular.patron))
        .take(usize::from(physics.tab_patrons)).map(|regular| regular.patron).collect();
    let_run.sort_unstable();
    let_run
}

/// Running a tab: someone in a town for the evening, away from any home of
/// theirs there, whose purse does not cover a bunk and the day's board, and whom the
/// keeper of the house here lets run one, has the shortfall stood them. It is owed from
/// the next morning, so tonight's bed is paid with it.
fn run_tab(view: &Deliberation, content: &Content) -> Option<Candidate> {
    let tavern = view.here.life.tavern.as_ref()?;
    if tavern.credit == 0 || hours(view, content) != Hours::Evening { return None; }
    if view.me.home.as_deref().is_some_and(|home| content.dwellings[home.dwelling.index()].location == view.me.location) { return None; }
    let bunk = view.here.life.housing.beds.iter().find(|quote| quote.bed == Lodging::Bunk).map(|quote| quote.fee)?;
    let needed = u64::from(bunk) + u64::from(means(view, content).board);
    let short = needed.saturating_sub(u64::from(uncommitted_col(view)));
    if bunk == 0 || short == 0 { return None; }
    let amount = u32::try_from(short.min(u64::from(tavern.credit))).expect("a tab fits");
    Some(Candidate { score: i32::from(content.leisure.day.night_urge), acts: vec![Act::RunTab { amount }], action: None })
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

    fn tie(player: PlayerId, trust: i16, broken: bool) -> RelationshipStatus {
        let memories = if broken { vec![MemoryStatus { kind: "commitment-broken".into(), event: EventId(7), time: SimTime::ZERO, weight: 800, text: "left a tab unpaid".into() }] } else { Vec::new() };
        RelationshipStatus { reliability: Default::default(), routine_kept: 0, routine_broken: 0, fights: 0, player, familiarity: Permille::new(300), affinity: 100, trust, respect: 0, friend: false, memories, seen: None, dead: false, occupation: None }
    }
    /// A keeper whose regulars are B and C, each of four evenings, and D, of one.
    fn keeper_of_regulars(c_broke_a_promise: bool) -> Vec<Act> {
        let (b, c, d) = (PlayerId(1), PlayerId(2), PlayerId(3));
        let (content, mut actor) = settled(800, Some(PlayerId(0)));
        actor.me.keeps = Some(KeptTavern { town: LocationId(0), since: SimTime::ZERO, rent: 100, paid_through_day: 13, takings: [200, 200], short_weeks: 0, credit: Vec::new(),
            regulars: vec![RegularStatus { patron: b, evenings: 4 }, RegularStatus { patron: c, evenings: 4 }, RegularStatus { patron: d, evenings: 1 }] });
        actor.relationships = vec![tie(b, 100, false), tie(c, 100, c_broke_a_promise), tie(d, 300, false)];
        offered(&actor, &content)
    }

    #[test]
    fn a_keeper_lets_the_regulars_who_have_not_let_them_down_run_a_tab_and_not_one_who_has() {
        let (b, c) = (PlayerId(1), PlayerId(2));
        // Two keepers differing only in whether C once broke their word to them.
        assert_eq!(keeper_of_regulars(false), [Act::TavernCredit { patrons: vec![b, c] }]);
        assert_eq!(keeper_of_regulars(true), [Act::TavernCredit { patrons: vec![b] }], "a debtor who defaulted, or anyone who broke their word, runs no tab here");
        // A list already as the keeper wants it is left alone.
        let (content, mut actor) = settled(800, Some(PlayerId(0)));
        actor.me.keeps = Some(KeptTavern { town: LocationId(0), since: SimTime::ZERO, rent: 100, paid_through_day: 13, takings: [200, 200], short_weeks: 0, credit: vec![b], regulars: vec![RegularStatus { patron: b, evenings: 4 }] });
        actor.relationships = vec![tie(b, 100, false)];
        assert!(offered(&actor, &content).is_empty());
    }

    /// Someone passing through the fixture's town in the evening, without a home there,
    /// whose purse is `col`, where a bunk costs 10 and the keeper would stand them `credit`.
    fn evening_traveller(col: u32, credit: u32, minute: u32) -> Vec<Act> {
        let (mut content, mut actor) = settled(500, Some(PlayerId(5)));
        content.leisure.evening_from = 1080;
        content.leisure.day = a2_content::DayDef { wake: 360, night_from: 1380, late_per_level: 0, night_urge: 3000, work_urge: 3000, keep_days: 3, meals_a_day: 2 };
        actor.me.home = None;
        actor.me.col = col;
        actor.time.minute_of_day = minute;
        actor.here.life.housing.beds = vec![BedQuote { bed: a2_base::Lodging::Rough, fee: 0, comfort: 0 }, BedQuote { bed: a2_base::Lodging::Bunk, fee: 10, comfort: 2 }, BedQuote { bed: a2_base::Lodging::Room, fee: 30, comfort: 4 }];
        actor.here.life.tavern.as_mut().unwrap().credit = credit;
        offered(&actor, &content)
    }

    #[test]
    fn someone_short_of_a_bed_in_the_evening_runs_a_tab_where_the_keeper_lets_them_and_only_then() {
        assert_eq!(evening_traveller(3, 20, 1200), [Act::RunTab { amount: 7 }], "the shortfall of the bunk, the purse having nothing for board either");
        assert!(evening_traveller(3, 0, 1200).is_empty(), "nobody runs a tab the keeper does not let them run");
        assert!(evening_traveller(500, 20, 1200).is_empty(), "nobody borrows what their purse covers");
        assert!(evening_traveller(3, 20, 600).is_empty(), "a tab is run in the evening, for the night");
    }

    /// A tab of 20 owed at the fixture's first field, twenty minutes off, whose last day
    /// ends `left` minutes from now, by someone holding `col`.
    fn owing(col: u32, left: u32) -> bool {
        let mut content = pack();
        content.locations[1].safe = true;
        let mut actor = view();
        actor.me.col = col;
        actor.time = Clock { day: 3, minute_of_day: 600 };
        let now = SimTime(3 * 1440 + 600);
        let window = Window { start: SimTime(now.0 - 60), end: SimTime(now.0 + left) };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: actor.me.id, recipient: PlayerId(5), proposal: Proposal::Pay { amount: 20, at: LocationId(1), window: window.clone() }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: actor.me.id, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 20 }] } }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window), location: Some(LocationId(1)) });
        let subject = subjective(&actor, &mut content);
        let view = Deliberation::new(&subject, &content);
        crate::agent::social::obligation_score(&view, &content, &view.commitments[0], 0).due
    }

    #[test]
    fn a_debt_is_gone_back_to_with_the_col_in_hand_as_its_last_day_nears_and_not_before() {
        assert!(owing(100, 600), "the col in hand and the last day near");
        assert!(!owing(100, 5 * 1440), "days left: settled in passing, or later");
        assert!(!owing(5, 600), "nobody walks to a door with nothing to pay");
    }
}

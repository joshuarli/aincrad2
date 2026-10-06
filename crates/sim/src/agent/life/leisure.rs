//! What leisure would have a person do now: have the outing they came for, stay in town
//! while a nerve is broken, ease when stress is high or the day's work is done, and ask
//! someone warm to join them.

use a2_base::ids::{LocationId, PlayerId};
use a2_base::time::MINUTES_PER_HOUR;
use a2_base::Weather;
use a2_content::runtime::FactName;
use a2_content::{Content, PastimeDef, PastimeNeed};
use a2_protocol::{Act, Action, BoundStep, CommitmentState, Proposal, Window};
use super::Candidate;
use crate::agent::social::can_propose;
use crate::agent::{belief, now, quest_ready, risk, route, safe_town, tavern_attendance, Deliberation};
use crate::life::leisure::{eases, enjoyment, freshness, shared, Occasion};

/// What `minutes` of a pastime are worth to the person deciding, in thousandths of a point
/// of stress: what it would ease, more or less by whether today's weather suits it.
fn worth(view: &Deliberation, content: &Content, pastime: &PastimeDef, comfort: u8, minutes: u32, company: bool) -> i64 {
    let rules = &content.leisure;
    let held = |kind| view.me.sheet.traits().chain(view.me.leisure.lifestyle.iter().map(|held| (held.kind, held.level))).find(|held| held.0 == kind).map_or(0, |held| held.1);
    let leaning = |axis| view.mind.traits.iter().find(|known| known.kind == axis).map(|known| known.value);
    let enjoys = enjoyment(content, pastime, held, leaning, |stat, base| view.stat(content, stat, base));
    let fresh = freshness(rules, view.me.leisure.recent.iter().map(|had| (had.pastime, had.day)), pastime.id, view.time.day);
    let taste = content.taste(pastime.id);
    let feast = view.here.life.leisure.feast.is_some() && taste.is_some_and(|taste| taste.feast);
    let eased = eases(rules, pastime, minutes, &Occasion { enjoys, fresh, company, comfort, feast });
    // Rain sends people indoors: what is had under the sky is worth less to choose, and what is had under a roof more.
    let weather = if view.here.life.weather != Weather::Rain { 1000 } else if taste.is_some_and(|taste| taste.outdoors) { 1000 - i64::from(rules.rain_indoors) } else { 1000 + i64::from(rules.rain_indoors) };
    a2_base::fixed::mul_div(eased, weather.max(0), 1000)
}

fn warm(view: &Deliberation, content: &Content, other: PlayerId) -> bool {
    view.relationships.iter().find(|tie| tie.player == other).is_some_and(|tie| tie.friend || tie.affinity >= content.leisure.company_from)
}

/// The pastime to be had here that is worth most to this person now, among those they can
/// pay for and still pay for a bed, and what it is worth. Between equals the first in the pack wins.
fn best<'c>(view: &Deliberation, content: &'c Content, minutes: u32) -> Option<(&'c PastimeDef, i64)> {
    let reserve = view.here.inn.as_ref().map_or(0, |quote| quote.fee);
    let mut found: Option<(&PastimeDef, i64)> = None;
    for offer in &view.here.life.leisure.pastimes {
        let pastime = &content.pastimes[offer.pastime.index()];
        if offer.fee.saturating_add(reserve) > view.me.col { continue; }
        let company = shared(pastime) && view.here.life.leisure.at_leisure.iter().any(|other| other.pastime == pastime.id && warm(view, content, other.player));
        let value = worth(view, content, pastime, offer.comfort, minutes, company);
        if value > 0 && found.is_none_or(|held| value > held.1) { found = Some((pastime, value)); }
    }
    found
}

/// The way to a view the person knows of and is not at, when it lies near enough, in
/// country that is no danger to them, and the walk would be worth more than `value`: the
/// nearest such, and the lower id between two as near.
fn way_to_a_view(view: &Deliberation, content: &Content, minutes: u32, value: i64) -> Option<LocationId> {
    let walk = content.pastimes.iter().find(|pastime| pastime.needs == Some(PastimeNeed::Vista))?;
    if content.taste(walk.id).is_some_and(|taste| view.me.sheet.age() < taste.min_age) || worth(view, content, walk, 0, minutes, false) <= value { return None; }
    content.vistas.iter().map(|vista| vista.location).filter(|place| *place != view.me.location)
        .filter(|place| belief(view, content, FactName::Vista, u32::from(place.0), 0).is_some_and(|known| known.value == 1) && risk(view, content, *place) <= 0)
        .filter_map(|place| route(view, content, place).filter(|(_, away)| *away <= u32::from(content.leisure.walk_minutes)).map(|(to, away)| (away, place, to)))
        .min().map(|(_, _, to)| to)
}

/// Whether what the person means to do leaves them the next `minutes` free: they mean to
/// do nothing, or their plan waits on an answer, or on a meeting they are already at the
/// place of that does not begin before then. Nobody is free while the tavern's talk is
/// on or about to be, which is where someone with nothing to do goes.
fn free_for(view: &Deliberation, content: &Content, minutes: u32) -> bool {
    match tavern_attendance(view, content) {
        None => {},
        Some((_, Action::Wait { minutes: until })) if u32::from(until) >= minutes => {},
        Some(_) => return false,
    }
    let Some(intention) = &view.mind.intention else { return true; };
    match intention.steps.get(usize::from(intention.step)) {
        Some(BoundStep::Pending { .. }) => true,
        Some(BoundStep::Attend { commitment }) => view.commitments.iter().find(|plan| plan.id == *commitment).is_some_and(|plan| {
            matches!(plan.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active) && plan.location.is_none_or(|at| at == view.me.location)
                && plan.window.as_ref().is_some_and(|window| now(view).plus_minutes(minutes) <= window.start)
        }),
        _ => false,
    }
}

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let rules = &content.leisure;
    if content.pastimes.is_empty() || rules.session_hours == 0 { return Vec::new(); }
    let (leisure, here, stress) = (&view.me.leisure, view.me.location, view.me.stress);
    let session = u32::from(rules.session_hours) * MINUTES_PER_HOUR;
    let safe = content.locations[here.index()].safe;
    let urge = i32::from(stress) * i32::from(rules.urge_per_stress);
    // What was promised weighs as any promise does.
    let promise = i32::from(content.tuning.obligation_base);
    let have = |pastime: &PastimeDef| Some(Action::Relax { pastime: pastime.id, hours: rules.session_hours });
    let only = |score: i32, action: Option<Action>| vec![Candidate { score, acts: Vec::new(), action }];
    // An outing both came to is had while it can be.
    if let Some(outing) = &leisure.outing && now(view) < outing.until
        && view.here.life.leisure.pastimes.iter().any(|offer| offer.pastime == outing.pastime && offer.fee <= view.me.col) {
        return only(promise, have(&content.pastimes[outing.pastime.index()]));
    }
    // A broken nerve keeps a person in town. They go to the nearest one, and there they do
    // what eases most; with nothing to be had they only stay, which gives way to whatever
    // else daily life asks of them and to nothing that would take them out again.
    if leisure.withdrawn_until.is_some() {
        if !safe { return safe_town(view, content, false).and_then(|town| route(view, content, town)).map_or(Vec::new(), |(to, _)| only(promise + urge, Some(Action::Travel { to }))); }
        return match best(view, content, session) { Some((pastime, _)) => only(urge, have(pastime)), None => only(0, Some(Action::Wait { minutes: u16::try_from(session).expect("a session is a few hours") })) };
    }
    // A plan made with someone and taken up is kept before anything else is begun here; attending sees to it.
    if view.commitments.iter().any(|plan| matches!(plan.proposal, Proposal::Outing { .. } | Proposal::Spar { .. }) && matches!(plan.state, CommitmentState::Accepted | CommitmentState::Active)) { return Vec::new(); }
    // The day's work is done when it is evening, or when the plan has nothing for them to do for a while.
    let step = view.mind.intention.as_ref().and_then(|intention| intention.steps.get(usize::from(intention.step)));
    // Something the plan would do this instant is done first, and so is an errand that only
    // wants handing in; a pastime can wait a moment for either.
    if matches!(step, Some(BoundStep::Act(_))) || view.me.quests.iter().any(|quest| quest.accepted && !quest.completed && quest_ready(view, content, quest)) { return Vec::new(); }
    // Time at the tavern's talk is spoken for: a plan that has come to it is not broken off for a pastime.
    if stress < view.me.stress_shaken && matches!(step, Some(BoundStep::Action(Action::HangOut { .. }) | BoundStep::Repeat { action: Action::HangOut { .. }, .. })) { return Vec::new(); }
    let free = free_for(view, content, session);
    let evening = view.time.minute_of_day >= u32::from(rules.evening_from);
    if stress < rules.relax_from && !evening && !free { return Vec::new(); }
    // A day holds only so much leisure, unless nerve is shaken.
    if stress < view.me.stress_shaken && leisure.minutes_today >= rules.daily_minutes { return Vec::new(); }
    let score = urge + if evening || free { i32::from(rules.evening_urge) } else { 0 };
    // Weighed against what else they meant to do, unless that is only to wait.
    if !free && view.mind.intention.as_ref().is_some_and(|intention| intention.utility > score) { return Vec::new(); }
    let found = best(view, content, session);
    // Someone whose plan waits on a meeting stays where it is to be.
    let stays = free && view.mind.intention.is_some();
    if !stays && let Some(to) = way_to_a_view(view, content, session, found.map_or(0, |(_, value)| value)) { return only(score, Some(Action::Travel { to })); }
    let Some((pastime, value)) = found else {
        // Nothing to be had here: from a level of stress a person walks to a town for it.
        if stress < rules.travel_from || safe || stays { return Vec::new(); }
        return safe_town(view, content, false).and_then(|town| route(view, content, town)).map_or(Vec::new(), |(to, _)| only(score, Some(Action::Travel { to })));
    };
    // Someone warm who is here is asked along, once a day: to a bout when nothing weighs on
    // the asker and a bout would please them more, and otherwise to what they were about to
    // do. A friend whose nerve has broken is asked before any other. Then the asker waits
    // for the hour named.
    if safe && leisure.asked_day != Some(view.time.day) && view.failures.is_empty() && rules.outing_window_minutes > 0
        && let Some(friend) = view.here.players.iter().filter(|other| warm(view, content, other.player)).min_by_key(|other| (!view.here.life.leisure.withdrawn.contains(&other.player), other.player)) {
        let start = now(view).plus_minutes(u32::from(rules.outing_notice_minutes));
        let window = Window { start, end: start.plus_minutes(u32::from(rules.outing_window_minutes)) };
        let bout = content.pastimes.iter().find(|bout| bout.needs == Some(PastimeNeed::Partner));
        let proposal = if stress < rules.spar_below && bout.is_some_and(|bout| worth(view, content, bout, 0, session, true) > value) { Some(Proposal::Spar { at: here, window }) }
            else if shared(pastime) { Some(Proposal::Outing { pastime: pastime.id, at: here, window }) } else { None };
        if let Some(proposal) = proposal.filter(|proposal| can_propose(view, content, friend.player, proposal)) {
            return vec![Candidate { score, acts: vec![Act::Propose { to: friend.player, proposal, via: None }], action: Some(Action::Wait { minutes: rules.outing_notice_minutes.max(1) }) }];
        }
    }
    only(score, have(pastime))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_base::{Permille, SimTime};
    use a2_content::{Company, LeisureDef, PastimeTasteDef, ScaleDef, ScaleRung};
    use a2_protocol::*;
    use crate::agent::fixtures::{pack, subjective, view};

    const TOWN: LocationId = LocationId(0);
    const FIELD: LocationId = LocationId(1);
    const BOLDNESS: TraitId = TraitId(0);
    const SOCIABILITY: TraitId = TraitId(1);
    const BATH: PastimeId = PastimeId(0);
    const DRINKING: PastimeId = PastimeId(1);
    const SPARRING: PastimeId = PastimeId(2);
    const WALK: PastimeId = PastimeId(3);
    const CARDS: PastimeId = PastimeId(4);
    const FRIEND: PlayerId = PlayerId(1);

    /// The decision fixture with five pastimes: a bath and an evening's drinking, which the
    /// sociable like more; a bout, which the bold do; a walk under the sky and a hand of
    /// cards under a roof.
    fn content() -> Content {
        let mut content = pack();
        content.tuning.obligation_base = 500;
        content.scales.push(ScaleDef { id: ScaleId(0), name: "temperament-level".into(), quantity: String::new(), describe: String::new(), below: String::new(), rungs: [50, 150, 250, 350, 450].into_iter().map(|at| ScaleRung { at, rank: None, word: String::new() }).collect() });
        for (id, name, needs, eases_per_hour, company) in [(BATH, "bath", None, 14, Company::Either), (DRINKING, "drinking", Some(PastimeNeed::Tavern), 12, Company::Together), (SPARRING, "sparring", Some(PastimeNeed::Partner), 7, Company::Together), (WALK, "walk", None, 9, Company::Either), (CARDS, "cards", None, 8, Company::Alone)] {
            content.pastimes.push(PastimeDef { id, name: name.into(), title: name.into(), describe: String::new(), needs, fee: 0, eases_per_hour, leaves: None, company, liked_by: Vec::new(), also_gives: None });
        }
        let taste = |pastime, temperament, outdoors| PastimeTasteDef { pastime, temperament, wants: Vec::new(), outdoors, rests: false, feast: false, min_age: 0 };
        content.pastime_tastes = vec![taste(DRINKING, vec![(SOCIABILITY, true, 60)], false), taste(SPARRING, vec![(BOLDNESS, true, 60)], false), taste(WALK, Vec::new(), true)];
        content.leisure = LeisureDef { stale_per_repeat: 150, fresh_days: 3, stale_floor: 400, company_from: 300, company_bonus: 250, comfort_step: 40, town_comfort: 2, rain_indoors: 300,
            relax_from: 40, urge_per_stress: 20, evening_from: 1080, evening_urge: 600, session_hours: 2, daily_minutes: 180, travel_from: 80, outing_notice_minutes: 30, outing_window_minutes: 180, spar_below: 40, ..LeisureDef::default() };
        content
    }
    fn offer(pastime: PastimeId, fee: u32, comfort: u8) -> PastimeOffer { PastimeOffer { pastime, fee, comfort } }
    /// Someone in town at ten in the morning of day 1 with a bath and a tavern to hand, and
    /// something they mean to do that matters little.
    fn person(stress: u16) -> Observation {
        let mut actor = view();
        busy(&mut actor, 0);
        actor.time = Clock { day: 1, minute_of_day: 600 };
        actor.me.stress = stress;
        actor.me.stress_shaken = 60;
        actor.here.life.leisure.pastimes = vec![offer(BATH, 15, 2), offer(DRINKING, 24, 2)];
        actor
    }
    fn offered(actor: &Observation) -> Vec<Candidate> {
        let mut content = content();
        candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
    }
    fn only(score: i32, action: Action) -> Vec<Candidate> { vec![Candidate { score, acts: Vec::new(), action: Some(action) }] }
    fn relax(pastime: PastimeId) -> Action { Action::Relax { pastime, hours: 2 } }
    fn busy(actor: &mut Observation, utility: i32) {
        actor.mind.intention = Some(IntentionStatus { goal: 0, method: MethodId(0), step: 0, steps: [].into(), last_step_at: SimTime::ZERO, assumptions: [].into(), utility, started: SimTime::ZERO, protected_until: SimTime::ZERO, failures: 0, reasons: [].into() });
    }
    fn knows(actor: &mut Observation, other: PlayerId, affinity: i16) {
        actor.here.players.push(PerceivedPlayer { hurt: Default::default(), player: other, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.relationships.push(RelationshipStatus { player: other, affinity, trust: 0, respect: 0, familiarity: Permille::ONE, friend: false, memories: Vec::new() });
    }

    #[test]
    fn leisure_is_sought_when_stress_is_high_or_the_days_work_is_done_and_weighed_against_the_plan() {
        assert_eq!(offered(&person(39)), [], "an easy mind at ten in the morning has other things to do");
        // A bath eases 14 an hour to the tavern's 12.
        assert_eq!(offered(&person(40)), only(800, relax(BATH)));
        let mut evening = person(0);
        evening.time.minute_of_day = 1080;
        assert_eq!(offered(&evening), only(600, relax(BATH)), "the evening is for it whatever the day was");
        let mut planning = person(50);
        busy(&mut planning, 1001);
        assert_eq!(offered(&planning), [], "what they meant to do matters more");
        busy(&mut planning, 1000);
        assert_eq!(offered(&planning), only(1000, relax(BATH)));
    }

    #[test]
    fn time_a_plan_only_waits_is_free_for_leisure_and_time_at_the_taverns_talk_is_not() {
        let window = |start: u32| Window { start: SimTime(start), end: SimTime(start + 600) };
        let meeting = |start: u32, at: LocationId| CommitmentStatus { id: CommitmentId(4), proposer: FRIEND, recipient: PlayerId(0), proposal: Proposal::Meet { at, window: window(start) }, state: CommitmentState::Accepted, obligations: Vec::new(), offered_items: Vec::new(), window: Some(window(start)), location: Some(at) };
        // Ten in the morning of day 1 is minute 960 of the world.
        let mut waiting = person(0);
        busy(&mut waiting, 9000);
        assert_eq!(offered(&waiting), [], "someone at work is at work");
        waiting.mind.intention.as_mut().unwrap().steps = [BoundStep::Attend { commitment: CommitmentId(4) }].into();
        waiting.commitments = vec![meeting(1080, TOWN)];
        assert_eq!(offered(&waiting), only(600, relax(BATH)), "two hours before a meeting here are free");
        waiting.commitments = vec![meeting(1079, TOWN)];
        assert_eq!(offered(&waiting), [], "less than a session is not");
        waiting.commitments = vec![meeting(1080, FIELD)];
        assert_eq!(offered(&waiting), [], "nor is time owed to getting there");
        waiting.mind.intention.as_mut().unwrap().steps = [BoundStep::Pending { method: MethodId(0), step: 0, goal: GoalKindId(0), target: 0 }].into();
        assert_eq!(offered(&waiting), only(600, relax(BATH)), "a plan that waits on an answer leaves its time free");
        let mut idle = person(0);
        idle.mind.intention = None;
        assert_eq!(offered(&idle), only(600, relax(BATH)), "and so does meaning to do nothing");
        // The tavern's talk is on from noon: someone with nothing to do goes to that.
        let at_the_tavern = |actor: &Observation, sessions: Vec<(u16, u16)>| {
            let mut content = content();
            content.locations[0].tavern_sessions = sessions;
            content.verbs.push(a2_content::VerbDef { id: VerbId(2), name: "hang-out".into(), kind: a2_content::VerbKind::Action, resolver: "hang-out".into(), describe: "Talk".into(), min_minutes: 30, max_minutes: 120, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
            candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
        };
        assert_eq!(at_the_tavern(&waiting, vec![(720, 780)]), only(600, relax(BATH)), "two hours before it fills are free");
        assert_eq!(at_the_tavern(&waiting, vec![(660, 780)]), [], "an hour before it is not");
        waiting.time.minute_of_day = 700;
        assert_eq!(at_the_tavern(&waiting, vec![(660, 780)]), [], "nor while it is on");
        let mut acting = person(90);
        acting.mind.intention.as_mut().unwrap().steps = [BoundStep::Act(Act::LeaveParty), BoundStep::Action(Action::Explore)].into();
        assert_eq!(offered(&acting), [], "what the plan would do this instant is done before any pastime");
        acting.mind.intention.as_mut().unwrap().step = 1;
        assert_eq!(offered(&acting), only(1800, relax(BATH)));
        // An errand with everything it asks for in hand is handed in first.
        let mut errand = person(90);
        errand.me.quests = vec![QuestStatus { quest: QuestId(0), description: String::new(), location: TOWN, needs: ItemRequirement { kind: ItemKindId(0), qty: 1 }, reward: ItemKindId(1), accepted: true, completed: false }];
        assert_eq!(offered(&errand), only(1800, relax(BATH)), "one still short of what it asks is no reason to wait");
        errand.me.inventory = vec![InventoryEntry { item: None, kind: ItemKindId(0), qty: 1, plus: 0, durability: 0, grade: 0 }];
        assert_eq!(offered(&errand), []);
        let mut talking = person(50);
        busy(&mut talking, 100);
        talking.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::HangOut { slot: 0 })].into();
        assert_eq!(offered(&talking), [], "a plan that has come to the tavern is not broken off for a pastime");
        talking.me.stress = 60;
        assert_eq!(offered(&talking), only(1200, relax(BATH)), "unless nerve is shaken");
    }

    #[test]
    fn what_was_had_lately_and_who_is_asking_change_what_is_best() {
        let mut regular = person(50);
        regular.me.leisure.recent = vec![PastimeDone { pastime: BATH, day: 1 }, PastimeDone { pastime: BATH, day: 1 }];
        assert_eq!(offered(&regular), only(1000, relax(DRINKING)), "a third bath in a day is worth less than a first cup");
        regular.time.day = 4;
        assert_eq!(offered(&regular), only(1000, relax(BATH)), "and in three days it is fresh again");
        // Four levels toward company make the tavern a quarter more.
        let mut gregarious = person(50);
        gregarious.mind.traits[1].value = Permille::new(900);
        assert_eq!(offered(&gregarious), only(1000, relax(DRINKING)));
        // Someone warm already at it is company.
        let mut joined = person(50);
        knows(&mut joined, FRIEND, 400);
        joined.me.leisure.asked_day = Some(1);
        joined.here.life.leisure.at_leisure = vec![AtLeisure { player: FRIEND, pastime: DRINKING }];
        assert_eq!(offered(&joined), only(1000, relax(DRINKING)));
    }

    #[test]
    fn rain_sends_people_indoors() {
        let mut out = person(50);
        out.here.life.leisure.pastimes = vec![offer(WALK, 0, 0), offer(CARDS, 0, 0)];
        assert_eq!(offered(&out), only(1000, relax(WALK)));
        out.here.life.weather = a2_base::Weather::Rain;
        assert_eq!(offered(&out), only(1000, relax(CARDS)));
    }

    #[test]
    fn a_day_holds_only_so_much_leisure_and_a_purse_only_so_many_fees() {
        let mut sated = person(50);
        sated.me.leisure.minutes_today = 180;
        assert_eq!(offered(&sated), []);
        sated.me.stress = 60;
        assert_eq!(offered(&sated), only(1200, relax(BATH)), "nerve shaken, a person takes what ease they can");
        let mut poor = person(50);
        poor.me.col = 30;
        poor.here.inn = Some(InnQuote { fee: 10, minutes: 360 });
        assert_eq!(offered(&poor), only(1000, relax(BATH)), "the tavern would cost them their bed");
        poor.me.col = 20;
        assert_eq!(offered(&poor), []);
    }

    #[test]
    fn with_nothing_to_hand_and_stress_high_a_person_walks_to_town_for_it() {
        let mut out = person(79);
        out.me.location = FIELD;out.here.location = FIELD;out.me.visited_locations = vec![TOWN, FIELD];
        out.here.routes = vec![RouteStatus { to: TOWN, minutes: 20 }];
        out.here.life.leisure.pastimes.clear();
        assert_eq!(offered(&out), []);
        out.me.stress = 80;
        assert_eq!(offered(&out), only(1600, Action::Travel { to: TOWN }));
    }

    #[test]
    fn a_broken_nerve_keeps_a_person_in_town() {
        let mut broken = person(100);
        broken.me.leisure.withdrawn_until = Some(3);
        busy(&mut broken, 9000);
        assert_eq!(offered(&broken), only(2000, relax(BATH)), "whatever they had meant to do");
        broken.here.life.leisure.pastimes.clear();
        assert_eq!(offered(&broken), only(0, Action::Wait { minutes: 120 }), "with nothing to be had they only stay, and anything else daily life asks comes first");
        broken.me.location = FIELD;broken.here.location = FIELD;broken.me.visited_locations = vec![TOWN, FIELD];
        broken.here.routes = vec![RouteStatus { to: TOWN, minutes: 20 }];
        assert_eq!(offered(&broken), only(2500, Action::Travel { to: TOWN }));
    }

    #[test]
    fn an_outing_both_came_to_is_had_and_a_plan_taken_up_is_left_to_be_kept() {
        let mut kept = person(0);
        busy(&mut kept, 9000);
        kept.me.leisure.outing = Some(OutingStatus { pastime: DRINKING, with: FRIEND, until: SimTime(9000) });
        assert_eq!(offered(&kept), only(500, relax(DRINKING)), "what was promised weighs as a promise");
        kept.me.leisure.outing = Some(OutingStatus { pastime: DRINKING, with: FRIEND, until: SimTime(0) });
        assert_eq!(offered(&kept), [], "its time gone, it is nothing");
        let mut promised = person(50);
        let window = Window { start: SimTime(0), end: SimTime(9000) };
        promised.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: FRIEND, recipient: PlayerId(0), proposal: Proposal::Spar { at: TOWN, window: window.clone() }, state: CommitmentState::Accepted, obligations: Vec::new(), offered_items: Vec::new(), window: Some(window), location: Some(TOWN) });
        assert_eq!(offered(&promised), [], "attending sees to it");
    }

    #[test]
    fn someone_warm_who_is_here_is_asked_along_once_a_day() {
        let mut actor = person(50);
        knows(&mut actor, PlayerId(2), 299);
        assert_eq!(offered(&actor), only(1000, relax(BATH)), "nobody asks an acquaintance");
        knows(&mut actor, FRIEND, 300);
        let start = SimTime(1440 + 600 - 1080 + 30);
        let asked = offered(&actor);
        assert_eq!(asked, [Candidate { score: 1000, acts: vec![Act::Propose { to: FRIEND, proposal: Proposal::Outing { pastime: BATH, at: TOWN, window: Window { start, end: SimTime(start.0 + 180) } }, via: None }], action: Some(Action::Wait { minutes: 30 }) }]);
        actor.me.leisure.asked_day = Some(1);
        assert_eq!(offered(&actor), only(1000, relax(BATH)));
        // A friend whose nerve has broken is asked before any other.
        actor.me.leisure.asked_day = None;
        knows(&mut actor, PlayerId(3), 900);
        actor.here.life.leisure.withdrawn = vec![PlayerId(3)];
        assert!(matches!(&offered(&actor)[..], [Candidate { acts, .. }] if matches!(&acts[..], [Act::Propose { to: PlayerId(3), .. }])));
    }

    #[test]
    fn a_bout_is_asked_for_by_someone_at_ease_whom_it_would_please_more() {
        let mut actor = person(0);
        actor.time.minute_of_day = 1080;
        actor.here.life.leisure.pastimes = vec![offer(WALK, 0, 0)];
        knows(&mut actor, FRIEND, 400);
        // A walk is worth 9 an hour; a bout 7, a quarter more in company, and 6% more to someone a level bold: 9.3.
        let asked = offered(&actor);
        assert!(matches!(&asked[..], [Candidate { score: 600, acts, action: Some(Action::Wait { minutes: 30 }) }] if matches!(&acts[..], [Act::Propose { to: FRIEND, proposal: Proposal::Spar { at: TOWN, .. }, .. }])), "{asked:?}");
        actor.mind.traits[0].value = Permille::new(500);
        let asked = offered(&actor);
        assert!(matches!(&asked[..], [Candidate { acts, .. }] if matches!(&acts[..], [Act::Propose { proposal: Proposal::Outing { pastime: WALK, .. }, .. }])), "someone no bolder than most would sooner walk: {asked:?}");
        actor.mind.traits[0].value = Permille::new(600);
        actor.me.stress = 40;
        let asked = offered(&actor);
        assert!(matches!(&asked[..], [Candidate { acts, .. }] if matches!(&acts[..], [Act::Propose { proposal: Proposal::Outing { .. }, .. }])), "nobody with something weighing on them asks for a bout: {asked:?}");
    }

    #[test]
    fn a_view_someone_knows_of_is_walked_to_when_it_is_worth_more_than_what_is_to_hand() {
        let offered = |actor: &Observation| {
            let mut content = content();
            content.pastimes[WALK.index()].needs = Some(PastimeNeed::Vista);
            content.leisure.walk_minutes = 25;
            content.facts.push(a2_content::FactKindDef { id: FactKindId(3), name: "vista".into(), args: vec![], value: a2_content::FactType::Bool, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 4, price: 0, lie_allowed: false, truth: None, track: false });
            for place in [FIELD, LocationId(2)] { content.vistas.push(a2_content::VistaDef { id: VistaId(place.0 - 1), name: String::new(), location: place, describe: String::new(), best_at: String::new() }); }
            candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
        };
        let knows_of = |place: u32| BeliefStatus { fact: FactRef { kind: FactKindId(3), a: place, b: 0 }, value: 1, confidence: Permille::ONE, source: BeliefSource::Observed, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 };
        // A hand of cards is worth 8 an hour and a walk 9. The nearer field is no danger to someone of level 3; the farther is.
        let mut actor = person(50);
        actor.here.life.leisure.pastimes = vec![offer(CARDS, 0, 0)];
        assert_eq!(offered(&actor), only(1000, relax(CARDS)), "nobody walks to a view they have not heard of");
        actor.beliefs.push(knows_of(2));
        assert_eq!(offered(&actor), only(1000, relax(CARDS)), "nor to one too far off or too dangerous");
        actor.beliefs.push(knows_of(1));
        assert_eq!(offered(&actor), only(1000, Action::Travel { to: FIELD }));
        actor.here.life.leisure.pastimes = vec![offer(BATH, 15, 2)];
        assert_eq!(offered(&actor), only(1000, relax(BATH)), "a bath to hand is worth more");
        actor.here.life.leisure.pastimes = vec![offer(CARDS, 0, 0)];
        actor.here.life.weather = a2_base::Weather::Rain;
        assert_eq!(offered(&actor), only(1000, relax(CARDS)), "and nobody walks out to look at rain");
    }

    #[test]
    fn a_pack_with_no_pastimes_asks_nothing() {
        let mut bare = pack();
        let actor = person(90);
        assert_eq!(candidates(&Deliberation::new(&subjective(&actor, &mut bare), &bare), &bare), []);
    }
}

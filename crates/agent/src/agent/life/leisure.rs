//! What leisure would have a person do now: have the outing they came for, stay in town
//! while a nerve is broken, ease when stress is high or the day's work is done, and ask
//! someone warm to join them. A line in a water where they stand is among what is to be
//! had, and is had with `fish`.

use a2_base::fixed::mul_div_wide;
use a2_base::ids::{LocationId, PlayerId};
use a2_base::time::MINUTES_PER_HOUR;
use a2_base::Weather;
use a2_content::runtime::FactName;
use a2_content::{Content, PastimeDef, PastimeNeed};
use a2_protocol::{Act, Action, BoundStep, CommitmentState, Proposal, Window};
use super::{ease_urge, free_for, hours, means, outweighs, Candidate, Hours};
use crate::agent::social::can_propose;
use crate::agent::{belief, now, risk, route, safe_town, Deliberation};
use a2_model::reckon::{eases, enjoyment, freshness, shared, Occasion};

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
    // Weather scales the complete relief after its own successive rounded shares.
    mul_div_wide(eased,weather.max(0),1000)
}

fn warm(view: &Deliberation, content: &Content, other: PlayerId) -> bool {
    view.relationships.with(other).is_some_and(|tie| tie.friend || tie.affinity >= content.leisure.company_from)
}

/// A pastime to be had where the person stands: what it costs them, how comfortable the
/// place is, and the action that has it.
struct Offer<'c> { pastime: &'c PastimeDef, fee: u32, comfort: u8, action: Action }

/// Everything to be had here, in the pack's order: what the place offers for `relax`,
/// and a line in a water of the place that still has fish in it today, which is the
/// pastime that needs one.
fn offers<'c>(view: &Deliberation, content: &'c Content) -> Vec<Offer<'c>> {
    let hours = content.leisure.session_hours;
    let mut found: Vec<Offer> = view.here.life.leisure.pastimes.iter().map(|offer| Offer { pastime: &content.pastimes[offer.pastime.index()], fee: offer.fee, comfort: offer.comfort, action: Action::Relax { pastime: offer.pastime, hours } }).collect();
    if let Some(pastime) = content.pastimes.iter().find(|pastime| pastime.needs == Some(PastimeNeed::Water)).filter(|pastime| content.taste(pastime.id).is_none_or(|taste| view.me.sheet.age() >= taste.min_age))
        && let Some(seen) = view.here.life.waters.iter().filter(|seen| seen.stock > 0).min_by_key(|seen| seen.water) {
        found.push(Offer { pastime, fee: 0, comfort: 0, action: Action::Fish { water: seen.water, hours } });
    }
    // A house's night is had by sitting in on its session, from the hour before it begins
    // until it ends; it is held only if the keeper sits in too, which the room will see.
    let minute = view.time.minute_of_day;
    if let Some(tavern) = view.here.life.tavern.as_ref() && tavern.keeper.is_some() {
        for event in &tavern.events {
            let pastime = &content.pastimes[event.pastime.index()];
            let Some(&(start, end)) = content.locations[view.me.location.index()].tavern_sessions.get(usize::from(event.slot)) else { continue; };
            let on = minute + MINUTES_PER_HOUR >= u32::from(start) && minute < u32::from(end);
            if on && content.taste(pastime.id).is_none_or(|taste| view.me.sheet.age() >= taste.min_age) {
                found.push(Offer { pastime, fee: u32::from(pastime.fee), comfort: content.leisure.town_comfort, action: Action::HangOut { slot: event.slot } });
            }
        }
    }
    found.sort_by_key(|offer| offer.pastime.id);
    found
}

/// The pastime to be had here that is worth most to this person now, among those whose
/// fee is within what they have to `spare`, and what it is worth. Between equals the
/// first in the pack wins. A line in the water is not taken up for ease by someone who
/// has had the day's measure of it already, as whoever fishes for a living has.
fn best<'o, 'c>(view: &Deliberation, content: &Content, offers: &'o [Offer<'c>], minutes: u32, spare: u32) -> Option<(&'o Offer<'c>, i64)> {
    let mut found: Option<(&Offer, i64)> = None;
    for offer in offers {
        let pastime = offer.pastime;
        if offer.fee > spare { continue; }
        if matches!(offer.action, Action::Fish { .. }) && fished_out(view, content, pastime, minutes) { continue; }
        let company = shared(pastime) && view.here.life.leisure.at_leisure.iter().any(|other| other.pastime == pastime.id && warm(view, content, other.player));
        let value = worth(view, content, pastime, offer.comfort, minutes, company);
        if value > 0 && found.is_none_or(|held| value > held.1) { found = Some((offer, value)); }
    }
    found
}

/// Whether the person has had the day's measure of a line in the water already, as
/// whoever fishes for a living has: it is not then taken up for ease, unless nerve is shaken.
fn fished_out(view: &Deliberation, content: &Content, fishing: &PastimeDef, minutes: u32) -> bool {
    if view.me.stress >= view.me.stress_shaken { return false; }
    let had = view.me.leisure.recent.iter().filter(|had| had.pastime == fishing.id && had.day == view.time.day).count();
    u32::try_from(had).expect("few pastimes are remembered") * minutes >= u32::from(content.leisure.daily_minutes)
}

/// The way to somewhere worth walking out to that the person knows of and is not at: a
/// view, or a water to put a line in. It must lie near enough, in country that is no
/// danger to them, and what is had there must be worth more than `value`. Of a kind the
/// nearest is gone to, and the lower id between two as near; between a view and a water,
/// whichever is worth more.
fn way_out(view: &Deliberation, content: &Content, minutes: u32, value: i64) -> Option<LocationId> {
    let of_age = |pastime: &&PastimeDef| content.taste(pastime.id).is_none_or(|taste| view.me.sheet.age() >= taste.min_age);
    let had_by = |need: PastimeNeed| content.pastimes.iter().find(|pastime| pastime.needs == Some(need)).filter(of_age).map(|pastime| (pastime, worth(view, content, pastime, 0, minutes, false))).filter(|(_, worth)| *worth > value);
    let near = |place: LocationId| if place == view.me.location || risk(view, content, place) > 0 { None } else { route(view, content, place).filter(|(_, away)| *away <= u32::from(content.leisure.walk_minutes)).map(|(to, away)| (away, place, to)) };
    let vista = had_by(PastimeNeed::Vista).and_then(|(_, worth)| content.vistas.iter().map(|vista| vista.location)
        .filter(|place| belief(view, content, FactName::Vista, u32::from(place.0), 0).is_some_and(|known| known.value == 1)).filter_map(near).min().map(|(_, _, to)| (worth, to)));
    let water = had_by(PastimeNeed::Water).filter(|(fishing, _)| !fished_out(view, content, fishing, minutes)).and_then(|(_, worth)| content.waters.iter()
        .filter(|water| !water.hidden || belief(view, content, FactName::HiddenWater, u32::from(water.id.0), 0).is_some_and(|known| known.value != 0)).filter_map(|water| near(water.location)).min().map(|(_, _, to)| (worth, to)));
    match (vista, water) { (Some(view), Some(water)) if water.0 > view.0 => Some(water.1), (Some(view), _) => Some(view.1), (None, water) => water.map(|(_, to)| to) }
}

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let rules = &content.leisure;
    if content.pastimes.is_empty() || rules.session_hours == 0 { return Vec::new(); }
    let (leisure, here, stress) = (&view.me.leisure, view.me.location, view.me.stress);
    let session = u32::from(rules.session_hours) * MINUTES_PER_HOUR;
    let safe = content.locations[here.index()].safe;
    let urge = i32::from(stress) * i32::from(rules.urge_per_stress);
    // What was promised weighs as any promise does.
    let promise = view.stat(content,a2_content::stats::Stat::DutyWeight,i32::from(content.tuning.obligation_base));
    let offers = offers(view, content);
    let spare = means(view, content).spare();
    let only = |score: i32, action: Option<Action>| vec![Candidate { score, acts: Vec::new(), action }];
    if view.me.nerve.collapse_until.is_some() {return only(promise+urge,Some(Action::Rest {hours:6}));}
    if view.me.nerve.wandering_until.is_some()&&safe {if let Some(to)=view.here.routes.iter().map(|route|route.to).filter(|to|!content.locations[to.index()].safe).min() {return only(promise+urge,Some(Action::Travel {to}));}}
    if view.me.nerve.wandering_until.is_some()&&!safe {return only(promise+urge,Some(Action::Wait {minutes:u16::try_from(session).expect("session fits")}));}
    if !safe&&view.me.party.as_ref().is_some_and(|party|party.leader!=view.me.id)&&view.me.nerve.level>=3 {return vec![Candidate {score:promise+urge,acts:if view.me.nerve.level>=4 {vec![Act::LeaveParty]} else if !view.me.nerve.asked_turnback {vec![Act::AskTurnBack]} else {Vec::new()},action:None}];}
    if !safe&&(view.me.nerve.level>=3||view.here.players.iter().any(|other|(other.asked_turnback||other.nerve_band>=2)&&view.me.party.as_ref().is_some_and(|party|other.party==Some(party.id)))) {return safe_town(view,content,false).and_then(|town|route(view,content,town)).map_or(Vec::new(),|(to,_)|only(promise+urge,Some(Action::Travel {to})));}
    if content.nerve.levels.len()==5&&safe&&leisure.mourning_until.is_some()&&view.here.players.len()>0&&!view.failures.contains(&a2_protocol::Failure::NotAllowedHere)&&means(view,content).spare()>=u32::from(content.nerve.wake_cost) {if let Some(dead)=view.relationships.iter().filter(|tie|tie.dead&&tie.affinity>=rules.company_from).max_by_key(|tie|(tie.affinity,view.me.nerve.losses.iter().find(|loss|loss.deceased==tie.player).map_or(0,|loss|loss.acute_until),std::cmp::Reverse(tie.player))).map(|tie|tie.player) {return only(promise+urge,Some(Action::KeepWake {dead}));}}
    if content.nerve.levels.len()==5&&safe&&stress>=rules.relax_from&&view.me.nerve.confided_day.is_none_or(|day|now(view).day()>=day+u32::from(content.nerve.confide_days)) {if let Some(to)=view.here.players.iter().filter(|other|view.relationships.with(other.player).is_some_and(|tie|tie.trust>=content.nerve.trust_from)).max_by_key(|other|(view.relationships.with(other.player).map_or(0,|tie|i32::from(tie.reliability[2])+i32::from(tie.affinity)+i32::from(tie.trust)),std::cmp::Reverse(other.player))).map(|other|other.player) {return only(promise+urge,Some(Action::Confide {to}));}}
    if let Some(action)=picnic(view,content) {return only(promise+urge,Some(action));}
    // An outing both came to is had while it can be, whatever else was meant.
    if let Some(outing) = &leisure.outing && now(view) < outing.until
        && let Some(offer) = offers.iter().find(|offer| offer.pastime.id == outing.pastime && offer.fee <= view.me.col) {
        return only(promise, Some(offer.action.clone()));
    }
    // A broken nerve keeps a person in town, whatever they had meant to do. They go to the
    // nearest one, and there they do what eases most; with nothing to be had they only
    // stay, which gives way to anything else that would take their time and to nothing
    // that would take them out again.
    if leisure.withdrawn_until.is_some() {
        if !safe { return safe_town(view, content, false).and_then(|town| route(view, content, town)).map_or(Vec::new(), |(to, _)| only(promise + urge, Some(Action::Travel { to }))); }
        return match best(view, content, &offers, session, spare) { Some((offer, _)) => only(urge, Some(offer.action.clone())), None => only(0, Some(Action::Wait { minutes: u16::try_from(session).expect("a session is a few hours") })) };
    }
    // A plan made with someone and taken up is kept before anything else is begun here; attending sees to it.
    if view.commitments.iter().any(|plan| matches!(plan.proposal, Proposal::Outing { .. } | Proposal::Spar { .. }) && matches!(plan.state, CommitmentState::Accepted | CommitmentState::Active)) { return Vec::new(); }
    let step = view.mind.intention.as_ref().and_then(|intention| intention.steps.get(usize::from(intention.step)));
    // Ease is sought when stress asks for it, in the evening, and in time the plan leaves
    // free. The night is for sleep: only stress keeps a person from it.
    let free = free_for(view, content, session);
    // Time at the tavern's talk is spoken for: a plan that has come to it is not broken off
    // for a pastime while the talk is on or about to be. The hours before it are free.
    if !free && stress < view.me.stress_shaken && matches!(step, Some(BoundStep::Action(Action::HangOut { .. }) | BoundStep::Repeat { action: Action::HangOut { .. }, .. })) { return Vec::new(); }
    let part = hours(view, content);
    if stress < rules.relax_from && (part == Hours::Night || part == Hours::Work && !free) { return Vec::new(); }
    // A day holds only so much leisure, unless nerve is shaken.
    if stress < view.me.stress_shaken && leisure.minutes_today >= rules.daily_minutes { return Vec::new(); }
    let score = ease_urge(view, content, free);
    // What it comes to is weighed against what they meant to do, whatever form it takes.
    let only = |score: i32, action: Option<Action>| if action.as_ref().is_some_and(|action| outweighs(view, content, score, action)) { only(score, action) } else { Vec::new() };
    let found = best(view, content, &offers, session, spare);
    // Someone whose plan waits on a meeting stays where it is to be.
    let stays = free && view.mind.intention.is_some();
    if !stays && let Some(to) = way_out(view, content, session, found.map_or(0, |(_, value)| value)) { return only(score, Some(Action::Travel { to })); }
    let Some((offer, value)) = found else {
        // Nothing to be had here: from a level of stress a person walks to a town for it.
        if stress < rules.travel_from || safe || stays { return Vec::new(); }
        return safe_town(view, content, false).and_then(|town| route(view, content, town)).map_or(Vec::new(), |(to, _)| only(score, Some(Action::Travel { to })));
    };
    let pastime = offer.pastime;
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
        let wait = Action::Wait { minutes: rules.outing_notice_minutes.max(1) };
        if let Some(proposal) = proposal.filter(|proposal| can_propose(view, content, friend.player, proposal)) && outweighs(view, content, score, &offer.action) {
            return vec![Candidate { score, acts: vec![Act::Propose { to: friend.player, proposal, via: None }], action: Some(wait) }];
        }
    }
    only(score, Some(offer.action.clone()))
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
        content.scales.push(ScaleDef {better: a2_content::ScaleBetter::Neither,  id: ScaleId(0), name: "temperament-level".into(), quantity: String::new(), describe: String::new(), below: String::new(), rungs: [50, 150, 250, 350, 450].into_iter().map(|at| ScaleRung { at, rank: None, word: String::new() }).collect() });
        for (id, name, needs, eases_per_hour, company) in [(BATH, "bath", None, 14, Company::Either), (DRINKING, "drinking", Some(PastimeNeed::Tavern), 12, Company::Together), (SPARRING, "sparring", Some(PastimeNeed::Partner), 7, Company::Together), (WALK, "walk", None, 9, Company::Either), (CARDS, "cards", None, 8, Company::Alone)] {
            content.pastimes.push(PastimeDef { id, name: name.into(), title: name.into(), describe: String::new(), needs, fee: 0, eases_per_hour, leaves: None, company, liked_by: Vec::new(), also_gives: None });
        }
        let taste = |pastime, temperament, outdoors| PastimeTasteDef { pastime, temperament, wants: Vec::new(), outdoors, rests: false, feast: false, min_age: 0, house_night: None, gathering: false };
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
        actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: other, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: other, affinity, trust: 0, respect: 0, familiarity: Permille::ONE, friend: false, memories: Vec::new(), seen: None, dead: false, occupation: None });
    }

    #[test]
    fn care_context_beats_numeric_identity_for_either_assignment() {
        for better in [PlayerId(1),PlayerId(2)] {let mut actor=person(50);knows(&mut actor,PlayerId(1),400);knows(&mut actor,PlayerId(2),400);
            for tie in &mut actor.relationships {tie.trust=700;tie.reliability[2]=if tie.player==better {500}else{0};}
            let mut content=content();content.nerve.levels=(1..=5).map(|level|a2_content::NerveLevelDef {at:level*20,title:String::new(),modifiers:Vec::new()}).collect();content.nerve.trust_from=100;
            let observed=subjective(&actor,&mut content);let choices=candidates(&Deliberation::new(&observed,&content),&content);
            assert_eq!(choices[0].action,Some(Action::Confide {to:better}));
        }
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
        assert_eq!(at_the_tavern(&talking, vec![(660, 780)]), [], "a plan that has come to the tavern's talk is not broken off for a pastime");
        talking.me.stress = 60;
        assert_eq!(at_the_tavern(&talking, vec![(660, 780)]), only(1200, relax(BATH)), "unless nerve is shaken");
        talking.me.stress = 50;
        assert_eq!(at_the_tavern(&talking, vec![(720, 780)]), only(1600, relax(BATH)), "and the hours before the talk are free");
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
        // A fee comes out of what is beyond bed and board for the days kept back: here three days of a bunk at ten.
        let short = |actor: &Observation| {
            let mut content = content();
            content.locations[0].inn_price = 10;
            content.leisure.day = a2_content::DayDef { keep_days: 3, ..Default::default() };
            candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
        };
        let mut poor = person(50);
        poor.me.col = 45;
        assert_eq!(short(&poor), only(1000, relax(BATH)), "fifteen to spare: the bath, and not the tavern");
        poor.me.col = 44;
        assert_eq!(short(&poor), [], "nothing with a fee for someone who would have to go without a bed for it");
    }

    #[test]
    fn with_nothing_to_hand_and_stress_high_a_person_walks_to_town_for_it() {
        let mut out = person(79);
        out.me.location = FIELD;out.here.location = FIELD;out.map.places = vec![TOWN, FIELD];
        out.here.routes = vec![RouteStatus {fee:0, to: TOWN, minutes: 20 }];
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
        broken.me.location = FIELD;broken.here.location = FIELD;broken.map.places = vec![TOWN, FIELD];
        broken.here.routes = vec![RouteStatus {fee:0, to: TOWN, minutes: 20 }];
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
        let knows_of = |place: u32| BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(), fact: FactRef { kind: FactKindId(3), a: place, b: 0 }, value: 1, confidence: Permille::ONE, source: BeliefSource::Observed, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 };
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
    fn a_water_near_by_is_walked_out_to_when_a_line_in_it_is_worth_more_than_what_is_to_hand() {
        let offered = |actor: &Observation| {
            let mut content = content();
            content.leisure.walk_minutes = 25;
            content.pastimes.push(PastimeDef { id: PastimeId(5), name: "fishing".into(), title: "fishing".into(), describe: String::new(), needs: Some(PastimeNeed::Water), fee: 0, eases_per_hour: 20, leaves: None, company: Company::Either, liked_by: Vec::new(), also_gives: None });
            content.items.push(a2_content::ItemKindDef { id: ItemKindId(0), name: "minnow".into(), kind: a2_content::ItemKind::Ingredient, rarity: a2_content::ItemRarity::Poor, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 2, sell_price: 1, weapon_type: None, armor_slot: None });
            content.fish.push(a2_content::FishDef { item: ItemKindId(0), named: false, strength: None, lore: None });
            let water = |id: u16, at: LocationId, hidden: bool| a2_content::WaterDef { id: WaterId(id), name: String::new(), location: at, hidden, describe: String::new(), stock_per_day: 10, named_fish: None, catches: vec![a2_content::CatchDef { fish: ItemKindId(0), weight: 1000, min_proficiency: 0, hours: None, weather: None, bait: None }] };
            content.waters = vec![water(0, FIELD, false), water(1, LocationId(2), false), water(2, FIELD, true)];
            candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
        };
        // The nearer field is twenty minutes off and no danger to someone of level 3; the farther is both too far and too dangerous.
        let mut actor = person(50);
        assert_eq!(offered(&actor), only(1000, Action::Travel { to: FIELD }), "worth more than the bath");
        actor.here.life.leisure.pastimes.clear();
        assert_eq!(offered(&actor), only(1000, Action::Travel { to: FIELD }), "and a good deal more than nothing: a free hour for someone with no col for a fee");
        // Not by someone who has had the day's measure of it.
        actor.me.leisure.recent = vec![PastimeDone { pastime: PastimeId(5), day: 1 }, PastimeDone { pastime: PastimeId(5), day: 1 }];
        assert_eq!(offered(&actor), []);
        // Nor to a field they would not dare.
        let mut wary = person(50);
        wary.beliefs.iter_mut().find(|held| held.fact == crate::agent::fixtures::zone_belief(1, 0).fact).unwrap().value = 9;
        assert_eq!(offered(&wary), only(1000, relax(BATH)));
    }

    #[test]
    fn a_line_in_a_water_here_is_among_what_is_to_be_had_and_is_had_by_fishing() {
        let offered = |actor: &Observation| {
            let mut content = content();
            content.pastimes.push(PastimeDef { id: PastimeId(5), name: "fishing".into(), title: "fishing".into(), describe: String::new(), needs: Some(PastimeNeed::Water), fee: 0, eases_per_hour: 30, leaves: None, company: Company::Either, liked_by: Vec::new(), also_gives: None });
            candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
        };
        let fishing = PastimeId(5);
        let mut actor = person(50);
        assert_eq!(offered(&actor), only(1000, relax(BATH)), "no water here");
        actor.here.life.waters = vec![WaterHere { water: WaterId(3), stock: 0 }, WaterHere { water: WaterId(7), stock: 9 }];
        assert_eq!(offered(&actor), only(1000, Action::Fish { water: WaterId(7), hours: 2 }), "worth more than the bath, at the water that has fish left today");
        // The day's measure of it had already, as whoever fishes for a living has, it is not taken up for ease.
        actor.me.leisure.recent = vec![PastimeDone { pastime: fishing, day: 0 }, PastimeDone { pastime: fishing, day: 1 }];
        assert_eq!(offered(&actor), only(1000, Action::Fish { water: WaterId(7), hours: 2 }), "one bout today is not yet the day's three hours");
        actor.me.leisure.recent.push(PastimeDone { pastime: fishing, day: 1 });
        assert_eq!(offered(&actor), only(1000, relax(BATH)));
        actor.me.stress = 60;
        assert!(matches!(&offered(&actor)[..], [Candidate { action: Some(Action::Fish { .. }), .. }]), "unless nerve is shaken");
        // An outing to the water is had there.
        let mut kept = person(0);
        busy(&mut kept, 9000);
        kept.here.life.waters = vec![WaterHere { water: WaterId(7), stock: 9 }];
        kept.me.leisure.outing = Some(OutingStatus { pastime: fishing, with: FRIEND, until: SimTime(9000) });
        assert_eq!(offered(&kept), only(500, Action::Fish { water: WaterId(7), hours: 2 }));
    }

    #[test]
    fn the_night_is_for_sleep_unless_stress_keeps_a_person_from_it() {
        let offered = |actor: &Observation| {
            let mut content = content();
            content.leisure.day = a2_content::DayDef { wake: 360, night_from: 1380, ..Default::default() };
            candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
        };
        let mut idle = person(0);
        idle.mind.intention = None;
        idle.time.minute_of_day = 1379;
        assert_eq!(offered(&idle), only(600, relax(BATH)), "the last of the evening");
        idle.time.minute_of_day = 1380;
        assert_eq!(offered(&idle), [], "free or not, an easy mind goes to bed");
        idle.time.minute_of_day = 200;
        idle.me.stress = 40;
        assert_eq!(offered(&idle), only(1400, relax(BATH)), "a strained one seeks ease at any hour they have free");
    }

    #[test]
    fn a_wake_the_world_refused_is_not_asked_for_again() {
        let dead = PlayerId(2);
        let mut actor = person(0);
        knows(&mut actor, FRIEND, 400);
        knows(&mut actor, dead, 400);
        actor.here.players.pop();
        actor.relationships.last_mut().unwrap().dead = true;
        actor.me.leisure.mourning_until = Some(actor.time.day + 1);
        let keeps_wake = |actor: &Observation| {
            let mut content = content();
            content.nerve.levels = (1..=5).map(|level| a2_content::NerveLevelDef {at: level * 20, title: String::new(), modifiers: Vec::new()}).collect();
            let observed = subjective(actor, &mut content);
            candidates(&Deliberation::new(&observed, &content), &content).iter().any(|choice| choice.action == Some(Action::KeepWake {dead}))
        };
        assert!(keeps_wake(&actor), "a mourner with company offers a wake");
        actor.failures = vec![Failure::NotAllowedHere];
        assert!(!keeps_wake(&actor), "the world has just refused it");
    }

    #[test]
    fn a_pack_with_no_pastimes_asks_nothing() {
        let mut bare = pack();
        let actor = person(90);
        assert_eq!(candidates(&Deliberation::new(&subjective(&actor, &mut bare), &bare), &bare), []);
    }
    const SONG: PastimeId = PastimeId(5);

    /// The leisure fixture with a song night held at the town's tavern's evening session,
    /// which song-night regulars enjoy the more for each level of it.
    fn song_night(level: Option<u8>, keeper: Option<PlayerId>) -> Vec<Candidate> {
        let mut content = content();
        let regular = TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(a2_content::TraitDef::axis(regular, "song-night-regular"));
        content.pastimes.push(PastimeDef { id: SONG, name: "singing".into(), title: "singing".into(), describe: String::new(), needs: Some(PastimeNeed::HouseEvent), fee: 4, eases_per_hour: 11, leaves: None, company: Company::Together, liked_by: vec![(regular, 100)], also_gives: None });
        content.pastime_tastes.push(PastimeTasteDef { pastime: SONG, temperament: Vec::new(), wants: Vec::new(), outdoors: false, rests: false, feast: false, min_age: 0, house_night: Some(2), gathering: false });
        content.locations[TOWN.index()].tavern_sessions = vec![(1140, 1260)];
        let hang_out = VerbId(u16::try_from(content.verbs.len()).unwrap());
        content.verbs.push(a2_content::VerbDef { id: hang_out, name: "hang-out".into(), kind: a2_content::VerbKind::Action, resolver: "hang-out".into(), describe: "Talk".into(), min_minutes: 30, max_minutes: 120, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        let mut actor = person(50);
        actor.time = Clock { day: 2, minute_of_day: 1150 };
        actor.here.life.tavern = Some(TavernHere { keeper, guild: None, rent: 100, standing: 400, rooms: 0, rooms_free: 0, events: vec![HouseEventHere { slot: 0, pastime: SONG }], credit: 0, barred: false });
        if let Some(level) = level { actor.me.leisure.lifestyle.push(SheetTrait { kind: regular, level }); }
        candidates(&Deliberation::new(&subjective(&actor, &mut content), &content), &content)
    }

    #[test]
    fn someone_whom_earlier_song_nights_made_a_regular_sits_in_on_the_next_and_a_newcomer_takes_a_bath() {
        // Two people differing only in the song nights behind them.
        let regular = song_night(Some(5), Some(PlayerId(7)));
        assert_eq!(regular.first().and_then(|chosen| chosen.action.clone()), Some(Action::HangOut { slot: 0 }));
        let newcomer = song_night(None, Some(PlayerId(7)));
        assert_eq!(newcomer.first().and_then(|chosen| chosen.action.clone()), Some(relax(BATH)));
        // A house nobody keeps holds no night.
        let unkept = song_night(Some(5), None);
        assert_eq!(unkept.first().and_then(|chosen| chosen.action.clone()), Some(relax(BATH)));
    }
}

/// Bring light before going below, and burn what is carried when the party needs it.
pub(super) fn light_candidates(view:&Deliberation,content:&Content)->Vec<Candidate> {
    let below=content.locations[view.me.location.index()].kind==a2_content::LocationKind::Labyrinth;
    let intends=view.mind.intention.as_ref().is_some_and(|intention|intention.steps.iter().any(|step|matches!(step,BoundStep::Action(Action::Travel {to}) if content.locations[to.index()].kind==a2_content::LocationKind::Labyrinth)));
    if !below&&!intends {return Vec::new();}
    let carrying=|kind|view.me.inventory.iter().any(|item|item.kind==kind&&item.qty>0);
    let held=content.tools.iter().find(|tool|tool.kind==a2_content::ToolKind::Light&&carrying(tool.item)&&tool.fuel.is_none_or(carrying));
    let score=i32::from(content.tuning.obligation_base)+i32::from(content.leisure.evening_urge);
    if below&&view.me.nerve.light_until.is_none()&&let Some(tool)=held {return vec![Candidate {score,acts:vec![Act::Light {kind:tool.item}],action:None}];}
    if held.is_some() {return Vec::new();}
    let wanted=content.tools.iter().filter(|tool|tool.kind==a2_content::ToolKind::Light).map(|tool|if carrying(tool.item) {tool.fuel.unwrap_or(tool.item)} else {tool.item}).collect::<Vec<_>>();
    let best=view.here.vendors.iter().flat_map(|vendor|vendor.stock.iter().filter(|stock|wanted.contains(&stock.kind)&&stock.buy_price<=means(view,content).spare()).map(move |stock|(stock.buy_price,stock.kind,vendor.vendor))).min();
    best.map_or(Vec::new(),|(_,kind,vendor)|vec![Candidate {score,acts:vec![Act::Buy {vendor,item:kind,qty:1}],action:None}])
}

// A known place and visible friend are enough to try; weather and the moment's
// hour are checked against the observation before spending a serving.
fn picnic(view:&Deliberation,content:&Content)->Option<Action> {
    let verb=content.runtime.verb(a2_content::runtime::VerbName::Picnic)?;
    let duration=u32::from(content.verbs[verb.index()].min_minutes);
    if !free_for(view,content,duration)||view.me.raid.is_some()||view.me.party.is_some() {return None;}
    let with=view.here.players.iter().filter(|seen|seen.party.is_none()&&seen.raid.is_none()&&view.relationships.is_friend(seen.player)).map(|seen|seen.player).min()?;
    let food=view.me.larder.pantry.iter().find(|held|held.qty>1&&content.items[held.kind.index()].kind==a2_content::ItemKind::Food)?;
    let hour=u8::try_from(a2_base::fixed::mul_div(i64::from(now(view).plus_minutes(duration).minute_of_day()),1,60)).expect("hour fits");
    let moment=content.moments.iter().filter(|def|def.occasion==a2_content::MomentOccasion::Vista
        &&belief(view,content,FactName::MomentPlace,u32::from(def.id.0),0).is_some_and(|known|known.value==i32::from(view.me.location.0))
        &&!view.me.whimsy.moments.iter().any(|known|known.moment==def.id)
        &&def.weather.is_none_or(|weather|weather==view.here.life.weather)
        &&now(view).day()>=u32::from(def.days.0)&&now(view).day()<=u32::from(def.days.1)
        &&if def.hours.0<=def.hours.1 {(def.hours.0..=def.hours.1).contains(&hour)}else{hour>=def.hours.0||hour<=def.hours.1})
        .min_by_key(|def|def.id)?;
    Some(Action::Picnic {moment:moment.id,food:food.kind,grade:food.grade,with})
}

#[cfg(test)]
mod picnic_tests {
    use super::*;
    use a2_base::{ids::*, Permille};
    use a2_content::{FactKindDef, FactType, Inspiration, ItemKind, MomentDef, MomentOccasion, VerbDef, VerbKind};
    use a2_protocol::*;
    use crate::agent::fixtures::{pack, subjective, view};
    #[test]
    fn picnic_requires_subjective_place_lore_visible_company_food_and_the_observed_weather() {
        let mut content=pack();let mut actor=view();actor.me.party=None;actor.me.raid=None;actor.mind.intention=None;
        actor.time=Clock {day:1,minute_of_day:600};
        let food=ItemKindId(0);content.items.push(a2_content::ItemKindDef {id:food,name:"Picnic bread".into(),kind:ItemKind::Food,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None, armor_slot: None});
        actor.me.larder.pantry=vec![Graded {kind:food,grade:4,qty:2}];
        let moment=MomentId(0);content.moments.push(MomentDef {id:moment,name:"quiet-view".into(),title:"Quiet view".into(),describe:String::new(),location:actor.me.location,occasion:MomentOccasion::Vista,flavour:Inspiration::Wonder,condition:ConditionId(0),weather:Some(actor.here.life.weather),hours:(11,11),days:(0,20),song:false,notice:0,temperament:None,keepsake:None});
        let fact=FactKindId(u16::try_from(content.facts.len()).unwrap());content.facts.push(FactKindDef {id:fact,name:"moment-place".into(),args:vec![FactType::Moment],value:FactType::Location,secrecy:Permille::ZERO,news:Permille::ZERO,decay_per_day:0,price:0,lie_allowed:true,truth:Some("moment-place".into()),track:true,floor:0,cap:72});
        content.verbs.push(VerbDef {id:VerbId(u16::try_from(content.verbs.len()).unwrap()),name:"picnic".into(),kind:VerbKind::Action,resolver:"picnic".into(),describe:String::new(),min_minutes:60,max_minutes:60,fatigue_per_hour:0,learns:vec![],chronicles:vec![]});
        let friend=PlayerId(1);actor.here.players.retain(|seen|seen.player!=friend);actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,player:friend,group:None,nerve_band:0,asked_turnback:false,level:1,weapon:None,missing_parts:vec![],party:None,raid:None,hurt:Default::default()});actor.relationships.retain(|tie|tie.player!=friend);actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:friend,friend:true,affinity:500,trust:500,respect:500,familiarity:Permille::ONE,memories:vec![],seen:None,dead:false,occupation:None});
        let choose=|actor:&Observation,content:&mut Content|picnic(&Deliberation::new(&subjective(actor,content),content),content);
        assert_eq!(choose(&actor,&mut content),None,"authored truth alone is not a known place");
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind:fact,a:0,b:0},value:i32::from(actor.me.location.0),confidence:Permille::ONE,source:BeliefSource::Observed,hops:0,learned:a2_base::SimTime::ZERO,last_confirmed:a2_base::SimTime::ZERO});
        assert_eq!(choose(&actor,&mut content),Some(Action::Picnic {moment,food,grade:4,with:friend}));
        actor.here.life.weather=if actor.here.life.weather==Weather::Clear {Weather::Rain}else{Weather::Clear};assert_eq!(choose(&actor,&mut content),None);
    }

}

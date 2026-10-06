//! What leisure would have a person do now: have the outing they came for, stay in town
//! while a nerve is broken, ease when stress is high or the day's work is done, and ask
//! someone warm to join them.

use a2_base::ids::PlayerId;
use a2_base::time::MINUTES_PER_HOUR;
use a2_base::Weather;
use a2_content::{Content, PastimeDef, PastimeNeed};
use a2_protocol::{Act, Action, CommitmentState, Proposal, Window};
use super::Candidate;
use crate::agent::social::can_propose;
use crate::agent::{now, route, safe_town, Deliberation};
use crate::life::leisure::{eases, enjoyment, freshness, shared};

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
    let eased = eases(rules, pastime, minutes, enjoys, fresh, company, comfort, feast);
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
    let evening = view.time.minute_of_day >= u32::from(rules.evening_from);
    if stress < rules.relax_from && !evening { return Vec::new(); }
    // A day holds only so much leisure, unless nerve is shaken.
    if stress < view.me.stress_shaken && leisure.minutes_today >= rules.daily_minutes { return Vec::new(); }
    let score = urge + if evening { i32::from(rules.evening_urge) } else { 0 };
    // Weighed against what else they meant to do.
    if view.mind.intention.as_ref().is_some_and(|intention| intention.utility > score) { return Vec::new(); }
    let Some((pastime, value)) = best(view, content, session) else {
        // Nothing to be had here: from a level of stress a person walks to a town for it.
        if stress < rules.travel_from || safe { return Vec::new(); }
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

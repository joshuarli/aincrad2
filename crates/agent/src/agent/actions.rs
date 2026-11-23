//! Recovery, group choices, purchases and the final controller turn.
use super::*;
use a2_protocol::Gift;

pub(super) fn health_emergency(view: &AgentView<'_>, content: &Content) -> bool {
    ratio(view.me.hp, view.me.hp_max) <= i32::from(content.tuning.emergency_hp)
        || view.me.fatigue >= content.tuning.emergency_fatigue
}

// Followers budget the advertised group work rather than a private hunt they
// are not performing. A compatible group rest or known inn route can already
// provide recovery. Zero hunt fatigue needs no recovery.
pub(super) fn combat_recovery_needed(view: &Deliberation, content: &Content) -> bool {
    if !hunt_fatigue_budget_exhausted(view, content) { return false; }
    let group = view.me.raid.as_ref().map(|raid| (&raid.leader, raid.next_action.as_ref()))
        .or_else(|| view.me.party.as_ref().filter(|party| !party.suspended).map(|party| (&party.leader, party.next_action.as_ref())));
    if let Some((leader, action)) = group && *leader != view.me.id {
        return match action {
            Some(Action::Hunt { .. } | Action::Rest { .. } | Action::RestToHeal { .. }) => true,
            Some(Action::Travel { to }) => safe_town(view, content, false).filter(|town| *town != view.me.location)
                .and_then(|town| route(view, content, town)).is_some_and(|(first, _)| first == *to),
            _ => false,
        };
    }
    planned_combat_recovery_needed(view, content)
}

// An independent plan, including one resumed after leaving a group, looks
// through known travel to hunting. Other timed work stops that lookahead.
pub(super) fn planned_combat_recovery_needed(view: &Deliberation, content: &Content) -> bool {
    if !hunt_fatigue_budget_exhausted(view, content) { return false; }
    view.mind.intention.as_ref().is_some_and(|intention| {
        intention.steps.iter().skip(usize::from(intention.step)).find_map(|step| match step {
            BoundStep::Act(_) => None,
            BoundStep::Action(Action::Travel { to }) | BoundStep::Repeat { action: Action::Travel { to }, .. } => {
                if route(view, content, *to).is_some() { None } else { Some(false) }
            }
            BoundStep::Action(Action::Hunt { .. }) | BoundStep::Repeat { action: Action::Hunt { .. }, .. } => Some(true),
            BoundStep::Pending { method, step, .. } => {
                let definition = &content.methods[method.index()].steps[usize::from(*step)];
                let StepOperator::Verb(id) = definition.operator else { return Some(false); };
                let verb = &content.verbs[id.index()];
                match content.runtime.verb_name(verb.id).expect("registered method verb") {
                    VerbName::Travel => if location_selector(view, content, content.runtime.step(*method,usize::from(*step)).selector.unwrap_or(Selector::BestHuntingZone))
                        .and_then(|destination| route(view, content, destination)).is_some() { None } else { Some(false) },
                    VerbName::Hunt => Some(true),
                    _ if verb.kind == a2_content::VerbKind::Act => None,
                    _ => Some(false),
                }
            }
            _ => Some(false),
        }).unwrap_or(false)
    })
}

pub(super) fn emergency(view: &Deliberation, content: &Content) -> bool { health_emergency(view, content) }

pub(super) fn needs_recovery(view: &Deliberation, content: &Content) -> bool {
    health_emergency(view, content) || combat_recovery_needed(view, content)
        || serious_injury_mending(view) && !scouting_the_boss_way(view, content)
}

// A break constrains legal work before health, promises or leisure can choose it.
// Collapse prevents walking even when an overlapping wandering course remains active.
pub(super) fn mandatory_nerve_response(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    let place = &content.locations[view.me.location.index()];
    let wait = Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) };
    let action = if view.me.nerve.collapse_until.is_some() {
        let dungeon = place.kind == a2_content::LocationKind::Labyrinth
            || content.level(place.id).is_some()
            || content.bosses.iter().any(|boss| boss.location == place.id && !boss.field);
        if dungeon || place.safe && view.here.inn.as_ref().is_some_and(|quote| fund_inn(view, content, acts, quote.fee)) {
            let hours = u8::try_from(mul_div(i64::from(content.tuning.max_episode_minutes), 1, i64::from(MINUTES_PER_HOUR))).expect("rest hours fit").clamp(1, 6);
            Action::Rest { hours }
        } else { wait }
    } else if view.me.nerve.wandering_until.is_some() {
        if place.safe {
            view.here.routes.iter().map(|way| way.to)
                .filter(|to| !content.is_retired(*to) && !content.locations[to.index()].safe)
                .filter(|to| route(view, content, *to).is_some_and(|(first, _)| first == *to))
                .min().map_or(wait, |to| Action::Travel { to })
        } else { wait }
    } else { return None; };
    if group_follower(view) && !matches!(action, Action::Wait { .. }) && !acts.contains(&Act::LeaveParty) { acts.push(Act::LeaveParty); }
    Some(action)
}

pub(super) fn quest_ready(view: &AgentView<'_>, content: &Content, quest: &QuestStatus) -> bool {
    bill_short(view, content, &[(quest.needs.kind, quest.needs.qty)]).is_empty()
}

// After handover, custody and supplied materials enable an independent work trip.
// The agreed meeting remains the place for handing over what was worked.
pub(super) fn commission_work(view: &Deliberation, content: &Content, commitment: &CommitmentStatus) -> Option<Action> {
    let (recipe, item) = commitment.obligations.iter().filter(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending)
        .find_map(|obligation| if let ObligationDuty::Make { recipe, item } = obligation.duty { Some((recipe, item)) } else { None })?;
    let def = content.recipes.get(recipe.index())?;
    use crate::instrumentation::{Stage,Reason as Diagnostic};
    if !view.gate(Stage::MakingRecipe,None,can_follow(view,content,def),Diagnostic::UnknownRecipe) {return None;}
    if item.is_some_and(|item|!view.me.inventory.iter().any(|entry|entry.item==Some(item))) {view.note(Stage::MakingMaterials,None,Err(Diagnostic::MissingItems));return None;}
    let short=shortfall(view,content,def);
    if !view.gate(Stage::MakingMaterials,None,short.total()==0,if short.fuel.iter().any(|amount|*amount>0) {Diagnostic::MissingFuel}else{Diagnostic::MissingKeys}) {return None;}
    if station_here(view, def.station).is_some() { return Some(Action::Make { recipe, item, patient: None, commission: Some(commitment.id) }); }
    let workshop = station_town(view, content, def.station)?;
    route(view, content, workshop).map(|(to, _)| Action::Travel { to })
}

pub(super) fn attend(view: &Deliberation, content: &Content, commitment: CommitmentId) -> Option<Action> {
    let c = view.commitments.iter().find(|c| c.id == commitment)?;
    if matches!(c.proposal,Proposal::Membership) {return None;}
    if c.state == CommitmentState::Proposed {
        return Some(Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) });
    }
    if !matches!(c.state, CommitmentState::Accepted | CommitmentState::Active) { return None; }
    if let Some(work) = commission_work(view, content, c) { return Some(work); }
    if let Some(location) = &c.location && *location != view.me.location {
        let way=route(view,content,*location);
        view.note(crate::instrumentation::Stage::CommitmentAttendance,match c.proposal {Proposal::RaidSignup {boss}=>Some(boss),_=>None},if way.is_some() {Ok(())}else{Err(crate::instrumentation::Reason::UnknownRoute)});
        return way.map(|(to,_)|Action::Travel {to});
    }
    if romance::shared(&c.proposal) && c.window.as_ref().is_some_and(|window|window.start <= now(view) && now(view) <= window.end) {
        return Some(Action::Relationship {commitment:c.id});
    }
    // Once attendance has started, another participant's arrival or the deadline
    // resolves it. Polling the already-passed start cannot hasten either event.
    let minutes = c.window.as_ref().map_or(u32::from(content.tuning.max_episode_minutes), |window| {
        let boundary = if now(view) < window.start { window.start } else { window.end };
        boundary.0.saturating_sub(now(view).0).max(1)
    });
    Some(Action::Wait { minutes: u16::try_from(minutes.min(u32::from(content.tuning.max_episode_minutes))).expect("bounded wait") })
}

pub(super) fn next_action(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    next_action_with_attendance(view, content, acts, &mut None)
}

fn next_action_with_attendance(view: &Deliberation, content: &Content, acts: &mut Vec<Act>, attendance: &mut Option<CommitmentId>) -> Option<Action> {
    let intention = view.mind.intention.as_ref()?;
    for (offset, step) in intention.steps.iter().skip(usize::from(intention.step)).enumerate() {
        match step {
            BoundStep::Act(Act::Propose { to, proposal, .. }) if applied_proposal(view, *to, proposal).is_some() => {},
            BoundStep::Act(Act::AnnounceRaid { boss, at, window }) if applied_raid_announcement(view, *boss, *at, window) => {},
            BoundStep::Act(act) => {
                if !routine_purchase_available(view, content, act, acts) { return None; }
                acts.push(act.clone());
            },
            BoundStep::Pending { .. } => return None,
            BoundStep::Attend { commitment } => if let Some(action) = attend(view, content, *commitment) { *attendance = Some(*commitment); return Some(action); },
            BoundStep::Action(Action::Travel { to }) => {
                if *to != view.me.location { return route(view, content, *to).map(|(to, _)| Action::Travel { to }); }
            }
            // Recovery can move someone after their planned travel. Resume field
            // work at that destination rather than trying it where they recovered.
            BoundStep::Action(action) | BoundStep::Repeat { action, .. }
                if matches!(action, Action::Hunt { .. } | Action::Explore | Action::Forage { .. } | Action::Fish { .. } | Action::Stalk { .. }) => {
                let index = usize::from(intention.step) + offset;
                if let Some(destination) = intention.steps.iter().take(index).rev().find_map(|step| match step {
                    BoundStep::Action(Action::Travel { to }) => Some(*to), _ => None,
                }) && destination != view.me.location {
                    return route(view, content, destination).map(|(to, _)| Action::Travel { to });
                }
                return Some(if matches!(action, Action::Hunt { .. }) { Action::Hunt { hours: hunt_hours(view, content) } } else { action.clone() });
            },
            BoundStep::Action(Action::HangOut { .. }) | BoundStep::Repeat { action: Action::HangOut { .. }, .. } => return tavern_attendance(view, content).map(|(_, action)| action),
            BoundStep::Action(action) | BoundStep::Repeat { action, .. } => return Some(action.clone()),
        }
    }
    None
}

fn signup_departure_rest(view: &Deliberation, content: &Content, acts: &[Act], commitment: CommitmentId, action: &Action) -> Option<Action> {
    use a2_content::stats::Stat;
    const ARRIVAL_FATIGUE_LIMIT: i64 = 600;
    if !matches!(action, Action::Travel { .. }) || view.me.raid.is_some()
        || view.me.party.as_ref().is_some_and(|party| !party.suspended)
        || view.last_outcome.as_ref().is_some_and(|last| matches!(last.action, Action::Rest { .. } | Action::RestToHeal { .. }))
        || acts.iter().any(|act| match act {
            Act::Withdraw { commitment: id } => *id == commitment,
            Act::SetPolicy { policy } => policy.lodging != view.me.policy.lodging,
            _ => false,
        }) {
        return None;
    }
    let signup = view.commitments.iter().find(|c| c.id == commitment)?;
    let Proposal::RaidSignup { boss } = signup.proposal else { return None; };
    if content.bosses[boss.index()].field || content.is_retired(boss)
        || !matches!(signup.state, CommitmentState::Accepted | CommitmentState::Active)
        || !signup.obligations.iter().any(|d| d.player == view.me.id && d.state == ObligationState::Pending && matches!(d.duty, ObligationDuty::Attend))
        || !content.locations[view.me.location.index()].safe {
        return None;
    }
    let muster = signup.location.filter(|location| *location != view.me.location)?;
    let start = signup.window.as_ref()?.start.0;
    let fee = view.here.inn.as_ref()?.fee;
    let spent = acts.iter().map(|act| quoted_purchase_cost(view, act)).try_fold(0u64, |total, cost| cost.map(|cost| total + cost))?;
    let cost = u32::try_from(spent + u64::from(fee)).ok()?;
    uncommitted_col(view).checked_sub(cost)?;
    let mut remaining = (**view).clone();
    remaining.me.col = remaining.me.col.checked_sub(cost)?;
    let budgeted = Deliberation::new(&remaining, content);
    let (_, travel) = route(&budgeted, content, muster)?;
    let slack = start.checked_sub(now(view).0)?.checked_sub(travel)?.checked_sub(1)?;
    let mut max_hours = (slack.min(u32::from(content.tuning.max_episode_minutes)) / MINUTES_PER_HOUR).min(6);
    if max_hours == 0 { return None; }
    for other in view.commitments.iter().filter(|c| c.id != commitment && matches!(c.state, CommitmentState::Accepted | CommitmentState::Active)
        && c.obligations.iter().any(|d| d.player == view.me.id && d.state == ObligationState::Pending && matches!(d.duty, ObligationDuty::Attend))) {
        let Some((at, window)) = other.location.zip(other.window.as_ref()) else { continue; };
        let Some((_, travel)) = route(view, content, at) else { continue; };
        let arrives = now(view).0.checked_add(travel)?;
        let deadline = if arrives <= window.start.0 { window.start.0 } else { window.end.0 };
        if arrives <= deadline {
            let (_, budgeted_travel) = route(&budgeted, content, at)?;
            let slack = deadline.checked_sub(now(view).0)?.checked_sub(budgeted_travel)?.checked_sub(1)?;
            max_hours = max_hours.min(slack / MINUTES_PER_HOUR);
        }
    }
    let road_fatigue = mul_div(i64::from(travel) * i64::from(content.tuning.travel_fatigue), i64::from(view.stat(content, Stat::FatigueRate, 1000).max(0)), 60_000);
    let fatigue = i64::from(view.me.fatigue);
    if fatigue + road_fatigue <= ARRIVAL_FATIGUE_LIMIT { return None; }
    let hourly = mul_div(i64::from(content.tuning.rest_fatigue_per_hour), i64::from(view.stat(content, Stat::RestRate, 1000).max(0)), 1000);
    if hourly == 0 || fatigue == 0 || max_hours == 0 { return None; }
    let needed = (fatigue + road_fatigue - ARRIVAL_FATIGUE_LIMIT).min(fatigue);
    let hours = ((needed + hourly - 1) / hourly).min(i64::from(max_hours));
    Some(Action::Rest { hours: u8::try_from(hours).expect("rest limited to six hours") })
}

fn finish_attending(view: &Deliberation, content: &Content, acts: Vec<Act>, commitment: CommitmentId, action: Action, capture: bool, planned: bool) -> (Turn, Vec<DecisionBeliefUse>) {
    let (mut turn, evidence) = finish_decision(view, content, acts, action, capture, planned);
    if let Some(rest) = signup_departure_rest(view, content, &turn.acts, commitment, &turn.action) {
        turn.action = rest;
        let evidence = if capture { view.uncounted(|| belief_uses(view, content, &turn.action)) } else { Vec::new() };
        return (turn, evidence);
    }
    (turn, evidence)
}

// A recovery episode still leaves room for the prepared instant prefix. Its
// timing, qualifications and resources are rechecked; the future timed step
// remains in the intention for the ordinary review to advance after its receipt.
fn prepared_recovery_acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>,recovery:&Action) {
    if !view.me.alive || acts.len()>=MAX_ACTS_PER_TURN || !view.failures.is_empty() {return;}
    let Some(intention)=view.mind.intention.as_ref() else {return;};
    if !assumptions_valid(view,intention) || social_step_failed(view,intention) {return;}
    let mut prepared=Vec::new();
    let _=next_action(view,content,&mut prepared);
    for act in prepared {
        if acts.len()>=MAX_ACTS_PER_TURN {break;}
        if !instant_act_fits_recovery(view,content,&act,acts,recovery) {break;}
        acts.push(act);
    }
}

// Instant spending and pledged cash must leave the selected recovery funded.
fn instant_act_fits_recovery(view:&Deliberation,content:&Content,act:&Act,acts:&[Act],recovery:&Action)->bool {
        if let Act::AnnounceRaid {boss,at,window} =act {
            let Some(place)=content.locations.get(at.index()) else {return false;};
            let Some(target)=content.bosses.get(boss.index()) else {return false;};
            if !place.safe || content.runtime.floor_of(*at)!=content.runtime.floor_of(target.location)
                || window.start<=now(view) || window.end<window.start {return false;}
        }
        if !routine_purchase_available(view,content,act,acts) || !offer_respects_resources(view,content,act,acts) {return false;}
        let charges=acts.iter().chain(std::iter::once(act)).map(|act|life::cost(view,act)).sum::<u64>();
        let collateral=acts.iter().chain(std::iter::once(act)).flat_map(outgoing_goods)
            .filter_map(|good|if let Good::Col {amount}=good {Some(u64::from(*amount))} else {None}).sum::<u64>();
        let mut funded=acts.to_vec();funded.push(act.clone());
        let fee=life::action_cost(view,content,recovery,&funded);
        if charges+collateral+fee>u64::from(uncommitted_col(view)) {return false;}
    true
}

// Recovery can accept a qualified raid opportunity without replacing its timed
// care or held plan. Ordinary offers retain their existing ordering and gates.
fn collect_offers(view:&Deliberation,content:&Content,acts:&mut Vec<Act>,recovery:Option<&Action>) {
    let mut offers: Vec<_> = view.opportunities.iter().filter(|offer|recovery.is_none() || matches!(offer.act,Act::AnnounceRaid {..})).map(|offer| {
        let storylet = &content.storylets[offer.storylet.index()];
        let (score, allowed) = utility(view, content, &storylet.considerations, i32::from(storylet.weight));
        (offer, score, allowed)
    }).filter(|(offer,score,allowed)|view.gate(crate::instrumentation::Stage::OfferCandidate,match offer.act {Act::AnnounceRaid {boss,..}|Act::Propose {proposal:Proposal::RaidSignup {boss},..}=>Some(boss),_=>None},*allowed&&*score>=i32::from(content.tuning.offer_threshold),crate::instrumentation::Reason::Utility)).collect();
    offers.sort_by_key(|(offer, score, _)| (std::cmp::Reverse(*score), offer.storylet, offer.cast.iter().collect::<Vec<_>>()));
    for (offer, _, _) in offers {
        if matches!(offer.act, Act::Propose { to, proposal: Proposal::PartyInvite, .. } if !party_invite_available(view, to))
            || !offer_respects_resources(view, content, &offer.act, acts) {view.note(crate::instrumentation::Stage::OfferResources,None,Err(crate::instrumentation::Reason::BusyPromise));continue;}
        if acts.len()>=MAX_ACTS_PER_TURN {break;}
        if let Some(recovery)=recovery && !instant_act_fits_recovery(view,content,&offer.act,acts,recovery) {continue;}
        view.note(crate::instrumentation::Stage::OfferResources,None,Ok(()));
        let optional = acts.iter().filter(|act| matches!(act, Act::Propose { via: Some(_), .. } | Act::Tell { via: Some(_), .. })).count();
        if optional >= usize::from(content.agent_scoring.storylet_offer_limit) { break; }
        acts.push(offer.act.clone());
    }
}

/// What an authored verb of fixed length takes.
pub(super) fn verb_minutes(content: &Content, name: VerbName) -> u32 {
    u32::from(content.runtime.verb(name).map(|id| &content.verbs[id.index()]).unwrap_or_else(|| panic!("{} verb exists",name.name())).min_minutes)
}

pub(super) fn action_minutes(view: &Deliberation, content: &Content, action: &Action) -> u32 {
    match action {
        Action::Relationship {commitment}=>u32::from(romance::minutes(content,&view.commitments.iter().find(|promise|promise.id==*commitment)
            .expect("selected relationship episode requires its observed commitment").proposal).expect("relationship episode requires a shared proposal")),
        Action::CareForSpouse=>u32::from(content.relationships.care_minutes),
        Action::Picnic {..}=>verb_minutes(content,VerbName::Picnic),
        Action::Confide {..}=>u32::from(content.social_minutes(VerbName::Confide)),
        Action::KeepWake {..}=>u32::from(content.social_minutes(VerbName::KeepWake)),
        Action::Travel { to } => route(view, content, *to).map_or(u32::from(content.tuning.max_episode_minutes), |(_, minutes)| minutes),
        Action::Hunt { hours } | Action::Rest { hours } | Action::RestToHeal { hours } | Action::Fish { hours, .. } | Action::Relax { hours, .. } | Action::Forage { hours } | Action::Stalk { hours } | Action::KeepCounter { hours } => u32::from(*hours) * MINUTES_PER_HOUR,
        Action::Make { recipe, .. } => content.recipes.get(recipe.index()).map_or(0, |recipe| u32::from(recipe.minutes)),
        // A choice in a fight takes no time of its own: the fight's time is the episode's.
        Action::BattleMove { .. } => 0,
        Action::Treat { .. } => verb_minutes(content, VerbName::Treat),
        Action::Explore => u32::from(content.tuning.exploration_minutes(content.locations[view.me.location.index()].kind)),
        Action::HangOut { slot } => content.locations[view.me.location.index()].tavern_sessions.get(usize::from(*slot))
            .map_or(0, |(_, end)| u32::from(*end).saturating_sub(view.time.minute_of_day)),
        Action::Wait { minutes } => u32::from(*minutes),
        Action::Repair { .. } => u32::from(content.tuning.repair_minutes),
        Action::WriteGuide { .. } => u32::from(content.tuning.write_guide_minutes),
        Action::CopyGuide { .. } => u32::from(content.tuning.copy_guide_minutes),
        Action::FightBoss => u32::from(content.runtime.verb(VerbName::FightBoss).map(|id| &content.verbs[id.index()]).expect("boss fight verb exists").max_minutes.min(content.tuning.max_episode_minutes)),
        Action::Garden { work, .. } => u32::from(match work { a2_protocol::GardenWork::Sow { .. } => content.garden.sow_minutes, a2_protocol::GardenWork::Tend => content.garden.tend_minutes, a2_protocol::GardenWork::Harvest => content.garden.harvest_minutes }),
    }
}

/// Leading others right now: whatever this one does next, a company does with them.
pub(super) fn leads_company(view: &AgentView<'_>) -> bool {
    view.me.raid.as_ref().is_some_and(|raid| raid.leader == view.me.id && raid.members.len() > 1)
        || view.me.party.as_ref().is_some_and(|party| !party.suspended && party.leader == view.me.id && party.members.len() > 1)
}

pub(super) fn signup_served_by_own_raid(view: &AgentView<'_>, commitment: &CommitmentStatus) -> bool {
    matches!(commitment.proposal, Proposal::RaidSignup { boss } if view.me.raid.as_ref().is_some_and(|raid| raid.boss == boss))
}

fn withdraw_signups_served_by_own_raid(view: &AgentView<'_>, acts: &mut Vec<Act>) {
    let before_muster = view.commitments.iter().filter(|commitment| signup_served_by_own_raid(view, commitment)
        && commitment.window.as_ref().is_some_and(|window| now(view) < window.start)
        && commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending));
    for commitment in before_muster {
        if acts.len() == MAX_ACTS_PER_TURN { return; }
        acts.push(Act::Withdraw { commitment: commitment.id });
    }
}

pub(super) fn group_follower(view: &AgentView<'_>) -> bool {
    view.me.raid.as_ref().is_some_and(|raid| raid.leader != view.me.id)
        || view.me.party.as_ref().is_some_and(|party| !party.suspended && party.leader != view.me.id)
}

// The accepted raid objective carries the ordinary commitment value, plus any
// personal desire to clear a boss. Neither value makes membership compulsory.
fn raid_goal_value(view: &Deliberation, content: &Content) -> i32 {
    let priority = view.mind.goals.iter().filter(|goal| !content.is_retired(goal.kind) && Some(goal.kind) == content.runtime.goal(GoalName::ClearBoss))
        .map(|goal| goal.priority).max().unwrap_or(0);
    priority + i32::from(content.tuning.obligation_base)
}

// A known first hop or a fight at the matching room advances the raid objective.
// Unrelated travel, waiting and unknown routes supply no route progress.
pub(super) fn raid_goal_progress_value(view: &Deliberation, content: &Content, action: &Action) -> i32 {
    let Some(room) = location_selector(view, content, Selector::OwnRaidBossRoom) else { return 0; };
    let advances = match action {
        Action::Travel { to } if room != view.me.location => route(view, content, room).is_some_and(|(first, _)| first == *to),
        Action::FightBoss => room == view.me.location,
        _ => false,
    };
    if !advances { return 0; }
    raid_goal_value(view, content)
}

// A consenting raider can value the shared objective through a bounded recovery
// episode when its leader's visible condition explains the advertised preparation.
// This predicts readiness, not a wound's hidden prognosis or new map knowledge.
// Personal treatment and shaken nerve retain their independent opportunity cost.
fn raid_preparation_value(view: &Deliberation, content: &Content, action: &Action) -> i32 {
    let Some(raid) = &view.me.raid else { return 0; };
    let boss = &content.bosses[raid.boss.index()];
    if content.is_retired(boss.id) || believes_fallen(view, content, boss.id) || u16::from(view.me.level) < super::routes::level_asked_of(view, content, boss)
        || view.me.stress >= view.me.stress_shaken
        || view.me.injuries.iter().any(|injury| injury.infected || injury.open || !injury.permanent && !injury.treated && (injury.needs_treatment || injury.severity >= 2 && injury.mends.is_some_and(|until| until > now(view)))) {
        return 0;
    }
    if let Action::Make {recipe,..} = action {
        let cooking = matches!(content.recipes[recipe.index()].station, a2_content::Station::Kitchen | a2_content::Station::Campfire);
        let leader_here = view.here.players.iter().any(|person| person.player == raid.leader);
        return if cooking && leader_here { raid_goal_value(view, content) } else { 0 };
    }
    let verb = match action {
        Action::Rest {..} => VerbName::Rest,
        Action::RestToHeal {..} => VerbName::RestToHeal,
        _ => return 0,
    };
    let Some(verb) = content.runtime.verb(verb).map(|id| &content.verbs[id.index()]) else { return 0; };
    let minutes = action_minutes(view, content, action);
    if minutes < u32::from(verb.min_minutes) || minutes > u32::from(verb.max_minutes.min(content.tuning.max_episode_minutes))
        || !content.locations[view.me.location.index()].safe
        || !view.here.inn.as_ref().is_some_and(|quote| quote.fee <= uncommitted_col(view)) {
        return 0;
    }
    let needed = view.here.players.iter().find(|person| person.player == raid.leader).is_some_and(|leader| {
        let hurt = leader.hurt;
        !hurt.bleeding && !hurt.unset && hurt.infection == 0 && (hurt.open > 0 && hurt.dressing > 0 || leader.nerve_band > 0)
    });
    if needed { raid_goal_value(view, content) } else { 0 }
}

// Shared scouting earns its value from what this follower still wants to learn.
// Travelling must be the known next hop toward such a dungeon, and exploration
// must happen there; unrelated journeys and waiting carry no discovery benefit.
pub(super) fn dungeon_goal_progress_value(view: &Deliberation, content: &Content, action: &Action) -> i32 {
    let advances = view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|place| !place.safe && place.kind == a2_content::LocationKind::Labyrinth && !content.is_retired(place.id))
        .filter(|place| information_gain(view, content, place.id) > 0 && risk(view, content, place.id) <= 0)
        .any(|place| match action {
            Action::Travel { to } if place.id != view.me.location => route(view, content, place.id).is_some_and(|(first, _)| first == *to),
            Action::Explore => place.id == view.me.location,
            _ => false,
        });
    if advances { dungeon_goal_priority(view, content) } else { 0 }
}

pub(super) fn leaves_group(view: &Deliberation, content: &Content) -> bool {
    let group = view.me.raid.as_ref().map(|raid| (&raid.leader, raid.next_action.as_ref()))
        .or_else(|| view.me.party.as_ref().filter(|party| !party.suspended).map(|party| (&party.leader, party.next_action.as_ref())));
    let Some((leader, action)) = group else { return false; };
    if *leader == view.me.id { return false; }
    if emergency(view, content) || combat_recovery_needed(view, content) || serious_injury_mending(view) {
        let compatible = match action {
            Some(Action::Travel { to }) => {
                let destination = safe_town(view, content, false);
                destination.and_then(|destination| route(view, content, destination)).is_some_and(|(first, _)| first == *to)
            }
            Some(Action::RestToHeal {..}) if content.locations[view.me.location.index()].safe=>view.here.inn.as_ref().is_some_and(|quote|quote.fee<=view.me.col),
            Some(Action::Rest { .. }) if !serious_injury_mending(view) && (health_emergency(view, content) || combat_recovery_needed(view, content)) && content.locations[view.me.location.index()].safe => {
                view.here.inn.as_ref().is_some_and(|quote| quote.fee <= view.me.col)
            }
            _ => false,
        };
        return !compatible;
    }
    let alternative = view.mind.intention.as_ref().map_or(0, |intention| intention.utility);
    let preferred = view.commitments.iter().filter(|commitment| !matches!(commitment.proposal,Proposal::Membership)&&matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .filter_map(|commitment| {
            let score = obligation_score(view, content, commitment, alternative);
            if !score.due || score.keep < score.alternative && commission_work(view, content, commitment).is_none() { return None; }
            attend(view, content, commitment.id).map(|chosen| (score.keep, commitment, chosen))
        }).min_by_key(|(keep, commitment, _)| (std::cmp::Reverse(*keep), commitment.id));
    if let Some((_, commitment, chosen)) = preferred
        && commission_work(view, content, commitment).is_some() {
        let compatible_travel = matches!((&chosen, action), (Action::Travel { to: own }, Some(Action::Travel { to: group })) if own == group);
        if !compatible_travel { return true; }
    }
    let Some(action) = action else { return false; };
    if !willing_to_party_view(view,*leader) { return true; }
    let destination = match action { Action::Travel { to } => *to, _ => view.me.location };
    let hazardous = !content.locations[destination.index()].safe && matches!(action, Action::Travel { .. } | Action::Hunt { .. } | Action::Explore | Action::FightBoss);
    if hazardous && (risk(view, content, destination) > 0 || emergency(view, content)) { return true; }
    // Nobody follows a leader through a door they are not up to; what the door asks is its own boss's ask.
    let asked = view.me.raid.as_ref().map(|raid| raid.boss).or_else(|| content.bosses.iter().find(|boss| boss.location == view.me.location && !content.is_retired(boss.id)).map(|boss| boss.id))
        .map_or(0, |boss| super::routes::level_asked_of(view, content, &content.bosses[boss.index()]));
    if matches!(action,Action::FightBoss)&&u16::from(view.me.level)<asked {view.note(crate::instrumentation::Stage::BossQualification,view.me.raid.as_ref().map(|raid|raid.boss),Err(crate::instrumentation::Reason::UnderLevel));return true;}
    if let Some(planned) = next_action(view, content, &mut Vec::new()) {
        let compatible = match (&planned, action) {
            (Action::Travel { to: own }, Action::Travel { to: group }) => own == group,
            (Action::Hunt { .. }, Action::Hunt { .. }) | (Action::Rest { .. } | Action::RestToHeal { .. }, Action::Rest { .. } | Action::RestToHeal { .. })
                | (Action::Wait { .. }, Action::Wait { .. }) => true,
            _ => planned == *action,
        };
        let relationship = view.relationships.with(*leader).map_or(0, |edge| i32::from(edge.affinity) + i32::from(edge.trust));
        let preparation = if matches!(planned, Action::Treat {..} | Action::CareForSpouse) { 0 } else { raid_preparation_value(view, content, action) };
        let raid_progress=raid_goal_progress_value(view,content,action);
        let chart_progress=view.me.group.as_ref().and_then(|group|group.guild.aim.as_ref()).is_some_and(|aim| {
            let GuildAim::Chart(at)=aim else{return false;};
            knows_location(view,content,*at)&&information_gain(view,content,*at)>0&&risk(view,content,*at)<=0
                &&match action {Action::Travel {to} if *at!=view.me.location=>route(view,content,*at).is_some_and(|(first,_)|first==*to),Action::Explore=>*at==view.me.location,_=>false}
        });
        let useful_guild=view.me.group.as_ref().is_some_and(|group|group.guild.level>0&&group.members.contains(leader))
            &&!matches!(planned,Action::Treat {..}|Action::CareForSpouse)
            &&(raid_progress>0||preparation>0||chart_progress);
        let attachment=if useful_guild {super::cohesion::value(view,content)}else {
            mul_pm(i32::from(content.tuning.obligation_loyalty_weight),Permille::new(trait_value(view,content,TraitName::Loyalty)))
                +i32::try_from(mul_div(i64::from(relationship),i64::from(content.tuning.obligation_relationship_weight),1000)).expect("group relationship score fits")
        };
        let staying=attachment+i32::from(content.tuning.method_margin)
            +raid_progress.max(preparation).max(dungeon_goal_progress_value(view,content,action));
        let leader_turned_from_raid = matches!(action, Action::Hunt { .. } | Action::Explore);
        let led = view.me.raid.is_some() && !leader_turned_from_raid && raid_goal_progress_value(view, content, &planned) > 0;
        if !compatible && !led && alternative > staying { return true; }
    }
    view.commitments.iter().filter(|commitment| !matches!(commitment.proposal,Proposal::Membership)&&matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .filter(|commitment| commitment.obligations.iter().any(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending))
        .filter(|commitment| !signup_served_by_own_raid(view, commitment))
        .any(|commitment| {
            let score = obligation_score(view, content, commitment, alternative);
            let Some(window) = &commitment.window else { return false; };
            let appointment_route = commitment.location.as_ref().and_then(|location| route(view, content, *location));
            // The known first hop fulfills part of the promise's journey rather
            // than delaying it and requiring the whole route to be walked again.
            if matches!(action,Action::Travel {to} if appointment_route.is_some_and(|(first,_)|first==*to)) {return false;}
            let travel_back = appointment_route.map_or(0, |(_, minutes)| minutes);
            score.keep >= alternative && window.start <= now(view).plus_minutes(action_minutes(view, content, action).checked_add(travel_back).expect("leave-by horizon overflow"))
                && commitment.location.as_ref().is_some_and(|location| *location != destination)
        })
}

pub(super) fn policy(view: &Deliberation, content: &Content) -> Policy {
    let eval = |name: CurveName, argument: TraitName| content.runtime.curve(name).map(|id| &content.curves[id.index()])
        .unwrap_or_else(|| panic!("missing policy curve {}",name.name())).curve.eval(trait_value(view, content, argument));
    let potion = eval(CurveName::PolicyPotionByBoldness, TraitName::Boldness);
    let retreat = eval(CurveName::PolicyRetreatByBoldness, TraitName::Boldness);
    let talk = eval(CurveName::PolicyTalkBySociability, TraitName::Sociability);
    assert!((0..=1000).contains(&potion) && (0..=1000).contains(&retreat), "policy health thresholds must be permille");
    assert!((0..=4).contains(&talk), "policy conversations exceed social capacity");
    let share = match eval(CurveName::PolicyShareByGreed, TraitName::Greed) {
        0 => ShareMode::Open, 1 => ShareMode::Guarded, 2 => ShareMode::Secretive,
        other => panic!("invalid authored share mode {other}"),
    };
    // How fights are fought is not this controller's to change: it keeps whatever is set.
    Policy { potion_below: Permille::new(potion), retreat_below: Permille::new(retreat), tavern_talk: u8::try_from(talk).expect("validated talk capacity"), share, fights: view.me.policy.fights.clone(), encounters: view.me.policy.encounters.clone(), lodging: super::life::lodging(view, content) }
}

// Broken weapons contribute their packed share of listed attack. Compare effective attack
// rather than plus labels so a stronger quest reward can replace a starting blade.
pub(super) fn weapon_attack(content: &Content, kind: ItemKindId, plus: u8, durability: u16) -> u32 {
    let item = &content.items[kind.index()];
    let attack = u32::from(item.attack) + u32::from(item.per_plus) * u32::from(plus);
    if durability == 0 { u32::try_from(mul_div(i64::from(attack), i64::from(content.agent_scoring.broken_weapon_attack_share), 1000)).expect("weapon attack fits") } else { attack }
}

/// The type of weapon the person is for, read off their own sheet.
pub(super) fn own_weapon_type(view: &AgentView<'_>, content: &Content) -> Option<WeaponTypeId> {
    a2_model::reckon::starting_weapon_type(content, view.me.sheet.traits())
}

/// How a weapon ranks for someone of weapon type `own`: by effective attack, one of their
/// own type counting for as much more as another type must have to be taken over it.
pub(super) fn weapon_rank(content: &Content, own: Option<WeaponTypeId>, kind: ItemKindId, plus: u8, durability: u16) -> u64 {
    let favor = if content.items[kind.index()].weapon_type == own { u64::from(content.tuning.weapon_type_margin) } else { 0 };
    u64::from(weapon_attack(content, kind, plus, durability)) * (1000 + favor)
}

/// Whether the person would take up such a weapon in place of what is in their hand: it
/// is of their own type, or enough stronger to be worth changing type for.
pub(super) fn takes_weapon(view: &AgentView<'_>, content: &Content, kind: ItemKindId, plus: u8, durability: u16) -> bool {
    let own = own_weapon_type(view, content);
    content.items[kind.index()].weapon_type == own
        || view.me.weapon.as_ref().is_none_or(|held| weapon_rank(content, own, kind, plus, durability) > weapon_rank(content, own, held.kind, held.plus, held.durability))
}

/// Whether a quest's reward is worth the quest: anything but a weapon is, and a weapon
/// if the person would take it up unworn.
pub(super) fn wants_reward(view: &AgentView<'_>, content: &Content, reward: ItemKindId) -> bool {
    content.items.get(reward.index()).is_none_or(|item| item.kind != ItemKind::Weapon || takes_weapon(view, content, reward, 0, 1))
}

// Working armor keeps its full defense until exhausted. Items without a wear
// budget remain usable at zero durability.
pub(super) fn equipment_works(content:&Content,kind:ItemKindId,durability:u16)->bool {
    durability>0 || content.items[kind.index()].kind==ItemKind::Armor && content.items[kind.index()].durability==0
}

// Equip each owned piece only against what occupies its own slot. Equal choices
// keep the worn piece; ascending item IDs settle ties among carried candidates.
pub(super) fn equip_owned(view: &AgentView<'_>, content: &Content, acts: &mut Vec<Act>) {
    equip_owned_weapon(view,content,acts);
    equip_owned_armor(view,content,acts);
}

fn equip_owned_weapon(view:&AgentView<'_>,content:&Content,acts:&mut Vec<Act>) {
    if acts.len()>=MAX_ACTS_PER_TURN {return;}
    let own = own_weapon_type(view, content);
    if let Some(best)=view.me.inventory.iter().filter(|entry|entry.item.is_some()&&!content.is_retired(entry.kind)
        &&content.items[entry.kind.index()].kind==ItemKind::Weapon&&entry.durability>0)
        .min_by_key(|entry|(std::cmp::Reverse(weapon_rank(content,own,entry.kind,entry.plus,entry.durability)),std::cmp::Reverse(entry.durability),entry.item))
        &&view.me.weapon.as_ref().is_none_or(|weapon|weapon_rank(content,own,best.kind,best.plus,best.durability)>weapon_rank(content,own,weapon.kind,weapon.plus,weapon.durability)) {
        let act=Act::Equip {item:best.item.expect("filtered unique weapon")};
        if !acts.contains(&act) {acts.push(act);}
    }
}

fn equip_owned_armor(view:&AgentView<'_>,content:&Content,acts:&mut Vec<Act>) {
    for &slot in a2_base::ArmorSlot::ALL {
        if acts.len()>=MAX_ACTS_PER_TURN {break;}
        if acts.iter().any(|act|matches!(act,Act::Equip {item} if view.me.inventory.iter().any(|entry|entry.item==Some(*item)&&content.items[entry.kind.index()].armor_slot==Some(slot)))) {continue;}
        if let Some(best)=view.me.inventory.iter().filter(|entry|entry.item.is_some()&&!content.is_retired(entry.kind)
            &&content.items[entry.kind.index()].armor_slot==Some(slot)&&equipment_works(content,entry.kind,entry.durability))
            .min_by_key(|entry|(std::cmp::Reverse(content.items[entry.kind.index()].defense),entry.item))
            &&view.me.armor.get(slot).is_none_or(|held|!equipment_works(content,held.kind,held.durability)||content.items[best.kind.index()].defense>content.items[held.kind.index()].defense) {
            acts.push(Act::Equip {item:best.item.expect("filtered unique armor")});
        }
    }
}

// What the purse allows for gear bought while other work continues. Living costs, the
// selected episode, and queued payments already own their share of it.
fn passing_purchase_budget(view:&Deliberation,content:&Content,acts:&[Act],action:&Action)->Option<u64> {
    if acts.len()>=MAX_ACTS_PER_TURN || !view.me.alive || !view.failures.is_empty() {return None;}
    let episode_fee=life::quoted_action_cost(view,content,action,acts)?;
    let collateral=acts.iter().flat_map(outgoing_goods).filter_map(|good|if let Good::Col {amount}=good {Some(u64::from(*amount))} else {None}).sum::<u64>();
    let accepted=view.commitments.iter().filter(|commitment|commitment.state==CommitmentState::Proposed
        &&view.inbox.iter().any(|message|message.from==commitment.proposer&&matches!(&message.content,MessageContent::Proposal(proposal) if *proposal==commitment.proposal)
            &&acts.contains(&Act::Reply {message:message.id,accept:true})))
        .flat_map(|commitment|&commitment.obligations).filter(|obligation|obligation.player==view.me.id&&obligation.state==ObligationState::Pending)
        .filter_map(|obligation|if let ObligationDuty::Give {goods}=&obligation.duty {Some(goods)} else {None})
        .flat_map(|bundle|&bundle.goods).filter_map(|good|if let Good::Col {amount}=good {Some(u64::from(*amount))} else {None}).sum::<u64>();
    // Accepting a shared episode reserves its fee before completion charges it.
    // Its attendance duties carry no cash amount, so they cannot reserve it above.
    let shared_fee=view.inbox.iter().filter(|message|acts.contains(&Act::Reply {message:message.id,accept:true}))
        .filter_map(|message|match &message.content {MessageContent::Proposal(proposal) if romance::shared(proposal)=>Some(u64::from(romance::cost(content,proposal))),_=>None}).sum::<u64>();
    Some(u64::from(life::discretionary_col(view,content,acts)).saturating_sub(collateral)
        .saturating_sub(accepted)
        .saturating_sub(shared_fee)
        .saturating_sub(episode_fee))
}

// A missing piece can be bought while other work continues.
fn fill_missing_armor(view:&Deliberation,content:&Content,acts:&mut Vec<Act>,action:&Action) {
    let Some(affordable)=passing_purchase_budget(view,content,acts,action) else {return;};
    let candidate=view.here.vendors.iter().flat_map(|vendor|vendor.stock.iter().map(move |stock|(vendor.vendor,stock)))
        .filter(|(_,stock)| {
            let item=&content.items[stock.kind.index()];
            let Some(slot)=item.armor_slot else {return false;};
            item.kind==ItemKind::Armor && !content.is_retired(stock.kind) && item.defense>0
                &&u64::from(stock.buy_price)<=affordable && !working_armor_owned(view,content,slot)
                &&!acts.iter().any(|act|matches!(act,Act::Buy {item,..} if content.items[item.index()].armor_slot==Some(slot)))
        })
        .filter(|(vendor,stock)| {
            let purchase=Act::Buy {vendor:*vendor,item:stock.kind,qty:1};
            life::purchases_fit(view,content,acts.iter().chain(std::iter::once(&purchase)))
        })
        .min_by_key(|(vendor,stock)|(stock.buy_price,content.items[stock.kind.index()].armor_slot.expect("armor has a slot").index(),stock.kind,*vendor));
    if let Some((vendor,stock))=candidate {acts.push(Act::Buy {vendor,item:stock.kind,qty:1});}
}

// A clearly better weapon of the person's own kind is bought while other work continues,
// as a missing piece of armor is, and taken up as an owned weapon is.
fn buy_better_weapon(view:&Deliberation,content:&Content,acts:&mut Vec<Act>,action:&Action) {
    if view.me.raid.is_some()||leads_company(view)||acts.iter().any(|act|matches!(act,Act::Buy {item,..} if content.items.get(item.index()).is_some_and(|bought|bought.kind==ItemKind::Weapon))) {return;}
    let Some(affordable)=passing_purchase_budget(view,content,acts,action) else {return;};
    let own=own_weapon_type(view,content);
    let held=view.me.weapon.as_ref().map_or(0,|weapon|weapon_attack(content,weapon.kind,weapon.plus,weapon.durability));
    let held=view.me.inventory.iter().filter(|entry|entry.item.is_some()&&content.items[entry.kind.index()].kind==ItemKind::Weapon&&content.items[entry.kind.index()].weapon_type==own)
        .map(|entry|weapon_attack(content,entry.kind,entry.plus,entry.durability)).max().unwrap_or(0).max(held);
    let candidate=view.here.vendors.iter().flat_map(|vendor|vendor.stock.iter().map(move |stock|(vendor.vendor,stock)))
        .filter(|(_,stock)| {
            let item=&content.items[stock.kind.index()];
            item.kind==ItemKind::Weapon&&!content.is_retired(stock.kind)&&item.weapon_type==own
                &&u32::from(item.attack)*1000>held*(1000+u32::from(content.tuning.weapon_type_margin))&&u64::from(stock.buy_price)<=affordable
        })
        .filter(|(vendor,stock)| {
            let purchase=Act::Buy {vendor:*vendor,item:stock.kind,qty:1};
            life::purchases_fit(view,content,acts.iter().chain(std::iter::once(&purchase)))
        })
        .min_by_key(|(vendor,stock)|(std::cmp::Reverse(content.items[stock.kind.index()].attack),stock.buy_price,stock.kind,*vendor));
    if let Some((vendor,stock))=candidate {acts.push(Act::Buy {vendor,item:stock.kind,qty:1});}
}

/// Whether a rest that is about to be taken should be taken in bed: something is mending
/// that lying still would mend sooner, or nerve is shaken. It costs nothing a rest does
/// not, so it only needs to be long enough to count as one.
pub(super) fn bed_rest_wanted(view: &AgentView<'_>, content: &Content, hours: u8) -> bool {
    let Some(verb) = content.runtime.verb(VerbName::RestToHeal).map(|id| &content.verbs[id.index()]) else { return false; };
    if u32::from(hours) * MINUTES_PER_HOUR < u32::from(verb.min_minutes) { return false; }
    view.me.stress >= view.me.stress_shaken || serious_injury_mending(view)
}

fn scouting_the_boss_way(view: &Deliberation, content: &Content) -> bool {
    view.mind.intention.as_ref().is_some_and(|intention| content.methods[intention.method.index()].considerations.iter()
        .any(|weighted| content.runtime.input(weighted.consideration) == Input::BossNavigationNeeded))
}

pub(super) fn serious_injury_mending(view:&AgentView<'_>)->bool {
    view.me.injuries.iter().any(|injury|injury.severity>=2 && !injury.permanent
        && injury.mends.is_some_and(|until|until>now(view)) && (injury.treated || !injury.needs_treatment))
}

/// Seeing to the body borrows an episode the way mending a blade does: a wound that
/// wants setting is set at the first safe place, and a smith makes a part for whoever
/// in front of them is missing one, themself first.
pub(super) fn tend_body(view: &AgentView<'_>, content: &Content) -> Option<Action> {
    // A leader's episode is the company's: their own body waits until they are not holding others to it.
    if !content.locations[view.me.location.index()].safe || !view.failures.is_empty() || leads_company(view) { return None; }
    if content.runtime.verb(VerbName::Treat).is_some() && view.me.injuries.iter().any(|injury| !injury.treated && !injury.permanent
        && (injury.needs_treatment || injury.support_until.is_some_and(|until|until>now(view) && injury.mends.is_some_and(|known|until<known)))) {
        return Some(Action::Treat { patient: view.me.id, care: a2_protocol::Care::Own });
    }
    // A limb is made by whoever may follow the recipe for it, holds what it asks and stands at a station for it.
    let limb = |kind: ItemKindId| content.recipes.iter().find(|recipe| recipe.makes == a2_content::Made::Item(kind) && can_follow(view, content, recipe)
        && station_here(view, recipe.station).is_some() && shortfall(view, content, recipe).total() == 0).map(|recipe| recipe.id);
    if let Some(recipe) = view.me.injuries.iter().filter_map(|injury| injury.limb).find_map(limb) {
        return Some(Action::Make { recipe, item: None, patient: Some(view.me.id), commission: None });
    }
    view.here.players.iter().filter_map(|other| other.missing_parts.iter().find_map(|kind| limb(*kind)).map(|recipe| (other.player, recipe))).min()
        .map(|(patient, recipe)| Action::Make { recipe, item: None, patient: Some(patient), commission: None })
}

/// Maintenance borrows an episode without changing the intention that needs the equipment.
/// A blade worn to nothing comes first; armor worn to nothing after it.
pub(super) fn maintain_weapon(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    let worn_out = |piece: &&EquipmentStatus| piece.durability == 0 && content.items[piece.kind.index()].durability > 0;
    // A leader keeps a company standing about for a blade they cannot fight without, not for a coat.
    let weapon = view.me.weapon.as_ref().filter(|weapon| weapon.durability == 0).or_else(|| view.me.armor.iter().filter(worn_out)
        .filter(|piece|!working_armor_owned(view,content,content.items[piece.kind.index()].armor_slot.expect("armor has a slot")))
        .filter(|_| !leads_company(view)).min_by_key(|piece|piece.item))?;
    if acts.iter().any(|act| matches!(act, Act::Equip { item } if view.me.inventory.iter().any(|entry| entry.item == Some(*item) && content.items[entry.kind.index()].kind == ItemKind::Weapon))) { return None; }
    let own_smithing = skill_id(content, SkillName::Smithing).is_some_and(|skill| view.me.skills.iter().any(|slotted| slotted.skill == skill));
    if content.locations[view.me.location.index()].safe {
        if own_smithing { return Some(Action::Repair { item: weapon.item }); }
        if let Some(vendor) = view.here.vendors.iter().find(|vendor| vendor.services.iter().any(|quote| matches!(quote, NpcServiceQuote::Repair { item, fee } if *item == weapon.item && *fee <= uncommitted_col(view)))) {
            acts.push(Act::NpcService { vendor: vendor.vendor, service: NpcService::Repair, item: weapon.item });
            return None;
        }
    }
    // A broken blade is worth a journey; worn-out armor is mended when the road next passes a
    // smith, and never turns a company around.
    if view.me.weapon.as_ref().is_none_or(|held| held.item != weapon.item) { return None; }
    let destination = if own_smithing { safe_town(view, content, false) }
        else if uncommitted_col(view) >= u32::from(content.tuning.npc_repair_fee) { npc_smith_location(view, content) } else { None };
    destination.filter(|location| *location != view.me.location).and_then(|location| route(view, content, location)).map(|(to, _)| Action::Travel { to })
}

// Accepted pending payments are already owed, before their window opens too. Proposed
// requests do not reserve cash, and urgent recovery still uses the actual wallet rather
// than this budget.
pub(super) fn uncommitted_col(view: &AgentView<'_>) -> u32 {
    let pledged = view.commitments.iter().filter(|commitment| !matches!(commitment.proposal,Proposal::Membership)&&matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .filter(|commitment| !stood_tonight(view, commitment))
        .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending)
        .filter_map(|obligation| if let ObligationDuty::Give { goods } = &obligation.duty { Some(goods) } else { None })
        .flat_map(|bundle| &bundle.goods).filter_map(|good| if let Good::Col { amount } = good { Some(u64::from(*amount)) } else { None }).sum::<u64>();
    u32::try_from(u64::from(view.me.col).saturating_sub(pledged)).expect("spending budget bounded by own wallet")
}

// A tab: a debt this person ran up with the keeper of the house here, owed at it only
// from the morning after. Its col was stood them for tonight's bed and board, so until
// the debt opens it holds none of the purse back. Any other payment not yet due does.
fn stood_tonight(view: &AgentView<'_>, commitment: &CommitmentStatus) -> bool {
    commitment.proposer == view.me.id
        && matches!(&commitment.proposal, Proposal::Pay { at, window, .. } if *at == view.me.location && now(view) < window.start)
        && view.here.life.tavern.as_ref().is_some_and(|house| house.keeper == Some(commitment.recipient))
}

// A second purchase in the same turn shares the first purchase's cash budget.
// Service and stock quotes describe actual local fees without assuming proceeds
// from a proposal that has not settled.
pub(super) fn quoted_purchase_cost(view: &AgentView<'_>, act: &Act) -> Option<u64> {
    match act {
        Act::GivePurse {amount}=>Some(u64::from(*amount)),
        Act::Buy { vendor, item, qty } => view.here.vendors.iter().find(|quote| quote.vendor == *vendor)
            .and_then(|vendor| vendor.stock.iter().find(|quote| quote.kind == *item))
            .map(|quote| u64::from(quote.buy_price) * u64::from(*qty)),
        Act::NpcService { vendor, item, service } => view.here.vendors.iter().find(|quote| quote.vendor == *vendor)
            .and_then(|vendor| vendor.services.iter().find_map(|quote| match (quote, service) {
                (NpcServiceQuote::Repair { item: quoted, fee }, NpcService::Repair) if quoted == item => Some(u64::from(*fee)),
                (NpcServiceQuote::Upgrade { item: quoted, plus, fee, .. }, NpcService::Upgrade { plus: wanted }) if quoted == item && plus == wanted => Some(u64::from(*fee)),
                _ => None,
            })),
        _ => Some(0),
    }
}

pub(super) fn routine_purchase_available(view: &Deliberation, content: &Content, act: &Act, planned: &[Act]) -> bool {
    let Some(required) = quoted_purchase_cost(view, act) else { return false; };
    let Some(spent) = planned.iter().map(|act| quoted_purchase_cost(view, act)).try_fold(0u64, |total, cost| cost.map(|cost| total + cost)) else { return false; };
    let optional=match act {
        Act::NpcService {service:NpcService::Upgrade {..},..}=>true,
        Act::Buy {item,..}=>match content.items[item.index()].kind {
            ItemKind::Weapon=>working_equipment_owned(view,content,ItemKind::Weapon),
            ItemKind::Armor=>working_armor_owned(view,content,content.items[item.index()].armor_slot.expect("armor has a slot")),
            _=>false,
        },
        _=>false,
    };
    (!optional || required<=u64::from(life::discretionary_col(view,content,planned)))
        && required + spent <= u64::from(uncommitted_col(view)) && super::life::purchases_fit(view, content, planned.iter().chain(std::iter::once(act)))
}

pub(super) fn working_equipment_owned(view:&AgentView<'_>,content:&Content,kind:ItemKind)->bool {
    view.me.weapon.iter().chain(view.me.armor.iter()).any(|piece|equipment_works(content,piece.kind,piece.durability)&&content.items[piece.kind.index()].kind==kind)
        || view.me.inventory.iter().any(|piece|piece.item.is_some()&&equipment_works(content,piece.kind,piece.durability)&&content.items[piece.kind.index()].kind==kind)
}

pub(super) fn working_armor_owned(view:&AgentView<'_>,content:&Content,slot:a2_base::ArmorSlot)->bool {
    view.me.armor.get(slot).is_some_and(|piece|equipment_works(content,piece.kind,piece.durability))
        ||view.me.inventory.iter().any(|piece|piece.item.is_some()&&!content.is_retired(piece.kind)
            &&content.items[piece.kind.index()].armor_slot==Some(slot)&&equipment_works(content,piece.kind,piece.durability))
}

/// How many of a carried kind are spoken for: by the person's own next tempering, or by
/// what they have promised to hand over and what the work they have taken on asks for.
pub(super) fn reserved_material(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> u32 {
    // A maker keeps what their craft is made from.
    if craft_keeps(view, content, kind) { return u32::MAX; }
    let upgrade = next_tempering(view, content).map_or(0, |recipe| kept_for(view, content, recipe, kind));
    let pledged = view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active))
        .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending)
        .filter_map(|obligation| if let ObligationDuty::Give { goods: bundle } = &obligation.duty { Some(bundle) } else { None })
        .flat_map(|bundle| &bundle.goods).filter_map(|good| if let Good::Items { kind: promised, qty } = good { (*promised == kind).then_some(u32::from(*qty)) } else { None }).sum::<u32>();
    let work = view.commitments.iter().filter(|commitment| !matches!(commitment.proposal,Proposal::Membership)&&matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending)
        .filter_map(|obligation| if let ObligationDuty::Make { recipe, .. } = obligation.duty { content.recipes.get(recipe.index()) } else { None })
        .map(|recipe| kept_for(view, content, recipe, kind)).sum::<u32>();
    upgrade.max(pledged + work)
}

/// Emergency recovery can sell reserved materials after exhausting surplus. Quotes
/// and owned stacks determine both the proceeds and how much must be sold.
pub(super) fn fund_inn(view: &AgentView<'_>, content: &Content, acts: &mut Vec<Act>, fee: u32) -> bool {
    let spent: i64 = acts.iter().filter_map(|act| if let Act::Buy { vendor, item, qty } = act {
        view.here.vendors.iter().find(|quote| quote.vendor == *vendor)?.stock.iter().find(|quote| quote.kind == *item)
            .map(|quote| i64::from(quote.buy_price) * i64::from(*qty))
    } else { None }).sum();
    let mut shortfall = (i64::from(fee) + spent - i64::from(view.me.col)).max(0);
    if shortfall == 0 { return true; }
    let mut sold = Vec::<(ItemKindId, u16)>::new();
    let mut quotes: Vec<_> = view.here.vendors.iter().flat_map(|vendor| vendor.buyback.iter().map(move |quote| (vendor.vendor, quote)))
        .filter(|(_, quote)| quote.unit_price > 0).collect();
    quotes.sort_by_key(|(vendor, quote)| (std::cmp::Reverse(quote.unit_price), quote.kind, *vendor));
    for preserve in [true, false] {
        // Bulk is sold by the unit where the town trades in it: first what is to spare, then what was being kept.
        if let (Some(market), Some(vendor)) = (&view.here.life.market, view.here.vendors.first()) {
            let spare = stock_spare(view, content);
            for &stock in a2_base::Stock::ALL {
                let unit = market.sell[stock.index()];
                if shortfall == 0 { return true; }
                if unit == 0 { continue; }
                if acts.len() == MAX_ACTS_PER_TURN { return false; }
                let taken = acts.iter().filter_map(|act| if let Act::SellStock { stock: sold, amount, .. } = act { (*sold == stock).then_some(u32::from(*amount)) } else { None }).sum::<u32>();
                let available = if preserve { spare[stock.index()] } else { u32::from(view.me.making.stocks[stock.index()]) }.saturating_sub(taken);
                let required = mul_div(shortfall + i64::from(unit) - 1, 1, i64::from(unit));
                let amount = u16::try_from(required.min(i64::from(available))).expect("holdings bound the sale");
                if amount == 0 { continue; }
                acts.push(Act::SellStock { vendor: vendor.vendor, stock, amount });
                shortfall = (shortfall - i64::from(amount) * i64::from(unit)).max(0);
            }
        }
        for (vendor, quote) in &quotes {
            if shortfall == 0 { return true; }
            if acts.len() == MAX_ACTS_PER_TURN { return false; }
            let owned = view.me.inventory.iter().filter(|entry| entry.item.is_none() && entry.kind == quote.kind).map(|entry| u32::from(entry.qty)).sum::<u32>();
            let taken = sold.iter().find(|(kind, _)| *kind == quote.kind).map_or(0, |(_, quantity)| u32::from(*quantity));
            let reserved = if preserve { reserved_material(view, content, quote.kind) } else { 0 };
            let available = owned.saturating_sub(taken + reserved);
            let required = mul_div(shortfall + i64::from(quote.unit_price) - 1, 1, i64::from(quote.unit_price));
            let quantity = u16::try_from(required.min(i64::from(available))).expect("owned stack bounds sale quantity");
            if quantity == 0 { continue; }
            acts.push(Act::Sell { vendor: *vendor, item: quote.kind, qty: quantity });
            if let Some((_, taken)) = sold.iter_mut().find(|(kind, _)| *kind == quote.kind) { *taken = taken.checked_add(quantity).expect("sale bounded by owned stack"); }
            else { sold.push((quote.kind, quantity)); }
            shortfall = (shortfall - i64::from(quantity) * i64::from(quote.unit_price)).max(0);
        }
    }
    shortfall == 0
}

pub(super) fn outgoing_goods(act: &Act) -> Vec<&Good> {
    match act {
        Act::Propose { proposal: Proposal::Exchange { give, .. }, .. } => give.goods.iter().collect(),
        Act::Propose { proposal: Proposal::Commission { materials, payment, .. }, .. } => materials.goods.iter().chain(&payment.goods).collect(),
        _ => Vec::new(),
    }
}

/// Optional initiatives cannot double-promise the collateral of chosen work.
pub(super) fn offer_respects_resources(view: &Deliberation, content: &Content, offer: &Act, planned: &[Act]) -> bool {
    if matches!(offer, Act::Propose { .. } | Act::AnnounceRaid { .. }) {
        let selected = planned.iter().filter(|act| matches!(act, Act::Propose { .. } | Act::AnnounceRaid { .. })).count();
        let existing = commitment_slots_used(view);
        if existing + selected >= 8 { return false; }
        match offer {
            Act::Propose { to, proposal, .. } if !can_propose(view, content, *to, proposal) => return false,
            Act::AnnounceRaid { boss, .. } if planned.iter().any(|act| matches!(act, Act::AnnounceRaid { .. }))
                || !can_announce_raid(view, content, *boss) => return false,
            _ => {},
        }
    }
    // A commission pledges its unique weapon even though the material/payment
    // bundles omit that implicit handover collateral.
    if let Act::Propose { proposal: Proposal::Commission { item: Some(item), .. }, .. } = offer
        && planned.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::Commission { item: Some(pledged), .. }, .. } if pledged == item)
            || outgoing_goods(act).iter().any(|good| matches!(good, Good::Item { item: pledged } if pledged == item))) { return false; }
    for good in outgoing_goods(offer) {
        match good {
            Good::Items { kind, qty } => {
                let owned = view.me.inventory.iter().filter(|entry| entry.kind == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>();
                let chosen = planned.iter().flat_map(outgoing_goods).filter_map(|good| if let Good::Items { kind: selected, qty } = good { (*selected == *kind).then_some(u32::from(*qty)) } else { None }).sum::<u32>();
                let sold = planned.iter().filter_map(|act| if let Act::Sell { item, qty, .. } = act { (*item == *kind).then_some(u32::from(*qty)) } else { None }).sum::<u32>();
                let available = owned.saturating_sub(sold);
                if u32::from(*qty) > available || available - u32::from(*qty) < reserved_material(view, content, *kind).max(chosen) { return false; }
            }
            Good::Item { item } => {
                if view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active))
                    .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player == view.me.id && obligation.state == ObligationState::Pending)
                    .any(|obligation| matches!(&obligation.duty, ObligationDuty::Give { goods: bundle } if bundle.goods.iter().any(|good| matches!(good, Good::Item { item: promised } if promised == item)))) { return false; }
                if planned.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::Commission { item: Some(promised), .. }, .. } if promised == item)
                    || outgoing_goods(act).iter().any(|good| matches!(good, Good::Item { item: promised } if promised == item))) { return false; }
            }
            Good::Col { amount } => {
                let chosen = planned.iter().flat_map(outgoing_goods).filter_map(|good| if let Good::Col { amount } = good { Some(u64::from(*amount)) } else { None }).sum::<u64>();
                let Some(purchases) = planned.iter().map(|act| quoted_purchase_cost(view, act)).try_fold(0u64, |total, cost| cost.map(|cost| total + cost)) else { return false; };
                if u64::from(*amount) + chosen + purchases > u64::from(uncommitted_col(view)) { return false; }
            }
            Good::Fact { .. } => {}
            // What of the pantry is offered must be there, and offered once.
            Good::Graded { kind, grade, qty } => {
                let held = view.me.larder.pantry.iter().find(|entry| entry.kind == *kind && entry.grade == *grade).map_or(0, |entry| entry.qty);
                if *qty > held || planned.iter().flat_map(outgoing_goods).any(|good| matches!(good, Good::Graded { kind: chosen, grade: at, .. } if chosen == kind && at == grade)) { return false; }
            }
            // Bulk is offered only from what is to spare, less what this turn already parts with.
            Good::Stock { stock, amount } => {
                let parted = planned.iter().flat_map(outgoing_goods).filter_map(|good| if let Good::Stock { stock: chosen, amount } = good { (chosen == stock).then_some(u32::from(*amount)) } else { None }).sum::<u32>()
                    + planned.iter().filter_map(|act| if let Act::SellStock { stock: sold, amount, .. } = act { (sold == stock).then_some(u32::from(*amount)) } else { None }).sum::<u32>();
                if u32::from(*amount) + parted > stock_spare(view, content)[stock.index()] { return false; }
            }
            // Nothing yet counts what of these is already spoken for, so none is offered.
            Good::Parts { .. } => return false,
        }
    }
    true
}

/// Replacing sold equipment borrows an episode and uses only quoted stock or
/// previously learned prices. The next observation supplies the new unique ID.
/// Any weapon is better than none, so a person's own type is only looked for first.
pub(super) fn replace_weapon(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    if view.me.weapon.is_some() || view.me.inventory.iter().any(|entry| entry.item.is_some() && entry.durability > 0 && content.items[entry.kind.index()].kind == ItemKind::Weapon) { return None; }
    if let Some(commission) = view.commitments.iter().find(|commitment| {
        let Proposal::Commission { item: Some(item), .. } = commitment.proposal else { return false; };
        commitment.proposer == view.me.id && matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active)
            && commitment.obligations.iter().any(|obligation| obligation.player != view.me.id && obligation.state == ObligationState::Pending
                && matches!(obligation.duty, ObligationDuty::Return { item: returning } if returning == item))
    }) {
        // A weapon entrusted for work is temporarily unavailable. Buying another
        // weapon before its promised return can consume the payment for that work.
        // Its return happens at the agreed meeting, so waiting elsewhere cannot
        // fulfill the customer's side of receiving the completed work.
        if group_follower(view) && !acts.contains(&Act::LeaveParty) { acts.push(Act::LeaveParty); }
        if let Some(location) = &commission.location
            && *location != view.me.location
            && let Some((to, _)) = route(view, content, *location) { return Some(Action::Travel { to }); }
        let remaining = commission.window.as_ref().map_or(u32::from(content.tuning.max_episode_minutes), |window| window.end.0.saturating_sub(now(view).0));
        return Some(Action::Wait { minutes: u16::try_from(remaining.clamp(1, u32::from(content.tuning.max_episode_minutes))).expect("bounded weapon return wait") });
    }
    // A broken owned blade can be restored without consuming another pack place.
    // Repair its full attack value, keeping upgrades rather than buying a plain copy.
    let own = own_weapon_type(view, content);
    if content.locations[view.me.location.index()].safe {
        let smithing = skill_id(content, SkillName::Smithing).is_some_and(|skill| view.me.skills.iter().any(|held| held.skill == skill));
        let repairable = view.me.inventory.iter().filter(|held| held.item.is_some() && held.durability == 0
            && !content.is_retired(held.kind) && content.items[held.kind.index()].kind == ItemKind::Weapon && content.items[held.kind.index()].durability > 0)
            .filter_map(|held| {
                let item = held.item.expect("unique owned weapon");
                let vendor = view.here.vendors.iter().filter(|vendor| vendor.services.iter().any(|quote| matches!(quote,NpcServiceQuote::Repair {item:quoted,fee} if *quoted == item && *fee <= uncommitted_col(view)))).map(|vendor| vendor.vendor).min();
                (smithing || vendor.is_some()).then_some((held, vendor))
            }).min_by_key(|(held, _)| (std::cmp::Reverse(weapon_rank(content, own, held.kind, held.plus, content.items[held.kind.index()].durability)), held.item));
        if let Some((held, vendor)) = repairable {
            let item = held.item.expect("unique owned weapon");
            if smithing { return Some(Action::Repair {item}); }
            acts.push(Act::NpcService {vendor:vendor.expect("quoted repair"),service:NpcService::Repair,item});
            acts.push(Act::Equip {item});
            return Some(Action::Wait {minutes:content.tuning.max_episode_minutes.max(1)});
        }
    }
    let spent = acts.iter().filter_map(|act| if let Act::Buy { vendor, item, qty } = act {
        view.here.vendors.iter().find(|quote| quote.vendor == *vendor)?.stock.iter().find(|quote| quote.kind == *item)
            .map(|quote| u64::from(quote.buy_price) * u64::from(*qty))
    } else { None }).sum::<u64>();
    let affordable = u64::from(uncommitted_col(view)).saturating_sub(spent);
    let own = own_weapon_type(view, content);
    let local = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |quote| (vendor.vendor, quote)))
        .filter(|(vendor, quote)| content.items[quote.kind.index()].kind == ItemKind::Weapon && u64::from(quote.buy_price) <= affordable
            && super::life::purchases_fit(view, content, acts.iter().chain(std::iter::once(&Act::Buy {vendor:*vendor,item:quote.kind,qty:1}))))
        .min_by_key(|(vendor, quote)| (content.items[quote.kind.index()].weapon_type != own, quote.buy_price, quote.kind, *vendor));
    let action = if let Some((vendor, quote)) = local {
        acts.push(Act::Buy { vendor, item: quote.kind, qty: 1 });
        Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }
    } else {
        let fact = fact_kind(content, FactName::VendorPrice)?;
        let destination = view.beliefs.of_kind(fact).filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)
            .filter_map(|belief| {
                let item = ItemKindId(u16::try_from(belief.fact.b).ok()?);
                let price = u32::try_from(belief.value).ok()?;
                let location = LocationId(u16::try_from(belief.fact.a).ok()?);
                if content.items.get(item.index())?.kind != ItemKind::Weapon || u64::from(price) > affordable || location == view.me.location
                    || !super::life::purchases_fit_with_item(view,content,acts.iter(),item,1) { return None; }
                route(view, content, location).map(|(next, minutes)| (content.items[item.index()].weapon_type != own, minutes, price, location, item, next))
            }).min()?;
        Action::Travel { to: destination.5 }
    };
    if group_follower(view) && matches!(action, Action::Travel { .. }) && !acts.contains(&Act::LeaveParty) { acts.push(Act::LeaveParty); }
    Some(action)
}

// Recruitment shares only the held announcement matching the actor's own live
// sign-up. Calls by different organizers keep separate time and location keys.
pub(super) fn raid_recruitment_facts(view: &AgentView<'_>, content: &Content) -> Option<Vec<FactRef>> {
    if view.me.raid.is_some() { return None; }
    view.commitments.iter().filter(|commitment| commitment.proposer == view.me.id && commitment.recipient == view.me.id
        && matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active)
        && commitment.obligations.iter().any(|obligation| obligation.player == view.me.id
            && obligation.duty == ObligationDuty::Attend && obligation.state == ObligationState::Pending))
        .filter_map(|commitment| {
            let Proposal::RaidSignup { boss } = commitment.proposal else { return None; };
            let window = commitment.window.as_ref()?;
            let at = commitment.location.as_ref()?;
            if now(view) >= window.end { return None; }
            let meeting = belief(view, content, FactName::RaidMeeting, u32::from(boss.0), view.me.id.0)
                .filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)?;
            let place = belief(view, content, FactName::RaidMeetingLocation, u32::from(boss.0), view.me.id.0)
                .filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)?;
            if i64::from(meeting.value) != i64::from(window.start.0) || place.value != i32::from(at.0) { return None; }
            Some((commitment.id, raid_call_facts(view, content, boss, *at)?))
        }).min_by_key(|(id, _)| *id).map(|(_, facts)| facts)
}

// The announcement supplies its keyed time and location facts when it resolves.
// Everything said beside those comes from the caller's held knowledge.
fn raid_call_facts(view: &AgentView<'_>, content: &Content, boss: BossId, at: LocationId) -> Option<Vec<FactRef>> {
    let mut facts=vec![FactRef {kind:fact_kind(content,FactName::RaidMeeting)?,a:u32::from(boss.0),b:view.me.id.0},FactRef {kind:fact_kind(content,FactName::RaidMeetingLocation)?,a:u32::from(boss.0),b:view.me.id.0}];
    let location=content.bosses[boss.index()].location;
    if let Some(exists)=fact_kind(content,FactName::LocationExists).and_then(|kind|view.knowledge_of(content,&FactRef {kind,a:u32::from(location.0),b:0}))
        .filter(|belief|belief.value>0&&belief.confidence.get()>=content.tuning.assumption_confidence) {facts.push(exists.fact);}
    // Where it gathers is no use to someone who cannot get there: the ways into the
    // place that the caller has walked or been told of go with the call, the shortest
    // first. A hearer whose own map has a way keeps nothing of it; anyone else holds
    // it as a thing told until they walk it.
    if let Some(kind)=fact_kind(content,FactName::Route) {
        let mut ways:Vec<_>=view.knowledge(content).filter(|belief|belief.fact.kind==kind&&belief.value>0&&belief.confidence.get()>=content.tuning.assumption_confidence
            &&(belief.fact.a==u32::from(at.0)||belief.fact.b==u32::from(at.0))).collect();
        ways.sort_by_key(|belief|(belief.value,belief.fact.a,belief.fact.b));
        facts.extend(ways.into_iter().take(usize::from(content.agent_scoring.raid_call_route_limit)).map(|belief|belief.fact));
    }
    if let Some(ways)=held_route_facts(view,content,location) {
        for way in ways {if !facts.contains(&way) {facts.push(way);}}
    }
    // A later objective needs the caller's news of earlier clears, or listeners
    // can still plan against those bosses. Unknown or uncertain falls stay unsaid.
    if let Some(kind)=fact_kind(content,FactName::BossFallen) {
        facts.extend(content.runtime.boss_order().iter().copied().take_while(|prior|*prior!=boss)
            .filter_map(|prior|view.knowledge_of(content,&FactRef {kind,a:u32::from(prior.0),b:0}))
            .filter(|held|held.value>0&&held.confidence.get()>=content.tuning.assumption_confidence)
            .map(|held|held.fact));
    }
    Some(facts)
}

pub(super) fn raid_recruit(view:&Deliberation,content:&Content,player:&PerceivedPlayer)->bool {
    use crate::instrumentation::{Stage,Reason as R};
    let refusal=if player.player==view.me.id {Some(R::NoNeed)}else if player.raid.is_some() {Some(R::AlreadyGrouped)}
        else if u16::from(player.level)<raid_level_asked(view,content)&&!view.relationships.is_friend(player.player) {Some(R::UnderLevel)}else{None};
    view.note(Stage::PartyCandidate,None,refusal.map_or(Ok(()),Err));refusal.is_none()
}

// An announced self-sign-up is a recruiting purpose even while another plan is
// selected. Planned acts and replies retain their budget priority.
pub(super) fn recruit_raid(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) {
    // Instant acts resolve in order. A call queued before these messages creates
    // the facts they tell, so local recruits need not wait for the next episode.
    let facts=raid_recruitment_facts(view,content).or_else(||acts.iter().find_map(|act|if let Act::AnnounceRaid {boss,at,..}=act {raid_call_facts(view,content,*boss,*at)}else{None}));
    let Some(facts)=facts else {return;};
    let mut players: Vec<_> = view.here.players.iter().filter(|player| raid_recruit(view, content, player)).map(|player|player.player).collect();
    players.sort();
    // Friendship permits remote contact, but supplies no remote level or availability.
    // The friend receives the call's facts and still weighs their own signup.
    let mut friends:Vec<_>=view.relationships.iter().filter(|edge|edge.friend&&!edge.dead).map(|edge|edge.player)
        .filter(|player|*player!=view.me.id&&!known_dead(view,*player)&&!view.here.players.iter().any(|seen|seen.player==*player)
            &&!facts.iter().all(|fact|super::presumes_viewer_fact(view,content,*player,fact))).collect();
    friends.sort();friends.dedup();players.extend(friends);
    for player in players {
        if acts.len() == MAX_ACTS_PER_TURN { break; }
        if acts.iter().any(|act| matches!(act, Act::Tell { to, facts: assertions, .. } if *to == player
            && assertions.iter().map(|assertion| &assertion.fact).eq(facts.iter()))) { continue; }
        acts.push(Act::Tell { to: player, facts: facts.iter().cloned().map(|fact| Assertion {cite_source:true, fact, value: None }).collect(), incidents:Vec::new(),via: None });
    }
}

/// Planned acts have priority over inbox replies and optional offers on every return path.
pub(super) fn finish_turn(view: &Deliberation, content: &Content, acts: Vec<Act>, mut action: Action) -> Turn {
    let (mut essential, offers): (Vec<_>, Vec<_>) = acts.into_iter().partition(|act| !matches!(act, Act::Propose { via: Some(_), .. } | Act::Tell { via: Some(_), .. }));
    assert!(essential.len() <= MAX_ACTS_PER_TURN, "planned act prefix exceeds shared turn budget");
    // An accepted shared episode already owns availability before this reply pass.
    // Only accepting a new episode replaces this turn's selected action with a wake.
    let relationship_reserved = view.me.romance.episode.is_some();
    let (mut joining, mut taking_work, mut relationship_busy) = (false, false, relationship_reserved);
    // Someone about to do work they took an order for goes nowhere with anyone until it is done.
    let at_work = matches!(action, Action::Make { commission: Some(_), .. });
    // These invitations replace the selected episode with waiting or group work,
    // which cannot replace the response required by an active nerve break.
    let nerve_break = view.me.nerve.collapse_until.is_some() || view.me.nerve.wandering_until.is_some();
    for message in view.inbox.iter() {
        if essential.len() == MAX_ACTS_PER_TURN { break; }
        if let MessageContent::Proposal(proposal) = &message.content {
            let group_invitation = matches!(proposal, Proposal::PartyInvite | Proposal::Meet { .. } | Proposal::Escort { .. });
            let scored=proposal_score(view,content,message,proposal).accept;
            let accept=scored&&(!group_invitation||!joining&&!relationship_busy&&!at_work&&!nerve_break)
                &&(!matches!(proposal,Proposal::Commission {..})||!relationship_busy&&!nerve_break)
                &&(!romance::shared(proposal)||!relationship_busy&&!joining&&!taking_work&&!at_work&&!nerve_break);
            view.note(crate::instrumentation::Stage::CommitmentCandidate,match proposal {Proposal::RaidSignup {boss}=>Some(*boss),_=>None},if accept {Ok(())}else{Err(if !scored {crate::instrumentation::Reason::Utility}else{crate::instrumentation::Reason::Busy})});
            if accept && group_invitation { joining = true; }
            if accept && matches!(proposal, Proposal::Commission { .. }) { taking_work = true; }
            if accept && romance::shared(proposal) { relationship_busy = true; }
            // A term in a skill not yet slotted is taken up in the slot it would be learned in.
            if accept && let Proposal::Apprenticeship { skill, .. } = proposal && let Some(Some(slot)) = super::life::slot_for(view, content, *skill) && essential.len() + 1 < MAX_ACTS_PER_TURN {
                essential.push(Act::SetSkillSlot { slot, skill: *skill });
            }
            essential.push(Act::Reply { message: message.id, accept });
        }
    }
    super::bands::acts(view,content,&mut essential);
    super::briefing::acts(view,content,&mut essential);
    super::renown::acts(view,content,&mut essential);
    equip_owned_armor(view,content,&mut essential);
    // Accepted invitations replace the selected work below. Budget that waiting
    // turn now so abandoned work releases its fee.
    let waiting=Action::Wait {minutes:1};
    let armor_action=if relationship_busy&&!relationship_reserved||joining||taking_work {&waiting} else {&action};
    fill_missing_armor(view,content,&mut essential,armor_action);
    buy_better_weapon(view,content,&mut essential,armor_action);
    let available = MAX_ACTS_PER_TURN - essential.len();
    // An invitation to a party is an offer to be found here. Whoever accepts one waits where it
    // was made, so it is not made by someone joining another party or on their way out of the place.
    let staying = !joining && !relationship_busy && !matches!(action, Action::Travel { .. });
    essential.extend(offers.into_iter().filter(|act| staying || !matches!(act, Act::Propose { proposal: Proposal::PartyInvite, .. })).take(available));
    if relationship_busy && !relationship_reserved { action = Action::Wait { minutes:1 }; }
    else if joining { action = Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }; }
    // Work just taken on is handed over as the reply is given, which this decision could
    // not yet see: the maker looks again at once instead of going on with something
    // that may outlast the order.
    else if taking_work { action = Action::Wait { minutes: 1 }; }
    if essential.len()<MAX_ACTS_PER_TURN&&let Some(treat)=field_treat(view,content,&action,&essential) {essential.push(treat);}
    if essential.len()<MAX_ACTS_PER_TURN&&let Some(moment)=view.me.whimsy.moments.iter().find(|moment|moment.can_name) {
        essential.push(Act::NameMoment {moment:moment.moment,name:format!("{}'s {}",view.me.name,moment.title).chars().take(64).collect::<String>().trim_end().to_owned()});
    }
    if essential.len()<MAX_ACTS_PER_TURN&&let Some(keepsake)=view.me.whimsy.keepsakes.iter().find(|keepsake|!keepsake.given&&view.me.whimsy.keepsakes.iter().filter(|held|held.moment!=keepsake.moment).count()>0) {
        if let Some(friend)=view.relationships.iter().find(|tie|tie.friend&&view.here.players.iter().any(|seen|seen.player==tie.player)) {
            essential.push(Act::GiveGift {gift:Gift::Keepsake {item:keepsake.item},to:friend.player});
        }
    }
    if essential.len()<MAX_ACTS_PER_TURN&&staying&&!matches!(action,Action::Picnic {..}|Action::Make {..}) {
        if let Some(food)=view.me.larder.pantry.iter().find(|held|held.qty>1&&!essential.iter().any(|act|matches!(act,Act::Consume {kind,..}|Act::ThrowTreat {kind,..} if *kind==held.kind))&&content.countryside.gifts.iter().any(|rule|rule.item==held.kind)) {
            if let Some(friend)=view.relationships.iter().filter(|tie|tie.friend&&view.here.players.iter().any(|seen|seen.player==tie.player)).min_by_key(|tie|tie.player) {
                essential.push(Act::GiveGift {gift:Gift::Food {kind:food.kind,grade:food.grade},to:friend.player});
            }
        }
    }
    super::guild_food::acts(view,content,&action,&mut essential);
    Turn { acts: essential, action:super::renown::marked_action(view,content,action) }
}

// Creature kinds are authored for the observed place; danger is the person's
// evidence that an offering may be useful now. No world population is consulted.
fn field_treat(view:&Deliberation,content:&Content,action:&Action,acts:&[Act])->Option<Act> {
    if !matches!(action,Action::Hunt {..}|Action::Explore|Action::Forage {..}|Action::Stalk {..})
        ||acts.iter().any(|act|matches!(act,Act::ThrowTreat {..})) {return None;}
    let danger=belief(view,content,FactName::ZoneDanger,u32::from(view.me.location.0),0)?;
    if danger.value<=0||danger.confidence.get()<content.tuning.assumption_confidence {return None;}
    let table=content.locations[view.me.location.index()].encounter_table?;
    content.encounter_tables[table.index()].groups.iter().filter_map(|group|{
        let taste=content.countryside.tastes.iter().find(|taste|taste.monster==group.monster)?;
        let food=view.me.larder.pantry.iter().filter(|held|held.kind==taste.loves&&held.qty>1
            &&!acts.iter().any(|act|matches!(act,Act::Consume {kind,..} if *kind==held.kind))).min_by_key(|held|(held.kind,held.grade))?;
        Some((taste.monster,food.kind,food.grade))
    }).min().map(|(monster,kind,grade)|Act::ThrowTreat {monster,kind,grade})
}

pub(super) fn finish_decision(view: &Deliberation, content: &Content, mut acts: Vec<Act>, action: Action, capture: bool, planned: bool) -> (Turn, Vec<DecisionBeliefUse>) {
    if !planned && matches!(action,Action::Rest {..}|Action::RestToHeal {..}|Action::Treat {..}) {
        prepared_recovery_acts(view,content,&mut acts,&action);
        collect_offers(view,content,&mut acts,Some(&action));
    }
    // Whoever is about to leave a safe place packs for where they are going.
    super::life::pack(view, content, &action, &mut acts);
    let mut turn = finish_turn(view, content, acts, action);
    recruit_raid(view, content, &mut turn.acts);
    // The reading asks again where the plan leads and where the frontier lies. It considers nothing
    // on the person's behalf, so none of its asking is counted as a candidate weighed.
    let used = if capture { view.uncounted(|| belief_uses(view, content, &turn.action)) } else { Vec::new() };
    (turn, used)
}

/// Whether going there or working there is what the held plan has its holder do next. Asked of
/// the view alone, with nothing already bought or said this turn.
fn plan_takes(view: &Deliberation, content: &Content, action: &Action) -> bool {
    if view.mind.intention.is_none() { return false; }
    let next = view.uncounted(|| next_action(view, content, &mut Vec::new()));
    match (next, action) {
        (Some(Action::Travel { to: planned }), Action::Travel { to }) => planned == *to,
        (Some(Action::Hunt { .. }), Action::Hunt { .. }) | (Some(Action::Explore), Action::Explore) => true,
        _ => false,
    }
}

// This is deliberately partial evidence: explicit selected risk inputs and the
// used first-hop route are covered. Uninstrumented inputs, losing targets and
// future boss phases cannot become causes just because their facts are held.
// It reads the view and the action taken and nothing of how the action was chosen,
// so a turn a person chose for themself and one chosen for them rest on the same beliefs.
fn belief_uses(view: &Deliberation, content: &Content, action: &Action) -> Vec<DecisionBeliefUse> {
    let actual = match action {
        Action::Travel { to } => *to,
        Action::Hunt { .. } | Action::Explore => view.me.location,
        _ => return Vec::new(),
    };
    let mut used = Vec::<BeliefStatus>::new();
    if let Action::Travel { to } = action
        && let Some(kind) = fact_kind(content, FactName::Route) {
        let start = u32::from(view.me.location.0);
        let target = u32::from(to.0);
        let public = view.here.routes.iter().filter(|route| route.to == *to).map(|route| i32::from(route.minutes)).min();
        if let Some(route) = view.beliefs.of_kind(kind).filter(|belief| super::routes::route_belief_is_way(content,belief.fact.a,belief.fact.b,belief.value) && belief.confidence.get() >= content.tuning.assumption_confidence)
            .filter(|belief| (belief.fact.a == start && belief.fact.b == target) || (belief.fact.a == target && belief.fact.b == start))
            .min_by_key(|belief| (belief.value, belief.fact.a, belief.fact.b))
            && public.is_none_or(|minutes| route.value < minutes) { used.push(route); }
    }
    if let Some(intention) = &view.mind.intention && plan_takes(view, content, action) {
        for weighted in &content.methods[intention.method.index()].considerations {
            let consideration = &content.considerations[weighted.consideration.index()];
            let selected = match content.runtime.input(consideration.id) {
                Input::BelievedTrainingDangerMinusRiskTolerance => training_zone(view, content),
                Input::BelievedFrontierDangerMinusRiskTolerance => frontier(view, content),
                Input::BelievedZoneDangerMinusRiskTolerance => hunting_zone(view, content, false),
                Input::BelievedZoneDanger => match &consideration.argument {
                    Some(ConsiderationArgument::Location(id)) => Some(*id),
                    None => hunting_zone(view, content, false),
                    _ => None,
                },
                _ => None,
            };
            if selected != Some(actual) { continue; }
            if let Some(danger) = belief_status(view, content, FactName::ZoneDanger, u32::from(actual.0), 0)
                .filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence) { used.push(danger); }
            else if content.runtime.input(consideration.id) == Input::BelievedFrontierDangerMinusRiskTolerance
                && let Some(baseline) = content.locations.iter().filter(|location| !location.safe)
                    .filter_map(|location| belief_status(view, content, FactName::ZoneDanger, u32::from(location.id.0), 0))
                    .filter(|belief| belief.value > 0 && belief.confidence.get() >= content.tuning.assumption_confidence)
                    .min_by_key(|belief| (belief.value, belief.fact.a)) { used.push(baseline); }
        }
    }
    used.sort_by_key(|belief| (belief.fact.kind, belief.fact.a, belief.fact.b));
    used.dedup_by_key(|belief| (belief.fact.kind, belief.fact.a, belief.fact.b));
    used.into_iter().take(MAX_DECISION_BELIEF_USES).map(|belief| DecisionBeliefUse { decision_maker: view.me.id, fact: belief.fact.clone(), value: belief.value }).collect()
}

/// The beliefs a turn rests on, for whoever chose it: the same reading a person's own decision is
/// given, made of the view they were shown and the action they took.
pub fn belief_uses_view(view: &AgentView<'_>, content: &Content, turn: &Turn) -> Vec<DecisionBeliefUse> {
    belief_uses(&Deliberation::new(view, content), content, &turn.action)
}

/// All decisions, including social initiatives and recovery, use controller verbs.
pub fn decide_view(view: &AgentView<'_>, content: &Content) -> Turn {
    let view = &Deliberation::new(view, content);
    decide_internal(view, content, false).0
}

/// Companion evidence leaves the selected turn unchanged and excludes future steps.
pub fn decide_with_evidence_view(view: &AgentView<'_>, content: &Content) -> (Turn, Vec<DecisionBeliefUse>) {
    let view = &Deliberation::new(view, content);
    decide_internal(view, content, true)
}

pub fn decide_counted_view(view:&AgentView<'_>,content:&Content,diagnostics:&crate::instrumentation::DecisionTallies)->(Turn,Vec<DecisionBeliefUse>) {decide_internal(&Deliberation::counted(view,content,Some(diagnostics)),content,true)}

#[cfg(test)]
mod raid_preparation_tests {
    use super::*;
    use super::super::fixtures::{decide, infirmary, review, view, hurt, zone_belief, subjective};
    use a2_content::{BossDef, GoalDef, LocationKind, FactKindDef, FactType};

    fn company() -> GroupStatus {
        GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(PlayerId(1)),members:vec![PlayerId(0),PlayerId(1)],purse:0,dues:0,owed:0,loot:a2_base::GroupLoot::ByTurn,address:LocationId(0),loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:1,capacity:12,prestige:12000,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:Vec::new(),halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Member,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}}
    }

    fn preparing_raid() -> (Content, Observation) {
        let mut content = infirmary();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        content.tuning.obligation_base = 500;
        content.locations[1].safe = true;
        content.locations[1].kind = LocationKind::Town;
        content.bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(2),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:8,raid_min_size:1});
        content.goals.push(GoalDef {id:GoalKindId(1),name:"clear-boss".into(),complete:"boss-defeated".into(),abandon_after_failures:3,abandon_if:Vec::new(),methods:Vec::new()});
        let mut clear = actor.mind.goals[0].clone();
        clear.kind = GoalKindId(1);
        clear.priority = 1000;
        actor.mind.goals.push(clear);
        actor.me.level = 12;
        actor.me.group = Some(company());
        actor.mind.intention.as_mut().unwrap().utility = 800;
        actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Travel {to:LocationId(1)})].into();
        actor.me.raid = Some(RaidStatus {id:RaidId(0),boss:BossId(0),leader:PlayerId(1),members:vec![actor.me.id,PlayerId(1)],next_action:Some(Action::RestToHeal {hours:6})});
        actor.here.players.push(PerceivedPlayer {player:PlayerId(1),group:Some(GroupId(0)),rank:Some(GuildRank::Leader),spouse:None,mark:Mark::Clear,gender:a2_base::Gender::Man,age:20,nerve_band:0,asked_turnback:false,level:12,weapon:None,missing_parts:Vec::new(),party:None,raid:Some(RaidId(0)),hurt:Hurt {open:1,dressing:1,..Hurt::default()}});
        actor.here.inn.as_mut().unwrap().fee = 10;
        (content, actor)
    }

    #[test]
    fn a_healthy_guild_raider_values_bounded_visible_preparation_before_known_travel() {
        let (content, mut actor) = preparing_raid();
        let healing = decide(&actor, &content);
        assert!(!healing.acts.contains(&Act::LeaveParty), "the accepted boss objective survives the leader's bounded healing: {:?}", healing.acts);
        assert!(matches!(healing.action, Action::Wait {..}));
        actor.me.raid.as_mut().unwrap().next_action = Some(Action::Travel {to:LocationId(2)});
        assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty), "a route already known still advances the objective");
        actor.mind.intention.as_mut().unwrap().utility = 3000;
        actor.me.raid.as_mut().unwrap().next_action = Some(Action::RestToHeal {hours:6});
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty), "a stronger private alternative can still win");
    }

    #[test]
    fn a_raider_waits_out_the_leaders_cooking_but_not_other_work_at_the_stove() {
        let (mut content, mut actor) = preparing_raid();
        let mut cooking = vec![];
        for station in [a2_content::Station::Kitchen, a2_content::Station::Campfire, a2_content::Station::Forge] {
            let recipe = super::super::fixtures::recipe(&mut content, a2_content::Made::Part(a2_base::Part::Fittings), 0);
            content.recipes[recipe.index()].station = station;
            cooking.push(recipe);
        }
        actor.me.raid.as_mut().unwrap().next_action = Some(Action::Make {recipe: cooking[0], item: None, patient: None, commission: None});
        assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty), "the company waits for the leader's meal at the kitchen");
        actor.me.raid.as_mut().unwrap().next_action = Some(Action::Make {recipe: cooking[1], item: None, patient: None, commission: None});
        assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty), "and at a campfire");
        actor.me.raid.as_mut().unwrap().next_action = Some(Action::Make {recipe: cooking[2], item: None, patient: None, commission: None});
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty), "smithing is not a meal");
        actor.me.raid.as_mut().unwrap().next_action = Some(Action::Make {recipe: cooking[0], item: None, patient: None, commission: None});
        actor.mind.intention.as_mut().unwrap().utility = 3000;
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty), "a stronger private alternative can still win");
        actor.mind.intention.as_mut().unwrap().utility = 800;
        actor.here.players.clear();
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty), "a leader who is elsewhere is not being waited for");
    }

    #[test]
    fn shared_preparation_does_not_manufacture_a_route_or_override_a_treatment_plan() {
        let (content, actor) = preparing_raid();
        let mut unknown = actor.clone();
        unknown.here.routes.retain(|way| way.to != LocationId(2));
        unknown.beliefs.retain(|belief| belief.fact.a != 2);
        assert!(!decide(&unknown, &content).acts.contains(&Act::LeaveParty), "membership names the preparation objective without supplying a route");
        unknown.me.raid.as_mut().unwrap().next_action = Some(Action::Travel {to:LocationId(2)});
        assert!(decide(&unknown, &content).acts.contains(&Act::LeaveParty), "an unknown journey still supplies no verified route progress");
        let mut treating = actor;
        treating.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Treat {patient:PlayerId(2),care:Care::Own})].into();
        assert!(decide(&treating, &content).acts.contains(&Act::LeaveParty), "an explicit care plan keeps its existing opportunity cost");
    }

    #[test]
    fn cohesion_supports_useful_guild_preparation_but_does_not_require_unrelated_leisure_or_care_abandonment() {
        let (mut content,mut actor)=preparing_raid();
        actor.mind.intention.as_mut().unwrap().utility=2500;
        assert!(decide(&actor,&content).acts.contains(&Act::LeaveParty));
        super::super::cohesion::tests::attached(&mut actor,&mut content);
        assert!(!decide(&actor,&content).acts.contains(&Act::LeaveParty));
        let held=subjective(&actor,&mut content);
        let projected=held.clone().into_observation();
        assert_eq!(decide_view(&held,&content),decide_view(&AgentView::from_observation(&projected),&content));
        actor.me.raid.as_mut().unwrap().next_action=Some(Action::Relax {hours:2,pastime:PastimeId(0)});
        assert!(decide(&actor,&content).acts.contains(&Act::LeaveParty));
        actor.me.raid.as_mut().unwrap().next_action=Some(Action::RestToHeal {hours:6});
        actor.mind.intention.as_mut().unwrap().steps=[BoundStep::Action(Action::Treat {patient:PlayerId(2),care:Care::Own})].into();
        assert!(decide(&actor,&content).acts.contains(&Act::LeaveParty));
        actor.mind.intention.as_mut().unwrap().steps=[BoundStep::Action(Action::Travel {to:LocationId(1)})].into();
        actor.me.group.as_mut().unwrap().members=vec![actor.me.id];
        assert!(decide(&actor,&content).acts.contains(&Act::LeaveParty));
        actor.me.group.as_mut().unwrap().members.push(PlayerId(1));
        actor.me.raid.as_mut().unwrap().next_action=Some(Action::Travel {to:LocationId(2)});
        actor.me.hp=1;
        assert!(decide(&actor,&content).acts.contains(&Act::LeaveParty),"mandatory recovery retains its own departure choice");
        actor.me.hp=actor.me.hp_max;
        actor.me.raid.as_mut().unwrap().next_action=Some(Action::RestToHeal {hours:6});
        content.tuning.obligation_base=5000;
        let window=Window {start:SimTime::ZERO,end:SimTime(60)};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(1),recipient:actor.me.id,proposal:Proposal::GuildOrder {at:LocationId(1),window:window.clone()},state:CommitmentState::Accepted,offered_items:Vec::new(),location:Some(LocationId(1)),window:Some(window),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}]});
        assert!(decide(&actor,&content).acts.contains(&Act::LeaveParty),"cohesion cannot conceal an accepted conflicting deadline");
    }

    #[test]
    fn raid_preparation_needs_visible_need_an_affordable_bed_and_an_authored_duration() {
        let (content, actor) = preparing_raid();
        for refusal in ["unseen", "whole", "undressed", "bleeding", "unset", "infection", "unaffordable", "no-bed", "unsafe", "too-long", "too-short", "under-level", "ordinary-party"] {
            let mut own = actor.clone();
            let mut pack = content.clone();
            match refusal {
                "unseen" => own.here.players.clear(),
                "whole" => own.here.players[0].hurt = Hurt::default(),
                "undressed" => own.here.players[0].hurt.dressing = 0,
                "bleeding" => own.here.players[0].hurt.bleeding = true,
                "unset" => own.here.players[0].hurt.unset = true,
                "infection" => own.here.players[0].hurt.infection = 1,
                "unaffordable" => own.here.inn.as_mut().unwrap().fee = own.me.col + 1,
                "no-bed" => own.here.inn = None,
                "unsafe" => pack.locations[0].safe = false,
                "too-long" => own.me.raid.as_mut().unwrap().next_action = Some(Action::RestToHeal {hours:7}),
                "too-short" => own.me.raid.as_mut().unwrap().next_action = Some(Action::RestToHeal {hours:3}),
                "under-level" => own.me.level = 7,
                "ordinary-party" => {own.me.raid = None; own.me.party = Some(PartyStatus {id:PartyId(0),suspended:false,leader:PlayerId(1),members:vec![own.me.id,PlayerId(1)],next_action:Some(Action::RestToHeal {hours:6})});},
                _ => unreachable!(),
            }
            assert!(decide(&own, &pack).acts.contains(&Act::LeaveParty), "{refusal}");
        }
    }

    #[test]
    fn preparation_keeps_a_live_objective_held_relationships_and_accepted_cash_reserves() {
        let (mut content, actor) = preparing_raid();
        let kind = FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:kind,name:"boss-fallen".into(),args:vec![FactType::Boss],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:0,cap:256});
        let mut fallen = actor.clone();
        let mut held = zone_belief(0, 1);
        held.fact.kind = kind;
        fallen.beliefs.push(held);
        assert!(decide(&fallen, &content).acts.contains(&Act::LeaveParty), "a boss believed defeated supplies no preparation purpose");
        let mut distrust = actor.clone();
        distrust.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),player:PlayerId(1),affinity:-100,trust:0,respect:0,familiarity:Permille::ONE,friend:false,seen:None,dead:false,occupation:None,fights:0,memories:Vec::new()});
        assert!(decide(&distrust, &content).acts.contains(&Act::LeaveParty), "the objective does not override an unwilling relationship");
        let mut paying = actor;
        let window = Window {start:SimTime(1000),end:SimTime(2000)};
        paying.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:paying.me.id,recipient:PlayerId(2),proposal:Proposal::Pay {amount:91,at:paying.me.location,window:window.clone()},state:CommitmentState::Accepted,offered_items:Vec::new(),location:Some(paying.me.location),window:Some(window),obligations:vec![ObligationStatus {player:paying.me.id,duty:ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:91}]}},state:ObligationState::Pending}]});
        assert!(decide(&paying, &content).acts.contains(&Act::LeaveParty), "the bed cannot spend money already accepted for another payment");
    }

    #[test]
    fn a_raider_keeps_personal_care_strain_and_accepted_appointments_ahead_of_preparation() {
        let (content, actor) = preparing_raid();
        let mut treatment = actor.clone();
        treatment.me.injuries = vec![hurt(2, Some("fracture"), true, false)];
        treatment.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Treat {patient:treatment.me.id,care:Care::Own})].into();
        assert!(decide(&treatment, &content).acts.contains(&Act::LeaveParty), "personal treatment stays available");
        let mut strained = actor.clone();
        strained.me.stress = 85;
        strained.me.stress_shaken = 60;
        assert!(decide(&strained, &content).acts.contains(&Act::LeaveParty), "strained members keep their independent recovery choice");
        let mut meeting = actor.clone();
        let start = SimTime::ZERO.plus_minutes(20);
        let window = Window {start,end:start.plus_minutes(80)};
        meeting.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:meeting.me.id,recipient:PlayerId(2),proposal:Proposal::Meet {at:LocationId(1),window:window.clone()},state:CommitmentState::Accepted,offered_items:Vec::new(),location:Some(LocationId(1)),window:Some(window),obligations:vec![ObligationStatus {player:meeting.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}]});
        let mut obliged = content.clone();
        obliged.tuning.obligation_base = 2000;
        assert!(decide(&meeting, &obliged).acts.contains(&Act::LeaveParty), "an accepted appointment keeps its leave-by horizon");
    }

    #[test]
    fn shared_travel_toward_an_accepted_appointment_keeps_the_group_but_detours_and_waiting_do_not() {
        for in_raid in [true,false] {
            for guild_order in [true,false] {
                let (mut content,mut actor)=preparing_raid();
                content.tuning.obligation_base=2000;
                content.locations[2].safe=true;
                let mut detour=content.locations[0].clone();detour.id=LocationId(3);detour.name="detour".into();content.locations.push(detour);
                actor.mind.intention.as_mut().unwrap().steps=[BoundStep::Action(Action::Travel {to:LocationId(2)})].into();
                actor.mind.intention.as_mut().unwrap().utility=0;
                actor.here.routes=vec![RouteStatus {fee:0,to:LocationId(1),minutes:20},RouteStatus {fee:0,to:LocationId(3),minutes:20}];
                actor.map.ways=vec![MapWay {from:LocationId(1),to:LocationId(2),minutes:20,open:true}];
                let shared=Action::Travel {to:LocationId(1)};
                if in_raid {actor.me.raid.as_mut().unwrap().next_action=Some(shared.clone());}
                else {
                    actor.me.raid=None;
                    actor.me.party=Some(PartyStatus {id:PartyId(0),suspended:false,leader:PlayerId(1),members:vec![actor.me.id,PlayerId(1)],next_action:Some(shared.clone())});
                }
                assert!(!decide(&actor,&content).acts.contains(&Act::LeaveParty),"the known shared hop is otherwise compatible");
                let start=now(&subjective(&actor,&mut content)).plus_minutes(40);
                let window=Window {start,end:start.plus_minutes(80)};
                let proposal=if guild_order {Proposal::GuildOrder {at:LocationId(2),window:window.clone()}}
                    else {Proposal::Meet {at:LocationId(2),window:window.clone()}};
                actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(1),recipient:actor.me.id,proposal,state:CommitmentState::Accepted,
                    offered_items:Vec::new(),location:Some(LocationId(2)),window:Some(window),obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}]});
                let following=decide(&actor,&content);
                assert!(!following.acts.contains(&Act::LeaveParty),"the first hop toward the accepted appointment fulfills part of its route: raid={in_raid}, guild-order={guild_order}");
                assert!(matches!(following.action,Action::Wait {..}),"the follower still takes the shared journey");
                for unrelated in [Action::Travel {to:LocationId(3)},Action::Wait {minutes:20}] {
                    if in_raid {actor.me.raid.as_mut().unwrap().next_action=Some(unrelated.clone());}
                    else {actor.me.party.as_mut().unwrap().next_action=Some(unrelated.clone());}
                    let leaving=decide(&actor,&content);
                    assert!(leaving.acts.contains(&Act::LeaveParty),"a detour or pause still consumes the appointment's leave-by horizon: {unrelated:?}");
                    assert_eq!(leaving.action,shared);
                }
            }
        }
    }
}

pub(super) fn decide_internal(view: &Deliberation, content: &Content, capture: bool) -> (Turn, Vec<DecisionBeliefUse>) {
    let mut acts = Vec::new();
    let policy = policy(view, content);
    if policy != view.me.policy { acts.push(Act::SetPolicy { policy }); }
    if leaves_group(view, content) { acts.push(Act::LeaveParty); }
    withdraw_signups_served_by_own_raid(view, &mut acts);
    if let Some(career) = &view.mind.career
        && let Some(skill) = content.careers[career.index()].slot.filter(|id| !content.is_retired(*id))
        && let Some(slot) = skill_slot(view, skill) {
        acts.push(Act::SetSkillSlot { slot, skill });
    }
    equip_owned_weapon(view, content, &mut acts);
    let needs_rest = needs_recovery(view, content)
        || (acts.contains(&Act::LeaveParty) && planned_combat_recovery_needed(view, content));
    // Recovery takes the episode, while meals and carried remedies still happen in passing.
    let passing_upkeep = needs_rest || view.me.nerve.collapse_until.is_some() || view.me.nerve.wandering_until.is_some();
    if let Some(action) = mandatory_nerve_response(view, content, &mut acts) {
        if passing_upkeep {super::life::upkeep_reserving(view,content,&mut acts,&action);}
        return finish_decision(view, content, acts, action, capture, false);
    }
    // A bleed, an infection or an open wound comes before the rest of the day.
    if let Some(action) = super::life::tend_urgently(view, content, &mut acts) {
        super::life::upkeep_reserving(view,content,&mut acts,&action);
        return finish_decision(view, content, acts, action, capture, false);
    }
    if passing_upkeep { let _ = super::life::upkeep(view, content, &mut acts, false); }
    if !health_emergency(view, content) && let Some(action) = replace_weapon(view, content, &mut acts) {
        return finish_decision(view, content, acts, action, capture, false);
    }
    if group_follower(view) && !acts.contains(&Act::LeaveParty) {
        // A follower cannot cook on the company's time, so one whose meal is long gone, in a place with a fire, leaves it to eat.
        if view.me.raid.is_none() && content.locations[view.me.location.index()].safe && !health_emergency(view, content) {
            let mut leaving = acts.clone();
            leaving.push(Act::LeaveParty);
            if let Some(action) = super::life::cook_first(view, content, &mut leaving) { return finish_decision(view, content, leaving, action, capture, false); }
        }
        // Someone who follows still sees to themself in passing, and does what their own plan
        // has them do where they stand before it next takes them anywhere: a purchase or an
        // offer waits on nobody. Where they go is the leader's to say.
        if !passing_upkeep { let _ = super::life::upkeep(view, content, &mut acts, false); }
        let mut own = Vec::new();
        let _ = next_action(view, content, &mut own);
        let room = MAX_ACTS_PER_TURN.saturating_sub(acts.len());
        acts.extend(own.into_iter().take(room));
        return finish_decision(view, content, acts, Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }, capture, false);
    }
    if emergency(view, content) || needs_rest {
        // Whoever is hungry and can cook does it first: the rest comes after a meal.
        if !health_emergency(view, content) && let Some(action) = super::life::cook_first(view, content, &mut acts) { return finish_decision(view, content, acts, action, capture, false); }
        let action = if content.locations[view.me.location.index()].safe
            && view.here.inn.as_ref().is_some_and(|quote| fund_inn(view, content, &mut acts, quote.fee)) {
            if view.me.party.is_some() && view.failures.contains(&Failure::InsufficientCol) && !acts.contains(&Act::LeaveParty) {
                if acts.len() == MAX_ACTS_PER_TURN { return finish_decision(view, content, acts, Action::Wait { minutes: content.tuning.max_episode_minutes }, capture, false); }
                acts.push(Act::LeaveParty);
            }
            let hours = u8::try_from(mul_div(i64::from(content.tuning.max_episode_minutes), 1, i64::from(MINUTES_PER_HOUR))).expect("rest hours fit").clamp(1, 6);
            if bed_rest_wanted(view, content, hours) { Action::RestToHeal { hours } } else { Action::Rest { hours } }
        } else {
            let destination = safe_town(view, content, false).filter(|location| *location != view.me.location);
            destination.and_then(|target| route(view, content, target)).map_or(Action::Wait { minutes: content.tuning.max_episode_minutes }, |(to, _)| Action::Travel { to })
        };
        return finish_decision(view, content, acts, action, capture, false);
    }
    let alternative = view.mind.intention.as_ref().map_or(0, |i| i.utility);
    let mut due: Vec<_> = view.commitments.iter().filter(|c| matches!(c.state, CommitmentState::Accepted | CommitmentState::Active))
        .filter(|c| !signup_served_by_own_raid(view, c))
        .map(|c| (c, obligation_score(view, content, c, alternative))).filter(|(_, score)| score.due).collect();
    // Work taken on with the customer's piece and materials already in hand is done first,
    // whatever else the day had in it: it is no longer a meeting to be weighed, and a
    // meeting kept in the same hours is kept by being there once the work is done.
    let in_hand: Vec<CommitmentId> = due.iter().filter(|(c, _)| commission_work(view, content, c).is_some()).map(|(c, _)| c.id).collect();
    due.sort_by_key(|(c, score)| (!in_hand.contains(&c.id), std::cmp::Reverse(score.keep), c.id));
    for (commitment, score) in due {
        view.note(crate::instrumentation::Stage::CommitmentDue,match commitment.proposal {Proposal::RaidSignup {boss}=>Some(boss),_=>None},if score.keep>=score.alternative||in_hand.contains(&commitment.id) {Ok(())}else{Err(crate::instrumentation::Reason::Utility)});
        // Whether the signers the person can see are what keeps their name on a call.
        let visible = super::roster::kept_by(view, content, commitment);
        if let (Proposal::RaidSignup { boss }, true) = (&commitment.proposal, visible != 0) {
            let tipped = score.keep >= score.alternative && score.keep - visible < score.alternative;
            view.note(crate::instrumentation::Stage::RosterWeighed, Some(*boss), if tipped { Ok(()) } else { Err(crate::instrumentation::Reason::Utility) });
        }
        if score.keep >= score.alternative || in_hand.contains(&commitment.id) {
            if let Some(action) = attend(view, content, commitment.id) {
                return finish_attending(view, content, acts, commitment.id, action, capture, false);
            }
        } else if romance::shared(&commitment.proposal) || commitment.window.as_ref().is_some_and(|w| now(view) < w.start) {
            acts.push(Act::Withdraw { commitment: commitment.id });
        }
    }
    if let Some(action) = tend_body(view, content) { return finish_decision(view, content, acts, action, capture, false); }
    if let Some(action) = maintain_weapon(view, content, &mut acts) { return finish_decision(view, content, acts, action, capture, false); }
    if let Some(action) = super::life::upkeep(view, content, &mut acts, true) { return finish_decision(view, content, acts, action, capture, false); }
    if let Some(quest) = view.me.quests.iter().filter(|quest| quest.accepted && !quest.completed && quest_ready(view, content, quest))
        .filter_map(|quest| route(view, content, quest.location).map(|(_, minutes)| (minutes, quest.quest, quest.location))).min() {
        if quest.2 == view.me.location {
            acts.push(Act::TurnIn { quest: quest.1 });
            return finish_decision(view, content, acts, Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }, capture, false);
        }
        else if let Some((to, _)) = route(view, content, quest.2) { return finish_decision(view, content, acts, Action::Travel { to }, capture, false); }
    }
    let mut attendance = None;
    let planned = next_action_with_attendance(view, content, &mut acts, &mut attendance);
    let action = planned.clone().unwrap_or_else(|| tavern_attendance(view, content)
        .map_or(Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }, |(_, action)| action));
    collect_offers(view,content,&mut acts,None);
    if let Some(id) = attendance {
        return finish_attending(view, content, acts, id, action, capture, true);
    }
    finish_decision(view, content, acts, action, capture, planned.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{review,review_with_cause,decide,subjective,pack,view,zone_belief,infirmary,hurt,tempering,forge,recipe};

    #[test]
    fn signup_departure_rest_sizes_sleep_and_preserves_travel_slack() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        content.tuning.travel_fatigue = 60;
        content.tuning.rest_fatigue_per_hour = 100;
        actor.me.fatigue = 680;
        actor.here.inn.as_mut().unwrap().fee = 40;
        let route_here = &mut actor.here.routes[0];
        route_here.fee = 30;
        let id = CommitmentId(0);
        actor.commitments.push(CommitmentStatus { id, proposer: PlayerId(1), recipient: PlayerId(1), proposal: Proposal::RaidSignup { boss: BossId(0) },
            state: CommitmentState::Accepted, obligations: vec![ObligationStatus { player: actor.me.id, duty: ObligationDuty::Attend, state: ObligationState::Pending }],
            offered_items: vec![], window: Some(Window { start: SimTime(141), end: SimTime(210) }), location: Some(LocationId(1)) });
        let travel = Action::Travel { to: LocationId(1) };
        let check = |actor: &Observation, content: &mut Content| {
            let held = subjective(actor, content);
            signup_departure_rest(&Deliberation::new(&held, content), content, &[], id, &travel)
        };
        assert_eq!(check(&actor, &mut content), Some(Action::Rest { hours: 1 }));
        actor.me.fatigue = 681;
        assert_eq!(check(&actor, &mut content), Some(Action::Rest { hours: 2 }));
        actor.commitments[0].window.as_mut().unwrap().start = SimTime(140);
        assert_eq!(check(&actor, &mut content), Some(Action::Rest { hours: 1 }));
        actor.commitments[0].window.as_mut().unwrap().start = SimTime(80);
        assert_eq!(check(&actor, &mut content), None);
        actor.commitments[0].window.as_mut().unwrap().start = SimTime(141);
        actor.me.col = 69;
        assert_eq!(check(&actor, &mut content), None);
        actor.me.col = 100;
        actor.commitments[0].state = CommitmentState::Proposed;
        assert_eq!(check(&actor, &mut content), None);
    }
    use a2_base::fixed::Curve;
    use a2_content::*;

    #[test]
    fn exploration_episode_horizons_use_the_current_places_authored_duration() {
        let mut content = pack();
        content.tuning.explore_minutes = 120;
        content.tuning.dungeon_explore_minutes = 60;
        let mut actor = view();
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        let held = subjective(&actor, &mut content);
        assert_eq!(action_minutes(&Deliberation::new(&held, &content), &content, &Action::Explore), 120);
        content.locations[1].kind = LocationKind::Labyrinth;
        let held = subjective(&actor, &mut content);
        assert_eq!(action_minutes(&Deliberation::new(&held, &content), &content, &Action::Explore), 60);
    }
    #[test]
    fn authored_social_episode_horizons_use_each_verbs_duration() {
        let mut content=pack();
        for (name,minutes) in [(VerbName::Confide,30),(VerbName::KeepWake,45)] {
            let id=VerbId(u16::try_from(content.verbs.len()).unwrap());
            content.verbs.push(VerbDef {id,name:name.name().into(),kind:VerbKind::Action,resolver:name.name().into(),describe:String::new(),min_minutes:1,max_minutes:minutes,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        }
        let actor=view();let held=subjective(&actor,&mut content);
        let view=Deliberation::new(&held,&content);
        assert_eq!(action_minutes(&view,&content,&Action::Confide {to:PlayerId(1)}),30);
        assert_eq!(action_minutes(&view,&content,&Action::KeepWake {dead:PlayerId(1)}),45);
    }

    #[test]
    fn packed_broken_weapon_share_changes_effective_attack() {
        let mut content = pack();
        let kind = ItemKindId(0);
        content.items.push(ItemKindDef {id:kind,name:"blade".into(),kind:ItemKind::Weapon,rarity:ItemRarity::Common,attack:20,defense:0,per_plus:4,max_plus:1,durability:100,heal:0,buy_price:0,sell_price:0,weapon_type:None,armor_slot:None});
        assert_eq!(weapon_attack(&content, kind, 1, 0), 12);
        content.agent_scoring.broken_weapon_attack_share = 250;
        assert_eq!(weapon_attack(&content, kind, 1, 0), 6);
        assert_eq!(weapon_attack(&content, kind, 1, 100), 24);
    }

    #[test]
    fn packed_storylet_limit_changes_optional_offers_within_the_turn_budget() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        content.storylets.push(StoryletDef {id:StoryletId(0),name:"offer".into(),roles:vec![],requires:vec![],considerations:vec![],verb:None,offer:Some(OfferKind::AnnounceRaid),window_minutes:120,quantity:0,price_multiplier:1000,base_price:0,weight:1000,cooldown_minutes:0,present:String::new()});
        actor.opportunities = (1..=3).map(|to| Opportunity {storylet:StoryletId(0),description:String::new(),cast:vec![PlayerId(to)],act:Act::Tell {to:PlayerId(to),facts:vec![Assertion {cite_source:true,fact:FactRef {kind:FactKindId(0),a:0,b:0},value:None}],incidents:Vec::new(),via:Some(StoryletId(0))}}).collect();
        for (limit, expected) in [(2, 2), (1, 1), (0, 0)] {
            content.agent_scoring.storylet_offer_limit = limit;
            let held = subjective(&actor, &mut content);
            let mut acts = Vec::new();
            collect_offers(&Deliberation::new(&held, &content), &content, &mut acts, None);
            assert_eq!(acts.len(), expected);
        }
    }

    #[test]
    fn packed_raid_route_limit_keeps_the_announcement_and_shortest_routes() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let kind = FactKindId(2);
        actor.here.routes.clear();
        actor.map.ways.clear();
        actor.beliefs.clear();
        for (to, minutes) in [(2, 50), (3, 40), (4, 30), (5, 20), (6, 10)] {
            actor.beliefs.push(BeliefStatus { fact: FactRef { kind, a: 0, b: to }, value: minutes, ..zone_belief(0, 0) });
        }
        for (limit, destinations) in [(4, vec![6, 5, 4, 3, 2]), (1, vec![6, 2]), (0, vec![2])] {
            content.agent_scoring.raid_call_route_limit = limit;
            let held = subjective(&actor, &mut content);
            let facts = raid_call_facts(&held, &content, BossId(0), LocationId(0)).unwrap();
            assert_eq!(facts[..2], [FactRef { kind: FactKindId(3), a: 0, b: actor.me.id.0 }, FactRef { kind: FactKindId(4), a: 0, b: actor.me.id.0 }]);
            assert_eq!(facts.iter().filter(|fact| fact.kind == kind).map(|fact| fact.b).collect::<Vec<_>>(), destinations);
        }
    }

    #[test]
    fn a_raid_call_carries_the_callers_way_to_the_boss_room() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let route = FactKindId(2);
        actor.here.routes.clear();
        actor.map.ways.clear();
        actor.beliefs.clear();
        actor.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(0), a: 2, b: 0 }, value: 1, ..zone_belief(0, 0) });
        for (from, to) in [(0, 1), (1, 2)] {
            actor.beliefs.push(BeliefStatus { fact: FactRef { kind: route, a: from, b: to }, value: 10, ..zone_belief(0, 0) });
        }
        let held = subjective(&actor, &mut content);
        let facts = raid_call_facts(&held, &content, BossId(0), LocationId(0)).unwrap();
        let ways: Vec<_> = facts.iter().filter(|fact| fact.kind == route).map(|fact| (fact.a, fact.b)).collect();
        assert_eq!(ways, vec![(0, 1), (1, 2)], "the hop into the room does not touch the meeting place and still goes with the call");
    }

    #[test]
    fn raid_calls_include_only_confident_held_news_of_prior_clears() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let fallen = FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:fallen,name:"boss-fallen".into(),args:vec![FactType::Boss],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:100,cap:16});
        for id in 1..=5 {
            let mut boss = content.bosses[0].clone();
            boss.id = BossId(id);
            boss.name = format!("boss-{id}");
            boss.field = id != 2;
            content.bosses.push(boss);
        }
        let clear = |id| FactRef {kind:fallen,a:id,b:0};
        for (id, value, confidence) in [(1, 1, 1000), (2, 1, 1000), (3, 1, i32::from(content.tuning.assumption_confidence)-1), (4, 0, 1000)] {
            actor.beliefs.push(BeliefStatus {retained_confidence:Permille::new(confidence),evidence:Default::default(),fact:clear(id),value,confidence:Permille::new(confidence),..zone_belief(0,0)});
        }
        let held = subjective(&actor, &mut content);
        let facts = raid_call_facts(&held, &content, BossId(0), LocationId(0)).unwrap();
        assert_eq!(facts.iter().filter(|fact|fact.kind==fallen).cloned().collect::<Vec<_>>(), vec![clear(1)], "a later, uncertain, standing or unknown boss cannot supply progress news");

        actor.beliefs.iter_mut().find(|belief|belief.fact==clear(3)).unwrap().confidence=Permille::new(i32::from(content.tuning.assumption_confidence));
        let held = subjective(&actor, &mut content);
        let facts = raid_call_facts(&held, &content, BossId(0), LocationId(0)).unwrap();
        assert_eq!(facts.iter().filter(|fact|fact.kind==fallen).cloned().collect::<Vec<_>>(), vec![clear(1),clear(3)]);
    }

    #[test]
    fn a_queued_raid_call_tells_held_progress_without_asserting_new_knowledge() {
        let (mut content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let fallen = FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:fallen,name:"boss-fallen".into(),args:vec![FactType::Boss],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:100,cap:16});
        let mut predecessor=content.bosses[0].clone();predecessor.id=BossId(1);predecessor.field=true;content.bosses.push(predecessor);
        let clear=FactRef {kind:fallen,a:1,b:0};
        actor.beliefs.push(BeliefStatus {fact:clear.clone(),value:1,..zone_belief(0,0)});
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None,asked_turnback:false,nerve_band:0,hurt:Default::default(),player:PlayerId(1),level:8,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
        let call=Act::AnnounceRaid {boss:BossId(0),at:actor.me.location,window:Window {start:SimTime(60),end:SimTime(360)}};
        let held=subjective(&actor,&mut content);
        let turn=finish_decision(&Deliberation::new(&held,&content),&content,vec![call.clone()],Action::Wait {minutes:60},false,true).0;
        assert_eq!(turn.acts[0],call);
        assert!(turn.acts.iter().any(|act|matches!(act,Act::Tell {to:PlayerId(1),facts,incidents:_,via:None} if facts.iter().any(|assertion|assertion.fact==clear&&assertion.value.is_none()))));
        assert_eq!(actor.beliefs.iter().find(|belief|belief.fact==clear).unwrap().source,BeliefSource::Observed);
    }

    fn raid_caller_with_remote_company_friend() -> (Content, Observation) {
        let (content, mut actor) = crate::agent::fixtures::raid_planning_fixture();
        let friend = PlayerId(32);
        actor.me.group = Some(GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(actor.me.id),members:vec![actor.me.id,friend],purse:0,dues:0,owed:0,loot:a2_base::GroupLoot::ByTurn,address:actor.me.location,loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:0,capacity:6,prestige:0,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:Vec::new(),halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Leader,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:friend,affinity:249,trust:83,respect:0,familiarity:Permille::ONE,friend:true,memories:Vec::new(),seen:Some(Sighting {at:LocationId(1),time:SimTime::ZERO}),dead:false,occupation:None});
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:actor.me.id,proposal:Proposal::RaidSignup {boss:BossId(0)},state:CommitmentState::Accepted,obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}],offered_items:Vec::new(),window:Some(Window {start:SimTime(60),end:SimTime(360)}),location:Some(actor.me.location)});
        for (kind, value) in [(3, 60), (4, 0)] {
            actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(kind),a:0,b:actor.me.id.0},value,..zone_belief(0,0)});
        }
        (content, actor)
    }

    #[test]
    fn a_live_raid_caller_tells_a_remote_company_friend_with_spare_act_budget() {
        let (mut content, actor) = raid_caller_with_remote_company_friend();
        let friend = PlayerId(32);
        let prefix = Act::SetPolicy {policy:actor.me.policy.clone()};
        let mut acts = vec![prefix.clone()];
        let held = subjective(&actor, &mut content);
        recruit_raid(&Deliberation::new(&held, &content), &content, &mut acts);
        assert_eq!(acts[0], prefix);
        let recipients: Vec<_> = acts.iter().filter_map(|act| if let Act::Tell {to,facts,incidents:_,via:None} = act {
            assert_eq!(facts[..2].iter().map(|assertion|assertion.fact.clone()).collect::<Vec<_>>(), vec![FactRef {kind:FactKindId(3),a:0,b:actor.me.id.0},FactRef {kind:FactKindId(4),a:0,b:actor.me.id.0}]);
            assert!(facts.iter().all(|assertion|assertion.value.is_none()));
            Some(*to)
        } else {None}).collect();
        assert_eq!(recipients, vec![PlayerId(1), friend], "the local recruit keeps priority and the remote company friend receives the same live call");
    }

    #[test]
    fn remote_raid_recruitment_preserves_friendship_and_local_eligibility() {
        let told=|actor:&Observation,content:&mut Content|{
            let held=subjective(actor,content);let mut acts=Vec::new();
            recruit_raid(&Deliberation::new(&held,content),content,&mut acts);
            acts.iter().filter_map(|act|if let Act::Tell {to,..}=act {Some(*to)}else{None}).collect::<Vec<_>>()
        };
        for refusal in 0..3 {
            let (mut content, mut actor) = raid_caller_with_remote_company_friend();
            match refusal {
                0=>actor.relationships[0].friend=false,
                1=>actor.relationships[0].dead=true,
                2=>actor.relationships[0].player=actor.me.id,
                _=>unreachable!(),
            }
            assert_eq!(told(&actor,&mut content),vec![PlayerId(1)],"refusal {refusal} must not create a remote recruit");
        }
        let (mut content, mut actor) = raid_caller_with_remote_company_friend();
        let mut local=actor.here.players[0].clone();local.player=PlayerId(32);local.raid=Some(RaidId(0));actor.here.players.push(local);
        assert_eq!(told(&actor,&mut content),vec![PlayerId(1)],"a friend standing here in a raid is judged as a local recruit");
        for outside in [false,true] {
            let (mut content, mut actor) = raid_caller_with_remote_company_friend();
            if outside {actor.me.group=None;} else {actor.me.group.as_mut().unwrap().members.retain(|member|*member!=PlayerId(32));}
            assert_eq!(told(&actor,&mut content),vec![PlayerId(1),PlayerId(32)],"a friend outside the caller's company hears of the call");
        }
        let (mut content, mut actor) = raid_caller_with_remote_company_friend();
        let held=subjective(&actor,&mut content);let mut acts=Vec::new();
        recruit_raid(&Deliberation::new(&held,&content),&content,&mut acts);
        let call=acts.iter().find_map(|act|if let Act::Tell {to,facts,..}=act&&*to==PlayerId(32) {Some(facts.clone())}else{None}).unwrap();
        actor.relationships[0].presumed=call.iter().map(|assertion|a2_protocol::Presumed {what:a2_protocol::PresumedWhat::Fact {fact:assertion.fact.clone(),value:actor.beliefs.iter().find(|belief|belief.fact==assertion.fact).unwrap().value},when:SimTime::ZERO}).collect();
        actor.relationships[0].presumed.sort_by_key(|held|held.key());
        assert_eq!(told(&actor,&mut content),vec![PlayerId(1)],"a friend taken to know the call already is not told it again");
    }

    #[test]
    fn remote_company_raid_friends_follow_local_order_in_bands_and_guilds() {
        for level in [0,4] {
            let (mut content,mut actor)=raid_caller_with_remote_company_friend();
            actor.me.group.as_mut().unwrap().guild.level=level;
            actor.me.group.as_mut().unwrap().guild.capacity=if level==0 {6}else{40};
            for raw in [16,4] {
                let mut edge=actor.relationships[0].clone();edge.player=PlayerId(raw);edge.seen=None;
                actor.relationships.push(edge);actor.me.group.as_mut().unwrap().members.push(PlayerId(raw));
            }
            let mut local=actor.here.players[0].clone();local.player=PlayerId(9);actor.here.players.insert(0,local);
            let held=subjective(&actor,&mut content);let mut acts=Vec::new();
            recruit_raid(&Deliberation::new(&held,&content),&content,&mut acts);
            assert_eq!(acts.iter().filter_map(|act|if let Act::Tell {to,..}=act {Some(*to)}else{None}).collect::<Vec<_>>(),vec![PlayerId(1),PlayerId(9),PlayerId(4),PlayerId(16),PlayerId(32)]);
        }
    }

    #[test]
    fn remote_company_raid_tells_keep_the_planned_prefix_and_remaining_budget() {
        for remaining in 0..=2 {
            let (mut content,actor)=raid_caller_with_remote_company_friend();
            let prefix=vec![Act::SetPolicy {policy:actor.me.policy.clone()};MAX_ACTS_PER_TURN-remaining];
            let mut acts=prefix.clone();let held=subjective(&actor,&mut content);
            recruit_raid(&Deliberation::new(&held,&content),&content,&mut acts);
            assert_eq!(&acts[..prefix.len()],prefix.as_slice());assert_eq!(acts.len(),MAX_ACTS_PER_TURN);
            assert_eq!(acts.iter().filter_map(|act|if let Act::Tell {to,..}=act {Some(*to)}else{None}).collect::<Vec<_>>(),[PlayerId(1),PlayerId(32)][..remaining]);
        }
    }

    #[test]
    fn remote_company_raid_recruitment_does_not_repeat_local_or_preplanned_tells() {
        for preplanned in [false,true] {
            let (mut content,mut actor)=raid_caller_with_remote_company_friend();
            if !preplanned {let mut local=actor.here.players[0].clone();local.player=PlayerId(32);actor.here.players.push(local);}
            let held=subjective(&actor,&mut content);
            let facts=raid_recruitment_facts(&held,&content).unwrap();
            let planned=Act::Tell {to:PlayerId(32),facts:facts.into_iter().map(|fact|Assertion {cite_source:true,fact,value:None}).collect(),incidents:Vec::new(),via:None};
            let mut acts=if preplanned {vec![planned.clone()]}else{Vec::new()};
            recruit_raid(&Deliberation::new(&held,&content),&content,&mut acts);
            if preplanned {assert_eq!(acts[0],planned);}
            assert_eq!(acts.iter().filter(|act|matches!(act,Act::Tell {to:PlayerId(32),..})).count(),1);
            assert_eq!(acts.iter().filter(|act|matches!(act,Act::Tell {to:PlayerId(1),..})).count(),1);
            assert_eq!(acts.len(),2);
        }
    }

    #[test]
    fn remote_company_raid_friends_receive_matching_calls_and_only_held_prior_falls() {
        for queued in [false,true] {
            let (mut content,mut actor)=raid_caller_with_remote_company_friend();
            let fallen=FactKindId(u16::try_from(content.facts.len()).unwrap());
            content.facts.push(FactKindDef {id:fallen,name:"boss-fallen".into(),args:vec![FactType::Boss],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:100,cap:16});
            for id in 1..=5 {let mut boss=content.bosses[0].clone();boss.id=BossId(id);boss.name=format!("boss-{id}");boss.field=id!=2;content.bosses.push(boss);}
            let clear=|id|FactRef {kind:fallen,a:id,b:0};
            for (id,value,confidence) in [(1,1,1000),(2,1,1000),(3,1,i32::from(content.tuning.assumption_confidence)-1),(4,0,1000)] {
                actor.beliefs.push(BeliefStatus {retained_confidence:Permille::new(confidence),evidence:Default::default(),fact:clear(id),value,confidence:Permille::new(confidence),..zone_belief(0,0)});
            }
            let call=Act::AnnounceRaid {boss:BossId(0),at:actor.me.location,window:Window {start:SimTime(60),end:SimTime(360)}};
            if queued {actor.commitments.clear();actor.beliefs.retain(|belief|!matches!(belief.fact.kind,FactKindId(3)|FactKindId(4))||belief.fact.b!=actor.me.id.0);}
            let mut acts=if queued {vec![call.clone()]}else{Vec::new()};let held=subjective(&actor,&mut content);
            recruit_raid(&Deliberation::new(&held,&content),&content,&mut acts);
            if queued {assert_eq!(acts[0],call);}
            let messages:Vec<_>=acts.iter().filter_map(|act|if let Act::Tell {to,facts,..}=act {Some((*to,facts))}else{None}).collect();
            assert_eq!(messages.iter().map(|(to,_)|*to).collect::<Vec<_>>(),vec![PlayerId(1),PlayerId(32)]);
            assert_eq!(messages[0].1,messages[1].1);
            assert_eq!(messages[1].1[..2].iter().map(|assertion|assertion.fact.clone()).collect::<Vec<_>>(),vec![FactRef {kind:FactKindId(3),a:0,b:actor.me.id.0},FactRef {kind:FactKindId(4),a:0,b:actor.me.id.0}]);
            assert_eq!(messages[1].1.iter().filter(|assertion|assertion.fact.kind==fallen).map(|assertion|assertion.fact.clone()).collect::<Vec<_>>(),vec![clear(1)]);
            assert!(messages[1].1.iter().all(|assertion|assertion.value.is_none()));
        }
    }

    #[test]
    fn remote_company_raid_recruitment_requires_the_callers_actual_live_meeting() {
        for invalid in 0..3 {
            let (mut content,mut actor)=raid_caller_with_remote_company_friend();
            match invalid {
                0=>{actor.commitments[0].proposer=PlayerId(1);actor.commitments[0].recipient=PlayerId(1);},
                1=>actor.beliefs.iter_mut().find(|belief|belief.fact.kind==FactKindId(4)&&belief.fact.b==actor.me.id.0).unwrap().value=1,
                2=>{actor.time.day=1;actor.time.minute_of_day=0;},
                _=>unreachable!(),
            }
            let prefix=Act::SetPolicy {policy:actor.me.policy.clone()};let mut acts=vec![prefix.clone()];let held=subjective(&actor,&mut content);
            recruit_raid(&Deliberation::new(&held,&content),&content,&mut acts);
            assert_eq!(acts,vec![prefix],"invalid meeting {invalid} must supply no local or remote recruitment facts");
        }
    }

    fn recovering_raid_caller() -> (Content, Observation) {
        let (mut content,mut actor)=crate::agent::fixtures::raid_planning_fixture();
        content.tuning.raid_notice_minutes=120;
        actor.beliefs.retain(|belief|belief.fact.kind.0<3);
        content.verbs.push(VerbDef {id:VerbId(4),name:"rest-to-heal".into(),kind:VerbKind::Action,resolver:"rest-to-heal".into(),describe:String::new(),min_minutes:240,max_minutes:360,fatigue_per_hour:0,learns:vec![],chronicles:vec![]});
        actor.mind=review(&actor,&content);
        actor.me.injuries=vec![hurt(1,Some("sprain"),false,true)];
        (content,actor)
    }

    #[test]
    fn recovery_executes_the_legal_prepared_raid_call_without_taking_its_timed_step() {
        let (content,actor)=recovering_raid_caller();
        let before=actor.mind.intention.clone();
        let turn=decide(&actor,&content);
        assert_eq!(turn.action,Action::RestToHeal {hours:6});
        assert!(turn.acts.iter().any(|act|matches!(act,Act::AnnounceRaid {boss:BossId(0),at:LocationId(0),..})));
        assert_eq!(actor.mind.intention,before,"collecting instant acts does not advance or replace the plan");
    }

    #[test]
    fn recovery_can_accept_a_legal_raid_opportunity_while_retaining_another_plan() {
        let (mut content,mut actor)=recovering_raid_caller();
        let call=match &actor.mind.intention.as_ref().unwrap().steps[0] {BoundStep::Act(act)=>act.clone(),_=>panic!("fixture has a raid call")};
        actor.mind.intention.as_mut().unwrap().steps=[BoundStep::Action(Action::Travel {to:LocationId(1)})].into();
        content.storylets.push(StoryletDef {id:StoryletId(0),name:"announce-meeting".into(),roles:vec![],requires:vec![],considerations:vec![],verb:None,offer:Some(OfferKind::AnnounceRaid),window_minutes:120,quantity:0,price_multiplier:1000,base_price:0,weight:1000,cooldown_minutes:0,present:String::new()});
        actor.opportunities=vec![Opportunity {storylet:StoryletId(0),description:String::new(),cast:vec![actor.me.id],act:call.clone()}];
        let turn=decide(&actor,&content);
        assert_eq!(turn.action,Action::RestToHeal {hours:6});
        assert!(turn.acts.contains(&call),"recovery must not discard a qualified instant opportunity just because the held plan is different");
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps[0],BoundStep::Action(Action::Travel {..})));
        actor.me.level=7;
        assert!(!decide(&actor,&content).acts.contains(&call),"an opportunity must retain its qualification gate");
        actor.me.level=8;content.storylets[0].weight=0;
        assert!(!decide(&actor,&content).acts.contains(&call),"an opportunity must retain its utility gate");
    }

    #[test]
    fn recovery_does_not_execute_a_prepared_call_after_qualification_or_place_is_lost() {
        for refusal in 0..6 {
            let (content,mut actor)=recovering_raid_caller();
            match refusal {
                0=>actor.me.level=7,
                1=>actor.here.routes.retain(|route|route.to!=LocationId(2)),
                2=>if let BoundStep::Act(Act::AnnounceRaid {at,..})=&mut actor.mind.intention.as_mut().unwrap().steps[0] {*at=LocationId(1);},
                3=>actor.me.nerve.level=4,
                4=>if let BoundStep::Act(Act::AnnounceRaid {window,..})=&mut actor.mind.intention.as_mut().unwrap().steps[0] {window.start=SimTime::ZERO;},
                5=>actor.mind.intention.as_mut().unwrap().assumptions=[AssumptionStatus {fact:FactRef {kind:FactKindId(1),a:1,b:0},value:99,confidence_min:Permille::ONE}].into(),
                _=>unreachable!(),
            }
            let turn=decide(&actor,&content);
            assert_eq!(turn.action,Action::RestToHeal {hours:6});
            assert!(!turn.acts.iter().any(|act|matches!(act,Act::AnnounceRaid {..})),"stale prepared call {refusal} must still pass its current gates");
        }
    }

    #[test]
    fn recovery_instant_purchases_share_the_reserved_inn_fee_and_act_limit() {
        let (mut content,mut actor)=recovering_raid_caller();
        content.items.push(ItemKindDef {id:ItemKindId(0),name:"page".into(),kind:ItemKind::Page,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:50,sell_price:0,weapon_type:None, armor_slot: None});
        actor.here.vendors=vec![VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:ItemKindId(0),buy_price:50,sell_price:0}],buyback:vec![],services:vec![]}];
        actor.here.inn.as_mut().unwrap().fee=40;
        actor.me.col=100;
        let buy=Act::Buy {vendor:VendorId(0),item:ItemKindId(0),qty:1};
        let future=Action::Travel {to:LocationId(1)};
        actor.mind.intention.as_mut().unwrap().steps=[BoundStep::Act(buy.clone()),BoundStep::Act(buy.clone()),BoundStep::Action(future)].into();
        let turn=decide(&actor,&content);
        assert_eq!(turn.action,Action::RestToHeal {hours:6});
        assert_eq!(turn.acts.iter().filter(|act|**act==buy).count(),1,"the second purchase cannot spend the selected bed fee");
        let mut prepared=content.clone();
        let seen=subjective(&actor,&mut prepared);
        let viewed=Deliberation::new(&seen,&prepared);
        let full=vec![Act::SetPolicy {policy:actor.me.policy.clone()};MAX_ACTS_PER_TURN];
        let (turn,_)=finish_decision(&viewed,&prepared,full,Action::RestToHeal {hours:6},false,false);
        assert_eq!(turn.acts.len(),MAX_ACTS_PER_TURN);
        assert!(!turn.acts.contains(&buy));
    }

    #[test]
    fn dungeon_scout_followers_value_shared_travel_and_exploration() {
        let (content, mut actor) = crate::agent::fixtures::dungeon_scout_fixture();
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![actor.me.id, PlayerId(1)], next_action: Some(Action::Travel { to: LocationId(2) }) });
        actor.here.players[0].party = Some(PartyId(0));
        actor.mind.intention.as_mut().unwrap().steps = vec![BoundStep::Action(Action::Travel { to: LocationId(1) })].into_iter().collect();
        actor.mind.intention.as_mut().unwrap().utility = 700;
        let travel = decide(&actor, &content);
        assert!(!travel.acts.contains(&Act::LeaveParty));
        assert!(matches!(travel.action, Action::Wait { .. }));
        actor.me.location = LocationId(2);
        actor.here.location = LocationId(2);
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }];
        actor.here.inn = None;
        actor.me.party.as_mut().unwrap().next_action = Some(Action::Explore);
        let explore = decide(&actor, &content);
        assert!(!explore.acts.contains(&Act::LeaveParty));
        assert!(matches!(explore.action, Action::Wait { .. }));
        actor.me.party.as_mut().unwrap().next_action = Some(Action::Hunt { hours: 1 });
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
        actor.me.party.as_mut().unwrap().next_action = Some(Action::Explore);
        actor.me.hp = 1;
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
    }

    #[test]
    fn mandatory_nerve_wandering_precedes_emergency_recovery() {
        let content = pack();
        let mut actor = view();
        actor.me.id = PlayerId(16);
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.inn = None;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.me.fatigue = content.tuning.emergency_fatigue;
        actor.me.stress = 100;
        actor.me.nerve.wandering_until = Some(actor.time.day + 3);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: content.tuning.max_episode_minutes });

        actor.me.location = LocationId(0);
        actor.here.location = actor.me.location;
        actor.here.inn = view().here.inn;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(2), minutes: 30 }, RouteStatus {fee:0, to: LocationId(1), minutes: 20 }];
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn mandatory_nerve_collapse_rests_only_where_rest_is_legal() {
        let mut content = pack();
        let mut actor = view();
        actor.me.nerve.collapse_until = Some(actor.time.day + 7);
        actor.me.nerve.wandering_until = Some(actor.time.day + 3);
        actor.me.fatigue = content.tuning.emergency_fatigue;
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });

        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.inn = None;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: content.tuning.max_episode_minutes });
        content.locations[1].kind = LocationKind::Labyrinth;
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
    }

    #[test]
    fn mandatory_nerve_wandering_cannot_be_replaced_by_joining_a_party() {
        let content = pack();
        let mut actor = view();
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None, appeal: 0 });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: true }));
        actor.me.nerve.wandering_until = Some(actor.time.day + 3);
        let turn = decide(&actor, &content);
        assert_eq!(turn.action, Action::Travel { to: LocationId(1) });
        assert!(turn.acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn mandatory_nerve_collapse_precedes_urgent_treatment_and_unaffordable_rest() {
        let content = infirmary();
        let mut actor = view();
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false)];
        assert!(matches!(decide(&actor, &content).action, Action::Treat { .. }));
        actor.me.nerve.collapse_until = Some(actor.time.day + 7);
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
        actor.here.inn.as_mut().unwrap().fee = actor.me.col + 1;
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: content.tuning.max_episode_minutes });
    }

    #[test]
    fn interrupted_scouting_returns_to_its_planned_ground_before_exploring() {
        let mut content = pack();
        content.verbs.push(VerbDef { id: VerbId(2), name: "explore".into(), kind: VerbKind::Action, resolver: "explore".into(), describe: "Explore".into(), min_minutes: 60, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps[1].operator = StepOperator::Verb(VerbId(2));
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let intention = actor.mind.intention.as_mut().unwrap();
        intention.step = 1;
        intention.steps = [BoundStep::Action(Action::Travel {to:LocationId(1)}), BoundStep::Action(Action::Explore)].into();
        assert_eq!(decide(&actor, &content).action, Action::Travel {to:LocationId(1)});
        actor.me.location = LocationId(1);
        actor.here.location = LocationId(1);
        assert_eq!(decide(&actor, &content).action, Action::Explore);
    }

    #[test]
    fn identical_self_state_with_different_beliefs_produces_different_plans() {
        let content = pack();
        let mut a = view();
        let mut b = a.clone();
        b.beliefs = vec![zone_belief(1, 8), zone_belief(2, 4)];
        a.mind = review(&a, &content);
        b.mind = review(&b, &content);
        assert_eq!(decide(&a, &content).action, Action::Travel { to: LocationId(1) });
        assert_eq!(decide(&b, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn a_failed_action_at_the_same_time_as_plan_adoption_counts_as_failure() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.failures.push(Failure::UnknownRoute);
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_eq!(cause, ReviewCause::Failure);
        assert_eq!(mind.goals[0].failures, 1);
    }

    #[test]
    fn a_wound_that_wants_setting_is_set_at_the_first_safe_place_and_nowhere_else() {
        let mut content = infirmary();
        let mut actor = view();
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false)];
        assert_eq!(decide(&actor, &content).action, Action::Treat { patient: actor.me.id, care: a2_protocol::Care::Own });
        // Once set there is nothing to do about it but wait; a bruise never wanted setting.
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, true), hurt(1, Some("bruise"), false, false)];
        assert!(!matches!(decide(&actor, &content).action, Action::Treat { .. }));
        // A refusal is not asked for again in the same breath.
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false)];
        actor.failures = vec![Failure::InvalidParams];
        assert!(!matches!(decide(&actor, &content).action, Action::Treat { .. }));
        // A world without the verb has nobody choosing it.
        actor.failures.clear();
        assert!(!matches!(decide(&actor, &pack()).action, Action::Treat { .. }));
        // Someone leading others does not spend the company's time on their own arm.
        let me = actor.me.id;
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, next_action: None, leader: me, members: vec![me, PlayerId(5)] });
        assert_eq!(tend_body(&subjective(&actor,&mut content), &content), None);
        actor.me.party.as_mut().unwrap().members.truncate(1);
        assert_eq!(tend_body(&subjective(&actor,&mut content), &content), Some(Action::Treat { patient: actor.me.id, care: a2_protocol::Care::Own }), "a party of one is nobody's company");
    }

    #[test]
    fn a_smith_makes_a_limb_for_themself_first_and_then_for_whoever_in_front_of_them_lacks_one() {
        let mut content = infirmary();
        tempering(&mut content, 1, 0);
        for (id, name) in ["hand", "leg"].into_iter().enumerate() {
            let kind = ItemKindId(u16::try_from(id).unwrap());
            content.items.push(ItemKindDef { id: kind, name: name.into(), kind: ItemKind::Prosthetic, rarity: a2_content::ItemRarity::Uncommon, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 0, sell_price: 0, weapon_type: None, armor_slot: None });
            recipe(&mut content, a2_content::Made::Item(kind), 0);
        }
        let (hand, leg) = (RecipeId(1), RecipeId(2));
        let limb = |recipe, patient| Action::Make { recipe, item: None, patient: Some(patient), commission: None };
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::new(500) });
        actor.here.life.stations = vec![forge()];
        let other = |id: u32, missing: &[u16]| PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(id), level: 3, weapon: None, party: None, raid: None, missing_parts: missing.iter().map(|kind| ItemKindId(*kind)).collect() };
        actor.here.players = vec![other(4, &[0]), other(2, &[1, 0]), other(3, &[])];
        assert_eq!(decide(&actor, &content).action, limb(leg, PlayerId(2)), "the lowest id among those missing something, and the first part they miss");
        actor.me.injuries = vec![InjuryStatus { limb: Some(ItemKindId(0)), ..hurt(6, None, false, false) }];
        assert_eq!(decide(&actor, &content).action, limb(hand, actor.me.id));
        // A part already worn is not made twice; nobody makes one away from a forge, or without the trade.
        actor.me.injuries[0].prosthetic = Some(ItemId(9));
        actor.me.injuries[0].limb = None;
        assert_eq!(decide(&actor, &content).action, limb(leg, PlayerId(2)));
        actor.here.life.stations.clear();
        assert!(!matches!(decide(&actor, &content).action, Action::Make { .. }));
        actor.here.life.stations = vec![forge()];
        actor.me.skills.clear();
        assert!(!matches!(decide(&actor, &content).action, Action::Make { .. }));
    }

    #[test]
    fn a_rest_is_taken_in_bed_when_something_is_mending_or_nerve_is_shaken() {
        let mut content = infirmary();
        let mut actor = view();
        assert!(!bed_rest_wanted(&subjective(&actor,&mut content), &content, 6), "someone whole and steady just sleeps");
        actor.me.injuries = vec![hurt(1, Some("deep-cut"), false, false)];
        assert!(bed_rest_wanted(&subjective(&actor,&mut content), &content, 6));
        assert!(!bed_rest_wanted(&subjective(&actor,&mut content), &content, 3), "three hours is too short to count as bed rest");
        // Lying still does nothing for a bone nobody has set, or for what will never mend.
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false), hurt(6, None, false, false)];
        assert!(!bed_rest_wanted(&subjective(&actor,&mut content), &content, 6));
        actor.me.stress = 60; actor.me.stress_shaken = 60;
        assert!(bed_rest_wanted(&subjective(&actor,&mut content), &content, 6));
        assert!(!bed_rest_wanted(&subjective(&actor,&mut content), &pack(), 6), "a world without the verb has nobody choosing it");
    }

    #[test]
    fn projected_closed_wound_support_is_taken_once_and_finished_in_bed() {
        let mut content=infirmary();
        let mut actor=view();
        let mut sprain=hurt(1,Some("sprain"),false,false);
        sprain.support_until=Some(SimTime(7000));
        actor.me.injuries=vec![sprain];
        assert_eq!(tend_body(&subjective(&actor,&mut content),&content),Some(Action::Treat {patient:actor.me.id,care:Care::Own}));
        actor.me.injuries[0].treated=true;
        actor.me.injuries[0].support_until=None;
        actor.me.injuries[0].mends=Some(SimTime(7000));
        assert_eq!(tend_body(&subjective(&actor,&mut content),&content),None);
        assert!(bed_rest_wanted(&subjective(&actor,&mut content),&content,6));
        assert_eq!(decide(&actor,&content).action,Action::RestToHeal {hours:6},"a still-mending serious injury needs recovery even before fatigue or low HP");
        actor.me.injuries[0].mends=Some(SimTime::ZERO);
        assert!(!bed_rest_wanted(&subjective(&actor,&mut content),&content,6));
    }

    #[test]
    fn optional_equipment_shares_the_living_reserve_and_queued_purchase_budget() {
        let mut content=pack();
        content.leisure.day.meals_a_day=1;content.leisure.day.keep_days=1;content.locations[0].inn_price=10;
        for (id,kind,defense) in [(0,ItemKind::Armor,10),(1,ItemKind::Armor,20),(2,ItemKind::Food,0)] {
            content.items.push(ItemKindDef {id:ItemKindId(id),name:format!("piece-{id}"),kind,rarity:ItemRarity::Common,attack:0,defense,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:60,sell_price:0,weapon_type:None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso)});
        }
        let mut actor=view();
        actor.me.armor.torso=Some(EquipmentStatus {item:ItemId(0),kind:ItemKindId(0),plus:0,durability:100,grade:0});
        actor.here.vendors=vec![VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:ItemKindId(1),buy_price:60,sell_price:0},VendorStock {kind:ItemKindId(2),buy_price:20,sell_price:0}],buyback:vec![],services:vec![NpcServiceQuote::Repair {item:ItemId(0),fee:60},NpcServiceQuote::Upgrade {item:ItemId(0),plus:1,fee:60,recipe:RecipeId(0),success:Permille::ONE}]}];
        let upgrade=Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:1};
        let meal=Act::Buy {vendor:VendorId(0),item:ItemKindId(2),qty:1};
        let seen=subjective(&actor,&mut content);
        assert!(routine_purchase_available(&Deliberation::new(&seen,&content),&content,&upgrade,&[]));
        assert!(!routine_purchase_available(&Deliberation::new(&seen,&content),&content,&upgrade,std::slice::from_ref(&meal)));
        assert!(routine_purchase_available(&Deliberation::new(&seen,&content),&content,&Act::NpcService {vendor:VendorId(0),item:ItemId(0),service:NpcService::Repair},std::slice::from_ref(&meal)));
        assert!(!routine_purchase_available(&Deliberation::new(&seen,&content),&content,&Act::NpcService {vendor:VendorId(0),item:ItemId(0),service:NpcService::Upgrade {plus:1}},std::slice::from_ref(&meal)));
        actor.me.armor=ArmorStatus::default();
        assert!({let seen=subjective(&actor,&mut content);routine_purchase_available(&Deliberation::new(&seen,&content),&content,&upgrade,std::slice::from_ref(&meal))},"essential missing armor can use uncommitted funds");
    }

    #[test]
    fn worn_out_armor_is_mended_where_a_smith_is_and_never_sends_anyone_travelling() {
        let mut content = infirmary();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "coat".into(), kind: ItemKind::Armor, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 10, per_plus: 0, max_plus: 0, durability: 80, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: Some(a2_base::ArmorSlot::Torso) });
        let mut actor = view();
        actor.me.armor.torso = Some(EquipmentStatus { item: ItemId(0), kind: ItemKindId(0), plus: 0, durability: 0, grade: 0 });
        let mut acts = Vec::new();
        assert_eq!(maintain_weapon(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &mut acts), None, "no smith here and no skill: it waits");
        assert!(acts.is_empty());
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::new(500) });
        assert_eq!(maintain_weapon(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &mut acts), Some(Action::Repair { item: ItemId(0) }));
        actor.me.armor.torso.as_mut().unwrap().durability = 1;
        assert_eq!(maintain_weapon(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &mut acts), None, "armor with anything left in it is left alone");
    }

    #[test]
    fn upgrading_discovers_an_unknown_material_source_before_gathering_it() {
        let mut content = pack();
        for id in 0..2 {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("material-{id}"), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        }
        tempering(&mut content, 1, 1);
        content.facts.push(FactKindDef { id: FactKindId(3), name: "zone-material".into(), args: vec![], value: FactType::Yield, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 40, price: 0, lie_allowed: true, truth: None, track: false });
        content.goals[0].name = "upgrade-weapon".into();
        content.goals[0].complete = "ongoing".into();
        content.methods[0].steps[0].selector = Some("upgrade-material-zone".into());
        content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(2), name: "unknown-source".into(), input: "upgrade-material-source-unavailable".into(), argument: None, curve: CurveId(0), weight: 0 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "explore".into(), kind: VerbKind::Action, resolver: "explore".into(), describe: "Explore".into(), min_minutes: 30, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods.push(MethodDef {says: String::new(),  id: MethodId(1), name: "find-upgrade-material-source".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("frontier-target".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None }] });
        content.goals[0].methods.push(MethodId(1));
        let mut actor = view();
        let mut unrelated_source = zone_belief(1, 100);
        unrelated_source.fact = FactRef { kind: FactKindId(3), a: 1, b: 1 };
        actor.beliefs.push(unrelated_source);
        assert_eq!(location_selector(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Selector::UpgradeMaterialZone), None);
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::UpgradeMaterialSourceUnavailable, None), 1000);
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(1));
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Explore);
        assert_eq!(location_selector(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Selector::UpgradeMaterialZone), None);
        actor.time.minute_of_day += 30;
        actor.me.explored_locations.push(actor.me.location);
        let mut learned_source = zone_belief(1, 50);
        learned_source.fact = FactRef { kind: FactKindId(3), a: 1, b: 0 };
        actor.last_outcome.as_mut().unwrap().action = Action::Explore;
        actor.last_outcome.as_mut().unwrap().learned.push(learned_source.clone());
        actor.beliefs.push(learned_source);
        actor.mind = review(&actor, &content);
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::UpgradeMaterialSourceUnavailable, None), 0);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(0));
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        actor.me.making.stocks[a2_base::Stock::Hide.index()] = 1;
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::UpgradeMaterialSourceUnavailable, None), 0);
        assert_eq!(location_selector(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Selector::UpgradeMaterialZone), None);
    }

    #[test]
    fn a_willing_follower_waits_for_the_leaders_compatible_episode() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![], next_action: Some(Action::Travel { to: LocationId(1) }) });
        let turn = decide(&actor, &content);
        assert!(!turn.acts.contains(&Act::LeaveParty));
        assert!(matches!(turn.action, Action::Wait { .. }));
    }

    #[test]
    fn a_follower_does_what_their_own_plan_has_them_do_where_they_stand() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "salt".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 10, sell_price: 2, weapon_type: None, armor_slot: None });
        let mut actor = view();
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(0), buy_price: 10, sell_price: 2 }], buyback: vec![], services: vec![] });
        actor.mind = review(&actor, &content);
        // Their plan's next step is a purchase at the counter in front of them.
        let purchase = Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 };
        let intention = actor.mind.intention.as_mut().unwrap();
        intention.steps = vec![BoundStep::Act(purchase.clone())].into_iter().collect();
        intention.step = 0;
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![], next_action: Some(Action::Wait { minutes: 60 }) });
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&purchase), "it waits on nobody: {:?}", turn.acts);
        assert!(!turn.acts.contains(&Act::LeaveParty) && matches!(turn.action, Action::Wait { .. }), "and where they go is still the leader's to say");
    }

    #[test]
    fn a_hop_that_ends_where_it_was_headed_is_not_a_failed_journey_whatever_else_failed_on_the_way() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        // A journey of two hops: the plan names the far end, and the first hop has just ended where it was headed.
        let intention = actor.mind.intention.as_mut().unwrap();
        intention.steps = vec![BoundStep::Action(Action::Travel { to: LocationId(2) })].into_iter().collect();
        intention.step = 0;
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(2), minutes: 30 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        // Something tried in passing on the way was refused.
        actor.failures.push(Failure::TargetUnavailable);
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_ne!(cause, ReviewCause::Failure);
        assert_eq!(mind.goals[0].failures, 0);
        // Thrown back to where they set out from, the hop did fail.
        actor.me.location = LocationId(0);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }, RouteStatus {fee:0, to: LocationId(2), minutes: 30 }];
        actor.last_outcome.as_mut().unwrap().action = Action::Travel { to: LocationId(1) };
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_eq!((cause, mind.goals[0].failures), (ReviewCause::Failure, 1));
    }

    #[test]
    fn colocated_waits_with_different_durations_keep_the_group_without_missing_a_duty() {
        let mut content = pack();
        content.tuning.obligation_base = 1000;
        // The raid in these views is on a boss, so the pack has one.
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:0,raid_min_size:0 });
        for in_raid in [false, true] {
            let mut actor = view();
            actor.mind = review(&actor, &content);
            actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Wait { minutes: 300 })].into();
            let leader = PlayerId(1);
            if in_raid {
                actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader, members: vec![], next_action: Some(Action::Wait { minutes: 120 }) });
            } else {
                actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader, members: vec![], next_action: Some(Action::Wait { minutes: 120 }) });
            }
            assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty));

            let meeting = Window { start: now(&subjective(&actor,&mut content)).plus_minutes(20), end: now(&subjective(&actor,&mut content)).plus_minutes(80) };
            let participant = actor.me.id;
            actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: participant, recipient: PlayerId(2), proposal: Proposal::Meet { at: LocationId(1), window: meeting.clone() }, state: CommitmentState::Accepted,
                obligations: vec![ObligationStatus { player: participant, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(meeting), location: Some(LocationId(1)) });
            let attending = decide(&actor, &content);
            assert!(attending.acts.contains(&Act::LeaveParty));
            assert_eq!(attending.action, Action::Travel { to: LocationId(1) });
        }
    }

    #[test]
    fn raid_progress_values_the_followers_own_clear_goal_against_an_npc_upgrade() {
        let mut content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        content.locations[1].safe = true;
        content.locations[1].kind = LocationKind::Town;
        let mut detour = content.locations[2].clone();
        detour.id = LocationId(3);
        detour.name = "detour".into();
        content.locations.push(detour);
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100, xp: 0, col: 0,field:false,raid_min_level:8,raid_min_size:0 });
        content.goals[0].name = "upgrade-weapon".into();
        content.goals[0].complete = "ongoing".into();
        content.goals.push(GoalDef { id: GoalKindId(1), name: "clear-boss".into(), complete: "boss-defeated".into(), abandon_after_failures: 3, abandon_if: vec![], methods: vec![] });
        content.methods[0].name = "npc-upgrade".into();
        actor.me.level = 12;
        actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Travel { to: LocationId(1) })].into();
        actor.mind.intention.as_mut().unwrap().utility = 800;
        let mut clear_goal = actor.mind.goals[0].clone();
        clear_goal.kind = GoalKindId(1);
        clear_goal.priority = 1000;
        actor.mind.goals.push(clear_goal);
        actor.here.routes.push(RouteStatus {fee:0, to: LocationId(3), minutes: 20 });
        actor.beliefs.push(zone_belief(3, 4));
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(0), leader: PlayerId(1), members: vec![], next_action: Some(Action::Travel { to: LocationId(2) }) });
        let following = decide(&actor, &content);
        assert!(!following.acts.contains(&Act::LeaveParty));
        assert!(matches!(following.action, Action::Wait { .. }));

        let mut stronger = actor.clone();
        stronger.mind.intention.as_mut().unwrap().utility = 1500;
        assert!(decide(&stronger, &content).acts.contains(&Act::LeaveParty));
        // Having mustered is an obligation of its own, on top of wanting the boss dead, and
        // it holds those who came along without wanting it for themselves. It holds nobody
        // to a raid that is not going there.
        let mut bound = content.clone();
        bound.tuning.obligation_base = 1000;
        assert!(!decide(&stronger, &bound).acts.contains(&Act::LeaveParty));
        let mut along = actor.clone();
        along.mind.goals.retain(|goal| content.goals[goal.kind.index()].name != "clear-boss");
        assert!(decide(&along, &content).acts.contains(&Act::LeaveParty));
        assert!(!decide(&along, &bound).acts.contains(&Act::LeaveParty));
        along.me.raid.as_mut().unwrap().next_action = Some(Action::Wait { minutes: 120 });
        assert!(decide(&along, &bound).acts.contains(&Act::LeaveParty));
        for action in [Action::Travel { to: LocationId(3) }, Action::Wait { minutes: 120 }, Action::FightBoss] {
            let mut unrelated = actor.clone();
            unrelated.me.raid.as_mut().unwrap().next_action = Some(action);
            assert!(decide(&unrelated, &content).acts.contains(&Act::LeaveParty));
        }
        // Someone whose own next step is the raid's business follows the road its leader takes
        // and waits out a pause, however much the plan is worth to them; a leader gone hunting is another matter.
        let mut own = actor.clone();
        own.mind.intention.as_mut().unwrap().steps = [BoundStep::Action(Action::Travel { to: LocationId(2) })].into();
        own.mind.intention.as_mut().unwrap().utility = 9000;
        for (led, leaves) in [(Action::Travel { to: LocationId(3) }, false), (Action::Wait { minutes: 120 }, false), (Action::Hunt { hours: 1 }, true)] {
            own.me.raid.as_mut().unwrap().next_action = Some(led.clone());
            assert_eq!(decide(&own, &content).acts.contains(&Act::LeaveParty), leaves, "{led:?}");
        }
        let mut unknown = actor.clone();
        unknown.here.routes.retain(|route| route.to != LocationId(2));
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        unknown.beliefs.push(known_room);
        assert!(decide(&unknown, &content).acts.contains(&Act::LeaveParty));
        let mut known_hops = unknown.clone();
        let mut remembered_route = zone_belief(3, 20);
        remembered_route.fact = FactRef { kind: FactKindId(2), a: 3, b: 2 };
        known_hops.beliefs.push(remembered_route);
        known_hops.me.raid.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(3) });
        assert!(!decide(&known_hops, &content).acts.contains(&Act::LeaveParty));
        let mut without_goal = actor.clone();
        without_goal.mind.goals.pop();
        assert!(decide(&without_goal, &content).acts.contains(&Act::LeaveParty));
        let mut unsafe_trip = actor.clone();
        unsafe_trip.beliefs[1].value = 30;
        assert!(decide(&unsafe_trip, &content).acts.contains(&Act::LeaveParty));
        let mut injured = actor.clone();
        injured.me.hp = 1;
        assert!(decide(&injured, &content).acts.contains(&Act::LeaveParty));

        let mut at_boss = actor.clone();
        at_boss.me.location = LocationId(2);
        at_boss.here.location = at_boss.me.location;
        at_boss.here.routes = vec![RouteStatus {fee:0, to: actor.here.routes[0].to, minutes: 20 }];
        at_boss.me.raid.as_mut().unwrap().next_action = Some(Action::FightBoss);
        assert!(!decide(&at_boss, &content).acts.contains(&Act::LeaveParty));
        at_boss.me.level = 7;
        at_boss.beliefs[1].value = 1;
        assert!(decide(&at_boss, &content).acts.contains(&Act::LeaveParty));

        content.tuning.obligation_base = 2000;
        let meeting = Window { start: now(&subjective(&actor,&mut content)).plus_minutes(10), end: now(&subjective(&actor,&mut content)).plus_minutes(90) };
        let participant = actor.me.id;
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: participant, recipient: PlayerId(2), proposal: Proposal::Meet { at: LocationId(1), window: meeting.clone() }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: participant, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(meeting), location: Some(actor.here.routes[0].to) });
        let attending = decide(&actor, &content);
        assert!(attending.acts.contains(&Act::LeaveParty));
        assert_eq!(attending.action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn recovery_with_a_full_inbox_keeps_the_turn_inside_the_shared_act_budget() {
        let content = pack();
        let mut actor = view();
        actor.me.hp = 1;
        for id in 0..32 {
            actor.inbox.push(InboxMessage { id: MessageId(id), from: PlayerId(id + 1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::Friend), via: None, appeal: 0 });
        }
        let turn = decide(&actor, &content);
        assert!(turn.acts.len() <= MAX_ACTS_PER_TURN);
        assert!(matches!(turn.action, Action::Rest { .. }));
    }

    #[test]
    fn essential_purchase_precedes_replies_when_the_inbox_is_full() {
        let mut content = pack();
        let mut actor = view();
        for id in 0..32 { actor.inbox.push(InboxMessage { id: MessageId(id), from: PlayerId(id + 1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::Friend), via: None, appeal: 0 }); }
        let purchase = Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 };
        let turn = finish_turn(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, vec![purchase.clone()], Action::Wait { minutes: 1 });
        assert_eq!(turn.acts[0], purchase);
        assert_eq!(turn.acts.len(), MAX_ACTS_PER_TURN);
    }

    #[test]
    fn a_follower_leaves_when_the_leader_delays_its_unrelated_training_goal() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![], next_action: Some(Action::Wait { minutes: 360 }) });
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::LeaveParty));
        assert_eq!(turn.action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn buying_frontier_information_requires_money_and_a_missing_fact() {
        let mut content = pack();
        content.goals[0].name = "discover".into();
        content.goals[0].complete = "ongoing".into();
        content.facts[1].price = 30;
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("fact-buyers".into()), argument: Some("exchange".into()), until: None }];
        let mut actor = view();
        actor.me.col = 0;
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: PlayerId(1), level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());
        actor.me.col = 100;
        actor.beliefs.clear();
        actor.inbox.push(InboxMessage { id: MessageId(0), from: actor.here.players[0].player, time: now(&subjective(&actor,&mut content)), content: MessageContent::Proposal(Proposal::Exchange { give: Bundle { goods: vec![Good::Fact { fact: FactRef { kind: FactKindId(1), a: 1, b: 0 } }] }, want: Bundle { goods: vec![Good::Col { amount: 30 }] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }), via: None, appeal: 0 });
        actor.mind.last_review_day = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::Exchange { give, want, .. }, .. } if give.goods == vec![Good::Col { amount: 30 }] && matches!(want.goods[0], Good::Fact { .. }))));
    }

    #[test]
    fn poor_recovery_sells_only_enough_surplus_to_pay_the_observed_inn_quote() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 2);
        let mut actor = view();
        actor.me.col = 0;
        actor.me.fatigue = 1000;
        actor.me.inventory.push(InventoryEntry { item: None, kind: ItemKindId(0), qty: 4, plus: 0, durability: 0, grade: 0 });
        actor.here.inn = Some(InnQuote { fee: 10, minutes: 360 });
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind, unit_price: 5 }], services: vec![] });
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 2 }));
        assert!(matches!(turn.action, Action::Rest { .. }));
        actor.me.inventory.clear();
        let penniless = decide(&actor, &content);
        assert!(!matches!(penniless.action, Action::Rest { .. }));
    }

    #[test]
    fn a_successful_planned_episode_is_not_failed_by_an_unrelated_social_act() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.failures.push(Failure::PartyFull);
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_ne!(cause, ReviewCause::Failure);
        assert_eq!(mind.intention.as_ref().unwrap().started, started);
        assert_eq!(mind.goals[0].failures, 0);
    }

    #[test]
    fn a_vendor_sale_can_fund_income_without_selling_reserved_upgrade_materials() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        tempering(&mut content, 1, 2);
        content.goals[0].complete = "wallet-at-least".into();
        content.verbs[1].name = "sell".into();
        content.verbs[1].resolver = "sell".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: ItemKindId(0), qty: 4, plus: 0, durability: 0, grade: 0 });
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind, unit_price: 5 }], services: vec![] });
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 2 }));
    }

    #[test]
    fn a_refused_party_purpose_fails_the_plan_and_waits_for_its_existing_window() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.verbs[1].resolver = "propose".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }];
        let mut actor = view();
        let partner = PlayerId(1);
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player: partner, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        let deadline = window(&subjective(&actor,&mut content), &content);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(3), proposer: (actor.me.id), recipient: partner, proposal: Proposal::PartyInvite, state: CommitmentState::Refused, obligations: vec![], offered_items: vec![], window: Some(deadline.clone()), location: Some(actor.me.location) });
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_eq!(cause, ReviewCause::Failure);
        assert_eq!(mind.goals[0].failures, 1);
        assert!(mind.intention.is_none());
        assert!(!can_propose(&subjective(&actor,&mut content), &content, PlayerId(1), &Proposal::PartyInvite));
        assert!(can_propose(&subjective(&actor,&mut content), &content, PlayerId(2), &Proposal::PartyInvite));
        assert!(can_propose(&subjective(&actor,&mut content), &content, PlayerId(1), &Proposal::Friend));
        actor.time.minute_of_day += u32::from(content.tuning.max_episode_minutes);
        assert_eq!(now(&subjective(&actor,&mut content)), deadline.end);
        assert!(can_propose(&subjective(&actor,&mut content), &content, PlayerId(1), &Proposal::PartyInvite));
        actor.mind = mind;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(1), proposal: Proposal::PartyInvite, .. })));
    }

    #[test]
    fn armor_preparation_buys_and_equips_an_improvement_without_repeating_or_spending_promised_cash() {
        let mut content = pack();
        for (id, kind, defense, price) in [(0, ItemKind::Armor, 6, 150), (1, ItemKind::Armor, 12, 700), (2, ItemKind::Consumable, 0, 50)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("item-{id}"), kind, rarity: a2_content::ItemRarity::Common, attack: 0, defense, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: price, sell_price: 0, weapon_type: None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso) });
        }
        content.curves.push(CurveDef { id: CurveId(content.curves.len() as u16), name: "armor-value".into(), curve: Curve::new(&[(0, 0), (6, 1000), (20, 1000)]).unwrap() });
        let curve = content.curves.last().unwrap().id;
        content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(2), name: "armor-benefit".into(), input: "armor-defense-gain".into(), argument: None, curve, weight: 2000 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "buy".into(), kind: VerbKind::Act, resolver: "buy".into(), describe: "Buy".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods.push(MethodDef {says: String::new(),  id: MethodId(1), name: "buy-armor".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("known-armor-vendor-location".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: Some("armor".into()), until: None }] });
        content.goals[0].methods.push(MethodId(1));
        let mut actor = view();
        actor.me.col = 150;
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(0), buy_price: 150, sell_price: 0 }, VendorStock { kind: ItemKindId(1), buy_price: 700, sell_price: 0 }], buyback: vec![], services: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(1));
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.me.fatigue = 1000;
        actor.here.inn.as_mut().unwrap().fee = 10;
        let recovery = decide(&actor, &content);
        assert_eq!(recovery.action, Action::Rest { hours: 6 });
        assert!(!recovery.acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        actor.me.fatigue = 0;
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: ItemKindId(0), qty: 1, plus: 0, durability: 0, grade: 0 });
        actor.me.col = 0;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(0));
        actor.me.inventory.clear();
        actor.me.col = 150;
        let customer = actor.me.id;
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: customer, recipient: PlayerId(1), proposal: Proposal::Pay { amount: 20, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: customer, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 20 }] } }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(0));
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Buy { .. })));
    }

    #[test]
    fn a_stronger_owned_quest_weapon_replaces_the_starting_weapon_by_effective_attack() {
        let mut content = pack();
        for (id, attack, per_plus) in [(0, 20, 4), (1, 32, 5)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("blade-{id}"), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack, defense: 0, per_plus, max_plus: 8, durability: 120, heal: 0, buy_price: 0, sell_price: 0, weapon_type: None, armor_slot: None });
        }
        let mut actor = view();
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: ItemKindId(0), plus: 0, durability: 100, grade: 0 });
        for item in [4, 3] {
            actor.me.inventory.push(InventoryEntry { item: Some(ItemId(item)), kind: ItemKindId(1), qty: 1, plus: 0, durability: 120, grade: 0 });
        }
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
        actor.me.weapon.as_mut().unwrap().plus = 4;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Equip { .. })));
        actor.me.weapon.as_mut().unwrap().durability = 0;
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
    }

    #[test]
    fn a_person_keeps_to_their_own_weapon_type_until_another_is_clearly_stronger() {
        use a2_content::{TraitAbout, TraitDef, TraitFamily};
        let mut content = pack();
        content.tuning.weapon_type_margin = 250;
        let (mace, sword) = (WeaponTypeId(0), WeaponTypeId(1));
        let aptitude = TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(TraitDef { family: TraitFamily::Aptitude, about: TraitAbout::Weapon(mace), ..TraitDef::axis(aptitude, "aptitude-mace") });
        // A practice mace and a shop mace, a practice sword, and a sword a tier above both practice pieces.
        for (id, attack, price, kind) in [(0, 20, 100, mace), (1, 30, 900, mace), (2, 20, 80, sword), (3, 32, 0, sword)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("weapon-{id}"), kind: ItemKind::Weapon, rarity: a2_content::ItemRarity::Common, attack, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: price, sell_price: 0, weapon_type: Some(kind), armor_slot: None });
        }
        let mut actor = view();
        actor.me.sheet.traits.push(SheetTrait { kind: aptitude, level: 1 });
        let held = |plus| Some(EquipmentStatus { item: ItemId(0), kind: ItemKindId(0), plus, durability: 100, grade: 0 });
        let owned = |item, kind, plus| InventoryEntry { item: Some(ItemId(item)), kind: ItemKindId(kind), qty: 1, plus, durability: 100, grade: 0 };
        let equips = |actor: &Observation| decide(actor, &content).acts.into_iter().find(|act| matches!(act, Act::Equip { .. }));
        // A plus on another type is not worth the change; a plus on their own is taken at once.
        actor.me.weapon = held(0);
        actor.me.inventory = vec![owned(5, 2, 1)];
        assert_eq!(equips(&actor), None, "a sword a fifth stronger is left in the pack");
        actor.me.inventory.push(owned(6, 0, 1));
        assert_eq!(equips(&actor), Some(Act::Equip { item: ItemId(6) }));
        // A tier up is: until their own is within the margin of it.
        actor.me.inventory = vec![owned(7, 3, 0)];
        assert_eq!(equips(&actor), Some(Act::Equip { item: ItemId(7) }));
        assert!(wants_reward(&subjective(&actor, &mut content.clone()), &content, ItemKindId(3)));
        actor.me.weapon = held(2);
        assert_eq!(equips(&actor), None, "32 against a practice mace at +2 is a seventh stronger");
        assert!(!wants_reward(&subjective(&actor, &mut content.clone()), &content, ItemKindId(3)));
        // With nothing in hand any weapon will do, and their own type is bought first where it can be afforded.
        actor.me.weapon = None;
        actor.me.inventory.clear();
        actor.me.col = 100;
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(2), buy_price: 80, sell_price: 0 }, VendorStock { kind: ItemKindId(0), buy_price: 100, sell_price: 0 }], buyback: vec![], services: vec![] });
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.me.col = 90;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(2), qty: 1 }));
        // Someone with no aptitude is of the type of the weapon everyone is handed.
        actor.me.sheet.traits.clear();
        content.population.weapon = ItemKindId(2);
        assert_eq!(own_weapon_type(&subjective(&actor, &mut content.clone()), &content), Some(sword));
    }

    #[test]
    fn owned_armor_uses_base_defense_and_does_not_delay_broken_weapon_repairs() {
        let mut content = pack();
        for (id, kind, defense) in [(0, ItemKind::Weapon, 0), (1, ItemKind::Armor, 6), (2, ItemKind::Armor, 12)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("item-{id}"), kind, rarity: a2_content::ItemRarity::Common, attack: 20, defense, per_plus: 1, max_plus: 1, durability: 0, heal: 0, buy_price: 0, sell_price: 0, weapon_type: None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso) });
        }
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::ONE });
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: ItemKindId(0), plus: 0, durability: 0, grade: 0 });
        for (item, kind, plus) in [(5, 1, 1), (4, 2, 0), (3, 2, 0)] {
            actor.me.inventory.push(InventoryEntry { item: Some(ItemId(item)), kind: ItemKindId(kind), qty: 1, plus, durability: 0, grade: 0 });
        }
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Equip { item: ItemId(3) }));
        assert_eq!(turn.action, Action::Repair { item: ItemId(0) });
    }

    #[test]
    fn a_weaponless_agent_buys_a_visible_replacement_then_equips_it() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        content.items.push(ItemKindDef { id: ItemKindId(1), name: "potion".into(), kind: ItemKind::Consumable, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 100, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        let mut actor = view();
        actor.me.col = 100;
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(0), buy_price: 100, sell_price: 25 }], buyback: vec![], services: vec![] });
        let purchase = decide(&actor, &content);
        assert!(purchase.acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        assert!(matches!(purchase.action, Action::Wait { .. }));
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: ItemKindId(0), qty: 1, plus: 0, durability: 100, grade: 0 });
        actor.me.col = 0;
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
    }

    #[test]
    fn replacement_journeys_respect_capacity_and_queued_purchases_before_spending_gate_fares() {
        let mut content=pack();content.apothecary.pack_places=1;content.tuning.gate_fee=5;
        for (id,kind) in [(0,ItemKind::Weapon),(1,ItemKind::Armor)] {
            content.items.push(ItemKindDef {id:ItemKindId(id),name:format!("gear-{id}"),kind,rarity:ItemRarity::Common,attack:20,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:10,sell_price:0,weapon_type:None,armor_slot:(kind==ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso)});
        }
        let town=content.locations[0].clone();content.locations.push(LocationDef {id:LocationId(3),name:"other-hub".into(),..town});
        let floor=|number,locations|FloorDef {number,locations,boss:None,monsters:Vec::new(),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,vec![LocationId(0),LocationId(1),LocationId(2)]),floor(2,vec![LocationId(3)])];
        let mut price=content.facts[0].clone();price.id=FactKindId(3);price.name="vendor-price".into();price.args=vec![FactType::Location,FactType::Item];price.value=FactType::Col;content.facts.push(price);
        let mut actor=view();actor.me.pack.places=1;
        actor.here.routes=vec![RouteStatus {to:LocationId(3),minutes:0,fee:5}];
        actor.here.vendors=vec![VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:ItemKindId(0),buy_price:10,sell_price:0},VendorStock {kind:ItemKindId(1),buy_price:10,sell_price:0}],buyback:Vec::new(),services:Vec::new()}];
        actor.beliefs.push(BeliefStatus {fact:FactRef {kind:FactKindId(3),a:3,b:0},value:10,..zone_belief(0,0)});
        for (used,queued) in [(1,Vec::new()),(0,vec![Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:1}])] {
            actor.me.pack.used=used;let mut acts=queued.clone();
            let seen=subjective(&actor,&mut content);
            assert_eq!(replace_weapon(&Deliberation::new(&seen,&content),&content,&mut acts),None,"neither a full pack nor its already reserved last place can hold the remote weapon");
            assert_eq!(acts,queued);
        }
        actor.me.pack.used=0;let mut acts=Vec::new();let seen=subjective(&actor,&mut content);
        assert_eq!(replace_weapon(&Deliberation::new(&seen,&content),&content,&mut acts),Some(Action::Wait {minutes:360}));
        assert!(acts.contains(&Act::Buy {vendor:VendorId(0),item:ItemKindId(0),qty:1}));
        actor.here.vendors[0].stock.retain(|quote|quote.kind!=ItemKindId(0));let seen=subjective(&actor,&mut content);
        assert_eq!(replace_weapon(&Deliberation::new(&seen,&content),&content,&mut Vec::new()),Some(Action::Travel {to:LocationId(3)}),"an affordable remembered weapon is still sought when it can fit");
    }

    #[test]
    fn a_weaponless_agent_mends_an_owned_broken_blade_before_buying_another() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity: ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        let mut actor = view();
        actor.me.col = 100;
        actor.me.pack.used = 1;
        actor.me.pack.places = 1;
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: ItemKindId(0), qty: 1, plus: 2, durability: 0, grade: 0 });
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(0), buy_price: 100, sell_price: 25 }], buyback: vec![], services: vec![NpcServiceQuote::Repair {item:ItemId(3),fee:25}] });
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::NpcService { vendor: VendorId(0), service: NpcService::Repair, item: ItemId(3) }));
        assert!(turn.acts.contains(&Act::Equip {item:ItemId(3)}));
        assert!(!turn.acts.iter().any(|act|matches!(act,Act::Buy {..})));
        actor.here.vendors[0].services.clear();
        actor.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::ZERO});
        assert_eq!(decide(&actor, &content).action, Action::Repair {item:ItemId(3)});
    }

    #[test]
    fn a_training_repeat_replans_when_its_bound_source_no_longer_gives_xp() {
        let mut content = pack();
        content.tuning.xp_danger = vec![(-3, 0), (-2, 50), (-1, 120), (0, 200), (1, 300), (2, 450), (3, 650)];
        content.methods[0].steps[1].until = Some("level-at-least".into());
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(2), minutes: 30 }];
        actor.beliefs = vec![zone_belief(1, 1), zone_belief(2, 5)];
        actor.me.level = 4;
        actor.mind.goals[0].target = 8;
        let intention = actor.mind.intention.as_mut().unwrap();
        intention.step = 1;
        intention.assumptions.clear();
        intention.steps = [BoundStep::Action(Action::Travel { to: LocationId(1) }), BoundStep::Repeat { action: Action::Hunt { hours: 1 }, until: Condition::LevelAtLeast, goal: actor.mind.goals[0].kind, target: 8 }].into();
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn routine_purchases_protect_accepted_cash_but_urgent_inn_recovery_can_use_it() {
        let mut content = pack();
        for (id, name, kind, price) in [(0, "page", ItemKind::Page, 100), (1, "potion", ItemKind::Consumable, 20)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: name.into(), kind, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: price, sell_price: 0, weapon_type: None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso) });
        }
        content.verbs[1].name = "buy".into();
        content.verbs[1].resolver = "buy".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: Some("page".into()), until: None }];
        let mut actor = view();
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(0), buy_price: 100, sell_price: 0 }], buyback: vec![], services: vec![] });
        let customer = actor.me.id;
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: customer, recipient: PlayerId(1), proposal: Proposal::Pay { amount: 20, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: customer, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 20 }] } }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        actor.mind = review(&actor, &content);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        actor.commitments[0].state = CommitmentState::Proposed;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.commitments[0].state = CommitmentState::Accepted;
        actor.commitments[0].obligations[0].state = ObligationState::Kept;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.commitments[0].obligations[0].state = ObligationState::Pending;
        actor.here.vendors[0].stock[0].buy_price = 70;
        actor.here.vendors[0].stock.push(VendorStock { kind: ItemKindId(1), buy_price: 20, sell_price: 0 });
        // What is left uncommitted still covers the page, and nothing is bought beside it for the sake of having one.
        let limited = decide(&actor, &content);
        assert!(limited.acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        assert!(!limited.acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(1), qty: 1 }));
        let offer = Act::Propose { to: PlayerId(1), proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 70 }] }, want: Bundle { goods: vec![] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, via: None };
        assert!(!offer_respects_resources(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, &offer, &[Act::Buy { vendor: VendorId(0), item: ItemKindId(1), qty: 2 }]));
        actor.me.hp = 1;
        actor.here.vendors[0].stock.pop();
        actor.here.inn.as_mut().unwrap().fee = 100;
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
    }

    #[test]
    fn a_weapon_return_pending_from_a_smith_prevents_unarmed_dangerous_work() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25, weapon_type: None, armor_slot: None });
        let mut actor = view();
        actor.me.col = 0;
        actor.mind = review(&actor, &content);
        let smith = PlayerId(1);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: (actor.me.id), recipient: smith, proposal: Proposal::Commission { recipe: RecipeId(0), item: Some(ItemId(0)), materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![] }, at: actor.me.location, window: window(&subjective(&actor,&mut content), &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Return { item: ItemId(0) }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&subjective(&actor,&mut content), &content)), location: Some(actor.me.location) });
        assert!(matches!(decide(&actor, &content).action, Action::Wait { minutes: 360 }));
        actor.me.location = LocationId(1);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.location = LocationId(0);
        actor.here.location = actor.me.location;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }];
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 360 });
        actor.commitments[0].state = CommitmentState::Broken;
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
    }
}

#[cfg(test)]
mod field_treat_tests {
    use super::*;
    use a2_content::{CreatureResponse, CreatureTasteDef, EncounterGroupDef, EncounterTableDef};
    use crate::agent::fixtures::{pack, subjective, view, zone_belief};
    #[test]
    fn field_treat_spends_surplus_only_with_local_danger_evidence() {
        let mut content=pack();let mut actor=view();actor.me.location=LocationId(1);actor.me.party=None;actor.me.raid=None;
        let kind=ItemKindId(0);actor.me.larder.pantry=vec![Graded {kind,grade:3,qty:2}];
        content.locations[1].encounter_table=Some(EncounterTableId(0));
        content.encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"field".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1000}]});
        content.countryside.tastes.push(CreatureTasteDef {monster:MonsterId(0),loves:kind,hates:ItemKindId(1),loved_response:CreatureResponse::StopsToEat,hated_response:CreatureResponse::Enraged,note:String::new()});
        actor.beliefs.retain(|belief|belief.fact!=zone_belief(1,0).fact);
        let choose=|actor:&Observation,content:&mut Content|field_treat(&Deliberation::new(&subjective(actor,content),content),content,&Action::Explore,&[]);
        assert_eq!(choose(&actor,&mut content),None);
        actor.beliefs.push(zone_belief(1,5));assert_eq!(choose(&actor,&mut content),Some(Act::ThrowTreat {monster:MonsterId(0),kind,grade:3}));
        actor.me.larder.pantry[0].qty=1;assert_eq!(choose(&actor,&mut content),None);
    }
}

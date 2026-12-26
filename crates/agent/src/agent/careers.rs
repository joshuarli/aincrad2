//! Career reviews, goal lifecycles and causal reasons.
use super::*;

pub fn recent_career_shock(view: &AgentView<'_>) -> Option<EventId> {
    let recent = |time: SimTime| time.day() >= view.mind.last_review_day.unwrap_or(view.time.day) && time.day() <= view.time.day;
    // `witnessed_death` is a death during shared combat. News that a friend died elsewhere does not establish that the actor witnessed it.
    let witnessed = view.relationships.iter().flat_map(|relationship| relationship.memories.of_class(|class| class.witnessed_death || class.broken || class.betrayal))
        .filter(|memory| recent(memory.time))
        .map(|memory| (memory.time, memory.event));
    let own = view.mind.recent_shock.iter().filter(|shock| recent(shock.time)).map(|shock| (shock.time, shock.event));
    witnessed.chain(own).max_by_key(|(time, event)| (*time, std::cmp::Reverse(*event))).map(|(_, event)| event)
}

/// How many places the person knows are there: those their map shows, and those they hold to exist on someone's word.
pub(super) fn known_locations(view: &AgentView<'_>, content: &Content) -> i32 {
    let told = fact_kind(content, FactName::LocationExists).map_or(0, |kind| view.beliefs.outlines_of_kind(kind).filter(|b| b.value != 0 && b.confidence.get() >= content.tuning.assumption_confidence).count());
    i32::try_from(view.map.shown().count() + told).expect("bounded knowledge")
}

pub fn career_reasons_view(view: &AgentView<'_>, content: &Content, career: CareerId) -> Vec<Reason> {
    career_reasons(&Deliberation::new(view, content), content, career)
}

fn career_reasons(view: &Deliberation, content: &Content, career: CareerId) -> Vec<Reason> {
    top_reasons(career_candidates(view, content).into_iter().find(|candidate| candidate.id == career.0)
        .map_or_else(Vec::new, |candidate| candidate.terms))
}

pub fn career_reasons_for_change_view(view:&AgentView<'_>,content:&Content,career:CareerId,prior:&MindStatus,shock:Option<EventId>)->Vec<Reason> {
    let mut reasons=career_reasons_view(view,content,career);
    if shock.is_some_and(|_|career_switch_needs_shock(view,content,career,prior)) {
        reasons.push(Reason {reference:ReasonRef::Event(shock.expect("shock checked")),weight:1});
    }
    reasons
}

fn career_switch_needs_shock(view:&AgentView<'_>,content:&Content,career:CareerId,prior:&MindStatus)->bool {
    let Some(current_id)=prior.career else {return false;};
    let view=&Deliberation::new(view,content);
    let candidates=career_candidates(view,content);
    let Some(best)=candidates.iter().find(|candidate|candidate.allowed) else {return false;};
    if best.id!=career.0||best.id==current_id.0 {return false;}
    let current=candidates.iter().find(|candidate|candidate.id==current_id.0);
    let clears_margin=match current {
        None=>true,
        Some(current) if current.id==best.id=>false,
        Some(current) if !current.allowed=>true,
        Some(current)=>best.utility>=current.utility+i32::from(content.tuning.career_margin),
    };
    let reviews=if prior.candidate_career.is_some_and(|candidate|candidate.0==best.id) {prior.candidate_reviews.saturating_add(1)}else{1};
    !clears_margin||reviews<content.tuning.career_reviews
}

pub(super) fn target(view: &Deliberation, content: &Content, goal: GoalKindId) -> i32 {
    match content.runtime.goal_complete(goal) {
        Condition::LevelAtLeast => i32::from(view.me.level) + 1,
        Condition::WeaponPlusAtLeast => view.me.weapon.as_ref().map_or(1, |w| i32::from(w.plus) + 1),
        Condition::WalletAtLeast => score_input(i64::from(view.me.col) + i64::from(content.population.wallet)),
        Condition::KnowledgeSalesAtLeast => i32::from(content.tuning.knowledge_sales_week_target),
        Condition::ProficiencyAtLeast => 1000,
        Condition::LocationKnown => location_selector(view, content, Selector::FrontierTarget).map_or(-1, |l| i32::from(l.0)),
        Condition::KnownLocationsAtLeast => known_locations(view, content) + 1,
        Condition::OwnsTargetItem => view.me.quests.iter().chain(&view.here.quest_givers).filter(|quest| !quest.completed)
            .filter(|quest| !view.me.inventory.iter().any(|entry| entry.kind == quest.reward && entry.qty > 0) && wants_reward(view, content, quest.reward))
            .min_by_key(|quest| quest.quest).map(|quest| i32::from(quest.reward.0))
            // With no reward worth going after, what they want is whatever their belt is short of.
            .or_else(|| super::life::wanted_remedy(view, content).map(|kind| i32::from(kind.0))).unwrap_or(-1),
        Condition::BossDefeated | Condition::Ongoing => 0,
        unknown => panic!("unregistered goal condition {unknown:?}"),
    }
}

pub(crate) fn goal_completed(view: &Deliberation, content: &Content, goal: &GoalStatus) -> bool {
    match content.runtime.goal_complete(goal.kind) {
        Condition::OwnsTargetItem => u16::try_from(goal.target).ok().is_some_and(|kind| view.me.inventory.iter().any(|entry| entry.kind == ItemKindId(kind) && entry.qty > 0) || view.me.larder.pantry.iter().any(|held| held.kind == ItemKindId(kind))),
        Condition::LevelAtLeast => i32::from(view.me.level) >= goal.target,
        Condition::WeaponPlusAtLeast => view.me.weapon.as_ref().is_some_and(|w| i32::from(w.plus) >= goal.target),
        Condition::WalletAtLeast => i64::from(view.me.col) >= i64::from(goal.target),
        Condition::KnowledgeSalesAtLeast => i64::from(view.me.knowledge_sales_this_week) >= i64::from(goal.target),
        Condition::ProficiencyAtLeast => view.me.skills.iter().filter(|s| Some(s.skill) == practised_skill(view, content)).any(|s| i32::from(s.proficiency.get()) >= goal.target),
        Condition::LocationKnown => goal.target >= 0 && u16::try_from(goal.target).ok().is_some_and(|id| zone_danger(view, content, LocationId(id)).is_some()),
        Condition::KnownLocationsAtLeast => known_locations(view, content) >= goal.target,
        Condition::BossDefeated => content.runtime.chronicle(ChronicleName::BossCleared).is_some_and(|cleared| view.last_outcome.as_ref().is_some_and(|outcome| outcome.events.iter().any(|event| *event == content.chronicle_kinds[cleared.index()].name))),
        Condition::Ongoing => false,
        unknown => panic!("unregistered goal condition {unknown:?}"),
    }
}

/// Origin references survive later method choices; stored plan terms explain the chosen work.
pub fn goal_reasons_view(view: &AgentView<'_>, content: &Content, goal: &GoalStatus) -> Vec<Reason> {
    goal_reasons(&Deliberation::new(view, content), goal, &mut |career| career_reasons_view(view, content, career))
}

/// [`goal_reasons_view`] of each of several goals that one review took up or let go. They share what `cache` holds of the review, and what
/// speaks for the career they come from is asked once.
pub fn reasons_of_goals<'g>(view: &AgentView<'_>, content: &Content, goals: impl IntoIterator<Item = &'g GoalStatus>, cache: &DeliberationCache) -> Vec<Vec<Reason>> {
    let view = &Deliberation::counted_cached(view, content, None, cache);
    let mut asked: Vec<(CareerId, Vec<Reason>)> = Vec::new();
    goals.into_iter().map(|goal| goal_reasons(view, goal, &mut |career| {
        if let Some((_, reasons)) = asked.iter().find(|(before, _)| *before == career) { return reasons.clone(); }
        let reasons = career_reasons(view, content, career);
        asked.push((career, reasons.clone()));
        reasons
    })).collect()
}

fn goal_reasons(view: &Deliberation, goal: &GoalStatus, of_career: &mut dyn FnMut(CareerId) -> Vec<Reason>) -> Vec<Reason> {
    let mut reasons = match &goal.origin {
        GoalOrigin::Career(career) => of_career(*career),
        GoalOrigin::Event(event) => vec![Reason { reference: ReasonRef::Event(*event), weight: goal.priority }],
        GoalOrigin::Commitment(commitment) => vec![Reason { reference: ReasonRef::Commitment(*commitment), weight: goal.priority }],
        GoalOrigin::Relationship(player) => view.relationships.with(*player)
            .map_or_else(Vec::new, |edge| edge.memories.iter().enumerate().map(|(slot, memory)| Reason {
                reference: ReasonRef::Memory { about: *player, slot: u8::try_from(slot).expect("bounded memory ring") }, weight: i32::from(memory.weight),
            }).collect()),
    };
    if let Some(intention) = &view.mind.intention
        && view.mind.goals.get(usize::from(intention.goal)).is_some_and(|active| active.kind == goal.kind && active.created == goal.created && active.target == goal.target) {
        reasons.extend(intention.reasons.clone());
        if let Some(commitment) = failed_social_commitment(view, intention) {
            reasons.push(Reason { reference: ReasonRef::Commitment(commitment.id), weight: goal.priority });
        }
    }
    top_reasons(reasons)
}

pub(super) fn goal_progress(view: &Deliberation, content: &Content, goal: &GoalStatus) -> Permille {
    if goal_completed(view, content, goal) { return Permille::ONE; }
    let value = match content.runtime.goal_complete(goal.kind) {
        Condition::LevelAtLeast => {
            let attained = i32::from(view.me.level) * 1000 + ratio(view.me.xp.min(view.me.xp_next), view.me.xp_next);
            i32::try_from(mul_div(i64::from(attained), 1, i64::from(goal.target.max(1)))).expect("level progress fits")
        }
        Condition::WeaponPlusAtLeast => ratio(u32::from(view.me.weapon.as_ref().map_or(0, |weapon| weapon.plus)), u32::try_from(goal.target.max(1)).expect("positive weapon target")),
        Condition::KnowledgeSalesAtLeast => ratio(view.me.knowledge_sales_this_week, u32::try_from(goal.target.max(1)).expect("positive knowledge sales target")),
        Condition::WalletAtLeast => ratio(view.me.col, u32::try_from(goal.target.max(1)).expect("positive wallet target")),
        Condition::KnownLocationsAtLeast => ratio(u32::try_from(known_locations(view, content)).expect("location count nonnegative"), u32::try_from(goal.target.max(1)).expect("positive discovery target")),
        Condition::ProficiencyAtLeast => view.me.skills.iter().filter(|skill| Some(skill.skill) == practised_skill(view, content)).map(|skill| i32::from(skill.proficiency.get())).max().unwrap_or(0),
        Condition::Ongoing | Condition::LocationKnown | Condition::BossDefeated | Condition::OwnsTargetItem => 0,
        unknown => panic!("unregistered goal progress {unknown:?}"),
    };
    Permille::new(value)
}

pub(super) fn condition(view: &Deliberation, content: &Content, goal: &GoalStatus, name: Condition) -> bool {
    match name {
        Condition::CreelFull => life::water::creel_full(view, content),
        Condition::GameBagFull => life::game::bag_full(view, content),
        Condition::FatigueHigh => view.me.fatigue >= content.tuning.emergency_fatigue || hunt_fatigue_budget_exhausted(view, content),
        Condition::CraftUnslotted => practised_skill(view, content).is_none_or(|id| !view.me.skills.iter().any(|s| s.skill == id)),
        Condition::FriendUnavailable => {
            match &goal.origin {
                GoalOrigin::Relationship(player) => !view.relationships.with(*player).is_some_and(|r| r.friend && r.affinity > 0 && !r.dead),
                GoalOrigin::Career(_) if content.runtime.goal(GoalName::KeepCompany) == Some(goal.kind) => false,
                _ => friend(view).is_none_or(|id| !view.relationships.with(id).is_some_and(|r| r.friend && r.affinity > 0 && !r.dead)),
            }
        }
        Condition::NoUpgradePath => best_smith(view, content).is_none() && skill_id(content, SkillName::Smithing).is_none_or(|id| !view.me.skills.iter().any(|s| s.skill == id))
            && npc_smith_location(view, content).is_none(),
        Condition::NothingSellable => view.knowledge_where(content, |kind, confidence| content.facts[kind.index()].price > 0 && confidence.get() >= content.tuning.assumption_confidence).next().is_none()
            && !view.me.inventory.iter().any(|i| i.qty > 0 && content.items[i.kind.index()].kind == ItemKind::Guide),
        Condition::NoSafeHuntingZone => hunting_zone(view, content, true).is_none()
            && !view.known_locations(content).iter().map(|id| &content.locations[id.index()]).any(|place| !place.safe && place.kind!=a2_content::LocationKind::Boss
                && !content.is_retired(place.id)
                && route(view, content, place.id).is_some() && zone_danger(view, content, place.id).is_none()),
        Condition::RaidLevelReady => u16::from(view.me.level) >= raid_level_asked(view, content),
        Condition::UpgradeMaterialsOwned => upgrade_deficit(view, content) == 0,
        Condition::QuestItemsOwned => view.me.quests.iter().any(|quest| quest.accepted && !quest.completed && quest_ready(view, content, quest)),
        Condition::SourceExhausted => completed_empty_hunt(view),
        Condition::NoProfitableTrade => {
            let mut compared = false;
            for vendor in &view.here.vendors {
                for quote in &vendor.stock {
                    if content.items[quote.kind.index()].kind != ItemKind::Material { continue; }
                    if let Some(market) = belief(view, content, FactName::MarketPrice, u32::from(quote.kind.0), 0) {
                        compared = true;
                        if i64::from(market.value) > i64::from(quote.buy_price) { return false; }
                    }
                    if let Some(kind) = fact_kind(content, FactName::VendorPrice) {
                        for source in view.beliefs.outlines_of_kind(kind).filter(|b| b.fact.b == u32::from(quote.kind.0)) {
                            compared = true;
                            if source.value >= 0 && i64::from(quote.sell_price) > i64::from(source.value) { return false; }
                        }
                    }
                }
            }
            // Bulk bought by the unit elsewhere is worth carrying here if this town pays more for it.
            if let (Some(market), Some(kind)) = (&view.here.life.market, fact_kind(content, FactName::StockPrice)) {
                for source in view.beliefs.outlines_of_kind(kind).filter(|belief| belief.fact.a != u32::from(view.me.location.0)) {
                    let Some(paid) = usize::try_from(source.fact.b).ok().and_then(|stock| market.sell.get(stock)) else { continue; };
                    compared = true;
                    if source.value >= 0 && i64::from(*paid) > i64::from(source.value) { return false; }
                }
            }
            if let Some(kind) = fact_kind(content, FactName::MarketPrice) {
                for market in view.beliefs.outlines_of_kind(kind) {
                    let Ok(raw) = u16::try_from(market.fact.a) else { continue; };
                    let Some(item) = content.items.get(usize::from(raw)) else { continue; };
                    if item.kind != ItemKind::Material { continue; }
                    compared = true;
                    if i64::from(market.value) > i64::from(item.sell_price) { return false; }
                }
            }
            compared
        },
        Condition::KnowledgeSalesAtLeast | Condition::LevelAtLeast | Condition::WeaponPlusAtLeast | Condition::WalletAtLeast | Condition::ProficiencyAtLeast | Condition::KnownLocationsAtLeast | Condition::LocationKnown | Condition::BossDefeated | Condition::Ongoing | Condition::OwnsTargetItem => goal_completed(view, content, goal),
    }
}

pub fn trace_view(view: &AgentView<'_>, content: &Content) -> DecisionTrace {
    let view = &Deliberation::new(view, content);
    let methods = method_candidates(view, content);
    let alternative = methods.iter().find(|c| c.allowed).map_or(0, |c| c.utility);
    DecisionTrace {
        retention: view.mind.intention.as_ref().map(|i| {
            let protected = now(view) < i.protected_until;
            let assumptions_valid = assumptions_valid(view, i);
            let inertia = i32::from(content.tuning.method_margin);
            RetentionScore { method: i.method, current: i.utility, best_alternative: alternative, inertia, protected, assumptions_valid,
                retained: assumptions_valid && planned_purchases_fit(view, content, i) && !training_source_exhausted(view, content, i) && !social_step_failed(view, i) && (view.failures.is_empty() || planned_episode_succeeded(view, i)) && (protected || alternative <= i.utility + inertia) }
        }),
        careers: career_candidates(view, content), methods,
        proposals: view.inbox.iter().filter_map(|m| match &m.content {
            MessageContent::Proposal(proposal) => Some(proposal_score(view, content, m, proposal)), _ => None,
        }).collect(),
        obligations: view.commitments.iter().filter(|c| matches!(c.state, CommitmentState::Accepted | CommitmentState::Active))
            .map(|c| obligation_score(view, content, c, alternative)).collect(),
    }
}

#[derive(Serialize)]
pub struct RaidReviewProbe {
    pub selected_call_boss: Option<BossId>,
    pub reachable: Option<ReachableRaidCall>,
    pub first_gate_vetoes: Vec<(MethodId, ConsiderationId)>,
    pub viable_methods: Vec<CandidateScore>,
    pub retention: Option<RetentionScore>,
    pub held_intention: Option<IntentionStatus>,
    pub turn_in_sampled_view: Turn,
}

#[derive(Serialize)]
pub struct ReachableRaidCall {
    pub organizer: PlayerId,
    pub location: LocationId,
    pub minutes_to_start: u32,
    pub travel_minutes: u32,
    pub visible: bool,
    pub friend: bool,
}

pub fn raid_review_probe(observation: &Observation, content: &Content, boss: BossId) -> RaidReviewProbe {
    let view = AgentView::from_observation(observation);
    let deliberation = Deliberation::new(&view, content);
    let reachable = joinable_raid_meeting(&deliberation, content, boss).map(|(organizer, location)| {
        let meeting = belief(&deliberation, content, FactName::RaidMeeting, u32::from(boss.0), organizer.0)
            .expect("the selected call has a held start");
        let start = u32::try_from(meeting.value).expect("the selected call has a valid start");
        ReachableRaidCall {
            organizer, location, minutes_to_start: start - now(&view).0,
            travel_minutes: travel_minutes_view(&view, content, location).expect("the selected call is reachable"),
            visible: view.here.players.iter().any(|player| player.player == organizer),
            friend: view.relationships.is_friend(organizer),
        }
    });
    let first_gate_vetoes = view.mind.goals.iter().filter(|goal| {
        !content.is_retired(goal.kind) && content.runtime.goal_name(goal.kind) == Some(GoalName::ClearBoss)
    }).flat_map(|goal| content.goals[goal.kind.index()].methods.iter().copied()).filter(|&id| !content.is_retired(id))
        .filter_map(|id| content.methods[id.index()].considerations.iter()
            .find(|term| weigh(&deliberation, content, term).refusal.is_some())
            .map(|term| (id, term.consideration))).collect();
    let trace = trace_view(&view, content);
    RaidReviewProbe {
        selected_call_boss: joinable_raid(&deliberation, content).map(|(id, _, _)| id),
        reachable, first_gate_vetoes,
        viable_methods: trace.methods.into_iter().filter(|method| method.allowed).collect(),
        retention: trace.retention, held_intention: view.mind.intention.clone(),
        turn_in_sampled_view: decide_view(&view, content),
    }
}

/// Where a goal taken up on instruction stands after one review of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PursuitState { Underway, Achieved, Abandoned }

/// One step of an instructed goal: the mind to hand back at the next wake, and the turn it chose.
#[derive(Clone, Debug)]
pub struct PursuitStep { pub mind: MindStatus, pub state: PursuitState, pub method: Option<MethodId>, pub turn: Turn }

/// Plans one goal with the native methods over the actor's own view. The goal replaces the
/// career's goals, and no daily review changes it. `held` is the mind the last step returned.
pub fn pursue(observation: &Observation, content: &Content, goal: GoalKindId, held: Option<&MindStatus>) -> PursuitStep {
    let mut seen = observation.clone();
    if let Some(held) = held.filter(|mind| mind.goals.iter().any(|active| active.kind == goal)) { seen.mind = held.clone(); }
    else {
        let wanted = |career: &a2_content::CareerDef| career.goals.iter().find(|(id, _)| *id == goal).map(|(_, priority)| *priority);
        let career = seen.mind.career.or_else(|| content.careers.iter().filter(|career| !content.is_retired(career.id)).max_by_key(|career| (wanted(career), std::cmp::Reverse(career.id))).map(|career| career.id)).expect("a playable pack has a career");
        let view = AgentView::from_observation(observation);
        let (target, created) = (target(&Deliberation::new(&view, content), content, goal), now(&view));
        seen.mind.goals = [GoalStatus { kind: goal, origin: GoalOrigin::Career(career), target, priority: 1000, progress: Permille::ZERO, failures: 0, abandonment: Vec::new(), created }].into();
        seen.mind.career = Some(career);
        seen.mind.intention = None;
    }
    seen.mind.last_review_day = Some(seen.time.day);
    let (mind, _, transitions) = review_with_transitions_view(&AgentView::from_observation(&seen), content);
    let state = transitions.iter().find_map(|transition| match transition {
        GoalTransition::Achieved(done) if done.kind == goal => Some(PursuitState::Achieved),
        GoalTransition::Abandoned(left) if left.kind == goal => Some(PursuitState::Abandoned),
        _ => None,
    }).unwrap_or(PursuitState::Underway);
    let method = mind.intention.as_ref().map(|intention| intention.method);
    seen.mind = mind;
    let turn = decide_view(&AgentView::from_observation(&seen), content);
    PursuitStep { mind: seen.mind, state, method, turn }
}

/// Daily strategy changes are distinct from wake-level plan progress and recovery.
pub fn review_view(view: &AgentView<'_>, content: &Content) -> MindStatus {
    review_with_cause_view(view, content).0
}

pub fn review_with_cause_view(view: &AgentView<'_>, content: &Content) -> (MindStatus, ReviewCause) {
    let (mind, cause, _) = review_with_transitions_view(view, content);
    (mind, cause)
}

/// Lifecycle events are captured at mutation boundaries, including same-time re-adoption.
pub fn review_with_transitions_view(view: &AgentView<'_>, content: &Content) -> (MindStatus, ReviewCause, Vec<GoalTransition>) {
    review_in_view(&mut view.clone(), content)
}

/// Reviews the mind of whoever `observation` is of, and returns the reviewed mind.
///
/// Methods are chosen as the reviewed mind would choose them, which is the same
/// observation around another mind. That mind is put into `observation` for as long as
/// the choosing takes and the one it came with is put back, so a review_view never copies what
/// someone sees in order to think about it. `observation` is the same before and after.
pub fn review_in_view(observation:&mut AgentView<'_>,content:&Content)->(MindStatus,ReviewCause,Vec<GoalTransition>) {review_counted_in_view(observation,content,None)}

pub fn review_counted_in_view(observation: &mut AgentView<'_>, content: &Content,diagnostics:Option<&crate::instrumentation::DecisionTallies>) -> (MindStatus, ReviewCause, Vec<GoalTransition>) {
    let cache = DeliberationCache::default();
    review_counted_in_view_cached(observation, content, diagnostics, &cache)
}

pub fn review_counted_in_view_cached(observation: &mut AgentView<'_>, content: &Content,diagnostics:Option<&crate::instrumentation::DecisionTallies>, cache: &DeliberationCache) -> (MindStatus, ReviewCause, Vec<GoalTransition>) {
    crate::allocation::phase(crate::allocation::Phase::Review, || {
    let (mind, mut cause, transitions, finishing_discovery, at) = match reviewed_goals(&Deliberation::counted_cached(observation, content, diagnostics, cache), content) {
        Goals::Reviewed { mind, cause, transitions, finishing_discovery, at } => (mind, cause, transitions, finishing_discovery, at),
        Goals::Settled(mind, cause, transitions) => return (mind, cause, transitions),
    };
    let held = std::mem::replace(&mut observation.mind, mind);
    // A discovery plan keeps its remaining exploration through goal completion.
    // Other plans compete normally once their protection deadline expires.
    let keep_intention = observation.mind.intention.as_ref().is_some_and(|intention| finishing_discovery || at < intention.protected_until);
    if let Some(counts)=diagnostics {counts.note(crate::instrumentation::Stage::MethodRetention,None,if keep_intention {Err(crate::instrumentation::Reason::Protected)}else{Ok(())});}
    let chosen = if keep_intention { None } else {
        let reviewed = Deliberation::counted_cached(observation, content, diagnostics, cache);
        let minimum_utility = reviewed.mind.intention.as_ref()
            .map(|intention| intention.utility + i32::from(content.tuning.method_margin));
        best_method_candidate(&reviewed, content, minimum_utility).and_then(|(best, steps)| {
            let goal_slot = best.goal.expect("method has goal");
            let method = &content.methods[usize::from(best.id)];
            let assumptions = assumptions(&reviewed, content, steps.iter());
            Some(IntentionStatus { goal: goal_slot, method: (method.id), step: 0, steps:steps.into_iter().collect(), last_step_at: at, assumptions:assumptions.into_iter().collect(), utility: best.utility,
                started: at, protected_until: at.plus_minutes(u32::from(method.min_minutes)), failures: 0, reasons: top_reasons(best.terms).into_iter().collect() })
        })
    };
    if let Some(intention) = chosen {
        if cause == ReviewCause::Retained { cause = if observation.mind.intention.is_some() { ReviewCause::Voluntary } else { ReviewCause::Initial }; }
        observation.mind.intention = Some(intention);
    }
    if let Some(mut intention) = observation.mind.intention.take() {
        let reviewed = Deliberation::counted_cached(observation, content, diagnostics, cache);
        materialize(&reviewed, content, &mut intention);
        if intention.started == at {
            let mut reasons:Vec<_> = intention.reasons.iter().cloned().collect();
            reasons.extend(intention.assumptions.iter().filter_map(|a| {
                let belief = reviewed.beliefs.outline_of(&a.fact)?;
                let reference = ReasonRef::Belief(a.fact.clone());
                if intention.reasons.iter().any(|r| r.reference == reference) { return None; }
                Some(Reason { reference, weight: i32::from(belief.confidence.get()) })
            }));
            intention.reasons = top_reasons(reasons).into_iter().collect();
        }
        observation.mind.intention = Some(intention);
    }
    (std::mem::replace(&mut observation.mind, held), cause, transitions)
    })
}

/// What the first half of a review_view comes to.
enum Goals {
    /// Nothing further to weigh: this is the review_view's answer.
    Settled(MindStatus, ReviewCause, Vec<GoalTransition>),
    /// Career and goals are reviewed and a method is still to be chosen. Remaining
    /// discovery exploration preserves that plan; `at` is the time.
    Reviewed { mind: MindStatus, cause: ReviewCause, transitions: Vec<GoalTransition>, finishing_discovery: bool, at: SimTime },
}

/// The first half of a review_view: career and goals, judged with the mind as it stands.
fn reviewed_goals(view: &Deliberation<'_, '_>, content: &Content) -> Goals {
    let mut transitions = Vec::new();
    let mut mind = view.mind.clone();
    let mut cause = ReviewCause::Retained;
    if !view.me.alive || content.careers.is_empty() { return Goals::Settled(mind, cause, transitions); }
    remember_training_outcome(view, content, &mut mind);
    let daily = mind.last_review_day != Some(view.time.day);
    if daily {
        let candidates = career_candidates(view, content);
        let best = candidates.iter().find(|c| c.allowed).expect("no feasible career in playable pack");
        let current = mind.career.as_ref().and_then(|career| candidates.iter().find(|c| c.id == career.0));
        let shock = recent_career_shock(view).is_some();
        let margin = if shock { i32::try_from(mul_div(i64::from(content.tuning.career_margin), i64::from(content.agent_scoring.career_shock_margin_share), 1000)).expect("margin fits") } else { i32::from(content.tuning.career_margin) };
        let required = if shock { u8::try_from(mul_div(i64::from(content.tuning.career_reviews), i64::from(content.agent_scoring.career_shock_reviews_share), 1000)).expect("review count fits").max(1) } else { content.tuning.career_reviews };
        let should_switch = match current {
            None => true,
            Some(current) if current.id == best.id => { mind.candidate_career = None; mind.candidate_reviews = 0; false }
            Some(current) if !current.allowed || best.utility >= current.utility + margin => {
                if mind.candidate_career.as_ref().is_some_and(|c| c.0 == best.id) {
                    mind.candidate_reviews = mind.candidate_reviews.saturating_add(1);
                } else {
                    let def = &content.careers[usize::from(best.id)];
                    mind.candidate_career = Some(def.id);
                    mind.candidate_reviews = 1;
                }
                mind.candidate_reviews >= required
            }
            Some(_) => { mind.candidate_career = None; mind.candidate_reviews = 0; false }
        };
        if should_switch {
            cause = if mind.career.is_none() { ReviewCause::Initial } else { ReviewCause::CareerChanged };
            let def = &content.careers[usize::from(best.id)];
            mind.career = Some(def.id);
            mind.career_since = now(view);
            mind.candidate_career = None;
            mind.candidate_reviews = 0;
            for goal in mind.goals.drain(..) {
                transitions.push(if goal_completed(view, content, &goal) { GoalTransition::Achieved(goal) } else { GoalTransition::Abandoned(goal) });
            }
            mind.intention = None;
        }
        mind.last_review_day = Some(view.time.day);
    }
    if emergency(view, content) {
        if let Some(intention) = mind.intention.as_mut()
            && let Some(BoundStep::Repeat { until, goal: kind, target, .. }) = intention.steps.get(usize::from(intention.step))
            && mind.goals.get(usize::from(intention.goal)).is_some_and(|goal| condition(view, content, &step_goal(goal, kind, *target), *until)) {
            intention.step = intention.step.checked_add(1).expect("bounded repeated step");
        }
        return Goals::Settled(mind, ReviewCause::Emergency, transitions);
    }
    if let Some(mut intention) = mind.intention.take() {
        let method = &content.methods[intention.method.index()];
        let priority = mind.goals.get(usize::from(intention.goal)).map_or(0, |g| g.priority);
        let (utility, allowed) = super::utility(view, content, &method.considerations, priority);
        intention.utility = utility;
        let valid = allowed && !content.is_retired(intention.method) && assumptions_valid(view, &intention) && !training_source_exhausted(view, content, &intention) && !life::water::line_out_of_reach(view, &intention) && planned_purchases_fit(view, content, &intention);
        if social_step_failed(view, &intention) || !view.failures.is_empty() && !planned_episode_succeeded(view, &intention) {
            cause = ReviewCause::Failure;
            if let Some(goal) = mind.goals.get_mut(usize::from(intention.goal)) { goal.failures = goal.failures.saturating_add(1); }
        } else if valid {
            advance(view, content, &mut intention);
            materialize(view, content, &mut intention);
            let blocked = matches!(intention.steps.get(usize::from(intention.step)), Some(BoundStep::Pending { .. }))
                && now(view) >= intention.started.plus_minutes(u32::from(content.tuning.max_episode_minutes));
            if blocked {
                if let Some(goal) = mind.goals.get_mut(usize::from(intention.goal)) { goal.failures = goal.failures.saturating_add(1); }
                cause = ReviewCause::Failure;
            } else if usize::from(intention.step) < intention.steps.len() { mind.intention = Some(intention); }
            else if let Some(goal) = mind.goals.get(usize::from(intention.goal)).filter(|goal| !goal_completed(view, content, goal))
                && let Some(steps) = bind_method(view, content, goal, intention.method, 0) {
                // A method cycle can repeat while its purpose remains unmet. Retain
                // the tenure and original protection deadline across those cycles.
                intention.steps = steps.into_iter().collect();
                intention.step = 0;
                intention.last_step_at = now(view);
                intention.assumptions = assumptions(view, content, intention.steps.iter());
                materialize(view, content, &mut intention);
                mind.intention = Some(intention);
            } else if cause == ReviewCause::Retained { cause = ReviewCause::MethodCompleted; }
        } else if cause == ReviewCause::Retained { cause = ReviewCause::AssumptionBroken; }
    }
    // Slot indexes in an intention refer to this vector, so compaction always invalidates it.
    for goal in &mut mind.goals {
        let definition = &content.goals[goal.kind.index()];
        for index in 0..definition.abandon_if.len() {
            let index = u8::try_from(index).expect("bounded goal predicates");
            if condition(view, content, goal, content.runtime.goal_abandon(goal.kind, usize::from(index))) {
                if !goal.abandonment.iter().any(|timer| timer.condition == index) { goal.abandonment.push(GoalAbandonStatus { condition: index, since: now(view) }); }
            } else { goal.abandonment.retain(|timer| timer.condition != index); }
        }
    }
    let quest_cleanup = mind.intention.as_ref().filter(|_| view.me.quests.iter().any(|quest| quest.accepted && !quest.completed))
        .filter(|intention| intention.steps.iter().skip(usize::from(intention.step)).any(|step| match step {
            BoundStep::Act(Act::TurnIn { .. }) => true,
            BoundStep::Pending { method, step, .. } => match content.methods[method.index()].steps[usize::from(*step)].operator {
                StepOperator::Verb(id) => content.runtime.verb_name(id) == Some(VerbName::TurnIn), _ => false,
            },
            _ => false,
        })).map(|intention| intention.goal);
    // Charting a waypoint can satisfy the count before its planned exploration.
    // Finish that authored field work while its assumptions and admission remain valid.
    let discovery_cleanup=mind.intention.as_ref().filter(|intention|view.mind.goals.get(usize::from(intention.goal))
        .is_some_and(|goal|content.runtime.goal_name(goal.kind)==Some(GoalName::Discover)))
        .filter(|intention|intention.steps.iter().skip(usize::from(intention.step)).any(|step|match step {
            BoundStep::Action(Action::Explore)=>true,
            BoundStep::Pending {method,step,..}=>matches!(content.methods[method.index()].steps[usize::from(*step)].operator,
                StepOperator::Verb(id) if content.runtime.verb_name(id)==Some(VerbName::Explore)),
            _=>false,
        })).map(|intention|intention.goal);
    let previous = mind.goals.len();
    mind.goals.retain(|goal| {
        let retain = !goal.abandonment.iter().any(|timer| now(view).0.saturating_sub(timer.since.0) >= u32::from(content.goals[goal.kind.index()].abandon_if[usize::from(timer.condition)].days) * MINUTES_PER_DAY);
        if !retain { transitions.push(if goal_completed(view, content, goal) { GoalTransition::Achieved(goal.clone()) } else { GoalTransition::Abandoned(goal.clone()) }); }
        retain
    });
    mind.goals.retain(|goal| {
        let complete = goal_completed(view, content, goal);
        let cleanup = quest_cleanup.or(discovery_cleanup).is_some_and(|slot| view.mind.goals.get(usize::from(slot)).is_some_and(|active| active.kind == goal.kind));
        let retain = !content.is_retired(goal.kind) && (!complete || cleanup) && u16::from(goal.failures) < content.goals[goal.kind.index()].abandon_after_failures;
        if !retain { transitions.push(if complete { GoalTransition::Achieved(goal.clone()) } else { GoalTransition::Abandoned(goal.clone()) }); }
        retain
    });
    if mind.goals.len() != previous {
        mind.intention = None;
        if cause == ReviewCause::Retained || cause == ReviewCause::MethodCompleted { cause = ReviewCause::GoalCompleted; }
    }
    let renew_discovery=transitions.iter().any(|transition|matches!(transition,GoalTransition::Achieved(goal)
        if content.runtime.goal_name(goal.kind)==Some(GoalName::Discover)));
    if daily || renew_discovery {
        let career = &content.careers[mind.career.as_ref().expect("career chosen").index()];
        let mut proposals = career.goals.clone();
        if let Some(aim)=view.me.group.as_ref().and_then(|group|group.guild.aim.as_ref()) {
            let wanted=match aim {a2_protocol::GuildAim::Boss(_)=>GoalName::ClearBoss,a2_protocol::GuildAim::Chart(_)=>GoalName::Discover,a2_protocol::GuildAim::Purse(_)=>GoalName::EarnCol,a2_protocol::GuildAim::Recruits(_)=>GoalName::KeepCompany};
            for (kind,priority) in &mut proposals {if content.runtime.goal_name(*kind)==Some(wanted){*priority=priority.saturating_add(content.guilds.aim_weight);}}
        }
        proposals.sort_by_key(|(id, priority)| (std::cmp::Reverse(*priority), *id));
        for (id, priority) in proposals {
            if !daily && content.runtime.goal_name(id)!=Some(GoalName::Discover) {continue;}
            if content.is_retired(id) { continue; }
            if let Some(goal) = mind.goals.iter_mut().find(|g| g.kind == id) { goal.priority = i32::from(priority); continue; }
            if mind.goals.len() == 3 { break; }
            let def = &content.goals[id.index()];
            if content.runtime.goal_complete(def.id) == Condition::KnowledgeSalesAtLeast && view.me.knowledge_sales_this_week >= u32::from(content.tuning.knowledge_sales_week_target) { continue; }
            mind.goals.push(GoalStatus { kind: id, origin: if Some(def.id) == content.runtime.goal(GoalName::KeepCompany) { friend(view).and_then(|id| view.relationships.with(id)).map_or_else(|| GoalOrigin::Career(mind.career.expect("career chosen")), |r| GoalOrigin::Relationship(r.player)) } else { GoalOrigin::Career(mind.career.expect("career chosen")) }, abandonment: Vec::new(), target: target(view, content, id), priority: i32::from(priority), progress: Permille::ZERO, failures: 0, created: now(view) });
            transitions.push(GoalTransition::Adopted(mind.goals.last().expect("goal just adopted").clone()));
        }
    }
    for goal in &mut mind.goals { goal.progress = goal_progress(view, content, goal); }
    Goals::Reviewed { mind, cause, transitions, finishing_discovery: discovery_cleanup.is_some(), at: now(view) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{review,review_with_cause,review_with_transitions,decide,career_reasons,subjective,pack,view,zone_belief};
    use a2_base::fixed::Curve;
    use a2_content::*;

    #[test]
    fn missing_training_danger_does_not_abandon_an_unmet_level_goal() {
        let mut content = pack();
        content.goals[0].abandon_if = vec![GoalAbandonDef { condition: "no-safe-hunting-zone".into(), days: 0 }];
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.beliefs.clear();
        actor.time.minute_of_day += 60;
        let (mind, _, transitions) = review_with_transitions(&actor, &content);
        assert_eq!(mind.goals.len(), 1);
        assert!(!transitions.iter().any(|transition| matches!(transition, GoalTransition::Abandoned(_))));
        actor.beliefs = vec![zone_belief(1, 20), zone_belief(2, 20)];
        let (mind, _, transitions) = review_with_transitions(&actor, &content);
        assert!(mind.goals.is_empty());
        assert!(transitions.iter().any(|transition| matches!(transition, GoalTransition::Abandoned(_))));
    }

    #[test]
    fn career_company_goal_does_not_abandon_itself_while_looking_for_a_friend() {
        let mut content=pack();
        let goal=GoalKindId(1);let method=MethodId(1);let hang_out=VerbId(2);
        content.goals.push(GoalDef {id:goal,name:"keep-company".into(),complete:"ongoing".into(),abandon_after_failures:3,abandon_if:vec![GoalAbandonDef {condition:"friend-unavailable".into(),days:0}],methods:vec![method]});
        content.careers[0].goals.push((goal,600));
        content.verbs.push(VerbDef {id:hang_out,name:"hang-out".into(),kind:VerbKind::Action,resolver:"hang-out".into(),describe:String::new(),min_minutes:30,max_minutes:120,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        content.methods.push(MethodDef {id:method,name:"meet-company".into(),goal,min_minutes:60,considerations:Vec::new(),steps:vec![StepDef {operator:StepOperator::Verb(hang_out),selector:None,argument:None,until:None}],says:String::new()});
        let mut actor=view();actor.mind=review(&actor,&content);
        let held=actor.mind.goals.iter().find(|held|held.kind==goal).expect("the career offers Keep Company");
        assert_eq!(held.origin,GoalOrigin::Career(CareerId(0)));
        actor.time.day=1;
        let (mind,_,transitions)=review_with_transitions(&actor,&content);
        assert!(mind.goals.iter().any(|held|held.kind==goal),"a career goal can use a tavern to meet someone before it has a friend");
        assert!(!transitions.iter().any(|transition|matches!(transition,GoalTransition::Abandoned(held) if held.kind==goal)));

        let mut relationship_goal=actor;
        relationship_goal.mind.goals.iter_mut().find(|held|held.kind==goal).expect("the career offers Keep Company").origin=GoalOrigin::Relationship(PlayerId(1));
        relationship_goal.time.day=1;
        let (mind,_,transitions)=review_with_transitions(&relationship_goal,&content);
        assert!(!mind.goals.iter().any(|held|held.kind==goal && matches!(held.origin,GoalOrigin::Relationship(PlayerId(1)))),"a goal for a specific unavailable friend should end");
        assert!(transitions.iter().any(|transition|matches!(transition,GoalTransition::Abandoned(held) if held.kind==goal && matches!(held.origin,GoalOrigin::Relationship(PlayerId(1))))));
    }

    #[test]
    fn review_restores_the_subjective_view_on_every_return_path() {
        let mut content = pack();
        let mut actor = view();
        for (alive, empty_careers, injured) in [(true, false, false), (false, false, false), (true, true, false), (true, false, true)] {
            actor.me.alive = alive;
            actor.me.hp = if injured { 1 } else { actor.me.hp_max };
            let careers = if empty_careers { std::mem::take(&mut content.careers) } else { Vec::new() };
            let mut observed = subjective(&actor, &mut content);
            let before = observed.clone().into_observation();
            let (_, cause, _) = review_in_view(&mut observed, &content);
            assert_eq!(observed.into_observation(), before);
            assert_eq!(cause, if !alive || empty_careers { ReviewCause::Retained } else if injured { ReviewCause::Emergency } else { ReviewCause::Initial });
            if empty_careers { content.careers = careers; }
        }
    }

    #[test]
    fn career_switch_requires_consecutive_daily_reviews_and_plan_survives_recovery() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let intention = actor.mind.intention.clone();
        actor.time.minute_of_day += 60;
        actor.me.hp = 1;
        let recovered = review(&actor, &content);
        assert_eq!(recovered.intention, intention);
        actor.me.hp = 100;
        actor.mind.traits[0].value = Permille::ZERO;
        for day in 1..3 {
            actor.time.day = day;
            actor.mind = review(&actor, &content);
            assert_eq!(actor.mind.career.unwrap(), CareerId(0));
        }
        actor.time.day = 3;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.career.unwrap(), CareerId(1));
        assert!(decide(&actor, &content).acts.contains(&Act::SetSkillSlot { slot: 1, skill: SkillId(1) }));
    }

    #[test]
    fn packed_career_shock_shares_change_the_reviewed_career() {
        let mut content = pack();
        let curve = CurveId(u16::try_from(content.curves.len()).unwrap());
        content.curves.push(CurveDef {id:curve,name:"constant-motive".into(),curve:Curve::new(&[(0,100),(1000,100)]).unwrap()});
        for id in 2..4 {
            content.considerations.push(ConsiderationDef {says:String::new(),id:ConsiderationId(id),name:format!("motive-{id}"),input:"trait".into(),argument:Some(ConsiderationArgument::Trait(TraitId(0))),curve,weight:1000});
            for career in &mut content.careers {career.considerations.push(WeightedConsideration {consideration:ConsiderationId(id),gate:false});}
        }
        let mut actor = view();actor.mind = review(&actor, &content);
        actor.time.day = 1;actor.mind.traits[0].value = Permille::new(450);
        actor.mind.recent_shock = Some(ShockStatus {event:EventId(7),time:SimTime(1440)});
        assert_eq!(review(&actor, &content).career, Some(CareerId(1)));
        content.agent_scoring.career_shock_margin_share = 1000;
        assert_eq!(review(&actor, &content).career, Some(CareerId(0)));
        content.agent_scoring.career_shock_margin_share = 500;
        content.agent_scoring.career_shock_reviews_share = 1000;
        assert_eq!(review(&actor, &content).career, Some(CareerId(0)));
    }

    #[test]
    fn an_actual_party_death_memory_changes_review_thresholds_and_keeps_its_event_reason() {
        let mut content = pack();
        content.memory_kinds.push(MemoryKindDef { id: MemoryKindId(0), name: "party-member-died".into() });
        content.curves.push(CurveDef { id: CurveId(content.curves.len() as u16), name: "constant-motive".into(), curve: Curve::new(&[(0, 100), (1000, 100)]).unwrap() });
        let curve = content.curves.last().unwrap().id;
        for id in 2..4 {
            content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(id), name: format!("other-motive-{id}"), input: "trait".into(), argument: Some(ConsiderationArgument::Trait(TraitId(0))), curve, weight: 1000 });
            for career in &mut content.careers { career.considerations.push(WeightedConsideration { consideration: ConsiderationId(id), gate: false }); }
        }
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.time.day = 1;
        actor.mind.traits[0].value = Permille::new(450);
        assert_eq!(review(&actor, &content).career.unwrap(), CareerId(0));
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: PlayerId(1), trust: 0, affinity: 40, respect: 0, familiarity: Permille::new(60), friend: false,
            memories: vec![MemoryStatus { kind: "party-member-died".into(), event: EventId(7), time: now(&subjective(&actor,&mut content)), weight: 40, text: "companion died during shared combat".into() }], seen: None, dead: false, occupation: None });
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::DaysSinceWitnessedDeath, None), 0);
        let prior=actor.mind.clone();
        let mut prior_view=subjective(&actor,&mut content);
        let shock=recent_career_shock(&prior_view);
        let (changed, cause) = review_with_cause(&actor, &content);
        let reviewed=review_in_view(&mut prior_view,&content);
        assert_eq!((&reviewed.0,reviewed.1),(&changed,cause));
        assert_eq!(prior_view.clone().into_observation(),actor);
        assert_eq!(changed.career.unwrap(), CareerId(1));
        assert_eq!(cause, ReviewCause::CareerChanged);
        let reasons=career_reasons_for_change_view(&prior_view,&content,CareerId(1),&prior,shock);
        assert!(reasons.iter().any(|reason|reason.reference==ReasonRef::Event(EventId(7))));
        assert_eq!(career_reasons_for_change_view(&prior_view,&content,CareerId(1),&prior_view.mind,recent_career_shock(&prior_view)),reasons);
        let mut already_eligible=prior.clone();already_eligible.candidate_career=Some(CareerId(1));already_eligible.candidate_reviews=content.tuning.career_reviews.saturating_sub(1);
        assert!(career_reasons_for_change_view(&prior_view,&content,CareerId(1),&already_eligible,shock).iter().any(|reason|reason.reference==ReasonRef::Event(EventId(7))),"enough reviews do not clear the full margin, so the shock still decided it");
        // A switch that clears the full margin after enough reviews happens with or without the shock, and does not cite it.
        let mut marginless=content.clone();marginless.tuning.career_margin=0;
        assert!(!career_reasons_for_change_view(&prior_view,&marginless,CareerId(1),&already_eligible,shock).iter().any(|reason|reason.reference==ReasonRef::Event(EventId(7))));
        actor.time.day += 2;
        assert_eq!(input(&Deliberation::new(&subjective(&actor,&mut content), &content), &content, Input::DaysSinceWitnessedDeath, None), 2);
        actor.mind.last_review_day = Some(2);
        assert!(!career_reasons(&actor, &content, CareerId(1)).iter().any(|reason| reason.reference == ReasonRef::Event(EventId(7))));
        assert_eq!(review(&actor, &content).career.unwrap(), CareerId(0));
    }

    #[test]
    fn changed_assumption_replans_but_unrelated_information_preserves_intention() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let original = actor.mind.intention.clone().unwrap();
        actor.time.minute_of_day += 30;
        actor.beliefs[1].value = 7;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, original.started);
        actor.beliefs = vec![zone_belief(1, 10), zone_belief(2, 4)];
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.as_ref().unwrap().started > original.started);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn review_reports_only_a_protected_then_beaten_valid_plan_as_voluntary() {
        let mut content = pack();
        content.considerations.push(ConsiderationDef {says: String::new(),  id: ConsiderationId(2), name: "curiosity".into(), input: "trait".into(), argument: Some(ConsiderationArgument::Trait(TraitId(2))), curve: CurveId(0), weight: 1000 });
        let mut alternative = content.methods[0].clone();
        alternative.id = MethodId(1);
        alternative.name = "curious-alternative".into();
        alternative.considerations = vec![WeightedConsideration { consideration: ConsiderationId(2), gate: false }];
        content.methods.push(alternative);
        content.goals[0].methods.push(MethodId(1));
        let mut actor = view();
        actor.mind.traits.push(TraitStatus { kind: TraitId(2), value: Permille::ZERO });
        let (mind, initial) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(initial, ReviewCause::Initial);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(0));
        actor.mind.traits[2].value = Permille::ONE;
        actor.time.minute_of_day += 60;
        let (mind, protected) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(protected, ReviewCause::Retained);
        actor.time.minute_of_day += 240;
        let (mind, switched) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(switched, ReviewCause::Voluntary);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method, MethodId(1));
        actor.time.minute_of_day += 20;
        actor.failures.push(Failure::UnknownRoute);
        let (_, failed) = review_with_cause(&actor, &content);
        assert_eq!(failed, ReviewCause::Failure);
        actor.failures.clear();
        actor.me.level += 1;
        let (_, completed) = review_with_cause(&actor, &content);
        assert_eq!(completed, ReviewCause::GoalCompleted);
    }

    fn accepted_quest_with_formed_raid()->(Content,Observation) {
        let mut content=pack();
        content.verbs.push(VerbDef {id:VerbId(2),name:"turn-in".into(),kind:VerbKind::Act,resolver:"turn-in".into(),describe:String::new(),min_minutes:0,max_minutes:0,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        content.methods[0].steps.push(StepDef {operator:StepOperator::Verb(VerbId(2)),selector:None,argument:None,until:None});
        let mut actor=view();
        actor.me.quests.push(QuestStatus {quest:QuestId(0),description:"Collect".into(),location:LocationId(0),needs:ItemRequirement {kind:ItemKindId(0),qty:2},reward:ItemKindId(1),accepted:true,completed:false});
        actor.mind=review(&actor,&content);
        content.bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(2),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:3,raid_min_size:3});
        content.considerations.push(ConsiderationDef {id:ConsiderationId(2),name:"formed-raid-member".into(),input:"formed-raid-member".into(),argument:None,curve:CurveId(0),weight:0,says:String::new()});
        content.goals.push(GoalDef {id:GoalKindId(1),name:"clear-boss".into(),complete:"boss-defeated".into(),abandon_after_failures:3,abandon_if:Vec::new(),methods:vec![MethodId(1)]});
        content.methods.push(MethodDef {id:MethodId(1),name:"continue-formed-raid".into(),goal:GoalKindId(1),min_minutes:60,considerations:vec![WeightedConsideration {consideration:ConsiderationId(2),gate:true}],steps:vec![StepDef {operator:StepOperator::Verb(VerbId(0)),selector:Some("own-raid-boss-room".into()),argument:None,until:None}],says:String::new()});
        content.careers[0].goals.push((GoalKindId(1),1000));
        actor.me.raid=Some(RaidStatus {id:RaidId(0),boss:BossId(0),leader:actor.me.id,members:vec![actor.me.id,PlayerId(1),PlayerId(2)],next_action:None});
        actor.mind.last_review_day=None;
        (content,actor)
    }

    #[test]
    fn an_expired_quest_plan_competes_with_a_formed_raid_without_losing_the_quest() {
        let (content,mut actor)=accepted_quest_with_formed_raid();
        let quests=actor.me.quests.clone();
        actor.time.minute_of_day+=240;
        let (mind,cause)=review_with_cause(&actor,&content);
        actor.mind=mind;
        assert_eq!(cause,ReviewCause::Voluntary);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method,MethodId(1));
        assert_eq!(decide(&actor,&content).action,Action::Travel {to:LocationId(2)});
        assert_eq!(actor.me.quests,quests);
        assert!(crate::agent::fixtures::trace(&actor,&content).retention.unwrap().retained);
    }

    #[test]
    fn a_quest_plan_keeps_its_protection_and_ordinary_inertia_margin() {
        for protected in [true,false] {
            let (mut content,mut actor)=accepted_quest_with_formed_raid();
            actor.time.minute_of_day+=if protected {60}else{240};
            if !protected {content.careers[0].goals[1].1=700;}
            let (mind,cause)=review_with_cause(&actor,&content);
            actor.mind=mind;
            assert_eq!(cause,ReviewCause::Retained);
            assert_eq!(actor.mind.intention.as_ref().unwrap().method,MethodId(0));
            assert!(actor.me.quests[0].accepted&&!actor.me.quests[0].completed);
        }
    }

    #[test]
    fn goal_transitions_preserve_same_time_abandonment_and_readoption() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let original = actor.mind.goals[0].clone();
        actor.mind.goals[0].failures = 3;
        actor.mind.last_review_day = None;
        let (mind, _, transitions) = review_with_transitions(&actor, &content);
        assert!(transitions.iter().any(|transition| matches!(transition, GoalTransition::Abandoned(goal) if goal.kind == original.kind && goal.created == original.created)));
        assert!(transitions.iter().any(|transition| matches!(transition, GoalTransition::Adopted(goal) if goal.kind == original.kind && goal.created == original.created)));
        assert_eq!(mind.goals[0].failures, 0);
        actor.mind = mind;
        actor.me.level += 1;
        let (_, _, completed) = review_with_transitions(&actor, &content);
        assert!(completed.iter().any(|transition| matches!(transition, GoalTransition::Achieved(goal) if goal.kind == original.kind)));
        assert!(!completed.iter().any(|transition| matches!(transition, GoalTransition::Abandoned(_))));
    }

    #[test]
    fn weekly_knowledge_quota_stays_complete_until_the_owned_counter_resets() {
        let mut content = pack();
        content.tuning.knowledge_sales_week_target = 5;
        content.goals[0].complete = "knowledge-sales-at-least".into();
        let mut actor = view();
        actor.me.knowledge_sales_this_week = 5;
        actor.mind = review(&actor, &content);
        assert!(actor.mind.goals.is_empty());
        actor.time.day = 7;
        actor.me.knowledge_sales_this_week = 0;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.goals[0].target, 5);
        actor.me.knowledge_sales_this_week = 5;
        actor.mind = review(&actor, &content);
        assert!(actor.mind.goals.is_empty());
    }

    #[test]
    fn knowing_ones_own_smith_career_does_not_create_a_self_commission_target() {
        let mut content = pack();
        content.careers[0].name = "smith".into();
        let mut actor = view();
        actor.mind.career = Some(CareerId(0));
        // Even a record of themself as a smith sends them to nobody.
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player: actor.me.id, affinity: 0, trust: 0, respect: 0, familiarity: Permille::ONE, friend: false, memories: vec![], seen: None, dead: false, occupation: Some(CareerId(0)) });
        assert_eq!(best_smith(&subjective(&actor,&mut content), &content), None);
        actor.relationships[0].player = PlayerId(1);
        assert_eq!(best_smith(&subjective(&actor,&mut content), &content), Some(PlayerId(1)), "someone else known to be a smith is who they go to");
        actor.relationships[0].dead = true;
        assert_eq!(best_smith(&subjective(&actor,&mut content), &content), None, "nobody goes to the dead");
    }

    #[test]
    fn goals_asked_about_together_have_the_reasons_each_has_alone() {
        let mut content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let mut goals: Vec<_> = actor.mind.goals.iter().cloned().collect();
        let from_career = goals.first().expect("the career offers a goal").clone();
        goals.push(GoalStatus { origin: GoalOrigin::Relationship(PlayerId(1)), ..from_career.clone() });
        goals.push(GoalStatus { target: from_career.target + 1, ..from_career });
        let seen = subjective(&actor, &mut content);
        let cache = DeliberationCache::default();
        let together = reasons_of_goals(&seen, &content, &goals, &cache);
        assert!(together.iter().any(|reasons| !reasons.is_empty()));
        assert_eq!(together, goals.iter().map(|goal| goal_reasons_view(&seen, &content, goal)).collect::<Vec<_>>());
    }
}

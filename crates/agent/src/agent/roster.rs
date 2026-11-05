//! How many signers a person can see for a raid call they know of.
//!
//! Everything here is read from the person's own view: the call's commitment when they hold
//! it, and otherwise the people standing beside the caller where they can see them. A signer
//! who is neither is not counted, so the count never moves with who signed out of sight.
use super::*;

/// The signers a commitment shows its holder: every pending attendance but their own and the
/// caller's, each person once.
pub(super) fn signed(view: &AgentView<'_>, call: &CommitmentStatus) -> i32 {
    let mut signers: Vec<PlayerId> = call.obligations.iter()
        .filter(|duty| duty.duty == ObligationDuty::Attend && duty.state == ObligationState::Pending && duty.player != view.me.id && duty.player != call.proposer)
        .map(|duty| duty.player).collect();
    signers.sort_unstable();
    signers.dedup();
    i32::try_from(signers.len()).expect("a call's signers fit")
}

/// The live call this person has put their name to, the earliest first.
fn signed_call<'a>(view: &'a AgentView<'_>) -> Option<&'a CommitmentStatus> {
    view.commitments.iter().filter(|commitment| matches!(commitment.proposal, Proposal::RaidSignup { .. })
        && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        && commitment.window.as_ref().is_some_and(|window| now(view) < window.end)
        && commitment.obligations.iter().any(|duty| duty.player == view.me.id && duty.duty == ObligationDuty::Attend && duty.state == ObligationState::Pending))
        .min_by_key(|commitment| commitment.id)
}

/// People the caller is seen with, in a party or a guild, who meet the boss's level ask and are
/// in no raid: those the caller could be taken to have with them. Nothing is seen of a caller
/// who is not here.
fn standing_with(view: &AgentView<'_>, content: &Content, boss: BossId, caller: PlayerId) -> i32 {
    let Some(caller_here) = view.here.players.iter().find(|seen| seen.player == caller) else { return 0; };
    let asked = super::routes::level_asked_of(view, content, &content.bosses[boss.index()]);
    let with_caller = |seen: &PerceivedPlayer| caller_here.party.is_some() && seen.party == caller_here.party || caller_here.group.is_some() && seen.group == caller_here.group;
    let standing = view.here.players.iter()
        .filter(|seen| seen.player != caller && seen.player != view.me.id && with_caller(seen) && u16::from(seen.level) >= asked && seen.raid.is_none() && !known_dead(view, seen.player))
        .count();
    i32::try_from(standing).expect("people in one place fit")
}

/// The signers visible for the call this person weighs: the one they have signed to, or else
/// the one they would answer. Zero when the switch is on, so the input is then silent.
pub(super) fn seen(view: &Deliberation, content: &Content) -> i32 {
    if content.tuning.withhold_roster != 0 { return 0; }
    if let Some(call) = signed_call(view) { return signed(view, call); }
    view.uncounted(|| joinable_raid(view, content)).map_or(0, |(boss, caller, _)| standing_with(view, content, boss, caller))
}

/// What the visible roster adds to the score of keeping a sign-up, from the authored curve.
pub(super) fn kept_by(view: &AgentView<'_>, content: &Content, call: &CommitmentStatus) -> i32 {
    if content.tuning.withhold_roster != 0 || !matches!(call.proposal, Proposal::RaidSignup { .. }) { return 0; }
    content.runtime.curve(CurveName::RaidRosterGathered).map_or(0, |curve| content.curves[curve.index()].curve.eval(signed(view, call)))
}

/// What the visible roster adds to a method's score through its considerations.
pub(super) fn weighed(view: &Deliberation, content: &Content, considerations: &[WeightedConsideration]) -> i32 {
    considerations.iter().filter(|held| content.runtime.input(content.considerations[held.consideration.index()].id) == Input::RaidRosterSeen).map(|held| {
        let consideration = &content.considerations[held.consideration.index()];
        let shaped = content.curves[consideration.curve.index()].curve.eval(seen(view, content));
        i32::try_from(mul_div(i64::from(consideration.weight), i64::from(shaped), 1000)).expect("roster contribution fits")
    }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{decide, raid_planning_fixture, review, subjective};
    use a2_base::Curve;
    use a2_content::{ConsiderationDef, CurveDef, MethodDef, StepDef, StepOperator};

    /// The raid fixture with the roster authored on joining, and a rival plan worth more than
    /// joining with nobody seen and less than joining with a gathering.
    fn call_with_rival() -> (Content, Observation) {
        let (mut content, actor) = raid_planning_fixture();
        let curve = CurveId(u16::try_from(content.curves.len()).unwrap());
        content.curves.push(CurveDef { id: curve, name: "raid-roster-gathered".into(), curve: Curve::new(&[(0, 0), (1, 250), (2, 450)]).unwrap() });
        let consideration = ConsiderationId(u16::try_from(content.considerations.len()).unwrap());
        content.considerations.push(ConsiderationDef { says: String::new(), id: consideration, name: "raid-roster-gathered".into(), input: "raid-roster-seen".into(), argument: None, curve, weight: 1000 });
        content.methods[1].considerations.push(WeightedConsideration { consideration, gate: false });
        content.methods.push(MethodDef { says: String::new(), id: MethodId(2), name: "rival".into(), goal: GoalKindId(0), min_minutes: 60,
            considerations: vec![WeightedConsideration { consideration: ConsiderationId(1), gate: false }],
            steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("best-hunting-zone".into()), argument: None, until: None }] });
        content.goals[0].methods.push(MethodId(2));
        (content, actor)
    }

    /// `count` people the caller is seen with, in the caller's party.
    fn with_company(actor: &mut Observation, count: u32) {
        actor.here.players[0].party = Some(PartyId(1));
        for id in 0..count {
            let mut companion = actor.here.players[0].clone();
            companion.player = PlayerId(10 + id);
            actor.here.players.push(companion);
        }
    }

    fn signs_up(content: &Content, actor: &Observation) -> bool {
        let mut actor = actor.clone();
        actor.mind = review(&actor, content);
        decide(&actor, content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::RaidSignup { .. }, .. }))
    }

    #[test]
    fn a_visible_gathering_tips_the_answer_to_a_call_and_the_switch_takes_it_back() {
        let (mut content, mut actor) = call_with_rival();
        assert!(!signs_up(&content, &actor), "with nobody seen the rival plan is worth more than joining");
        with_company(&mut actor, 2);
        assert!(signs_up(&content, &actor), "two people seen with the caller outweigh the rival plan");
        content.tuning.withhold_roster = 1;
        assert!(!signs_up(&content, &actor), "the same view with the input switched off takes the rival plan");
    }

    #[test]
    fn nobody_seen_with_the_caller_is_the_decision_without_the_input() {
        let (mut content, mut actor) = call_with_rival();
        actor.here.players[0].party = Some(PartyId(1));
        let mut stranger = actor.here.players[0].clone();
        stranger.player = PlayerId(10);
        stranger.party = None;
        actor.here.players.push(stranger);
        let on = decide(&actor_reviewed(&content, &actor), &content);
        content.tuning.withhold_roster = 1;
        let off = decide(&actor_reviewed(&content, &actor), &content);
        assert_eq!(on, off);
        // And it is today's decision: the same pack with no roster consideration on joining.
        let (mut plain, _) = call_with_rival();
        plain.methods[1].considerations.clear();
        assert_eq!(on, decide(&actor_reviewed(&plain, &actor), &plain));
    }

    fn actor_reviewed(content: &Content, actor: &Observation) -> Observation {
        let mut actor = actor.clone();
        actor.mind = review(&actor, content);
        actor
    }

    #[test]
    fn who_stands_with_the_caller_is_counted_only_where_the_caller_is_seen() {
        let (mut content, mut actor) = call_with_rival();
        with_company(&mut actor, 2);
        let count = |actor: &Observation, content: &mut Content| seen(&Deliberation::new(&subjective(actor, content), content), content);
        assert_eq!(count(&actor, &mut content), 2);
        // Someone short of the level ask, and someone already in a raid, are not people the caller could count on.
        actor.here.players[1].level = 1;
        actor.here.players[2].raid = Some(RaidId(0));
        assert_eq!(count(&actor, &mut content), 0);
        actor.here.players[1].level = 8;
        actor.here.players[2].raid = None;
        // The caller out of sight, and nothing is seen of who stands with them.
        actor.here.players.remove(0);
        assert_eq!(count(&actor, &mut content), 0);
    }

    #[test]
    fn a_signed_call_shows_its_signers_and_keeping_the_name_on_it_is_weighed_by_them() {
        let (mut content, mut actor) = call_with_rival();
        let (caller, me) = (PlayerId(1), actor.me.id);
        let attend = |player| ObligationStatus { player, duty: ObligationDuty::Attend, state: ObligationState::Pending };
        let window = Window { start: SimTime(600), end: SimTime(900) };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: caller, recipient: caller, proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Accepted,
            obligations: vec![attend(caller), attend(me), attend(PlayerId(4)), attend(PlayerId(5)), attend(PlayerId(5))], offered_items: vec![], window: Some(window), location: Some(LocationId(0)) });
        let weigh = |actor: &Observation, content: &mut Content| {
            let view = subjective(actor, content);
            let deliberation = Deliberation::new(&view, content);
            (seen(&deliberation, content), obligation_score(&deliberation, content, &actor.commitments[0], 0).keep)
        };
        let (signers, kept) = weigh(&actor, &mut content);
        assert_eq!(signers, 2, "the caller, the person themselves and a doubled name are not signers seen");
        content.tuning.withhold_roster = 1;
        let (silenced, kept_without) = weigh(&actor, &mut content);
        assert_eq!(silenced, 0);
        assert_eq!(kept - kept_without, 450, "the authored curve at two signers is what the roster adds to keeping the name");
        content.tuning.withhold_roster = 0;
        actor.commitments[0].obligations.truncate(2);
        assert_eq!(weigh(&actor, &mut content), (0, kept_without), "no signers seen is the keep score without the input");
    }
}

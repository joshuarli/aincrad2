use a2_base::{Permille, SimTime};
use a2_content::{Content, runtime::FactName};
use a2_protocol::{BeliefSource, BeliefStatus, FactRef, Observation};
use serde::Serialize;

use super::{Call, knows_call};

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum NoticePlacement {
    Local,
    PreviousGate,
}

impl NoticePlacement {
    fn posts_here(self, view: &Observation, call: &Call, content: &Content) -> bool {
        let at = view.me.location;
        match self {
            Self::Local => call.location == at,
            Self::PreviousGate => {
                let floor = content.runtime.floor_of(at);
                content.floor_hub(floor) == Some(at)
                    && content.hub_travel_fee(at, call.location).is_some()
                    && !content.bosses[call.boss.index()].field
                    && content.floors.iter().any(|f| Some(f.number) == floor.checked_add(1) && f.boss == Some(call.boss))
            }
        }
    }

    pub(super) fn overlay(self, view: &Observation, minute: SimTime, calls: &[Call], content: &Content) -> Option<(Observation, Vec<a2_base::ids::CommitmentId>)> {
        let mut held = std::collections::BTreeSet::new();
        let mut projected = None::<Observation>;
        let mut exposed = Vec::new();
        for call in calls {
            if minute < call.opened || minute >= call.meeting.start || view.me.id == call.caller
                || !self.posts_here(view, call, content)
                || !held.insert((call.boss, call.caller)) || knows_call(view, content, call) { continue; }
            let beliefs = &mut projected.get_or_insert_with(|| view.clone()).beliefs;
            for (name, value) in [(FactName::RaidMeeting, i32::try_from(call.meeting.start.0).ok()?),
                (FactName::RaidMeetingLocation, i32::from(call.location.0))] {
                let fact = FactRef { kind: content.runtime.fact(name)?, a: u32::from(call.boss.0), b: call.caller.0 };
                publish(beliefs, fact, value, minute);
            }
            exposed.push(call.id);
        }
        projected.map(|projected| (projected, exposed))
    }
}

fn publish(beliefs: &mut Vec<BeliefStatus>, fact: FactRef, value: i32, minute: SimTime) {
    let key = (fact.kind, fact.a, fact.b);
    let notice = BeliefStatus {
        retained_confidence: Permille::ONE, confidence: Permille::ONE, fact, value,
        evidence: Default::default(), source: BeliefSource::Observed,
        learned: minute, last_confirmed: minute, hops: 0,
    };
    match beliefs.binary_search_by_key(&key, |b| (b.fact.kind, b.fact.a, b.fact.b)) {
        Ok(i) => beliefs[i] = notice,
        Err(i) => beliefs.insert(i, notice),
    }
}

pub(super) fn refresh_signup_offers(view: &mut Observation, original: &Observation, content: &Content, seed: u64) {
    use a2_sim::storylet::raid_signup_offers_before_cooldown;
    let generated = raid_signup_offers_before_cooldown(view, content, seed);
    let previous = raid_signup_offers_before_cooldown(original, content, seed);
    let matches = |left: &a2_protocol::Opportunity, right: &a2_protocol::Opportunity| {
        left.storylet == right.storylet && left.cast == right.cast && left.act == right.act
    };
    view.opportunities.retain(|offer| !previous.iter().any(|base| matches(offer, base))
        || generated.iter().any(|new| matches(offer, new)));
    for offer in generated {
        if !previous.iter().any(|base| matches(&offer, base)) &&
            !view.opportunities.iter().any(|base| matches(&offer, base)) {
            view.opportunities.push(offer);
        }
    }
    view.opportunities.sort_by_key(|offer| offer.storylet);
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::FactKindId;

    #[test]
    fn a_post_replaces_only_the_matching_fact_and_keeps_lookup_order() {
        let fact = |a| FactRef { kind: FactKindId(1), a, b: 1 };
        let mut beliefs = Vec::new();
        publish(&mut beliefs, fact(3), 30, SimTime(4));
        publish(&mut beliefs, fact(1), 10, SimTime(4));
        publish(&mut beliefs, fact(3), 50, SimTime(5));
        assert_eq!(beliefs.iter().map(|b| (b.fact.a, b.value, b.learned)).collect::<Vec<_>>(),
            vec![(1, 10, SimTime(4)), (3, 50, SimTime(5))]);
    }
}

use std::{collections::{BTreeMap, BTreeSet}, fs::File, io::BufReader, path::{Path, PathBuf}};

use a2_base::{SimTime, ids::BossId, time::MINUTES_PER_DAY};
use a2_content::Content;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{Call, Corpus, MainControl, contact, knows_call, load_corpus, signed};
use crate::Result;

const HORIZON: u32 = 2 * MINUTES_PER_DAY;

#[derive(Deserialize)]
struct Input {
    arm: String,
    corpus: PathBuf,
    source_release: PathBuf,
}

#[derive(Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Frontier {
    NoSampledSupport,
    PartialRoster,
    SampledRouteToRoster,
}

#[derive(Serialize)]
struct Window {
    arm: String,
    seed: u64,
    floor: u8,
    from: SimTime,
    as_of: SimTime,
    until: SimTime,
    state: Frontier,
    observed_muster_and_attempt: bool,
}

fn target_calls(calls: &[Call], boss: BossId) -> impl Iterator<Item = &Call> + Clone {
    calls.iter().filter(move |call| call.boss == boss)
}

fn attempted_since<'a>(mut calls: impl Iterator<Item = &'a Call>, as_of: SimTime) -> bool {
    calls.any(|call| call.formed.is_some() && call.attempt.is_some() &&
        call.muster.as_ref().is_some_and(|(at, _)| *at >= as_of))
}

fn summarize(arm: String, corpus: &Corpus, content: &Content) -> Result<Window> {
    let as_of = SimTime(corpus.until.0.checked_sub(HORIZON).ok_or("forecast needs two full days")?);
    if !corpus.verified_saved_endpoint || as_of <= corpus.from ||
        !corpus.rows.iter().any(|r| r.input.minute < as_of) {
        return Err("forecast needs sampled decisions before a two-day horizon and a verified saved endpoint".into());
    }
    let boss = content.floors.iter().find(|f| f.number == corpus.floor).and_then(|f| f.boss).ok_or("floor has no authored boss")?;
    let calls = target_calls(&corpus.calls, boss);
    let mut state = Frontier::NoSampledSupport;
    for call in calls.clone().filter(|c| c.opened < as_of && c.meeting.start >= as_of) {
        let mut signers = BTreeSet::new();
        let mut prospects = BTreeSet::new();
        for r in corpus.rows.iter().filter(|r| call.opened <= r.input.minute && r.input.minute < as_of) {
            let view = &r.input.before_decide;
            if signed(view, call) { signers.insert(view.me.id); continue; }
            if view.me.id == call.caller || !contact(view, call) || !knows_call(view, content, call) { continue; }
            let (recovering, can_propose, _, asked) = a2_sim::agent::raid_policy_conditions(view, content, call.boss, call.caller);
            if !recovering && can_propose && view.me.raid.is_none() && u16::from(view.me.level) >= asked &&
                a2_sim::agent::travel_minutes(view, content, call.location).is_some_and(|n| n <= call.meeting.start.0 - r.input.minute.0) {
                prospects.insert(view.me.id);
            }
        }
        let required = usize::from(content.bosses[call.boss.index()].raid_min_size);
        if !signers.is_empty() && signers.union(&prospects).count() >= required {
            state = Frontier::SampledRouteToRoster;
        } else if !signers.is_empty() {
            state = state.max(Frontier::PartialRoster);
        }
    }
    let observed_muster_and_attempt = attempted_since(calls, as_of);
    Ok(Window { arm, seed: corpus.seed, floor: corpus.floor, from: corpus.from, as_of,
        until: corpus.until, state, observed_muster_and_attempt })
}

#[derive(Default, Serialize)]
struct Counts {
    windows: u32,
    outcomes: u32,
}

impl Counts {
    fn probability(&self) -> Option<f64> {
        (self.windows > 0).then(|| (f64::from(self.outcomes) + 0.5) / (f64::from(self.windows) + 1.0))
    }
}

fn fit(windows: &[Window], holdout: Option<&str>) -> BTreeMap<Frontier, Counts> {
    let mut rates = BTreeMap::<Frontier, Counts>::new();
    for window in windows.iter().filter(|w| holdout != Some(&w.arm)) {
        let counts = rates.entry(window.state).or_default();
        counts.windows += 1;
        counts.outcomes += u32::from(window.observed_muster_and_attempt);
    }
    rates
}

pub(super) fn run(path: &Path, control: &MainControl) -> Result<()> {
    let inputs: Vec<Input> = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    if inputs.is_empty() || inputs.len() > 64 { return Err("expected 1–64 bounded forecast windows".into()); }
    let mut windows = Vec::new();
    let mut arms = BTreeSet::new();
    let mut identities = BTreeMap::new();
    for input in inputs {
        let release = a2_release::inspect(&input.source_release)?;
        let corpus = load_corpus(&input.corpus, &release)?;
        if input.arm == "control" {
            control.require_capture(&corpus.capture_executable)?;
            control.require_saved(&corpus.saved_executable)?;
        }
        let identity = (&corpus.saved_executable, &corpus.content, &corpus.battle);
        if identities.insert((identity.0.clone(), identity.1.clone(), identity.2.clone()), input.arm.clone())
            .is_some_and(|previous| previous != input.arm) {
            return Err("one saved executable and pack identity cannot be split across arm labels".into());
        }
        arms.insert(input.arm.clone());
        windows.push(summarize(input.arm, &corpus, release.packs().content())?);
    }
    if !arms.contains("control") { return Err("policy model requires a verified control arm".into()); }
    for (i, a) in windows.iter().enumerate() {
        if windows[..i].iter().any(|b| a.arm == b.arm && a.seed == b.seed && a.from < b.until && b.from < a.until) {
            return Err("overlapping windows from the same seed and arm would count evidence twice".into());
        }
    }
    let mut holdouts = Vec::new();
    for arm in &arms {
        let counts = fit(&windows, Some(arm));
        let predictions: Vec<_> = windows.iter().filter(|w| &w.arm == arm).map(|w| {
            let samples = counts.get(&w.state);
            let probability = samples.and_then(Counts::probability);
            json!({"seed":w.seed,"floor":w.floor,"as_of":w.as_of,"state":w.state,"probability":probability,
                "training":samples,"observed":w.observed_muster_and_attempt,
                "brier":probability.map(|p| (p - f64::from(u8::from(w.observed_muster_and_attempt))).powi(2))})
        }).collect();
        holdouts.push(json!({"held_arm":arm,"predictions":predictions}));
    }
    let rates = fit(&windows, None).into_iter().map(|(state, counts)| json!({
        "state":state,"training":counts,"probability":counts.probability()
    })).collect::<Vec<_>>();
    println!("{}", json!({"horizon_minutes":HORIZON,"transition":"a newly formed raid against the captured floor boss attempts by the saved endpoint",
        "windows":windows,"rates":rates,"held_out_arms":holdouts,
        "verdict":"exploratory; absent buckets abstain, and sampled consent and routes do not imply joint attendance"}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{CommitmentId, EventId, LocationId, PlayerId};
    use a2_protocol::Window as MeetingWindow;

    #[test]
    fn a_field_boss_attempt_does_not_count_toward_the_floor_boss_transition() {
        let mut call = Call { id: CommitmentId(0), boss: BossId(1), caller: PlayerId(0), location: LocationId(0),
            opened: SimTime(1), meeting: MeetingWindow { start: SimTime(60), end: SimTime(120) },
            duties: vec![], requests: vec![], formed: Some(EventId(1)), active_at_end: Some(false),
            attempt: Some(EventId(2)), muster: Some((SimTime(60), vec![])) };
        assert!(!attempted_since(target_calls(std::slice::from_ref(&call), BossId(0)), SimTime(60)));
        call.boss = BossId(0);
        assert!(attempted_since(target_calls(std::slice::from_ref(&call), BossId(0)), SimTime(60)));
    }

    #[test]
    fn holding_out_an_arm_removes_all_of_its_outcomes_and_preserves_abstention() {
        let window = |arm: &str, state, observed| Window {
            arm: arm.into(), seed: 601, floor: 22, from: SimTime(0), as_of: SimTime(1),
            until: SimTime(2881), state, observed_muster_and_attempt: observed,
        };
        let windows = [window("control", Frontier::PartialRoster, false),
            window("hold", Frontier::PartialRoster, true),
            window("hold", Frontier::SampledRouteToRoster, true)];
        let trained = fit(&windows, Some("hold"));
        assert_eq!(trained[&Frontier::PartialRoster].probability(), Some(0.25));
        assert!(!trained.contains_key(&Frontier::SampledRouteToRoster));
    }
}

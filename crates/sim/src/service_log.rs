use a2_base::ids::{LocationId, PlayerId};
use a2_base::SimTime;
use a2_content::runtime::ChronicleName;

/// How long the guilds' weekly reckoning reads back.
pub(crate) const REACH_MINUTES: u32 = 7 * a2_base::time::MINUTES_PER_DAY;

/// The kinds of event a guild's halls serve.
const SERVED: [ChronicleName; 8] = [
    ChronicleName::Rest, ChronicleName::BookRead, ChronicleName::GuideRead, ChronicleName::Made,
    ChronicleName::Upgrade, ChronicleName::Repair, ChronicleName::Treated, ChronicleName::FineMeal,
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Service { pub time: SimTime, pub location: LocationId, pub kind: ChronicleName, pub value: i32, pub actors: Vec<PlayerId> }

/// The last week's events of the kinds a guild's halls serve, kept apart from the chronicle so that reading them back needs none of it.
/// Derived from the chronicle alone, so snapshots omit it and a restored world reads it afresh.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(crate) struct ServiceLog(Vec<Service>);

impl ServiceLog {
    pub fn note(&mut self, now: SimTime, kind: ChronicleName, location: LocationId, value: i32, actors: &[PlayerId]) {
        if !SERVED.contains(&kind) { return; }
        let stale = self.0.partition_point(|service| service.time.0 + REACH_MINUTES < now.0);
        self.0.drain(..stale);
        self.0.push(Service { time: now, location, kind, value, actors: actors.to_vec() });
    }
    pub fn since(&self, from: SimTime) -> impl Iterator<Item = &Service> {
        self.0[self.0.partition_point(|service| service.time < from)..].iter()
    }
    pub fn rebuilt<'a>(events: impl DoubleEndedIterator<Item = &'a a2_model::state::ChronicleEvent>, runtime: &a2_content::runtime::RuntimeRefs, now: SimTime) -> Self {
        let from = now.0.saturating_sub(REACH_MINUTES);
        // From the end, so that nothing older than it reads back is asked for.
        let mut reached: Vec<_> = events.rev().take_while(|event| event.time.0 >= from).collect();
        reached.reverse();
        Self(reached.into_iter().filter_map(|event| {
            let kind = runtime.chronicle_name(event.kind).filter(|kind| SERVED.contains(kind))?;
            Some(Service { time: event.time, location: event.location, kind, value: event.value, actors: event.actors.clone() })
        }).collect())
    }
}

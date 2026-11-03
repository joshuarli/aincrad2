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
/// Derived from the chronicle alone, so snapshots omit it and a restored world reads it afresh. A
/// company's copy shares the world's services as a base and notes its own after them.
#[derive(Clone, Default, Debug)]
pub(crate) struct ServiceLog { base: Option<std::sync::Arc<Vec<Service>>>, own: Vec<Service> }
impl PartialEq for ServiceLog { fn eq(&self, other: &Self) -> bool { self.since(SimTime::ZERO).eq(other.since(SimTime::ZERO)) } }
impl Eq for ServiceLog {}

impl ServiceLog {
    pub fn note(&mut self, now: SimTime, kind: ChronicleName, location: LocationId, value: i32, actors: &[PlayerId]) {
        if !SERVED.contains(&kind) { return; }
        if self.base.is_none() {
            let stale = self.own.partition_point(|service| service.time.0 + REACH_MINUTES < now.0);
            self.own.drain(..stale);
        }
        self.own.push(Service { time: now, location, kind, value, actors: actors.to_vec() });
    }
    pub fn since(&self, from: SimTime) -> impl Iterator<Item = &Service> {
        let base = self.base.as_deref().map_or(&[][..], Vec::as_slice);
        base[base.partition_point(|service| service.time < from)..].iter().chain(self.own[self.own.partition_point(|service| service.time < from)..].iter())
    }
    /// The services a copy noted after its base.
    pub fn recorded(&self) -> &[Service] { &self.own }
    /// Adds services a company's copy noted after its base.
    pub fn absorb(&mut self, services: impl IntoIterator<Item = Service>) { self.own.extend(services); }
    /// A company's copy: it reads every service noted so far from a base it shares with this log
    /// and every other copy. This log reads the same base until `settle`.
    pub fn copy(&mut self) -> Self {
        if self.base.is_none() { self.base = Some(std::sync::Arc::new(std::mem::take(&mut self.own))); }
        assert!(self.own.is_empty(), "a log notes nothing of its own while it has copies");
        Self { base: self.base.clone(), own: Vec::new() }
    }
    /// This log as one that owns all its services, whether or not it shares a base.
    pub fn detached(&self) -> Self { Self { base: None, own: self.since(SimTime::ZERO).cloned().collect() } }
    /// Owns its services again once every copy is gone, with those it noted after the base.
    pub fn settle(&mut self) {
        let Some(base) = self.base.take() else { return };
        let mut services = std::sync::Arc::try_unwrap(base).unwrap_or_else(|_| panic!("a log settles only after its copies are gone"));
        services.append(&mut self.own);
        self.own = services;
    }
    pub fn rebuilt<'a>(events: impl Iterator<Item = &'a a2_model::state::ChronicleEvent>, runtime: &a2_content::runtime::RuntimeRefs, now: SimTime) -> Self {
        let from = now.0.saturating_sub(REACH_MINUTES);
        Self { base: None, own: events.filter(|event| event.time.0 >= from).filter_map(|event| {
            let kind = runtime.chronicle_name(event.kind).filter(|kind| SERVED.contains(kind))?;
            Some(Service { time: event.time, location: event.location, kind, value: event.value, actors: event.actors.clone() })
        }).collect() }
    }
}

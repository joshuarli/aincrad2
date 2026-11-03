use std::cell::RefCell;
#[allow(clippy::disallowed_types)]
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outside { Commitment, Tavern, Boss, Guild, CookOff, DayStart, Condition, Violence }
impl Outside {
    pub const ALL: [Self; 8] = [Self::Commitment, Self::Tavern, Self::Boss, Self::Guild, Self::CookOff, Self::DayStart, Self::Condition, Self::Violence];
    pub fn name(self) -> &'static str {
        match self {
            Self::Commitment => "commitment windows and deadlines",
            Self::Tavern => "tavern sessions",
            Self::Boss => "boss resets",
            Self::Guild => "guild meals and meetings",
            Self::CookOff => "cook-off judging",
            Self::DayStart => "day start",
            Self::Condition => "condition ends",
            Self::Violence => "fights between people",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit { Company(u32), Outside(Outside) }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EffectCount { pub kind: u16, pub crossing: u64, pub total: u64 }

/// How a company's work reached a person: one outside it read or written by index, or the whole table walked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Touch { Read, Write, Scan }

/// How often one place in the source reached outside the acting company.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TouchCount { pub file: &'static str, pub line: u32, pub column: u32, pub touch: Touch, pub count: u64 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerBound { pub workers: usize, pub slowest_nanos: u64 }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BarrierReport {
    pub window_nanos: u64,
    pub company_nanos: u64,
    pub minutes: u64,
    pub largest_company_minute_nanos: u64,
    pub outside_nanos: Vec<(Outside, u64)>,
    pub bounds: Vec<WorkerBound>,
    pub effects: Vec<EffectCount>,
    pub touches: Vec<TouchCount>,
}
impl BarrierReport {
    pub fn serial_remainder_nanos(&self) -> u64 { self.window_nanos.saturating_sub(self.company_nanos) }
    pub fn predicted_speedup(&self, bound: &WorkerBound) -> f64 {
        self.window_nanos as f64 / (bound.slowest_nanos + self.serial_remainder_nanos()).max(1) as f64
    }
}

/// A host-clock reading for opt-in census timings. Deterministic runs never call it.
#[derive(Clone, Copy)]
#[allow(clippy::disallowed_types)]
pub struct Clock(Instant);
impl Clock {
    pub fn now() -> Self { Self(Instant::now()) }
    pub fn elapsed_nanos(self) -> u64 { u64::try_from(self.0.elapsed().as_nanos()).expect("a census interval fits") }
}

#[allow(clippy::disallowed_types)]
struct Recorder {    from_minute: u32,
    workers: Vec<usize>,
    window_started: Option<Instant>,
    window_ended: Option<Instant>,
    minute: Option<u32>,
    this_minute: Vec<(u32, u64)>,
    inside: bool,
    company: Option<u32>,
    pending_members: Vec<u32>,
    members: Vec<u32>,
    touches: std::collections::BTreeMap<(&'static str, u32, u32, Touch), u64>,
    report: BarrierReport,
}
#[allow(clippy::disallowed_types)]
impl Recorder {
    fn counted(&self, minute: u32) -> bool { minute >= self.from_minute }

    fn close_minute(&mut self) {
        let work = std::mem::take(&mut self.this_minute);
        if work.is_empty() { return; }
        let merged = company_loads(work);
        self.report.minutes += 1;
        self.report.company_nanos += merged.iter().sum::<u64>();
        self.report.largest_company_minute_nanos = self.report.largest_company_minute_nanos.max(merged.iter().copied().max().unwrap_or(0));
        for (bound, &workers) in self.report.bounds.iter_mut().zip(&self.workers) { bound.slowest_nanos += slowest_worker(&merged, workers); }
    }

    fn enter_minute(&mut self, minute: u32) {
        if self.minute == Some(minute) { return; }
        self.close_minute();
        self.minute = Some(minute);
        if self.window_started.is_none() && self.counted(minute) { self.window_started = Some(Instant::now()); }
    }
}

/// Each company's total work in a minute, however many times it acted.
pub fn company_loads(mut work: Vec<(u32, u64)>) -> Vec<u64> {
    work.sort_unstable_by_key(|&(company, _)| company);
    let mut loads: Vec<u64> = Vec::with_capacity(work.len());
    let mut last = None;
    for (company, nanos) in work {
        match loads.last_mut() { Some(total) if last == Some(company) => *total += nanos, _ => loads.push(nanos) }
        last = Some(company);
    }
    loads
}

/// The largest load of `workers` workers given `work` packed largest first onto the least loaded.
pub fn slowest_worker(work: &[u64], workers: usize) -> u64 {
    assert!(workers > 0, "a barrier needs at least one worker");
    let mut sorted = work.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let mut loads = vec![0u64; workers];
    for nanos in sorted {
        let least = (0..workers).min_by_key(|&worker| (loads[worker], worker)).expect("at least one worker");
        loads[least] += nanos;
    }
    loads.into_iter().max().unwrap_or(0)
}

thread_local! { static RECORDER: RefCell<Option<Recorder>> = const { RefCell::new(None) }; }

/// Record `operation` on this thread for the worker counts given, counting from `from_minute`.
#[allow(clippy::disallowed_types)]
pub fn plan_barrier<R>(workers: &[usize], from_minute: u32, operation: impl FnOnce() -> R) -> (R, BarrierReport) {
    RECORDER.with(|cell| {
        let mut slot = cell.borrow_mut();
        assert!(slot.is_none(), "barrier plans cannot nest");
        *slot = Some(Recorder {
            from_minute, workers: workers.to_vec(), window_started: None, window_ended: None, minute: None, this_minute: Vec::new(), inside: false, company: None, pending_members: Vec::new(), members: Vec::new(), touches: std::collections::BTreeMap::new(),
            report: BarrierReport {bounds: workers.iter().map(|&workers| WorkerBound {workers, slowest_nanos: 0}).collect(), ..BarrierReport::default()},
        });
    });
    let result = operation();
    let report = RECORDER.with(|cell| {
        let mut recorder = cell.borrow_mut().take().expect("the plan's recorder is still installed");
        recorder.close_minute();
        recorder.report.window_nanos = match (recorder.window_started, recorder.window_ended) {(Some(started), Some(ended)) => u64::try_from(ended.duration_since(started).as_nanos()).expect("window fits"), _ => 0};
        recorder.report.effects.retain(|effect| effect.total > 0);
        recorder.report.touches = std::mem::take(&mut recorder.touches).into_iter().map(|((file, line, column, touch), count)| TouchCount {file, line, column, touch, count}).collect();
        recorder.report
    });
    (result, report)
}

/// Attribute `operation` to a company or to work no company owns. Nested units belong to the outer one.
#[allow(clippy::disallowed_types)]
pub fn measure_unit<R>(minute: u32, unit: Unit, operation: impl FnOnce() -> R) -> R {
    let entered = RECORDER.with(|cell| {
        let mut slot = cell.borrow_mut();
        let recorder = slot.as_mut()?;
        if recorder.inside { return None; }
        recorder.enter_minute(minute);
        recorder.inside = true;
        recorder.company = match unit { Unit::Company(company) => Some(company), Unit::Outside(_) => None };
        let pending = std::mem::take(&mut recorder.pending_members);
        recorder.members = match unit { Unit::Company(company) if pending.is_empty() => vec![company], Unit::Company(_) => pending, Unit::Outside(_) => Vec::new() };
        Some((unit, Instant::now()))
    });
    let Some((unit, started)) = entered else { return operation() };
    let result = operation();
    let nanos = u64::try_from(started.elapsed().as_nanos()).expect("a unit's time fits");
    RECORDER.with(|cell| {
        let mut slot = cell.borrow_mut();
        let recorder = slot.as_mut().expect("the plan's recorder outlives its units");
        recorder.inside = false;
        recorder.company = None;
        recorder.members.clear();
        if !recorder.counted(minute) { return; }
        recorder.window_ended = Some(Instant::now());
        match unit {
            Unit::Company(company) => recorder.this_minute.push((company, nanos)),
            Unit::Outside(kind) => match recorder.report.outside_nanos.iter_mut().find(|(known, _)| *known == kind) {
                Some((_, total)) => *total += nanos,
                None => recorder.report.outside_nanos.push((kind, nanos)),
            },
        }
    });
    result
}

/// Names the people of the company the next unit is for, when a plan is recording and no unit is open.
pub fn note_members(members: impl FnOnce() -> Vec<u32>) {
    RECORDER.with(|cell| {
        if let Some(recorder) = cell.borrow_mut().as_mut() && !recorder.inside { recorder.pending_members = members(); }
    });
}

/// Counts a reach from inside a company's unit to person `player` (any person, for a walk of the whole table) at `at`.
pub fn note_touch(player: u32, touch: Touch, at: &'static std::panic::Location<'static>) {
    let _ = RECORDER.try_with(|cell| {
        let Ok(mut slot) = cell.try_borrow_mut() else { return };
        let Some(recorder) = slot.as_mut() else { return };
        let (Some(_), Some(minute)) = (recorder.company, recorder.minute) else { return };
        if !recorder.counted(minute) || (touch != Touch::Scan && recorder.members.contains(&player)) { return; }
        *recorder.touches.entry((at.file(), at.line(), at.column(), touch)).or_default() += 1;
    });
}

/// Count an effect of chronicle kind `kind` recorded inside a company's unit; `crosses` says
/// whether it names someone outside that company.
pub fn note_effect(kind: u16, crosses: impl FnOnce(u32) -> bool) {
    RECORDER.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(recorder) = slot.as_mut() else { return };
        let (Some(company), Some(minute)) = (recorder.company, recorder.minute) else { return };
        if !recorder.counted(minute) { return; }
        let crossing = crosses(company);
        let effects = &mut recorder.report.effects;
        if effects.len() <= usize::from(kind) { effects.resize_with(usize::from(kind) + 1, EffectCount::default); }
        let count = &mut effects[usize::from(kind)];
        count.kind = kind;
        count.total += 1;
        if crossing { count.crossing += 1; }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slowest_worker_carries_the_largest_company_or_its_share() {
        assert_eq!(slowest_worker(&[5, 4, 3, 3, 3], 2), 10);
        assert_eq!(slowest_worker(&[10, 1, 1], 4), 10);
        assert_eq!(slowest_worker(&[2, 2, 2, 2], 1), 8);
        assert_eq!(slowest_worker(&[], 3), 0);
    }

    #[test]
    fn a_company_acting_twice_in_a_minute_is_one_load() {
        assert_eq!(company_loads(vec![(7, 2), (3, 1), (7, 5)]), vec![1, 7]);
    }

    #[test]
    fn minutes_before_the_window_and_nested_units_are_not_counted() {
        let ((), report) = plan_barrier(&[1], 10, || {
            measure_unit(3, Unit::Company(1), || ());
            measure_unit(10, Unit::Company(1), || {
                measure_unit(10, Unit::Outside(Outside::Tavern), || ());
                note_effect(2, |company| company != 1);
                note_effect(2, |company| company == 1);
            });
        });
        assert_eq!(report.minutes, 1);
        assert!(report.outside_nanos.is_empty());
        assert_eq!(report.effects, vec![EffectCount {kind: 2, crossing: 1, total: 2}]);
    }
}

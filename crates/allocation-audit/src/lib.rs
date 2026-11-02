//! Allocation measurements for tools that explicitly install `AuditAllocator`.
//!
//! A run counts requests on its current thread only. Child threads are excluded;
//! independent seed workers can each measure their own run. The wrapper forwards
//! to its chosen allocator unchanged; this library does not select a global allocator.
//!
//! Counted bytes are requested sizes, including the full new size of a realloc;
//! they are allocation traffic, not live or peak memory. Failed allocation
//! requests also count. Compiler-elided allocations and calls bypassing the wrapper
//! are outside this counter's observation.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(unused_must_use)]

use std::alloc::{GlobalAlloc, Layout};
use std::cell::RefCell;
// Timings are passive tool metadata, outside simulation state and decisions.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

/// Forward every request unchanged to the chosen allocator. Installing this as
/// a global allocator is an explicit choice made by the measurement tool.
pub struct AuditAllocator<A>(pub A);

// SAFETY: Every pointer, layout and size goes unchanged to the corresponding
// chosen allocator method. Recording never allocates, dereferences user memory, or unwinds.
unsafe impl<A: GlobalAlloc> GlobalAlloc for AuditAllocator<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(Request::Allocate, layout.size());
        // SAFETY: The caller provides the layout required by GlobalAlloc.
        unsafe { self.0.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(Request::Allocate, layout.size());
        // SAFETY: The caller provides the layout required by GlobalAlloc.
        unsafe { self.0.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(Request::Reallocate, new_size);
        // SAFETY: The caller provides a live pointer, its layout, and a valid new size.
        unsafe { self.0.realloc(pointer, layout, new_size) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        record(Request::Deallocate, 0);
        // SAFETY: The caller provides a live pointer and its allocation layout.
        unsafe { self.0.dealloc(pointer, layout) }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub allocations: u64,
    pub reallocations: u64,
    pub deallocations: u64,
    pub requested_bytes: u64,
}
impl Counters {
    const EMPTY: Self = Self {allocations: 0, reallocations: 0, deallocations: 0, requested_bytes: 0};

    pub fn allocation_requests(self) -> u64 {
        self.allocations.checked_add(self.reallocations).expect("allocation request count exhausted")
    }

    fn record(&mut self, request: Request, bytes: u64) {
        match request {
            Request::Allocate => add(&mut self.allocations, 1),
            Request::Reallocate => add(&mut self.reallocations, 1),
            Request::Deallocate => add(&mut self.deallocations, 1),
        }
        add(&mut self.requested_bytes, bytes);
    }
}

/// Gross costs include nested phases. Exclusive costs belong only to the
/// innermost phase; a decision containing a fight therefore exposes both costs.
/// Invocations count entered scopes, including nested scopes of the same phase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhaseCounts {
    pub invocations: u64,
    pub gross: Counters,
    pub exclusive: Counters,
    pub elapsed_nanos: u64,
    pub exclusive_nanos: u64,
}
impl PhaseCounts {
    const EMPTY: Self = Self {invocations: 0, gross: Counters::EMPTY, exclusive: Counters::EMPTY, elapsed_nanos: 0, exclusive_nanos: 0};
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunCounts {
    pub total: Counters,
    pub views: PhaseCounts,
    pub reviews: PhaseCounts,
    pub offers: PhaseCounts,
    pub decisions: PhaseCounts,
    pub fights: PhaseCounts,
    pub applies: PhaseCounts,
    pub events: PhaseCounts,
    pub day_starts: PhaseCounts,
}
impl RunCounts {
    const EMPTY: Self = Self {total: Counters::EMPTY, views: PhaseCounts::EMPTY, reviews: PhaseCounts::EMPTY, offers: PhaseCounts::EMPTY, decisions: PhaseCounts::EMPTY, fights: PhaseCounts::EMPTY, applies: PhaseCounts::EMPTY, events: PhaseCounts::EMPTY, day_starts: PhaseCounts::EMPTY};

    fn phase_mut(&mut self, phase: Phase) -> &mut PhaseCounts {
        match phase {
            Phase::View => &mut self.views,
            Phase::Review => &mut self.reviews,
            Phase::Offers => &mut self.offers,
            Phase::Decision => &mut self.decisions,
            Phase::Fight => &mut self.fights,
            Phase::Apply => &mut self.applies,
            Phase::Event => &mut self.events,
            Phase::DayStart => &mut self.day_starts,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase { View, Review, Offers, Decision, Fight, Apply, Event, DayStart }
impl Phase {
    const COUNT: usize = 8;
    const ALL: [Self; Self::COUNT] = [Self::View, Self::Review, Self::Offers, Self::Decision, Self::Fight, Self::Apply, Self::Event, Self::DayStart];
    fn index(self) -> usize { self as usize }
}

#[derive(Clone, Copy)]
enum Request { Allocate, Reallocate, Deallocate }

#[derive(Clone, Copy)]
struct State {
    running: bool,
    active: bool,
    phase: Option<Phase>,
    depths: [u16; Phase::COUNT],
    child_nanos: u64,
    excluded_nanos: u64,
    counts: RunCounts,
}
impl State {
    const EMPTY: Self = Self {running: false, active: false, phase: None, depths: [0; Phase::COUNT], child_nanos: 0, excluded_nanos: 0, counts: RunCounts::EMPTY};
}

// Constant initialization and plain values avoid lazy initialization allocations
// and thread-local destructors. The mutable borrow never crosses user code.
thread_local! { static STATE: RefCell<State> = const { RefCell::new(State::EMPTY) }; }

// Allocator code cannot unwind. Overflow or unexpected re-entry aborts rather
// than silently wrapping a measurement or panicking across GlobalAlloc.
fn add(value: &mut u64, amount: u64) {
    *value = value.checked_add(amount).unwrap_or_else(|| std::process::abort());
}
fn record(request: Request, bytes: usize) {
    let bytes = u64::try_from(bytes).unwrap_or_else(|_| std::process::abort());
    // A thread whose local storage is unavailable cannot have a live run scope.
    let _ = STATE.try_with(|cell| {
        let mut state = cell.try_borrow_mut().unwrap_or_else(|_| std::process::abort());
        if !state.active { return; }
        state.counts.total.record(request, bytes);
        for phase in Phase::ALL {
            if state.depths[phase.index()] != 0 { state.counts.phase_mut(phase).gross.record(request, bytes); }
        }
        if let Some(phase) = state.phase { state.counts.phase_mut(phase).exclusive.record(request, bytes); }
    });
}

struct RunScope { previous: State }
impl Drop for RunScope {
    fn drop(&mut self) { STATE.with(|cell| {cell.replace(self.previous);}); }
}
#[allow(clippy::disallowed_types)]
struct PhaseScope { phase: Phase, previous_phase: Option<Phase>, previous_depths: [u16; Phase::COUNT], previous_child_nanos: u64, excluded_nanos: u64, started: Instant }
impl Drop for PhaseScope {
    fn drop(&mut self) {
        let elapsed = u64::try_from(self.started.elapsed().as_nanos()).unwrap_or_else(|_| std::process::abort());
        STATE.with(|cell| {
            let mut state = cell.borrow_mut();
            let excluded = state.excluded_nanos.checked_sub(self.excluded_nanos).unwrap_or_else(|| std::process::abort());
            let elapsed = elapsed.checked_sub(excluded).unwrap_or_else(|| std::process::abort());
            let exclusive = elapsed.checked_sub(state.child_nanos).unwrap_or_else(|| std::process::abort());
            let counts = state.counts.phase_mut(self.phase);
            add(&mut counts.elapsed_nanos, elapsed);add(&mut counts.exclusive_nanos, exclusive);
            state.child_nanos = self.previous_child_nanos;
            if self.previous_phase.is_some() { add(&mut state.child_nanos, elapsed); }
            state.phase = self.previous_phase;state.depths = self.previous_depths;
        });
    }
}
#[allow(clippy::disallowed_types)]
struct ExcludedScope { started: Instant }
impl Drop for ExcludedScope {
    fn drop(&mut self) {
        let elapsed = u64::try_from(self.started.elapsed().as_nanos()).unwrap_or_else(|_| std::process::abort());
        STATE.with(|cell| {let mut state = cell.borrow_mut();add(&mut state.excluded_nanos, elapsed);state.active = true;});
    }
}

/// Reset and measure exactly one operation on this thread. A nested run panics
/// before resetting its parent's counters. Unwinding restores the prior state,
/// so the next seed on a reused worker starts clean. Allocating a return value
/// inside the operation counts; destroying it after this function returns does not.
pub fn measure_run<R>(operation: impl FnOnce() -> R) -> (R, RunCounts) {
    let previous = STATE.with(|cell| *cell.borrow());
    assert!(!previous.running, "allocation measurement runs cannot nest");
    STATE.with(|cell| {cell.replace(State {running: true, active: true, ..State::EMPTY});});
    let _scope = RunScope {previous};
    let result = operation();
    (result, snapshot())
}

/// Attribute an operation to a phase within the current measured run. Without
/// a run the wrapper simply executes the operation. Nested phases restore their
/// enclosing attribution on return or unwind and never double-count requests.
pub fn measure_phase<R>(phase: Phase, operation: impl FnOnce() -> R) -> R {
    let mut state = STATE.with(|cell| *cell.borrow());
    if !state.active { return operation(); }
    #[allow(clippy::disallowed_types)]
    let scope = PhaseScope {phase, previous_phase: state.phase, previous_depths: state.depths, previous_child_nanos: state.child_nanos, excluded_nanos: state.excluded_nanos, started: Instant::now()};
    state.depths[phase.index()] = state.depths[phase.index()].checked_add(1).expect("allocation phase nesting exhausted");
    let counts = state.counts.phase_mut(phase);
    counts.invocations = counts.invocations.checked_add(1).expect("allocation phase invocation count exhausted");
    state.phase = Some(phase);
    state.child_nanos = 0;
    STATE.with(|cell| {cell.replace(state);});
    let _scope = scope;
    operation()
}

/// Exclude tool work such as persistence from both request counts and enclosing
/// phase timings. Exclusion nests without resetting the run, and unwinding
/// resumes its previous attribution. A run remains exclusive while paused.
pub fn unmeasured<R>(operation: impl FnOnce() -> R) -> R {
    let active = STATE.with(|cell| cell.borrow().active);
    if !active { return operation(); }
    #[allow(clippy::disallowed_types)]
    let scope = ExcludedScope {started: Instant::now()};
    STATE.with(|cell| {cell.borrow_mut().active = false;});
    let _scope = scope;
    operation()
}

/// Snapshot the current run without allocating or resetting any counters.
/// Reading outside a measured run panics instead of returning stale results.
pub fn snapshot() -> RunCounts {
    let state = STATE.with(|cell| *cell.borrow());
    assert!(state.running, "allocation snapshot requires an active run");
    state.counts
}

pub mod barrier;

#[cfg(test)]
mod tests;

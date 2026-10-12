use super::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

// Each request owns one valid, nonzero allocation and frees it with the same
// allocator and layout. No test installs a global allocator, so harness traffic
// cannot contaminate the counts.
fn request(bytes: usize) {
    let layout = Layout::from_size_align(bytes, 8).unwrap();
    // SAFETY: The layout is nonzero. A successful pointer remains live until
    // deallocation below, which uses the exact allocation layout.
    unsafe {
        let pointer = AuditAllocator(System).alloc(layout);
        assert!(!pointer.is_null());
        std::hint::black_box(pointer);
        AuditAllocator(System).dealloc(pointer, layout);
    }
}

#[test]
fn system_forwarding_preserves_alignment_bytes_zeroing_and_reallocation() {
    let (_, counts) = measure_run(|| {
        let initial = Layout::from_size_align(16, 16).unwrap();
        let grown = Layout::from_size_align(32, 16).unwrap();
        let zeroed = Layout::from_size_align(8, 8).unwrap();
        // SAFETY: All layouts are valid and nonzero. Pointers are checked before
        // accessing their allocated bounds, and each successful allocation is
        // freed once using its final layout. Reallocation consumes the old pointer.
        unsafe {
            let pointer = AuditAllocator(System).alloc(initial);
            assert!(!pointer.is_null());assert_eq!(pointer.addr() % 16, 0);
            pointer.write_bytes(0x7f, 16);
            let pointer = AuditAllocator(System).realloc(pointer, initial, 32);
            assert!(!pointer.is_null());assert_eq!(pointer.addr() % 16, 0);
            for offset in 0..16 {assert_eq!(pointer.add(offset).read(), 0x7f);}
            AuditAllocator(System).dealloc(pointer, grown);
            let pointer = AuditAllocator(System).alloc_zeroed(zeroed);
            assert!(!pointer.is_null());assert_eq!(pointer.addr() % 8, 0);
            for offset in 0..8 {assert_eq!(pointer.add(offset).read(), 0);}
            AuditAllocator(System).dealloc(pointer, zeroed);
        }
    });
    assert_eq!(counts.total, Counters {allocations: 2, reallocations: 1, deallocations: 2, requested_bytes: 56});
    assert_eq!(counts.total.allocation_requests(), 3);
    assert_eq!(counts.decisions, PhaseCounts::default());
    assert_eq!(counts.fights, PhaseCounts::default());
}

#[test]
fn selected_allocator_receives_every_request_unchanged() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Call {
        Allocate(Layout),
        AllocateZeroed(Layout),
        Reallocate(*mut u8, Layout, usize),
        Deallocate(*mut u8, Layout),
    }
    struct TrackingAllocator { calls: Cell<[Option<Call>; 5]>, next: Cell<usize> }
    impl TrackingAllocator {
        fn record(&self, call: Call) {
            let mut calls = self.calls.get();
            let slot = calls.get_mut(self.next.get()).unwrap_or_else(|| std::process::abort());
            *slot = Some(call);self.calls.set(calls);
            self.next.set(self.next.get().checked_add(1).unwrap_or_else(|| std::process::abort()));
        }
    }
    // SAFETY: Every request is passed unchanged to System. The fixed call log
    // allocates no memory and aborts on exhaustion instead of unwinding.
    unsafe impl GlobalAlloc for TrackingAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            self.record(Call::Allocate(layout));
            // SAFETY: The caller supplies a valid allocation layout.
            unsafe { System.alloc(layout) }
        }
        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            self.record(Call::AllocateZeroed(layout));
            // SAFETY: The caller supplies a valid allocation layout.
            unsafe { System.alloc_zeroed(layout) }
        }
        unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            self.record(Call::Reallocate(pointer, layout, new_size));
            // SAFETY: The caller supplies a live pointer, its layout and a valid new size.
            unsafe { System.realloc(pointer, layout, new_size) }
        }
        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            self.record(Call::Deallocate(pointer, layout));
            // SAFETY: The caller supplies a live pointer and its allocation layout.
            unsafe { System.dealloc(pointer, layout) }
        }
    }
    let allocator = AuditAllocator(TrackingAllocator {calls: Cell::new([None; 5]), next: Cell::new(0)});
    let initial = Layout::from_size_align(16, 32).unwrap();
    let grown = Layout::from_size_align(64, 32).unwrap();
    let zeroed = Layout::from_size_align(8, 16).unwrap();
    let (expected, counts) = measure_run(|| {
        // SAFETY: All layouts are valid and nonzero. Successful pointers are
        // checked before accessing their bounds and freed once with their final
        // layout. Reallocation consumes the initial allocation.
        unsafe {
            let initial_pointer = allocator.alloc(initial);
            assert!(!initial_pointer.is_null());assert_eq!(initial_pointer.addr() % initial.align(), 0);
            initial_pointer.write_bytes(0x7f, initial.size());
            let grown_pointer = allocator.realloc(initial_pointer, initial, grown.size());
            assert!(!grown_pointer.is_null());assert_eq!(grown_pointer.addr() % grown.align(), 0);
            for offset in 0..initial.size() {assert_eq!(grown_pointer.add(offset).read(), 0x7f);}
            allocator.dealloc(grown_pointer, grown);
            let zeroed_pointer = allocator.alloc_zeroed(zeroed);
            assert!(!zeroed_pointer.is_null());assert_eq!(zeroed_pointer.addr() % zeroed.align(), 0);
            for offset in 0..zeroed.size() {assert_eq!(zeroed_pointer.add(offset).read(), 0);}
            allocator.dealloc(zeroed_pointer, zeroed);
            [Some(Call::Allocate(initial)), Some(Call::Reallocate(initial_pointer, initial, grown.size())),
                Some(Call::Deallocate(grown_pointer, grown)), Some(Call::AllocateZeroed(zeroed)),
                Some(Call::Deallocate(zeroed_pointer, zeroed))]
        }
    });
    assert_eq!(allocator.0.calls.get(), expected);
    assert_eq!(allocator.0.next.get(), 5);
    assert_eq!(counts.total, Counters {allocations: 2, reallocations: 1, deallocations: 2, requested_bytes: 88});
}

#[test]
fn nested_phases_keep_gross_costs_and_attribute_exclusive_cost_once() {
    let (during, counts) = measure_run(|| {
        request(1);
        measure_phase(Phase::Decision, || {
            request(2);
            measure_phase(Phase::Fight, || request(4));
            request(8);
        });
        measure_phase(Phase::Fight, || request(16));
        snapshot()
    });
    assert_eq!(during, counts);
    assert_eq!(counts.total.allocations, 5);assert_eq!(counts.total.requested_bytes, 31);
    assert_eq!(counts.decisions.invocations, 1);
    assert_eq!(counts.decisions.gross.allocations, 3);assert_eq!(counts.decisions.gross.requested_bytes, 14);
    assert_eq!(counts.decisions.exclusive.allocations, 2);assert_eq!(counts.decisions.exclusive.requested_bytes, 10);
    assert_eq!(counts.fights.invocations, 2);
    assert_eq!(counts.fights.gross.allocations, 2);assert_eq!(counts.fights.gross.requested_bytes, 20);
    assert_eq!(counts.fights.exclusive, counts.fights.gross);
}

#[test]
fn repeated_nested_phase_does_not_double_count_allocations() {
    let (_, counts) = measure_run(|| measure_phase(Phase::Decision, || measure_phase(Phase::Decision, || request(8))));
    assert_eq!(counts.decisions.invocations, 2);
    assert_eq!(counts.decisions.gross.allocations, 1);assert_eq!(counts.decisions.exclusive.allocations, 1);
}

#[test]
fn nested_run_is_rejected_without_resetting_the_outer_run() {
    let (_, counts) = measure_run(|| {
        request(3);
        assert!(catch_unwind(|| measure_run(|| request(99))).is_err());
        request(5);
    });
    assert_eq!(counts.total.allocations, 2);assert_eq!(counts.total.requested_bytes, 8);
}

#[test]
fn phase_unwinding_restores_outer_attribution() {
    let (_, counts) = measure_run(|| measure_phase(Phase::Decision, || {
        request(2);
        assert!(catch_unwind(AssertUnwindSafe(|| measure_phase(Phase::Fight, || {request(4);panic!("phase interrupted");}))).is_err());
        request(8);
    }));
    assert_eq!(counts.decisions.gross.requested_bytes, 14);
    assert_eq!(counts.decisions.exclusive.requested_bytes, 10);
    assert_eq!(counts.fights.gross.requested_bytes, 4);
}

#[test]
fn run_unwinding_and_sequential_runs_reset_all_counters() {
    assert!(catch_unwind(|| measure_run(|| {request(9);panic!("run interrupted");})).is_err());
    let (_, first) = measure_run(|| request(3));
    let (_, second) = measure_run(|| request(5));
    assert_eq!(first.total.allocations, 1);assert_eq!(first.total.requested_bytes, 3);
    assert_eq!(second.total.allocations, 1);assert_eq!(second.total.requested_bytes, 5);
    assert!(catch_unwind(snapshot).is_err());
}

#[test]
fn parallel_runs_keep_counters_on_their_own_threads() {
    let counts = std::thread::scope(|scope| {
        let first = scope.spawn(|| measure_run(|| {for _ in 0..3 {request(2);}}).1);
        let second = scope.spawn(|| measure_run(|| {for _ in 0..5 {request(7);}}).1);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(counts[0].total.allocations, 3);assert_eq!(counts[0].total.requested_bytes, 6);
    assert_eq!(counts[1].total.allocations, 5);assert_eq!(counts[1].total.requested_bytes, 35);
}

#[test]
fn inactive_phase_wrappers_preserve_results_without_starting_a_run() {
    assert_eq!(measure_phase(Phase::Decision, || {request(8);42}), 42);
    let (_, counts) = measure_run(|| request(3));
    assert_eq!(counts.total.allocations, 1);assert_eq!(counts.decisions.invocations, 0);
}

#[test]
fn overflowing_allocator_counters_abort_instead_of_unwinding() {
    const CHILD: &str = "A2_ALLOCATION_AUDIT_OVERFLOW_CHILD";
    if std::env::var_os(CHILD).is_some() {
        STATE.with(|state| {
            let mut current = State::EMPTY;current.active = true;
            current.counts.total.allocations = u64::MAX;state.replace(current);
        });
        request(8);
        panic!("overflowing allocator returned");
    }
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::overflowing_allocator_counters_abort_instead_of_unwinding", "--nocapture"])
        .env(CHILD, "1").current_dir(std::env::temp_dir()).output().unwrap();
    assert!(!result.status.success());assert_ne!(result.status.code(), Some(101));
    #[cfg(unix)] {
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(result.status.signal(), Some(6));
    }
}

#[test]
fn decision_subphases_preserve_total_and_gross_decision_cost() {
    let (_, counts) = measure_run(|| measure_phase(Phase::Decision, || {
        measure_phase(Phase::View, || request(1));
        measure_phase(Phase::Review, || request(2));
        measure_phase(Phase::Offers, || request(4));
        request(8);
    }));
    assert_eq!(counts.total.requested_bytes, 15);
    assert_eq!(counts.decisions.gross.requested_bytes, 15);
    assert_eq!(counts.decisions.exclusive.requested_bytes, 8);
    assert_eq!(counts.views.gross.requested_bytes, 1);
    assert_eq!(counts.reviews.gross.requested_bytes, 2);
    assert_eq!(counts.offers.gross.requested_bytes, 4);
    for phase in [counts.views, counts.reviews, counts.offers] {
        assert_eq!(phase.invocations, 1);assert_eq!(phase.gross, phase.exclusive);
    }
}

#[test]
fn exclusions_preserve_outer_counts_and_reject_nested_runs() {
    let (_, counts) = measure_run(|| measure_phase(Phase::Decision, || {
        request(2);
        unmeasured(|| {
            request(99);
            unmeasured(|| request(99));
            assert!(catch_unwind(|| measure_run(|| request(99))).is_err());
            measure_phase(Phase::Fight, || request(99));
        });
        request(8);
    }));
    assert_eq!(counts.total.allocations, 2);assert_eq!(counts.total.requested_bytes, 10);
    assert_eq!(counts.decisions.gross.requested_bytes, 10);
    assert_eq!(counts.fights.invocations, 0);
}

#[test]
fn exclusion_unwinding_resumes_counts_and_phase_timing_balances() {
    let (_, counts) = measure_run(|| measure_phase(Phase::Decision, || {
        assert!(catch_unwind(|| unmeasured(|| {request(99);panic!("excluded work interrupted");})).is_err());
        request(2);
        measure_phase(Phase::Fight, || request(4));
    }));
    assert_eq!(counts.total.requested_bytes, 6);
    assert_eq!(counts.decisions.elapsed_nanos, counts.decisions.exclusive_nanos + counts.fights.elapsed_nanos);
    assert_eq!(counts.fights.elapsed_nanos, counts.fights.exclusive_nanos);
}

#[test]
fn scheduler_phases_nest_around_applied_turns_and_day_starts() {
    let (_, counts) = measure_run(|| measure_phase(Phase::Event, || {
        request(1);
        measure_phase(Phase::DayStart, || request(2));
        measure_phase(Phase::Apply, || {
            request(4);
            measure_phase(Phase::Fight, || request(8));
        });
    }));
    assert_eq!(counts.total.requested_bytes, 15);
    assert_eq!(counts.events.gross.requested_bytes, 15);
    assert_eq!(counts.events.exclusive.requested_bytes, 1);
    assert_eq!(counts.day_starts.gross, counts.day_starts.exclusive);
    assert_eq!(counts.day_starts.gross.requested_bytes, 2);
    assert_eq!(counts.applies.gross.requested_bytes, 12);
    assert_eq!(counts.applies.exclusive.requested_bytes, 4);
    assert_eq!(counts.fights.gross.requested_bytes, 8);
    for phase in [counts.events, counts.day_starts, counts.applies, counts.fights] { assert_eq!(phase.invocations, 1); }
    let elapsed = counts.events.elapsed_nanos;
    assert_eq!(counts.events.exclusive_nanos + counts.day_starts.elapsed_nanos + counts.applies.elapsed_nanos, elapsed);
}

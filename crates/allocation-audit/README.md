# Allocation audit crate

This std-only library contains the owner-approved isolated unsafe allocator
forwarder. It installs no global allocator itself. Worldlab installs it only
with its default-off `allocation-audit` feature; sim's matching feature enables
passive phase scopes. Normal worldlab builds do not link this crate. Worldlab
selects mimalloc in both modes; the audit wrapper takes that same allocator as
`AuditAllocator(mimalloc::MiMalloc)`.

Use `measure_run` around one worker's simulation, `measure_phase` around named
operations, `unmeasured` around tool work, and the returned `RunCounts` when
assembling metrics. Counters and timings never enter simulation state or decisions. Worldlab also times the
stages of a `world` command (load, setup, validation, snapshots, sampling, recognition, saving,
history) with `Instant` in the tool crate alone, and writes them beside the phases.

## Counting contract

- Counters belong to one thread. Independent seed workers have separate counters.
  A measured run does not include allocations made by its child threads.
- Each run resets counters on entry. Nested runs fail before resetting the outer
  run. Returning or unwinding restores the previous inactive state.
- Allocation and zeroed allocation requests increment `allocations`; resizing
  increments `reallocations`. Their sum is `allocation_requests()`. Deallocation
  requests are recorded separately.
- Requested bytes include each allocation's size and the entire new size of a
  reallocation. This counts traffic, not live or peak memory. Failed requests
  count too. Elided allocations and direct calls to the inner allocator are not observed.
- Whole-run totals include all requests while the operation runs. Returning a
  value may allocate inside that operation; its later destruction is excluded.
- View, review, offers, decision, fight, apply (a whole applied turn and its resolvers), event
  (the scheduler's dispatch of one popped event) and day start scopes record invocations, gross costs,
  and exclusive costs. Gross costs include nested phases; exclusive costs belong
  to the innermost phase. Gross decision costs therefore include nested fights,
  while exclusive decision costs exclude nested fights and other named subphases.
  Phase clocks report corresponding gross and exclusive elapsed nanoseconds.
- Repeating the same phase counts each entered invocation, but each allocation
  is charged only once to that phase. Phases restore outer attribution on unwind.
- `unmeasured` excludes tool work from counts and phase clocks without resetting
  the run. Nested exclusions and panics restore the enclosing attribution.
- Phase wrappers outside a run simply execute their operation. Reading a snapshot
  outside a run fails instead of returning stale data.

## Unsafe surface and constraints

Production unsafe is one `unsafe impl GlobalAlloc`, its four trait methods, and
four blocks forwarding calls unchanged to its selected `GlobalAlloc`. This code performs no raw
pointer reads, writes, casts, ownership changes, custom alignment, or bookkeeping
in user allocations. Pointer/layout validity remains the caller's allocator
contract. Unit tests exercise raw pointers with owned valid allocations.

Recording uses constant-initialized thread-local plain state. It allocates no
memory, runs no user callback, holds no borrow across user code, and cannot unwind.
Unexpected reentry or counter overflow aborts the measurement process. It neither
silently wraps counters nor panics across an allocator boundary.

The forwarding and non-unwinding obligations follow the standard
[GlobalAlloc contract](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html).
Optional call-stack capture is not included in the allocator: safe Rust
backtrace capture may allocate and requires a separate reviewed design.

## Isolated verification

No workspace linking or Cargo mutation is needed:

```sh
rustc --edition=2024 --test src/lib.rs -o /tmp/a2-allocation-audit-tests
/tmp/a2-allocation-audit-tests
```

The fourteen tests cover memory forwarding, alignment, retained bytes during resizing,
zero initialization, request/deallocation counts, nested gross/exclusive phases,
all named subphases, scheduler phases nesting around applied turns, sequential reset, panic restoration, independent threads,
exclusion of tool work, balanced nested timings, and abort rather than unwind
when allocator counters overflow. Tests call the allocator directly so parallel
test-harness traffic cannot affect their counts.

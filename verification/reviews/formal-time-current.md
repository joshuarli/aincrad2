# Independent current time statement review

Reviewer: `formal-time-current`.

Reviewed current `verification/contracts/time.json` at `2ddd85ad`, its public
`reference-v1` world-profile clauses, every elaborated theorem listed by the eight
entries whose formal evidence currently says `pass`, and the Lean definitions on
which those statements depend. No implementation source, implementation evidence,
prior review, or author handoff informed these verdicts. Campaign independence,
frozen-statement and disagreement rules apply: no contract, hypothesis, definition,
profile, registry or status was changed to make a claim pass.

These are formal statement verdicts, not native conformance, recovery-drill,
release, or full-profile verdicts. TIM-02, TIM-08, TIM-11 through TIM-15 do not have
a passing formal claim in this subject and were not approval candidates. In
particular, this review grants no durability, storage-atomicity or lease guarantee.

| Contract | Complete current claim | Supported scope / outstanding clause |
|---|---|---|
| TIM-01 | Rejected | Sorted-list minimum, removal, fresh natural-number allocation and preservation of queue validity; bounded overflow is absent. |
| TIM-03 | Rejected | A popped entry from a valid queue is not before the clock; an earlier horizon can rewind the modeled clock. |
| TIM-04 | Approved within the stated scheduler slice | A stale Wake preserves its superseded episode/decision effect while clock/queue state changes. |
| TIM-05 | Rejected | Removal from one sorted remainder; no temporal committed-resolution uniqueness or occurrence-lineage theorem. |
| TIM-06 | Rejected | Lowest element after erasing a member from a sorted roster; shared work, ownership, interruptions, non-joining members and death remain unsupported. |
| TIM-07 | Rejected | A conditional queued-decision failure and conditional positive wait; no whole-run progress theorem and the positive minimum is not a state invariant. |
| TIM-09 | Rejected | Pointwise standing fallback and independence of another actor's returned choice; no live settlement or nonblocking scheduler theorem. |
| TIM-10 | Rejected | Exact abstract scheduler state/work/status budget composition; no normalized trace is represented. |

## Elaborated statements and semantic closure

The shared read-only Lean artifact was made available only after the coordinator's
proof gate. From its `verification/lean` directory, I ran `lake env lean` on my
absolute scratch file under the review worktree's `.work/tmp`. The final invocation
exited 0. `#check` inspected all fourteen distinct registered theorem types below;
no theorem was inferred solely from its name or source comment.

| Theorem in `Aincrad.Time` | Elaborated logical content |
|---|---|
| `pop_is_minimum` | `Sorted q` and `pop q = some (e,rest)` imply every member `x` of `rest` satisfies `e.before x`. |
| `pop_removes` | Under the same conditions, `e ∉ rest ∧ Sorted rest`. |
| `sorted_insertEntry` | Sorted input and absence of the new `(due,seq)` key imply sorted insertion. |
| `mem_insertEntry` | Membership after insertion is exactly equality to the inserted entry or prior membership. |
| `schedule_fresh` | A successful schedule gives `s'.seq = s.seq+1`, `s.time ≤ due`, and unchanged time. |
| `schedule_valid` | Valid input and successful scheduling imply valid output. |
| `popped_not_before_clock` | Valid input and a successful pop imply `s.time ≤ e.due`. |
| `stale_wake_inert` | With no ended/pending stop, no queued decisions, the named Wake at the head, a reached horizon, and a generation mismatch, episode, decisions, pending and wake generation are unchanged. |
| `startWait_wake_in_future` | `1 ≤ s.waitMin` and successful `startWait` imply `s.time < s.time + min m s.episodeCap`. |
| `successor_is_lowest` | A strictly ascending roster and a head `l` after `erase p` imply `l ≤ q` for every remaining member. |
| `guard_trips_as_failure` | With no stop, a queued decision, matching guard minute and `limit < decided+1`, one-unit advancement returns `failed "decision-guard"`. |
| `silence_does_not_block_others` | Fixed standing choices and agreement of `given'` with `given` outside actor `a` imply equal returned choices for `b ≠ a`. |
| `silent_takes_standing` | `given p = none` implies the returned choice equals `standing p`. |
| `advance_split` | Advancing by `b1+b2` equals advancing by `b1` and resuming with `b2` only on `budget`, adding work; first-part stopped/failed results are final. |

I inspected `Entry`, `EventKind`, lexicographic `Entry.before`, `Sorted`,
`insertEntry`, `pop`, the whole `Sched` record, `schedule`, `decide`, `iterate`,
`advance`, `Outcome`, `Status`, `untilMax`, `startWait`, `submitWait`, `Sched.Valid`
and `decideFor`. For the declared but unconnected `World.leaveBand` dependency,
I inspected the world state, duty lookup, member release, point update and
obligation-settlement definitions. The roster theorem's elaborated type does not
mention that transition. Imported admission and selected-frame definitions do not
provide a hidden live decision/scheduling connection to `decideFor`.

`Sched.Valid` means sorted queue plus nonpast due times and `entry.seq ≤ s.seq`.
It does not require pairwise distinct sequence numbers, a finite-width counter,
a positive wait minimum, a valid horizon, or a retained execution history. Lean's
finite lists and natural-number arithmetic are material assumptions of these
proofs; they do not supply missing bounded-width or temporal properties.

## TIM-01: reject the complete claim

The queue lemmas express the lexicographic minimum and single removal correctly.
Insertion's missing-key hypothesis is supplied by the fresh counter under
`Sched.Valid`, and the scheduling lemmas have inhabited successful cases. For
example, a two-person state at time 10 can schedule a wake at 11, and same-time
entries with sequences 1 then 2 form a strictly sorted queue.

The public profile specifies one global `u64` sequence and an explicit exhaustion
failure. The model instead accepts sequence `18446744073709551615` and schedules
another entry with sequence `18446744073709551616`. This is a checked successful
model operation, not an overflow refusal. The contract's gap explicitly retains
exhaustion outside the slice; that does not prove its clause that overflow is
explicit. Nor does the one-step counter lemma establish a history-wide allocation
invariant by itself. Sorting a queue by time alone would fail the same-time
sequence-1/sequence-2 order requirement; this is the cheapest weakened-order
control. Accept the local natural-number results, reject approval of the complete
current statement.

## TIM-03: reject the complete claim

The popped-entry theorem is a valid local nonpast lemma. It does not cover the
branch that encounters an event after the requested horizon. That branch writes
`time := until_` without testing `s.time ≤ until_`.

Checked counterexample: a valid two-person scheduler at time 10, sequence 1, with
one stale Wake due at 11. `advance 9 1` returns time 9. All listed domain
assumptions hold: the modeled event is a Wake, the time is before 360, and no
heuristic decision is involved. The public gap mentions a different outside-model
handling of earlier horizons; no formal applicability predicate excludes this
input. This is a modeled clock counterexample, not a claim about implementation
behavior. There is also no execution-frontier state or theorem in these
declarations. A valid-horizon condition and a frontier theorem cannot be silently
added by this review.

## TIM-04: approve the complete claim in its stated slice

The formal stale-work slice processes only Wakes; other event kinds return
unsupported. For a processed stale Wake, the generation mismatch prevents the
episode-clearing and decision-request branch. The elaborated theorem preserves
all four relevant effect fields. The actual transition definition changes only
the clock and queue in this branch, so the superseded effect is suppressed rather
than the entire transition being a no-op. Removing the head strictly shortens the
queue even when the clock already equals the due time.

The preconditions are inhabited together: two people, time 10, no pending or
queued decision, one Wake for person 0 due at 11 with sequence 1 and generation 1,
current generation 0, and an existing episode `(0,20)`. At horizon 11, the queue
becomes empty and time becomes 11 while the episode and pending request are
unchanged. I applied the actual registered theorem to this witness. With
`waitMin = 1`, cap/max 60 and requested duration 1, a successful new wait has due
time 11; I also applied its registered positive-duration theorem.

A separately defined weakened Wake handler omitting the generation test clears
the episode of the stale witness. Lean checked that its episode differs from the
original one. This supplies a distinguishing negative control without changing
the model. Approval does not cover party/encounter renewal writers, finite-width
generation exhaustion, unmodeled tagged event resolvers, or implementation
conformance. Those limits are already retained by the current claim's slice/gaps.

## TIM-05: reject the complete claim

`pop_removes` speaks only about the full entry's absence from the immediate
remainder. It has no committed effects, execution history, request log or
occurrence-lineage relation. A later operation could reinsert the removed entry
and still satisfy the theorem's sorted-list conditions.

Moreover, `Sched.Valid` accepts Wakes due at 10 and 11 with the same sequence 1,
under counter 1. A checked two-unit advance dispatches both when the actor is
not alive. This shows that the current validity predicate alone does not supply
global allocation uniqueness. It is not presented as two gameplay effects, since
the model has no committed-resolution observation. Establishing that the state
is unreachable under an approved scheduling history is precisely a missing
temporal obligation. Distinct later occurrences remain possible by scheduling a
new sequence; this positive case does not complete the exactly-once claim.

## TIM-06: reject the complete claim

The sorted-list theorem has satisfiable hypotheses: roster `[0,2,3]`, departing
member 0, successor 2. Its conclusion is the lowest remaining ID. Choosing the
last member instead would give successor 3 while member 2 remains, a minimal
weakened-tie-break counterexample.

The theorem does not apply `World.leaveBand`, prove episode completion or
interruption, identify shared episode ownership, distinguish joining from
non-joining members, or connect death to work/leadership. The public episode
profile contains these behaviors explicitly, and the registered gap retains
them as unmodeled. A generic list minimum cannot approve those clauses.

## TIM-07: reject the complete claim

The guard lemma describes a genuine failure, not progress, under its stated
conditions. A witness at minute/time 10 with limit 128, decided 128 and one queued
decision returns `failed "decision-guard"` with work 0. The positive-duration
lemma likewise works for an accepted duration 1 with minimum 1.

Neither is a whole-run termination/progress theorem. `1 ≤ waitMin` is a real,
satisfiable theorem hypothesis, but it is absent from `Sched.Valid` and the
contract assumptions. With min/max/cap all zero, a nonzero requested wait of 1
is accepted with a wake at the current minute 10. Two repetitions of real
`submitWait` followed by `iterate` keep time 10 and guard count 0, while producing
successive pending Wake requests. The inline Wake request path does not increment
the queued-decision guard. This is a formal state/configuration counterexample
to inferring universal positive-duration work from the current definitions; it
does not assert that production content admits those parameters. The profile's
population-derived guard bound and all work classes also lack a connecting
progress argument here. Adding a content admissibility hypothesis would require
an explicit reviewed claim change.

## TIM-09: reject the complete claim

`decideFor` chooses an already supplied natural-number choice, or a fixed standing
choice. Its two theorems are non-vacuous and correct: silence returns a standing
30, and another actor's explicit 4 remains 4. A weakened function returning actor
0's submitted choice for every actor would immediately violate the independent
actor-1 choice.

There is no clock, scheduler transition, settlement, authorization, plan expiry,
safety fallback or live/laboratory mode in this definition. Agreement of another
actor's returned value cannot prove that the caller reaches that actor, that a
missing input settles immediately, or that laboratory pending lockstep is a
different mode. The modeled `Sched` itself stops when pending is set; it is not a
live-session bridge for these theorems. Retain the pointwise results but reject
the complete temporal claim.

## TIM-10: reject the complete claim

`advance_split` proves exact equality of every represented scheduler field,
additive work and final status for a fixed horizon. It has no validity or
positive-budget precondition and is stronger than a merely adequate-budget
result at that abstraction. A concrete 1+2 split instantiates the theorem.
Preserving the first stopped/failed result is part of its explicit equation;
it does not resume either outcome. A weakened partitioner that reset the guard
count between chunks would differ when the first chunk reaches the decision
limit and the second crosses it.

The state and result types contain no trace, emitted event list, random-request
log or normalization relation. Equality of final state/work/status does not
identify normalized causal outputs. This is an unsupported clause rather than
a counterexample to the correct recurrence theorem. The model also has no
admitted session-input schedule or retained battle work to connect its equation
to the broader public session profile. The contract already preserves that
boundary in its gaps. Full normalized-trace approval remains unavailable.

## Probe reproduction

The following minimized Lean input reproduces the decisive modeled boundaries
against the reviewed definitions. It belongs in a scratch file under the
repository's `.work/tmp`, compiled with `lake env lean <absolute-file>` from the
qualified read-only proof artifact. The review's larger scratch also checked all
fourteen theorem types, their witnesses, stale retention and the weakened Wake
control described above. No native solver was used.

```lean
import Aincrad.Time.Session
open Aincrad.Time
def base : Sched :=
  { nPlayers := 2, time := 10, seq := 0, queue := []
    alive := fun _ => true, wakeGen := fun _ => 0
    episode := fun _ => some (0,20), decisions := [], pending := none
    nextEpisode := 1, minute := 10, decided := 0, ended := false
    limit := 128, waitMin := 1, waitMax := 60, episodeCap := 60
    rejectedWait := 30 }
def rewind : Sched :=
  { base with seq := 1, queue := [⟨11,1,.wake 0 1⟩] }
example : rewind.Valid := by simp [Sched.Valid, Sorted, rewind, base]
example : (rewind.advance 9 1).1.time < rewind.time := by decide
def atLimit : Sched := { base with seq := 18446744073709551615 }
example : (atLimit.schedule 10 (.wake 0 0)).map Sched.seq =
    some 18446744073709551616 := by decide
def duplicateSequence : Sched :=
  { base with
    seq := 1
    queue := [⟨10,1,.wake 0 0⟩,⟨11,1,.wake 0 0⟩]
    alive := fun _ => false }
example : duplicateSequence.Valid := by
  simp [Sched.Valid, Sorted, duplicateSequence, base, Entry.before]
example : (duplicateSequence.advance 11 2).2.1 = 2 := by decide
def zeroWait : Sched :=
  { base with waitMin := 0, waitMax := 0, episodeCap := 0 }
def requested : Sched := { zeroWait with pending := some (0,0,0) }
def cycle (s : Sched) : Sched := ((s.submitWait 0 1).1.iterate 10).1
example : (cycle (cycle requested)).time = 10 := by decide
example : (cycle (cycle requested)).decided = 0 := by decide
example : (cycle (cycle requested)).pending = some (0,2,0) := by decide
```

Only TIM-04 is eligible for an approved certificate from this review, after the
coordinator supplies the exact current review subject. No approved certificate
may be issued for the seven rejected complete statements. Existing status and
profile records remain untouched by this lane.

## Exact certificate binding

The coordinator's current subject export at integration `6e89d148` supplies the
exact subject for `TIM-04`. The approved `TIM-04.json` certificate copies that
exported subject object unchanged and names reviewer `formal-time-current`.
The statement, model definitions, profile and reviewed semantic claim are
unchanged from this review; reviewer metadata alone binds its approval. Exact
subject equality against the export was checked with `jaq`. The seven rejected
complete claims remain rejected and have no approval certificate from this lane.

## Exact rejected-review retention

The current subject export under `review-subjects-retention-7086cc69` supplies
the exact subjects for TIM-01, TIM-03, TIM-05, TIM-06, TIM-07, TIM-09 and TIM-10.
Their reviewed semantic claim fields were compared with this review's contract
entries and remain unchanged. Each canonical JSON record copies its exported
subject exactly, names reviewer `formal-time-current`, and records decision
`rejected`. Exact certificate equality against that export was checked with
`jaq`. Short canonical Markdown summaries link to this complete independent
review. These records retain completed negative reviews; a validator rejection
is their intended result. No rejected statement, proof, profile or contract
status was changed, and TIM-04's approval remains as recorded above.

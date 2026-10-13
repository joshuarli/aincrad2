# Native boundary test audit

Bounded review of the choice-privacy, observation-trace, session-restore,
settlement, and heldout-session native checks against their registered cases and
public production boundaries. These findings concern regression coverage only;
neither establishes a production defect or changes a contract status.

## Findings

### Heldout session tests do not pin the required case inventory

`heldout_session.rs` filters the included corpus by variant and asserts only
that it contains three cutoff rows and four malformed-checkpoint rows
([test, cutoff inventory](../adapter/tests/heldout_session.rs#L99),
[test, checkpoint inventory](../adapter/tests/heldout_session.rs#L196)). The
loops validate each row's recognized position or kind, but neither checks
uniqueness nor equality with the required set. In the current corpus there are
three distinct positions (`before-cutoff`, `at-cutoff`, `after-cutoff`) and four
distinct kinds (`truncated-header`, `wrong-magic`, `old-format`,
`truncated-payload`)
([corpus](../corpus/heldout/session-boundaries.json#L1)). Replacing the
`opportunity-at-cutoff` row with a duplicate
`opportunity-one-millisecond-before-cutoff` keeps the count three and executes
the same branch twice. Replacing `checkpoint-old-format` with a duplicate
`checkpoint-wrong-magic` keeps the count four and validates the same bytes and
error twice. The missing boundary or format is then no longer tested while the
corresponding test can still pass. These are exact copies of rows whose paths
already pass; `id` is used for diagnostics, not as an assertion. The
repository's heldout findings summary
([follow-up results](../heldout-findings.md#L32)) records the two ignored tests
passing, but does not bind their individual IDs. A separate full runner report
could bind them independently; this finding is specifically about these Rust
test loops and makes no claim about such an artifact. It is a corpus-drift
coverage hole, not evidence that the currently authored cases fail.

### Hidden source refusals use an unrelated invalid target

The hidden-clock and hidden-source setups alter actor 1's mounted ability
source, while `open_pair` requires actor 0 to receive the request. Their probe
selects actor 0's ordinary strike and targets unknown actor 99
([request and probe](../adapter/src/ops/choice_privacy.rs#L154),
[source setup and cases](../adapter/src/ops/choice_privacy.rs#L440)). The
engine resolves that target to no actor and returns `BadTarget` after checking
actor 0's ability; the result does not depend on actor 1's source
([validation order](../../crates/battle/src/engine.rs#L566)). Thus equality
of this refusal does not test whether the hidden source changes rejection
behavior for an otherwise source-sensitive choice. The paired offer checks
remain meaningful and can detect changes to actor 0's offers, metadata, or
anatomy; this finding is limited to the refusal subassertion. The registered
INF-06 entry already limits conformance to listed fixtures and names uncovered
source variants and ordering as gaps
([INF-06](../contracts/info.json#L514)).
For a relevant action probe, the existing `Probe::OfferedActor(ActorId(1))`
path used by the hearing control tests actor 0's strike against actor 1. The
hidden-source pair could compare that valid action on both sides, retain the
unknown-actor result as a separate negative `BadTarget` control, and add an
actor-0-owned source control whose offer change proves the fixture can
distinguish a source-dependent result. No policy change is inferred from the
current check.

## Checks that held up

- The choice-privacy hidden pairs reject empty offers, compare offer membership,
  count, order, source and group metadata plus anatomy, and require exact
  refusals. The own-health, visible-anatomy, and hearing controls require a
  positive offer/detail change, so a constant or empty implementation does not
  satisfy the named cases ([checks](../adapter/src/ops/choice_privacy.rs#L234),
  [controls](../adapter/src/ops/choice_privacy.rs#L622)).
- The observation checker changes one wallet by `+1` and another by `-1`,
  validates both worlds, and confirms that normalizing only those two facts
  restores the complete original snapshot before comparing the public session
  trace. It checks a bounded native trace; it does not claim Lean conformance
  ([pair construction](../adapter/src/ops/observation_traces.rs#L40),
  [reported boundary](../adapter/src/ops/observation_traces.rs#L89)).
- Session restore loads an accepted release through the current native release
  loader, then compares complete checkpoints, input outcomes, input logs, and
  decisions between uninterrupted and restored suffixes. It is a
  same-implementation check, not an invocation of the nominated release
  executable or a Rust/Lean comparison ([release loading](../adapter/src/ops/session_restore.rs#L251),
  [suffix equality](../adapter/src/ops/session_restore.rs#L601)).
- Settlement uses public `World::apply`, encounter advancement, snapshots, and
  restore. The retained-occurrence loop checks item ownership and money
  conservation after each occurrence; hunt retry compares complete snapshots.
  The WLD-10/11 entries keep broader bridge/refinement and private-callback
  obligations inconclusive ([checker](../adapter/src/ops/settlement.rs#L10),
  [public cases](../adapter/src/ops/settlement.rs#L170),
  [WLD-10](../contracts/world.json)).

The fixtures do not all have the same identity boundary: choice privacy builds
a synthetic programmatic battle pack, observation traces compile content source,
settlement uses the small-world fixture, and session restore consumes an
accepted release artifact through linked Rust libraries. None of these checks
is presented here as a run of a nominated release executable.

## Verification performed

Using the cached adapter CLI from `fab31c70` (the reviewed operation sources
were unchanged since that artifact was built):

- `/home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification choice-privacy --root /home/josh/d/aincrad2/.work/wt/native-review` — 7 cases passed.
- `/home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification observation-traces --root /home/josh/d/aincrad2/.work/wt/native-review` — passed as a same-implementation checker.

No Cargo build was run. The accepted-release session restore and ignored
release-bound heldout tests were not run here; no settlement test harness was
run. The review therefore records source-level coverage judgments for those
checks, not fresh execution evidence.

# Disposable durability drills

Build `a2-verification-drills` with the adapter's `verif` profile. Set
`A2_SERVER_TEST_DATABASE` to a disposable trust-authenticated PostgreSQL 18 URL on
`127.0.0.1`, `A2_SERVER_TEST_BINARY` to the actual archived `a2-server` executable,
and `A2_SERVER_TEST_RELEASE` to a compatible immutable release built by Cardinal
from the same engine source. Missing configuration fails. The coordinator owns the
container and removes it and its `.work/` data on every outcome. This runner never
starts a container or fetches an image.

The runner calls the nominated executable for initialization, mutation, takeover
and recovery. Store queries and the final revoked-observation library check are
diagnostic calls recorded separately; nominating a binary does not turn them into
execution by that binary. It prints both executable digests.

Implemented boundaries (not yet run) are an actual SQL exception before journal
commit, a living old process after a newer process takes its epoch, process kill
after committed checkpoint, scoped request retries/conflicts, revoked execution,
principal isolation and stable unacknowledged cursor redelivery. A one-connection
PostgreSQL protocol proxy drops the actual armed COMMIT response after PostgreSQL
has committed. For the publication window, a trigger blocks acknowledgement on an
advisory lock: the runner observes the flushed publication, kills its server, then
checks that the restarted actual server redelivers its identity. Corrupt checkpoint,
journal gap, missing release and wrong durable executable identity must fail with
their intended errors. The runner exits zero only after all these checks pass.

This lane compiled the runner and checked the Lean module; it did not run a
database or the actual server. Those checks remain coordinator-owned. The wrong
build test changes the disposable realm's required identity; invoking a genuinely
different executable is still owed. No successful applied-command/transfer retry
or GameSession/Lean trace conformance is claimed. Existing server library tests
provide separate diagnostic coverage and are not actual executable evidence.

The independent Lean module models unbounded positions from a zero checkpoint
boundary, a canonical payload identity, a serialized fence, durable request state,
committed publication and current grant authority. `AtomicStorage` is an explicit
assumption; PostgreSQL, WAL, network, filesystem and hardware correctness are not
proved. Historical receipts and projection references remain readable by their
principal after revocation, while resolving current actor state requires the active
matching generation. Cursor ordering is per committed position and ordinal and
does not confer control authority.

Focused checks: `lake build Aincrad.Durability.Protocol`,
`lake env leanchecker --fresh Aincrad.Durability.Protocol` (stdin closed), and
`lake env .lake/build/bin/audit --registry ../drills/theorems.registry`.
The registry is an integration input for the shared audit register. Negative
fixtures `WeakFence.lean` and `UnknownRollback.lean` are outside the accepted
closure and must fail specifically because their closed proposition is false.

No public production API, schema or format changes. The adapter adds the existing
local `a2-server` crate and its existing transitive dependencies to its own lockfile;
root dependency files and the production graph are unchanged. Final executable
size and build measurements belong to the coordinator's nominated build, not this
lane's `cargo check`.

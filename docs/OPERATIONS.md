# Local realm operations

`a2-server` owns one private `a2-runtime::GameSession` per writer. It loads an
immutable release through `a2-release`; its production dependency graph reaches
neither Cardinal nor Worldlab. PostgreSQL holds the recovery journal and complete
session checkpoints, protected control grants, receipts, and publication outbox.
The current executable's BLAKE3 identity is bound to the realm. Restore requires
that exact executable and release, including their engine semantics identity.
Archive the executable and immutable release directory before booting a realm.

The local operator CLI is a trusted application boundary. Its principal argument
is supplied by the operator. It is not an authentication implementation or a
public API. The connection uses `NoTls` for the local PostgreSQL deployment.
Public transports, credentials, remote TLS, and public deployment remain separate
work; do not expose this CLI or database port to untrusted callers.

Start the local database and build the native development executable:

```sh
docker compose -f crates/server/compose.yaml up -d
cargo build -p a2-server
export A2_DATABASE_URL='postgres://aincrad:local-development-only@127.0.0.1:55432/aincrad'
target/debug/a2-server migrate "$A2_DATABASE_URL"
target/debug/a2-server init "$A2_DATABASE_URL" local /absolute/path/to/release 17
target/debug/a2-server writer "$A2_DATABASE_URL" local
```

`init` is an explicit new realm operation. It refuses an existing realm and never
acts as recovery fallback. `migrate` installs the initial schema idempotently;
there is no supported upgrade from an unpublished earlier development schema.
The writer prints its ownership epoch after it verifies checkpoint and journal
replay. Stdin accepts `grant alice 0`, `revoke alice 0`, `advance MINUTE`,
`checkpoint`, `digest`, `publish`, `pause`, `resume`, and `drain`. Account admission here means
granting one existing simulated character; character creation is separate work.
Control changes reach the session as ordered causal inputs in the same transaction
as the protected grant. Changing the actor ID or principal does not inherit a grant.

For continuous pacing, use `serve DATABASE_URL REALM MAXIMUM_LAG_MILLISECONDS`.
One real millisecond permits one simulation millisecond. A monotonic anchor starts
after recovery, so wall clock correction and downtime never create catch-up
play. A 100ms bounded wait services pacing. Stdin accepts `checkpoint`, `pause`,
and `drain`; its bounded 64-item queue applies backpressure to the operator.
Closed operator stdin leaves the paced daemon running. From a separate terminal,
`a2-server drain DATABASE_URL REALM` obtains a new fence, recovers, and drains the
realm. The older daemon stops when its next mutation detects the replacement.
Choose the maximum lag explicitly for the test environment. Exceeding it records
a pause and stops the writer. The head's paused state, queue counts, publication
backlog, committed horizon and position are visible with `health`.

The ingress stores at most 1024 nonterminal commands per realm, accepts command
bodies up to 64KiB, and normalizes at most 64 received requests per batch. Each
advance has a 4096-unit causal work budget. Exhaustion records an explicit pause.
When a publication backlog leaves insufficient room for a bounded receipt and
projection batch, advancement pauses. Complete checkpoint bytes are limited to
128MiB and each journal payload to 8MiB.
Replay reads at most 64 journal rows at once. These are structural resource limits,
not gameplay tuning. TCP connection attempts, PostgreSQL statements and lock waits have five-second
deadlines. Commits require synchronous PostgreSQL WAL
acknowledgement. Health reads one committed MVCC snapshot and does not wait for
the speculative writer's realm row lock.

Submit from a second terminal:

```sh
target/debug/a2-server submit "$A2_DATABASE_URL" local alice request-1 command.json
target/debug/a2-server receipt "$A2_DATABASE_URL" local alice request-1
target/debug/a2-server events "$A2_DATABASE_URL" local alice 0 -1
target/debug/a2-server health "$A2_DATABASE_URL" local
```

The command JSON contains `actor`, `generation`, `not_before` (minute and
subminute_millis), optional `expires`, and an externally tagged `intent` (`act` or
`set-plan`). Obtain current generation and opportunity from the shared application
interface. Duplicate JSON fields, oversized bodies, unknown command fields, stale
grants and conflicting request identities fail. Canonical payload hashing ignores
whitespace and object field order. Dedupe is scoped to realm, principal and request
identity and persists across restarts. A retry with the same identity and payload
returns its original receipt even when the realm is paused.

`received` means durable ingress. `accepted` means the writer assigned and recorded
a processing position. Receipt-time reservations are not supported in this local
service: the writer assigns the input instant at its processing horizon or the
requested future instant, whichever is later. Delayed processing can therefore
expire a receipt or reject a missed cutoff; it never backdates the input. Both
admission states are nonterminal. `applied`, `rejected`, `superseded`,
and `expired` are terminal. `expires` is an exclusive admission deadline; after acceptance,
the session validates opportunity and authority when the input executes. Standing
plans have their own execution expiry. Revocation can therefore reject an accepted
future intention. A newer intention replacing an older queued intention reports
`superseded`. Applied receipts retain the actual typed TurnReport alongside their committed
position. These report committed command effects; activity completion
can occur later.

The writer sorts selected ingress by principal/request ID and records its chosen
normalization order. Database identity/sequence allocation is never gameplay
ordering. Journal, realm head, receipt transitions, and recipient-scoped outbox
records share a transaction guarded by a row lock, expected position, and ownership
epoch. Checkpoints are complete sessions, stored before the head points to them in
the same transaction. A takeover increments the epoch; an older process can remain
alive but cannot commit another authoritative transaction. PostgreSQL row locking
provides serialization while the epoch guards ownership. See the
[PostgreSQL locking contract](https://www.postgresql.org/docs/current/explicit-locking.html).

Any error after speculative application clears the working session and committed
read projections. Restart the writer to reconcile durable position; a lost commit
response does not establish rollback. Recovery reads the stored checkpoint,
replays the contiguous committed journal, and verifies every execution digest. It
refuses a missing/corrupt checkpoint, journal gap, missing release, changed engine,
or different executable. It records the outage wall interval in ownership history
and resumes from the committed simulation horizon. No empty-world fallback exists.

Outbox payloads are typed receipts or controlled actor projection references.
After each causal batch or control change, changed subjective observations publish
a reference containing actor, authority generation, committed position and release.
The recipient is the locked active grant; the reference exposes no world digest or
truth and prompts a normal current observation read. It does not promise a historic
full observation. The reference and projection become visible only after the same
journal transaction commits. Native and standing progress generate these references
without a new user command. Capacity includes both receipts and references.

Outbox gateway reads are bounded to 64 events. Event identity is
`realm:position:ordinal`. Gateway reads repeat until `Store::acknowledge` records publication. The paced
server prints and flushes committed publications before acknowledging them. This
is at-least-once publication; consumers deduplicate the event identity. A crash
before acknowledgement repeats publication without repeating the game effect.
Client polling uses `Store::events_since` with its own durable cursor and reads
retained events regardless of gateway acknowledgement. A disconnected client
therefore cannot hold the publisher queue open. The operator `events` command
inspects pending publication without acknowledging it; supplying position and
ordinal reads the independent client cursor instead. While paused, the operator
writer's `publish` drains at most 64 pending gateway events, after which `resume`
can restart pacing once the backlog is below its reserve.

Drain refuses new ingress, accepts the remaining received work in bounded batches at the
current horizon, saves a full checkpoint, and pauses. Future accepted inputs remain
in that checkpoint. It never advances to future deadlines merely to empty a queue.
The paused session stays paused after recovery until an operator explicitly
resumes it; pending counts remain visible in health.

Run the explicit PostgreSQL drills against a disposable local database and an
already compiled release:

```sh
A2_SERVER_TEST_DATABASE="$A2_DATABASE_URL" \
A2_SERVER_TEST_RELEASE=/absolute/path/to/release \
cargo test -p a2-server --test postgres -- --ignored --test-threads=1
```

Missing environment variables fail these explicit drills. Ordinary unit tests do
not pretend the database drills ran. Library differential tests explicitly nominate
the native CLI binary with `Store::connect_nominated_build`; deployment uses
`Store::connect`, bound to its actual executable. A nominated test host is diagnostic
only and must execute the same engine code as that archived binary.

Back up PostgreSQL using `pg_dump` and separately copy the exact release directories
and executable archives named in the database. Restore into an isolated database
with `pg_restore`, start the archived executable, and require checkpoint/journal
verification plus receipt and outbox inspection before treating a backup as valid.
An application crash with PostgreSQL intact retains every committed effect.
Database/storage loss follows the chosen backup or replication recovery window;
these local instructions establish no zero-loss database disaster guarantee.

Release or executable upgrades are refused by ordinary recovery. A supported
migration and activation operation must be implemented and verified before an
operator can change a live realm's bindings. Do not edit the sole checkpoint or
release registration as an upgrade procedure.

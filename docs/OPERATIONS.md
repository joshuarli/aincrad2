# Local realm operations

`a2-server` owns one private `a2-runtime::GameSession` per writer. It loads an
immutable release through `a2-release`; its production dependency graph reaches
neither Cardinal nor Worldlab. PostgreSQL holds the recovery journal, complete
session checkpoints, protected control grants, receipts and the publication outbox.
The executable's BLAKE3 identity is bound to the realm: restore requires that exact
executable and release, including its engine semantics identity. Archive both before
booting a realm.

The operator CLI is a trusted local boundary, not an authentication implementation or
a public API: the principal argument is supplied by the operator and the database
connection uses neither TLS nor a password. Do not expose the CLI or the database port
to untrusted callers. Character creation, credentials, remote TLS and public transports
are out of scope.

## Database client

`a2_server::pg` is the server's own synchronous PostgreSQL client over a plain TCP
socket; there is no async runtime in the dependency tree. It accepts
`postgres://USER@HOST[:PORT][/DBNAME][?application_name=NAME]` and authenticates by
trust only: the database must let that user connect from the server's host without a
password, and a password in the URL is ignored. A server that asks for a password,
SCRAM or any other method is refused with an error naming the method. Each connection
sets `synchronous_commit=on` and 5-second statement and lock timeouts; a connection
attempt waits at most `MAX_DATABASE_WAIT_MILLIS` and a reply that makes no progress for
`MAX_DATABASE_SILENCE_MILLIS` fails the call. After a transport failure, a timeout or a
FATAL server error the connection refuses further use, and the caller reconnects. An
ordinary SQL error (reported with its SQLSTATE) leaves the connection usable and aborts
only the open transaction. The client does not support TLS, password authentication,
COPY, LISTEN/NOTIFY, arrays or value types other than bigint, integer, boolean, text,
varchar, char, name and bytea, query cancellation or Unix sockets.

## Start a realm

```sh
docker compose -f crates/server/compose.yaml up -d
cargo build -p a2-server
export A2_DATABASE_URL='postgres://aincrad@127.0.0.1:55432/aincrad'
target/debug/a2-server migrate "$A2_DATABASE_URL"
target/debug/a2-server init "$A2_DATABASE_URL" local /absolute/path/to/release SEED
target/debug/a2-server writer "$A2_DATABASE_URL" local
```

`init` creates a new realm and refuses an existing one; it is never a recovery
fallback. `migrate` installs the schema idempotently (`crates/server/schema.sql`);
there is no upgrade path from an earlier development schema. The writer prints its
ownership epoch after it verifies checkpoint and journal replay, then reads operator
commands from stdin: `grant PRINCIPAL ACTOR`, `revoke PRINCIPAL ACTOR`,
`advance MINUTE`, `advance-millis MINUTE MILLIS`, `checkpoint`, `digest`, `publish`,
`pause`, `resume`, `drain`. Granting binds one existing simulated character to a
principal; changing either does not inherit a grant. Control changes reach the session
as ordered causal inputs in the same transaction as the grant.

`serve DATABASE_URL REALM MAXIMUM_LAG_MILLISECONDS` paces continuously: one real
millisecond permits one simulation millisecond, from a monotonic anchor created after
recovery, so downtime and wall-clock corrections never cause catch-up. Stdin accepts
`checkpoint`, `pause` and `drain`; a closed stdin leaves the daemon running. Maximum
lag is at least 100 and is chosen per environment; exceeding it records a pause and
stops the writer. `a2-server drain DATABASE_URL REALM` from another terminal takes a
new fence, recovers and drains; the older daemon stops at its next mutation.
`health` shows paused state, queue counts, publication backlog, committed horizon and
position from one committed MVCC snapshot, without waiting on the writer's row lock.

Structural limits (`MAX_COMMAND_BYTES`, `MAX_PENDING`, `MAX_BATCH`, `MAX_WORK`,
`MAX_OUTBOX_PENDING`, `MAX_DATABASE_WAIT_MILLIS`, `MAX_DATABASE_SILENCE_MILLIS` in
`crates/server/src/lib.rs`; payload
and checkpoint byte checks in `schema.sql`) bound ingress, per-advance causal work,
publication backlog, journal payloads, checkpoints and database waits. Exhausting
causal work records a pause; so does a publication backlog with no room for a bounded
receipt and projection batch. Commits require synchronous WAL acknowledgement. These
limits are not gameplay tuning.

## Commands and receipts

```sh
target/debug/a2-server submit "$A2_DATABASE_URL" local alice request-1 command.json
target/debug/a2-server receipt "$A2_DATABASE_URL" local alice request-1
target/debug/a2-server events "$A2_DATABASE_URL" local alice 0 -1
target/debug/a2-server health "$A2_DATABASE_URL" local
```

A command is JSON with `actor`, `generation`, `not_before` (minute and
`subminute_millis`), optional `expires` and an externally tagged `intent` (`act` or
`set-plan`). Duplicate fields, unknown fields, oversized bodies, stale grants and
conflicting request identities fail. Payload hashing ignores whitespace and field
order. Dedupe is scoped to realm, principal and request identity, persists across
restarts, and returns the original receipt on a retry even while paused.

| State | Meaning |
|---|---|
| `received` | Durable ingress (nonterminal). |
| `accepted` | The writer assigned a processing position (nonterminal). |
| `applied` | Executed; the receipt keeps the typed `TurnReport` and committed position (effects of the command, not later activity completion). |
| `rejected`, `expired` | Refused at execution (authority revoked, opportunity gone) or past its deadline. `expires` is an exclusive admission deadline; standing plans have their own execution expiry. |
| `superseded` | A newer queued intention replaced it. |

There are no receipt-time reservations: the writer assigns the input instant at its
processing horizon or the requested future instant, whichever is later, so delayed
processing can expire a receipt or miss a cutoff but never backdates an input.

## Consistency and recovery

The writer sorts selected ingress by principal and request ID and records the order;
database identity or sequence allocation is never gameplay ordering. Journal, realm
head, receipt transitions and recipient-scoped outbox records share one transaction
guarded by a row lock, the expected position and the ownership epoch. A checkpoint is a
complete session stored before the head points to it. A takeover increments the epoch;
an older process cannot commit another authoritative transaction.

After any error following speculative application the writer clears its working
session and read projections; restart it to reconcile (a lost commit response does not
establish rollback). Recovery reads the checkpoint, replays the contiguous committed
journal and verifies every execution digest. It refuses a missing or corrupt
checkpoint, a journal gap, a missing release, a changed engine or a different
executable, records the outage interval in ownership history, and resumes from the
committed horizon. There is no empty-world fallback. Release or executable upgrades are
refused until a supported migration is implemented; do not edit the checkpoint or
release registration by hand.

`drain` refuses new ingress, accepts remaining received work in bounded batches at the
current horizon, saves a full checkpoint and pauses; future accepted inputs stay in the
checkpoint, and it never advances to future deadlines to empty a queue. A paused
session stays paused after recovery until an operator runs `resume`.

## Publication

Outbox payloads are typed receipts or actor projection references. After each causal
batch or control change, a changed subjective observation publishes a reference
(actor, authority generation, committed position, release) to the locked active
grant. It exposes no world digest or truth; the recipient reads a normal current
observation. Receipts and references become visible only after their journal
transaction commits, and both count toward outbox capacity.

Event identity is `realm:position:ordinal`. Gateway reads are bounded to 64 events and
repeat until `Store::acknowledge`; the paced server prints and flushes publications
before acknowledging, so delivery is at-least-once and consumers deduplicate by event
identity. Clients poll `Store::events_since` with their own cursor, independent of
gateway acknowledgement, so a disconnected client cannot hold the queue open. The
operator `events` command without a position and ordinal inspects pending publication
without acknowledging; with them it reads the client cursor. While paused,
`publish` drains up to 64 pending events, after which `resume` can restart pacing once
the backlog is under its reserve.

## Tests and backups

The PostgreSQL drills need a disposable trust-authenticated database and a compiled
release; missing variables fail them rather than skipping. The release comes from
`a2-cardinal release build content --out DIR` built from the same tree: its engine
identity covers `Cargo.toml` and `Cargo.lock`, so rebuild it after a dependency change.
Without Docker, `initdb -D DIR -U aincrad --auth=trust`, then
`pg_ctl -D DIR -o "-p PORT -k DIR" start` and `createdb -h 127.0.0.1 -p PORT -U aincrad aincrad`
give a disposable cluster.

```sh
A2_SERVER_TEST_DATABASE="$A2_DATABASE_URL" \
A2_SERVER_TEST_RELEASE=/absolute/path/to/release \
cargo test -p a2-server --test postgres --test live_recovery -- --ignored --test-threads=1
A2_SERVER_TEST_DATABASE="$A2_DATABASE_URL" cargo test -p a2-server --test pg_client -- --ignored
```

Library differential tests nominate the native binary with
`Store::connect_nominated_build`; deployment uses `Store::connect`, bound to its actual
executable. A nominated host is diagnostic only and must run the same engine code as
the archived binary.

Back up with `pg_dump` and copy the exact release directories and executable archives
the database names. Restore into an isolated database with `pg_restore`, start the
archived executable, and require checkpoint and journal verification plus receipt and
outbox inspection before trusting the backup. An application crash with PostgreSQL
intact keeps every committed effect; database loss follows the backup or replication
window, and no zero-loss guarantee is made.

## Development loop

Three tiers, cheapest first. Each is a subset of the next; only the last is the gate.

- `make quick` (about two minutes on a warm build: the check, then about 75 s of tests; three to
  four times that while other lanes are compiling): `cargo check --workspace --all-features
  --tests` so every test target compiles, then the tests of `a2-base`,
  `a2-content`, `a2-protocol`, `a2-model`, `a2-battle`, `a2-battle-text`, `a2-story`,
  `a2-cardinal`, `a2-cards`, `a2-analysis`, `a2-worldlab` and `a2-server` without the tests
  listed in `tools/slow-tests.txt`. `a2-sim`, `a2-agent`, `a2-runtime`, `a2-release` and
  `a2-battlelab` are left out (long to build and run; `make ci` covers them). Nothing is
  weakened: the list names a filter and a reason per line, and `make test` runs them all.
  The crates are excluded rather than selected with `-p` because cargo resolves features
  over the selected set, and a different set than `make test` rebuilds every dependency.
- one test: `cargo test --profile iteration-test --workspace --all-features <name>`; keep
  `--workspace --all-features` (a `-p` selection resolves other features and rebuilds the
  dependencies, minutes each way). Add `-- -Zunstable-options --report-time --test-threads=1`
  to see what a test costs on its own.
- `make test`: the complete set. `make ci`: the gate.

A slow test belongs in `tools/slow-tests.txt` when it costs more than about ten seconds of
its own, or is the only reason a large shared fixture would be built. Prefer making it cheaper
first: share the expensive world through a `OnceLock`, run independent seeds or compile cases
side by side with `std::thread::scope` (as `crate::tests::each_in_parallel` does in
`a2-cardinal`), and keep the assertion the same.

### Reference runs

`make refs` (or `scripts/refs.sh [N]`) builds the iteration `worldlab`, copies it to
`runs/refN/worldlab`, and makes seeds 1, 3 and 5 at 100 people for 30 days, 200 for 60 days and
200 for 60 days as `runs/refN/r1`, `r3`, `r5`, side by side. A run that is already complete is
kept, an interrupted one is made again, and `runs/refN/DONE` is written last; the script prints
one `REFS ...` line with the paths and the commit. After a record-format change make a new N.
Re-render a ref with its own program: `runs/refN/worldlab history runs/refN/r3 --assets
crates/worldlab/src/report -o /tmp/lane/h.html`.

### Worktree disk

Each worktree has its own `target/`: 25 to 40 GB after a day of edits (38 GB measured, 24 GB after
`make clean-incremental`). The incremental caches are the largest part and also what makes a
rebuild after an edit take under a minute and not three, so drop them when `df` falls below
40 GB and not before: `make clean-incremental` keeps the current builds and binaries.
`cargo clean --profile iteration-test` drops the test builds as well; run it when a lane ends.
Never point two worktrees at one `CARGO_TARGET_DIR`; they would rebuild each other's crates.

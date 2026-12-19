# Local realm operations

## Try the laboratory from a source checkout

Obtain a checkout and run the bootstrap:

```sh
git clone https://github.com/joshuarli/aincrad2.git
cd aincrad2
scripts/setup-dev
. "$HOME/.cargo/env"   # only if setup just installed rustup
make check ci
```

On a prepared native Linux musl host, Make selects the explicit Rust host
target so Cargo builds host proc macros separately from static binaries.
For direct Cargo commands export `CARGO_BUILD_TARGET=x86_64-unknown-linux-musl`
or `aarch64-unknown-linux-musl` to match `rustc -vV`. Insert that triple
between `target/` and the profile in binary paths below.

Build a release and its consumer in the same checkout. Cargo also reads
ancestor configuration in nested worktrees under `.work/wt/`. Repeated target
flags change engine identity even when the tracked causal sources match.

`scripts/setup-dev` is safe to rerun; `make setup` runs it once `make` exists. On Ubuntu it installs these
packages with `apt-get`, using `sudo` when not root; it refuses other Linux distributions,
which need the same packages installed by hand:

| Package | Consumer |
|---|---|
| `make` | the porcelain in `Makefile` |
| `build-essential` | `cc`, the linker driver, and the C builds in `zstd-sys` and `blake3` |
| `git`, `ca-certificates`, `curl` | the clone, the rustup installer and crates.io |
| `musl` | the dynamic loader for the owned Mold binary |
| `python3` | extracting the Mold archive and reading the run's code identity |

It then installs Mold 3.0.0 into `/usr/local` from the owned tar.xz release, checked
against its published SHA-256, unless `ld.mold` 3 or later is already on `PATH`: `.cargo/config.toml`
passes `-fuse-ld=mold` on Linux, the build needs Mold 3 or later, and Ubuntu 24.04 packages 2.30.
On any host it then installs rustup if it is missing, the toolchain pinned in
`rust-toolchain.toml`, and the crates in `Cargo.lock`.

The `kache` rustc wrapper is optional: with it on `PATH`, set `RUSTC_WRAPPER=kache` to share
compiled crates across worktrees. Docker and Node are needed only for the Tolbana realm
below, and PostgreSQL only for it and the ignored `live_recovery` test.

`make run SEED=1 DAYS=90` builds the local iteration tool and saves the simulation
and profile under a new `runs/run.*` directory. Only use `make history` when you want
to generate and serve the page. For CLI
inspection, use `target/iteration/worldlab --help`. The local realm server below is an
operator interface, not a public service.

## Command-line help

`a2-cardinal`, `a2-cards`, `a2-server`, `a2-gateway`, `battlelab` and `worldlab` follow the same
help contract. `TOOL --help` (or `-h`, on any command and after any arguments) prints the complete
reference to standard output and exits 0: usage, every command with its arguments, options and a
description, the common options, one `Examples:` line per command, and the owned-tool footer
once at the end (`crates/help/src/lib.rs`, one definition for all six). A bare `TOOL` prints the same
text and exits 0. Help works offline: it does not open a database, read a run, start a server or write
a file. A usage error (an unknown command or option, a missing or surplus argument) prints a message
naming the argument and the `--help` hint to standard error and exits 2; a runtime failure exits 1.
The help text is a hand-written declaration beside each parser (`a2-server` renders its page from its
command table), and each crate's `tests/help.rs` runs the built executable against the contract in
`crates/help/src/contract.rs`; unit tests parse every documented example with the real parser.

`worldlab run` and `worldlab world` accept experimental `--barrier` (parked by
[D226](DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path): it changes behaviour and is not faster than serial); set `A2_WORKERS` to a
positive worker budget. Saved mode and pending turns survive restore. Restored worlds use
one worker until the caller changes the budget; worker counts do not enter saved hashes.
Run format 31 and snapshot format 83 refuse older files, which need their preserved executable.

`a2-server` owns one private `a2-runtime::GameSession` per writer. It loads an
immutable release through `a2-release`; its production dependency graph reaches
neither Cardinal nor Worldlab. PostgreSQL holds the recovery journal, complete
session checkpoints, protected control grants, receipts and the publication outbox.
The executable's BLAKE3 identity is bound to the realm: restore requires that exact
executable and release, including its engine semantics identity. Archive both before
booting a realm.

The operator CLI and HTTP gateway serve trusted local controllers. Profile names are
caller-selected gameplay identities; they carry no authentication. The database
connection uses neither TLS nor a password. The gateway binds to loopback. Controller
generations and actor-scoped observations still enforce the game's authority and
subjective-knowledge rules.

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
target/debug/a2-server --help   # every command, its arguments and an example; needs no database
target/debug/a2-server migrate "$A2_DATABASE_URL"
target/debug/a2-server init "$A2_DATABASE_URL" local /absolute/path/to/release SEED
target/debug/a2-server writer "$A2_DATABASE_URL" local
```

`init` creates a new realm and refuses an existing one; it is never a recovery
fallback. `claim DATABASE_URL REALM PROFILE ACTOR` takes the writer fence, binds a profile to an
existing actor at the current committed instant and exits without advancing, so a fresh realm can
bind its human before the first paced decision. `migrate` installs the schema idempotently (`crates/server/schema.sql`);
there is no upgrade path from an earlier development schema. The writer prints its
ownership epoch after it verifies checkpoint and journal replay, then reads operator
commands from stdin: `grant PRINCIPAL ACTOR`, `revoke PRINCIPAL ACTOR`,
`advance MINUTE`, `advance-millis MINUTE MILLIS`, `checkpoint`, `digest`, `publish`,
`pause`, `resume`, `drain`, `claim PROFILE ACTOR`. Granting binds one existing simulated character to a
principal; changing either does not inherit a grant. Control changes reach the session
as ordered causal inputs in the same transaction as the grant.

`serve DATABASE_URL REALM MAXIMUM_LAG_MILLISECONDS [SOCKET_PATH]` paces continuously: one real
millisecond permits one simulation millisecond, from a monotonic anchor created after
recovery, so downtime and wall-clock corrections never cause catch-up. Stdin accepts
`checkpoint`, `pause`, `claim PROFILE ACTOR` and `drain`; a closed stdin leaves the daemon running. Maximum
lag is at least 100 and is chosen per environment; exceeding it records a pause and
stops the writer. `a2-server drain DATABASE_URL REALM` from another terminal takes a
new fence, recovers and drains; the older daemon stops at its next mutation.
`health` shows paused state, queue counts, publication backlog, committed horizon and
position from one committed MVCC snapshot, without waiting on the writer's row lock.
`roster` verifies the committed checkpoint and journal like a writer takeover, without
taking the fence or advancing, and prints each actor's name, location, controller and activity.
It is a local operator view, not a controller route. `scene` loads the same archived release,
revalidates the compiled scene digest and every anchor and route target, and proves each spawn,
anchor and exit is reachable from the first spawn by deterministic BFS. It is the server-side check
for the client's scene catalog.

## Local gateway and SDK

Pass `SOCKET_PATH` to `serve` to enable the private writer bridge, then start
`a2-gateway SOCKET_PATH [LOOPBACK_ADDRESS]` in another terminal (`a2-gateway --help` documents it; run
bare it prints that help and does not serve). The default address is
`127.0.0.1:8080`. The gateway forwards requests to the existing writer; it does not
load or advance another simulation. `claim PROFILE ACTOR` binds a profile to an
uncontrolled seeded actor and its authority generation. Profile ownership is durable
and unique within the realm.

The HTTP prefix is `/v1/realms/REALM/profiles/PROFILE`. `GET` reads the profile,
`/observation`, `/opportunities`, `/events`, or `/commands/REQUEST_ID`. Submit a
command with `POST /commands` and an `Idempotency-Key` header. Responses identify the
protocol, realm, release, actor, generation and committed position. Observation responses
include the opportunities offered at that same committed position; the SDK runner chooses
from this combined response. Separate opportunity reads remain available. Event polling
accepts an opaque `cursor` and a `limit` from 1 to 64. HTTP failures use typed
categories and status codes: invalid input 400, missing resources 404, conflicts 409,
incompatible protocol 426, unavailable writer or capacity 503.

The Bun SDK provides raw commands, bounded controller runs and helpers over the
supplied subjective observation. Its [quickstart](../packages/sdk/README.md) and
[API reference](../packages/sdk/docs/api.md) describe both HTTP and offline use.
Build worldlab with `--features sdk` for offline SDK commands.
`worldlab sdk-session --release DIR --seed SEED` starts the framed offline host;
`--checkpoint FILE` replaces `--seed`. It reads one compact JSON request per line,
writes one response per line, and advances only on explicit requests. Use
`--archive DIR` to retain replay inputs and
`worldlab sdk-session-verify DIR` to verify the complete final session.

Framing and bounds are defined in [sdk_session.rs](../crates/worldlab/src/sdk_session.rs).
The private writer bridge's queue/frame/deadline limits and shutdown behavior belong to
[bridge.rs](../crates/server/src/bridge.rs) and [bridge_socket.rs](../crates/server/src/bridge_socket.rs).

`eval "$(make aincradbench-setup)"` rebuilds disposable benchmark tooling and standard
Harbor task copies beneath `.work/`, then loads their paths into the current shell. See the [setup guide](../tools/sdk-server/README.md)
for prerequisites, exported paths, isolated databases and the two-profile demo.
It makes no model-provider calls.

To join an ongoing realm with a fresh character, use an unused profile and a stable
enrollment key:

```sh
curl --fail-with-body -X POST \
  -H 'Content-Type: application/json' -H 'Idempotency-Key: first-entry' \
  --data '{"protocol":49}' \
  http://127.0.0.1:8080/v1/realms/local/profiles/new-player/join
```

The typed receipt is either `admitted` with the request ID and actor identity, or
`refused` with `profile-used`, `capacity`, `no-name` or `realm-ended`. Gameplay
refusals use HTTP 200; transport and malformed-request errors use the normal error
envelope. Retrying the same key returns the original receipt, including while paused.
Use the admitted identity with the normal observation and command routes.

A profile owns one lifetime character per realm, including a seeded character bound
by `claim`. Death and revoked control do not free that profile for another character.
New entrants receive an unused, eligible authored name in deterministic order and
ordinary starting equipment and knowledge at the current world time. They receive no
past history or catch-up income. Dead characters count toward the admission limit:
the smaller of 1,000 retained characters and the eligible authored name pool. A seeded
realm above that limit remains readable and refuses new entrants.

Admission is one authoritative normalized input. Its profile assignment, initial
generation-1 grant, enrollment receipt, journal batch and publication commit together
under the writer fence. Refusals leave actor-indexed state unchanged. Enrollment
receipts are stored in `profile_join_requests`, keyed by realm, profile and request
ID; they survive writer recovery. A lost commit acknowledgement requires recovery
before retrying the same key.

Structural limits (`MAX_COMMAND_BYTES`, `MAX_PENDING`, `MAX_BATCH`, `MAX_WORK`,
`MAX_OUTBOX_PENDING`, `MAX_DATABASE_WAIT_MILLIS`, `MAX_DATABASE_SILENCE_MILLIS` in
`crates/server/src/lib.rs`; payload
and checkpoint byte checks in `schema.sql`) bound ingress, per-advance causal work,
publication backlog, journal payloads, checkpoints and database waits. Exhausting
causal work records a pause; so does a publication backlog with no room for a bounded
receipt and projection batch. Commits require synchronous WAL acknowledgement. These
limits are not gameplay tuning.

## Tolbana MVP realm

The playable MVP is an ordinary immutable release plus a dedicated, isolated development realm. It
does not use the default content population or the default database.

Prerequisites: Rust (the pinned toolchain), Docker with Compose, Node 22+ with npm, `curl` and `jaq`.
The first run pulls `postgres:18`.

```sh
make mvp-release      # freeze Floor 1, 20 players, Tolbana start under target/mvp/releases/
make mvp-setup        # start the isolated PostgreSQL, init the realm, claim Kirito before it acts
make mvp-dev          # start the writer and loopback gateway again, if they are not running
make mvp-roster       # print the committed actors, locations, controllers and activities
make mvp-scene        # export the current release's compiled scene catalog for the client
make mvp-client       # export the catalog and run the Vite client on 127.0.0.1:5173
make mvp-client-build # build the static client into client/dist/
make mvp-smoke        # assert 20 actors, the scene, an applied walk, a rejected move and recovery
make mvp-shots        # capture the town, a walk and an NPC interaction at three sizes
make mvp-purchase     # apply a real vendor purchase and capture it after a refresh
make mvp-reset        # remove only this realm, its volume and .work/mvp state
```

The database project is `aincrad-tolbana-mvp` on `127.0.0.1:55433`, its volume is
`aincrad-tolbana-mvp-data`, the realm is `tolbana-mvp`, the release is the directory named by
`target/mvp/current` under `target/mvp/releases/`, the gateway is `127.0.0.1:8787`, the seed is `1`,
and the claimed profile is `mvp-kirito` (actor 7 in the current cast, resolved from the release
rather than hard-coded by clients). Runtime state, logs and smoke artifacts live under `.work/mvp/`.

A fresh `mvp-setup` binds `mvp-kirito` at the first committed instant, before the paced writer lets
the seed world choose an opening activity. `mvp-setup` reuses the current release when it exists and
checks its id against the durable realm;
`mvp-reset` keeps built releases and only retires the realm. A built release is immutable, so a
rebuilt artifact gets its own id-keyed directory instead of replacing the artifact an initialized
realm points at. The server binds its executable identity to the realm, so a realm cannot recover
under a rebuilt `a2-server`: after changing Rust sources or the release, run `make mvp-release` when
the content changed, then `make mvp-reset` and `MVP_REBUILD_TOOLS=1 make mvp-setup` rather than
forcing recovery under a different binary. `mvp-smoke` writes a checkpoint, stops and restarts the
same writer binary, and checks the recovered position, population and claim. It walks the claimed
actor, waits for an applied receipt, confirms two reads agree on the tile, confirms a blocked target
is a rejected receipt with a reason, and confirms the tile after the restart. It also compares the
server's scene report against `a2-cardinal scene export`. It therefore takes over the writer for a
moment.

`make mvp-client` regenerates `client/public/scene/catalog.json` from `target/mvp/current`, installs
the client dependencies on first use, and serves Vite on `127.0.0.1:5173`. The catalog is a
release-bound build artifact and is not committed; a rebuilt release needs a fresh
`make mvp-client`. The client proxies `/v1` to the gateway and refuses a catalog whose release id
does not match the realm. Set `A2_GATEWAY_URL` before the command to proxy another gateway. The
retired `game/` prototype is not part of this path; [BROWSER-PROTOTYPE](BROWSER-PROTOTYPE.md) keeps
its history. `mvp-shots` writes the presentation captures; `mvp-purchase` buys through the real shop
window and waits for the actor's next decision, so it can take a while.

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

Receipts expose `normalized_order` once the writer assigns the causal input order.
Actor-visible lifecycle events carry that order, actor, generation and opportunity.
`started` identifies the episode and its participants; `completed` carries the
originating actor's resolver evidence. `interrupted` distinguishes activity replacement
from death. `immediate` and `refused` retain the turn report or typed refusal. Match
these events to the receipt order rather than inferring completion from a later
observation or a missing activity.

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

Outbox payloads are typed receipts, lifecycle events or actor projection references. After each causal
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
outbox inspection before trusting the backup. The current versions are protocol 49,
session format 5 and world save format 83; their owners are `PROTOCOL_VERSION` in
`crates/protocol/src/lib.rs`, `SESSION_FORMAT` in `crates/runtime/src/lib.rs` and
`SAVE_FORMAT` in `crates/sim/src/world.rs`. Session and world restoration reject a
mismatched format. Keep an initialized
older realm's executable, release and database together until an operator selects a
migration; the setup tool uses separate disposable databases. An application crash with PostgreSQL
intact keeps every committed effect; database loss follows the backup or replication
window, and no zero-loss guarantee is made.

## Development loop

From the workspace root, plain Cargo builds select the simulation, content
compiler and worldlab. Server, gateway, client and SDK work is parked.
Use explicit packages for isolated checks and `--workspace --all-features`
for full qualification. A changed workspace manifest changes engine identity.
Rebuild native releases from the same sources as their consumers.

Cheapest first; each is a subset of the next, and only `make ci` is the gate.
`make determinism` checks repeatability, not gameplay quality; judge intended behavior
drift with multi-seed `worldlab batch` and `worldlab compare`. A single seed is only a
smoke run. The gate keeps no pinned baseline hashes, so intentional behavior changes do
not need an acknowledgement step ([architecture.md](architecture.md) §9).

For bounded source-based checks, use the [tiered gate planner](VERIFICATION-GATES.md).
It never falls back to `make quick`, `make test` or `make ci`. Run those Make targets
directly when you intend the full manual checks.

- `make quick`: every test target compiles, then the core crates' tests run without the
  ones listed in `tools/slow-tests.txt`. The crates it leaves out and why are named beside
  `QUICK_EXCLUDE` in the `Makefile`; nothing is weakened, `make test` runs everything.
  Crates are excluded rather than selected with `-p` because cargo resolves features over
  the selected set, and a different set than `make test` rebuilds every dependency.
- one test: `cargo test --profile iteration-test --workspace --all-features <name>`; keep
  `--workspace --all-features` (a `-p` selection resolves other features and rebuilds the
  dependencies, minutes each way). Add `-- -Zunstable-options --report-time --test-threads=1`
  to see what a test costs on its own.
- `make test`: the complete set. `make ci`: the gate.

### Isolated allocation-audit tests

The allocation-audit crate depends only on `std`, so its unit tests can compile without
building or linking the workspace. They instantiate the wrapper directly rather than
installing a global allocator, keeping test-harness allocations out of the counts. Run
this from the repository root; `kache` must be on `PATH` and rustup must have installed
the pinned compiler. The fourteen tests cover allocator forwarding, alignment, zeroing
and resizing, request counts, nested phases and exclusions, reset and unwind behavior,
thread isolation, scheduler nesting and overflow aborts.

```sh
mkdir -p .work/tmp
export TMPDIR="$PWD/.work/tmp"
test_compiler="$(rustup which rustc)"
case "$(uname -s)" in
  Linux)
    kache "$test_compiler" --edition=2024 --test crates/allocation-audit/src/lib.rs \
      -C link-arg=-fuse-ld=mold -o .work/tmp/a2-allocation-audit-tests
    ;;
  *)
    kache "$test_compiler" --edition=2024 --test crates/allocation-audit/src/lib.rs \
      -o .work/tmp/a2-allocation-audit-tests
    ;;
esac
.work/tmp/a2-allocation-audit-tests
```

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
crates/worldlab/src/report -o runs/refN/h.html`.

### Worktree builds

Keep Cargo targets local to each worktree; a shared `CARGO_TARGET_DIR` makes builds interfere.
`make clean` removes local Cargo output. Use `make clean-runs` separately to
remove simulation runs and batches.

`make clean-incremental` removes incremental caches while keeping built binaries. Run
`cargo clean --profile iteration-test` to remove the iteration test artifacts.

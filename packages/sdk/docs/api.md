# SDK API reference

The package root exports the generated Rust wire types, `RawSdk`, both transports, `runCharacter`, and the subjective helpers.

## RawSdk

Construct `RawSdk` with a transport and profile name. Every operation uses that profile.

| Method | Result | Purpose |
|---|---|---|
| `join({ requestId })` | `JoinView` | Request profile admission; the typed receipt includes the request ID for admitted and refused outcomes. |
| `getProfile()` | `ProfileView` | Read the active profile and its current actor identity. |
| `observe()` | `ObservationView` | Read the actor's subjective observation, opportunities, and exact simulation instant from one server snapshot. |
| `opportunities()` | `OpportunityView` | Read the actor's currently available decision opportunities. |
| `submitTurn({ requestId, command })` | `ReceiptView` | Submit a command whose intent is an `act` turn. |
| `setStandingPlan({ requestId, command })` | `ReceiptView` | Submit a command whose intent is a standing plan. |
| `getReceipt(requestId)` | `ReceiptView` | Read the receipt for a submitted command. |
| `events({ cursor, limit })` | `EventView` | Read actor-scoped events after a cursor. |
| `completed(requestId, { cursor, afterSequence, expiresAt })` | `CompletionResult` | Read one bounded page and correlate terminal lifecycle evidence with the receipt's normalized order. |
| `close()` | `void` | Close the underlying transport. |

`submitTurn` and `setStandingPlan` return admission receipts. A receipt state of `applied` means the runtime accepted and applied the command. It does not mean a longer activity has finished. Use `completed` with a `submitTurn` request ID; standing-plan changes do not produce lifecycle events. It returns `pending` with its next cursor until the matching lifecycle event appears; terminal results preserve completed action evidence, immediate turn reports, refusal reasons, or interruption reasons. Expired receipts and unavailable offline history have distinct statuses. It reads at most one bounded lifecycle or event page per call.

`join` returns a typed `admitted` or `refused` receipt. After admission, call `observe` before submitting a command. Offline sessions choose their actor at startup and do not support profile joining.

```ts
const admission = await sdk.join({ requestId: "agent-join-1" });
if ("refused" in admission.receipt) throw new Error("profile admission was refused");
const observed = await sdk.observe();
```

Every method that reads or writes the realm accepts an optional `AbortSignal` through its options or input object. `expiresAt` bounds admission while the receipt is still `received`; a command with a normalized order is already admitted and can finish after that deadline. `RawSdk.completed` can continue reading that command's outcome after admission. `runCharacter` applies its own run boundary: when a fresh observation reaches `expiresAt` before lifecycle evidence arrives, it returns `expired` with the request ID in `pendingRequestId`. The command may continue in the realm, and callers can resume tracking it with that ID. `RawSdk` tracks release, actor, and authority generation. A changed generation requires a fresh observation before a new command ID can be submitted. If delivery was uncertain, retry the same request ID with the exact original command; the SDK preserves those bytes and lets server idempotency return the original receipt. Receipt reads can reveal a changed generation and make new commands require a fresh observation.

## HttpTransport

Construct `HttpTransport` with `baseUrl`, `realm`, and `profile`. The transport maps the raw client operations to the gateway's HTTP endpoints.

Command submissions and joins carry the request ID as the idempotency key. The transport retries retryable writes up to three attempts within ten seconds. Every attempt reuses the same request ID and body. `close()` aborts active HTTP requests.

Optional `fetch` and `retryClock` fields let tests provide deterministic network behavior and retry timing.

## OfflineTransport

Construct `OfflineTransport` under Bun with a `worldlab` binary, release path, actor, and profile. Choose exactly one startup source:

- `seed` starts a new deterministic session.
- `checkpoint` restores an existing session.

Set `archive` to record a replayable session archive. The transport applies an operator control grant to the configured actor during startup. Player methods do not expose control, pause, or restore operations.

Offline methods include `advance({ through, budget })`, `currentInstant()`, and `checkpoint()`. Advance the simulation explicitly. `checkpoint()` returns a hex-encoded checkpoint; decode it to bytes before writing a file for a later `checkpoint` startup. `close()` closes the framed worldlab process and waits for it to exit.

## runCharacter

`runCharacter` requires a `RawSdk`, a `decide` callback, and a simulation `expiresAt`. It accepts an optional step limit and abort signal. The callback receives the current observation, an opportunity from that observation's same server snapshot, and the optional abort signal. The separate `opportunities()` method remains available for callers that need an independent read. The runner polls pending receipt and lifecycle pages, and stops on abort, run end, actor death, or the simulation expiry. JavaScript callers that omit `expiresAt` receive an `invalid-input` error before the runner sends a request. If expiry arrives while an admitted activity is still running, the result retains its `pendingRequestId` so the caller can track the activity later. The runner closes the SDK even when validation or decision code throws.

`ObservationView.now` is the exact simulation instant for the snapshot. `ObservationView.observation.time` is the actor-facing display clock; use `now` for expiry calculations.

The runner returns a `CharacterRunResult` containing its status, settled command steps, event cursor, and lifecycle sequence. The optional step limit cannot exceed the runner's built-in maximum.

## Subjective helpers

Helpers inspect only their `Observation` argument. They do not read world state or make requests.

| Module | Exported functions | Decisions |
|---|---|---|
| `bot/combat` | `chooseBattleMove` | Select an offered option, source, target, and aim. |
| `bot/crafting` | `craftKnownRecipe` | Craft a known recipe at a visible station. |
| `bot/economy` | `buyFromVisibleVendor`, `sellToVisibleVendor` | Trade against visible quotes and current inventory. |
| `bot/knowledge` | `lookupBelief`, `lookupIncident` | Read facts and incidents held in the observation. |
| `bot/navigation` | `navigateKnownMap`, `chooseUncertainRoute` | Follow known routes or explicitly accept or decline a held belief lead. |
| `bot/raid` | `acceptRaidInvitation` | Accept an offered raid signup. |
| `bot/social` | `answerProposal`, `tellHeldFact` | Reply to visible proposals or share a held fact with a visible person. |
| `bot/survival` | `chooseSurvivalAction` | Recover when the current health and fatigue state calls for it. |

Each decision returns `status: "ready"` with a `Turn` and evidence, or `status: "refused"` with a typed failure. Evidence records the observation time and the facts used by the helper.

## Wire types and errors

The public wire types and `validate*Wire` decoders are in [`src/raw/generated.ts`](../src/raw/generated.ts). The protocol exporter generates this file from the Rust serde contract. Run `bun --bun run protocol:check` to detect stale output. For Rust wire changes, run `tools/protocol-export/run.sh --write`, refresh the Rust-serialized enum witnesses with `tools/protocol-export/run.sh test --test serde_oracle -- --ignored refresh_rust_serialized_enum_witnesses --exact`, then run `--check` and the normal Rust oracle test through the same wrapper. The wrapper keeps exporter builds under `.work` and uses `kache`.

SDK failures use `SdkError`. Its `category` identifies the failure, `retryable` says whether the transport may retry the command, and `status` holds an HTTP status when available.

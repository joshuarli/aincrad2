import {
  type AdvanceResult,
  type BridgeIdentity,
  type BridgeOperation,
  type BridgePayload,
  type Command,
  type Digest,
  type Event,
  type EventCursor,
  type LifecyclePage,
  type InputOutcome,
  type NormalizedInput,
  type PlayerId,
  type PublicationPayload,
  type Receipt,
  type SessionInput,
  type SimInstant,
  type TurnReport,
  validateAdvanceResultWire,
  validateAuthorityGenerationWire,
  validateBridgeOperationWire,
  validateBridgePayloadWire,
  validateCommandWire,
  validateDigestWire,
  validateEventWire,
  validateEventCursorWire,
  validateLifecyclePageWire,
  validateNormalizedInputWire,
  validateObservationWire,
  validatePlayerIdWire,
  validatePublicationPayloadWire,
  validateReceiptWire,
  validateSessionInputWire,
  validateSessionOpportunityWire,
  validateSimInstantWire,
  validateTurnReportWire,
  normalizeCommandForRust,
  wireLimits,
} from "../raw/generated";
import { SdkError } from "../raw/errors";
import type { LifecycleHistoryResult, RequestOptions, SdkTransport } from "../raw/client";

const MAX_STDERR_BYTES = 64 * 1024;
const CLOSE_TIMEOUT_MILLIS = 5_000;

type StartupOptions =
  | { readonly seed: string | bigint; readonly checkpoint?: never }
  | { readonly checkpoint: string; readonly seed?: never };

export type OfflineTransportOptions = StartupOptions & {
  readonly worldlab: string;
  readonly release: string;
  readonly archive?: string;
  readonly actor: PlayerId | number;
  readonly profile: string;
};

export interface OfflineAdvanceOptions {
  readonly through: SimInstant;
  readonly budget?: number;
  readonly signal?: AbortSignal;
}

type HarnessIdentity = {
  readonly actor: PlayerId;
  readonly generation: number;
  readonly position: string;
};

type HarnessError = {
  readonly category: "invalid-input" | "incompatible-version" | "internal";
  readonly message: string;
};

type HarnessResponse = {
  readonly protocol: number;
  readonly release: Digest;
  readonly now: SimInstant;
  readonly identity: HarnessIdentity | null;
  readonly result: unknown;
  readonly digest: Digest;
};

type AcceptedCommand = {
  readonly requestId: string;
  readonly command: Command;
  readonly wire: string;
  state: Receipt["state"];
  order?: number;
  reason: string | null;
  result: TurnReport | null;
};

type EventPosition = {
  readonly position: number;
  readonly ordinal: number;
};

import { spawn, type ChildProcessByStdio } from "node:child_process";
import { once } from "node:events";
import { Readable, type Writable } from "node:stream";

type OfflineOperation = Exclude<BridgeOperation, { readonly join: unknown }>;

export class OfflineTransport implements SdkTransport {
  readonly profile: string;
  readonly actor: PlayerId;
  readonly #options: OfflineTransportOptions;
  readonly #ready: Promise<void>;
  readonly #receipts = new Map<string, AcceptedCommand>();
  readonly #commandsByOrder = new Map<number, AcceptedCommand>();
  readonly #events: Event[] = [];
  #child: ChildProcessByStdio<Writable, Readable, Readable> | undefined;
  #stdin: Writable | undefined;
  #frames: FrameReader | undefined;
  #stderr: BoundedCapture | undefined;
  #stderrDone: Promise<void> | undefined;
  #tail: Promise<void> = Promise.resolve();
  #identity: BridgeIdentity | undefined;
  #now: SimInstant | undefined;
  #projectionWire: string | undefined;
  #nextEventPosition = 1;
  #closed = false;
  #closing = false;

  constructor(options: OfflineTransportOptions) {
    this.#options = options;
    this.profile = options.profile;
    this.actor = validatePlayerIdWire(options.actor);
    this.#ready = this.#start();
  }

  request(operation: BridgeOperation, options: RequestOptions = {}): Promise<BridgePayload> {
    if (this.#closed || this.#closing) return Promise.reject(new SdkError("transport", "offline transport is closed"));
    let validated: BridgeOperation;
    try {
      validated = validateBridgeOperationWire(operation);
    } catch (cause) {
      return Promise.reject(new SdkError("invalid-input", "operation does not match the Rust wire contract", { cause }));
    }
    if ("join" in validated) {
      return Promise.reject(new SdkError("invalid-input", "offline sessions select their actor at startup and cannot join profiles"));
    }
    return this.#enqueue(async () => {
      await this.#ready;
      return await this.#request(validated);
    }, options.signal);
  }

  advance(options: OfflineAdvanceOptions): Promise<AdvanceResult> {
    if (this.#closed || this.#closing) return Promise.reject(new SdkError("transport", "offline transport is closed"));
    return this.#enqueue(async () => {
      await this.#ready;
      return await this.#advance(options);
    }, options.signal);
  }

  currentInstant(options: RequestOptions = {}): Promise<SimInstant> {
    if (this.#closed || this.#closing) return Promise.reject(new SdkError("transport", "offline transport is closed"));
    return this.#enqueue(async () => {
      await this.#ready;
      const now = this.#now;
      if (now === undefined) throw malformedHarnessResponse("offline session has no current simulation instant");
      return now;
    }, options.signal);
  }

  lifecycleHistory(after: number, options: RequestOptions = {}): Promise<LifecycleHistoryResult> {
    if (this.#closed || this.#closing) return Promise.reject(new SdkError("transport", "offline transport is closed"));
    let cursor: number;
    try {
      cursor = validateLifecyclePageWire({ events: [], oldest_sequence: after, next_sequence: after }).next_sequence;
    } catch (cause) {
      return Promise.reject(new SdkError("invalid-input", "lifecycle cursor must be an unsigned 32-bit integer", { cause }));
    }
    return this.#enqueue(async () => {
      await this.#ready;
      const response = await this.#exchange({ "lifecycle-events": { actor: this.actor, after: cursor, limit: wireLimits.MAX_EVENT_PAGE } });
      this.#now = response.now;
      const result = response.result;
      if (!isRecord(result)) throw malformedHarnessResponse("lifecycle response result is not an object");
      if ("lifecycle-events" in result) {
        const page: LifecyclePage = validateLifecyclePageWire(result["lifecycle-events"]);
        return { status: "page", page };
      }
      if ("history-unavailable" in result) {
        const unavailable = result["history-unavailable"];
        if (!isRecord(unavailable) || !hasOnlyKeys(unavailable, ["after", "oldest_sequence"])) {
          throw malformedHarnessResponse("history-unavailable result differs from the Rust harness");
        }
        const values = validateLifecyclePageWire({
          events: [],
          oldest_sequence: unavailable.oldest_sequence,
          next_sequence: unavailable.oldest_sequence,
        });
        const requested = validateLifecyclePageWire({ events: [], oldest_sequence: unavailable.after, next_sequence: unavailable.after });
        if (requested.next_sequence !== cursor) throw malformedHarnessResponse("history-unavailable response changed its cursor");
        return { status: "history-unavailable", after: requested.next_sequence, oldestSequence: values.oldest_sequence };
      }
      if ("future-cursor" in result) throw new SdkError("invalid-input", "lifecycle cursor is newer than session history");
      throw malformedHarnessResponse("lifecycle response has no known result variant");
    }, options.signal);
  }

  checkpoint(options: RequestOptions = {}): Promise<string> {
    if (this.#closed || this.#closing) return Promise.reject(new SdkError("transport", "offline transport is closed"));
    return this.#enqueue(async () => {
      await this.#ready;
      const response = await this.#exchange({ checkpoint: {} });
      return expectStringTag(response.result, "checkpoint", "checkpoint hex");
    }, options.signal);
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    if (this.#closing) {
      await this.#tail;
      return;
    }
    this.#closing = true;
    const work = this.#tail.then(async () => {
      await this.#ready;
      const response = await this.#exchange({ close: {} });
      if (!isRecord(response.result) || response.result.closed !== true) {
        throw malformedHarnessResponse("close response did not confirm shutdown");
      }
      await this.#finishChild();
    });
    this.#tail = work.then(() => undefined, () => undefined);
    try {
      await withTimeout(work, CLOSE_TIMEOUT_MILLIS, "offline session did not close before its deadline");
    } catch (error) {
      if (this.#child !== undefined) {
        this.#child.kill();
        await childExited(this.#child);
      }
      this.#frames?.release();
      throw normalizeOfflineFailure(error);
    } finally {
      this.#closed = true;
      this.#closing = false;
    }
  }

  async #start(): Promise<void> {
    const args = ["sdk-session", "--release", this.#options.release];
    if ("seed" in this.#options) args.push("--seed", String(this.#options.seed));
    else args.push("--checkpoint", this.#options.checkpoint);
    if (this.#options.archive !== undefined) args.push("--archive", this.#options.archive);
    let child: ChildProcessByStdio<Writable, Readable, Readable>;
    try {
      child = spawn(this.#options.worldlab, args, { stdio: ["pipe", "pipe", "pipe"] });
    } catch (cause) {
      throw new SdkError("transport", "could not start the worldlab offline session", { cause });
    }
    this.#child = child;
    this.#stdin = child.stdin;
    this.#frames = new FrameReader(Readable.toWeb(child.stdout) as ReadableStream<Uint8Array>);
    this.#stderr = new BoundedCapture(MAX_STDERR_BYTES);
    this.#stderrDone = drain(Readable.toWeb(child.stderr) as ReadableStream<Uint8Array>, this.#stderr);
    try {
      const response = await this.#exchange({ observe: { actor: this.actor } });
      const initialIdentity = expectIdentity(response);
      if (initialIdentity.actor !== this.actor) throw malformedHarnessResponse("observation names a different actor");
      this.#identity = identity(response, initialIdentity);
      const generation = validateAuthorityGenerationWire(Number(initialIdentity.generation) + 1);
      const takeControl: SessionInput = validateSessionInputWire({ "take-control": { actor: this.actor, generation } });
      const admitted = await this.#submitInput(response.now, takeControl);
      let applied = false;
      for (let work = 0; work < wireLimits.MAX_WORK; work += 1) {
        const advanceResponse = await this.#exchange({ advance: { through: response.now, budget: 1 } });
        const advance = expectAdvance(advanceResponse.result);
        this.#now = advance.now;
        const controlOutcome = advance.outcomes.find((outcome) => outcome.order === admitted.order);
        if (controlOutcome !== undefined) {
          if (controlOutcome.stage !== "applied" || !isOkResult(controlOutcome.result) || controlOutcome.result.ok !== null) {
            throw new SdkError("malformed-response", "offline session did not apply its operator control input");
          }
          applied = true;
          break;
        }
        if (!advance.more_due) break;
      }
      if (!applied) {
        throw new SdkError("malformed-response", "offline session could not apply its operator control input within the work bound");
      }
      const controlled = await this.#exchange({ observe: { actor: this.actor } });
      const controlledIdentity = expectIdentity(controlled);
      if (controlledIdentity.generation !== generation) {
        throw new SdkError("malformed-response", "offline session did not apply the assigned control generation");
      }
      this.#identity = identity(controlled, controlledIdentity);
      this.#now = controlled.now;
      this.#recordProjection(expectObservation(controlled.result));
    } catch (cause) {
      child.kill();
      await childExited(child);
      await this.#stderrDone;
      this.#frames?.release();
      if (cause instanceof SdkError) throw cause;
      throw this.#processFailure("offline session initialization failed", cause);
    }
  }

  async #request(operation: OfflineOperation): Promise<BridgePayload> {
    this.#assertProfile(operation);
    if ("profile" in operation) {
      const response = await this.#observe();
      return validateBridgePayloadWire({ profile: { identity: this.#requireIdentity(response), active: true } });
    }
    if ("observe" in operation) {
      const response = await this.#observe();
      const observedIdentity = this.#requireIdentity(response);
      const observation = expectObservation(response.result);
      const opportunitiesResponse = await this.#exchange({ opportunities: { actor: this.actor } });
      const opportunitiesIdentity = identity(opportunitiesResponse, expectIdentity(opportunitiesResponse));
      if (!sameIdentity(observedIdentity, opportunitiesIdentity) || compareInstant(response.now, opportunitiesResponse.now) !== 0) {
        throw malformedHarnessResponse("offline observation and opportunities changed identity or time without advancing");
      }
      const opportunities = expectArrayTag(opportunitiesResponse.result, "opportunities", validateSessionOpportunityWire);
      this.#identity = opportunitiesIdentity;
      this.#now = opportunitiesResponse.now;
      return validateBridgePayloadWire({ observation: { identity: observedIdentity, now: response.now, observation, opportunities } });
    }
    if ("opportunities" in operation) {
      const response = await this.#exchange({ opportunities: { actor: this.actor } });
      const opportunities = expectArrayTag(response.result, "opportunities", validateSessionOpportunityWire);
      this.#identity = identity(response, expectIdentity(response));
      this.#now = response.now;
      return validateBridgePayloadWire({ opportunities: { identity: this.#identity, opportunities } });
    }
    if ("submit-turn" in operation || "set-standing-plan" in operation) {
      const submission = "submit-turn" in operation ? operation["submit-turn"] : operation["set-standing-plan"];
      const receipt = await this.#submitCommand(submission.request_id, submission.command, "submit-turn" in operation);
      const response = await this.#observe();
      return validateBridgePayloadWire({ receipt: { identity: this.#requireIdentity(response), receipt } });
    }
    if ("get-receipt" in operation) {
      const item = this.#receipts.get(operation["get-receipt"].request_id);
      if (item === undefined) throw new SdkError("missing-resource", "offline command receipt was not found");
      const response = await this.#observe();
      return validateBridgePayloadWire({ receipt: { identity: this.#requireIdentity(response), receipt: receipt(item) } });
    }
    if ("events" in operation) {
      if (!Number.isInteger(operation.events.limit) || operation.events.limit < 1 || operation.events.limit > wireLimits.MAX_EVENT_PAGE) {
        throw new SdkError("invalid-input", `event limit must be an integer from 1 through ${wireLimits.MAX_EVENT_PAGE}`);
      }
      const requestedCursor = operation.events.cursor == null ? null : validateEventCursorWire(operation.events.cursor);
      const after = parseEventCursor(requestedCursor);
      const response = await this.#observe();
      const events = this.#events
        .filter((event) => compareEventPosition(parseEventId(event.id), after) > 0)
        .slice(0, operation.events.limit);
      const cursor = events.length === 0 ? requestedCursor : validateEventCursorWire(eventCursor(events.at(-1)!));
      return validateBridgePayloadWire({ events: { identity: this.#requireIdentity(response), events, cursor } });
    }
    return assertNever(operation);
  }

  async #observe(): Promise<HarnessResponse> {
    const response = await this.#exchange({ observe: { actor: this.actor } });
    const observation = expectObservation(response.result);
    const wireIdentity = expectIdentity(response);
    this.#identity = identity(response, wireIdentity);
    this.#now = response.now;
    if (observation === undefined) throw malformedHarnessResponse("observation payload is missing");
    this.#recordProjection(observation);
    return response;
  }

  #recordProjection(observation: ReturnType<typeof validateObservationWire>): void {
    const identity = this.#identity;
    if (identity === undefined) throw malformedHarnessResponse("projection has no actor identity");
    const projection = canonicalJson({ actor: identity.actor, generation: identity.generation, observation, release: identity.release });
    if (projection === this.#projectionWire) return;
    this.#appendEvent({ "projection-ref": {
      actor: identity.actor,
      generation: identity.generation,
      position: identity.position,
      release: identity.release,
    } });
    this.#projectionWire = projection;
  }

  #assertProfile(operation: OfflineOperation): void {
    const data = "profile" in operation ? operation.profile
      : "observe" in operation ? operation.observe
      : "opportunities" in operation ? operation.opportunities
      : "submit-turn" in operation ? operation["submit-turn"]
      : "set-standing-plan" in operation ? operation["set-standing-plan"]
      : "get-receipt" in operation ? operation["get-receipt"]
      : operation.events;
    if (data.profile !== this.profile) throw new SdkError("invalid-input", "operation profile differs from the offline profile");
  }

  async #submitCommand(requestId: string, command: Command, isTurn: boolean): Promise<Receipt> {
    let snapshot: Command;
    let commandWire: string;
    let serializedBytes: number;
    try {
      const serialized = JSON.stringify(validateCommandWire(command));
      if (serialized === undefined) throw new Error("command did not serialize to JSON");
      serializedBytes = new TextEncoder().encode(serialized).byteLength;
      snapshot = normalizeCommandForRust(JSON.parse(serialized));
      commandWire = canonicalJson(snapshot);
    } catch (cause) {
      throw new SdkError("invalid-input", "command cannot be serialized as the Rust wire contract", { cause });
    }
    if (serializedBytes > wireLimits.MAX_COMMAND_BYTES) {
      throw new SdkError("invalid-input", "command request exceeds " + wireLimits.MAX_COMMAND_BYTES + " bytes");
    }
    const previous = this.#receipts.get(requestId);
    if (previous !== undefined) {
      if (previous.wire !== commandWire) throw new SdkError("conflict", "request-id conflict: original payload differs");
      return receipt(previous);
    }
    validateIdentity(requestId);
    const identity = this.#identity ?? this.#requireIdentity(await this.#observe());
    if (snapshot.actor !== identity.actor || snapshot.generation !== identity.generation) {
      throw new SdkError("stale-control", "command actor or generation differs from the offline profile");
    }
    const isAct = "act" in snapshot.intent;
    if (isAct !== isTurn) throw new SdkError("invalid-input", "command variant does not match the offline operation");
    if (new TextEncoder().encode(commandWire).byteLength > wireLimits.MAX_COMMAND_BYTES) {
      throw new SdkError("invalid-input", "canonical command request exceeds " + wireLimits.MAX_COMMAND_BYTES + " bytes");
    }
    this.#ensureEventCapacity(1);
    const item: AcceptedCommand = {
      requestId,
      command: snapshot,
      wire: commandWire,
      state: "received",
      reason: null,
      result: null,
    };
    this.#receipts.set(requestId, item);
    return receipt(item);
  }

  async #advance(options: OfflineAdvanceOptions): Promise<AdvanceResult> {
    const through = validateSimInstantWire(options.through);
    const budget = options.budget ?? wireLimits.MAX_WORK;
    if (!Number.isInteger(budget) || budget < 1 || budget > wireLimits.MAX_WORK) {
      throw new SdkError("invalid-input", `advance budget must be an integer from 1 through ${wireLimits.MAX_WORK}`);
    }
    if (this.#now !== undefined && compareInstant(through, this.#now) < 0) {
      throw new SdkError("invalid-input", "simulation horizon cannot rewind");
    }
    this.#ensureEventCapacity(1);
    for (const item of this.#receipts.values()) {
      if (item.state !== "received") continue;
      const now = this.#now;
      if (now === undefined) throw malformedHarnessResponse("offline session has no current simulation instant");
      const at = compareInstant(item.command.not_before, now) > 0 ? item.command.not_before : now;
      if (item.command.expires != null && compareInstant(item.command.expires, at) <= 0) {
        item.state = "expired";
        item.reason = "command deadline elapsed";
        this.#appendReceiptEvent(item);
        continue;
      }
      const input = commandInput(item.command);
      const normalized = await this.#submitInput(at, input);
      item.order = normalized.order;
      item.state = "accepted";
      this.#commandsByOrder.set(normalized.order, item);
    }
    const response = await this.#exchange({ advance: { through, budget } });
    const advance = expectAdvance(response.result);
    this.#now = advance.now;
    this.#applyOutcomes(advance.outcomes);
    await this.#observe();
    return advance;
  }

  async #submitInput(at: SimInstant, input: SessionInput): Promise<NormalizedInput> {
    const response = await this.#exchange({ "submit-input": { at, input } });
    const normalized = expectNormalizedInput(response.result);
    this.#now = response.now;
    return normalized;
  }

  #applyOutcomes(outcomes: ReadonlyArray<InputOutcome>): void {
    for (const outcome of outcomes) {
      const item = this.#commandsByOrder.get(outcome.order);
      if (item === undefined) continue;
      if (outcome.stage === "scheduled") {
        item.state = "accepted";
        continue;
      }
      if (outcome.stage === "superseded") {
        item.state = "superseded";
        item.reason = resultError(outcome) ?? "command was superseded";
        this.#commandsByOrder.delete(outcome.order);
        this.#appendReceiptEvent(item);
        continue;
      }
      if (outcome.stage === "rejected" || "err" in outcome.result) {
        item.state = "rejected";
        item.reason = resultError(outcome) ?? "runtime rejected the command";
        this.#commandsByOrder.delete(outcome.order);
        this.#appendReceiptEvent(item);
        continue;
      }
      item.state = "applied";
      item.reason = null;
      item.result = outcome.result.ok === null ? null : validateTurnReportWire(outcome.result.ok);
      this.#commandsByOrder.delete(outcome.order);
      this.#appendReceiptEvent(item);
    }
  }

  #appendReceiptEvent(item: AcceptedCommand): void {
    this.#appendEvent({ receipt: receipt(item) });
  }

  #appendEvent(payload: PublicationPayload): void {
    this.#ensureEventCapacity(1);
    const identity = this.#identity;
    if (identity === undefined) throw malformedHarnessResponse("offline event has no actor identity");
    if (!Number.isSafeInteger(this.#nextEventPosition)) throw new SdkError("internal", "offline event cursor exhausted the safe integer range");
    const position = this.#nextEventPosition++;
    const event = validateEventWire({
      id: `${this.profile}:${position}:0`,
      payload: validatePublicationPayloadWire(payload),
    });
    this.#events.push(event);
  }

  #ensureEventCapacity(additional: number): void {
    const pendingReceipts = [...this.#receipts.values()].filter((item) => item.state === "received" || item.state === "accepted").length;
    if (this.#events.length + pendingReceipts + additional > wireLimits.MAX_OUTBOX_PENDING) {
      throw new SdkError("busy", `offline event history is full at ${wireLimits.MAX_OUTBOX_PENDING} entries`);
    }
  }

  async #exchange(operation: unknown): Promise<HarnessResponse> {
    const request = { protocol: wireLimits.PROTOCOL_VERSION, operation };
    const encoded = `${JSON.stringify(request)}\n`;
    const bytes = new TextEncoder().encode(encoded);
    if (bytes.byteLength > wireLimits.MAX_BRIDGE_FRAME_BYTES) {
      throw new SdkError("invalid-input", `offline request exceeds ${wireLimits.MAX_BRIDGE_FRAME_BYTES} bytes`);
    }
    const stdin = this.#stdin;
    const frames = this.#frames;
    if (stdin === undefined || frames === undefined) throw new SdkError("transport", "offline session process is unavailable");
    try {
      await writeAll(stdin, bytes);
      const frame = await frames.readFrame();
      let value: unknown;
      try {
        value = JSON.parse(frame);
      } catch (cause) {
        throw new SdkError("malformed-response", "offline session returned invalid JSON", { cause });
      }
      const response = await this.#decodeResponse(value);
      if (this.#identity !== undefined && response.release !== this.#identity.release) {
        throw new SdkError("release-mismatch", "offline response changed release identity");
      }
      return response;
    } catch (error) {
      if (error instanceof SdkError) throw error;
      throw await this.#processFailure("offline session communication failed", error);
    }
  }

  async #decodeResponse(value: unknown): Promise<HarnessResponse> {
    if (!isRecord(value) || !hasOnlyKeys(value, ["protocol", "release", "now", "identity", "result", "digest"])) {
      throw malformedHarnessResponse("response envelope fields differ from the Rust harness");
    }
    const protocol = requireInteger(value.protocol, "protocol");
    if (protocol !== wireLimits.PROTOCOL_VERSION) {
      throw new SdkError("incompatible-version", `offline protocol ${protocol} differs from SDK protocol ${wireLimits.PROTOCOL_VERSION}`);
    }
    const release = validateDigestWire(value.release);
    const now = validateSimInstantWire(value.now);
    const digest = validateDigestWire(value.digest);
    const identity = value.identity === null ? null : decodeIdentity(value.identity);
    if (!isRecord(value.result) || Object.keys(value.result).length !== 1) {
      throw malformedHarnessResponse("response result must contain one tagged variant");
    }
    if ("error" in value.result) {
      const error = decodeHarnessError(value.result.error);
      throw new SdkError(error.category, error.message);
    }
    return { protocol, release, now, identity, result: value.result, digest };
  }

  #requireIdentity(response: HarnessResponse): BridgeIdentity {
    const wireIdentity = expectIdentity(response);
    this.#identity = identity(response, wireIdentity);
    return this.#identity;
  }

  async #finishChild(): Promise<void> {
    const stdin = this.#stdin;
    if (stdin !== undefined) await endStream(stdin);
    const child = this.#child;
    if (child === undefined) return;
    const [code] = await childExited(child);
    await this.#stderrDone;
    this.#frames?.release();
    if (code !== 0) throw this.#processFailure(`worldlab offline session exited with status ${code ?? 1}`);
  }

  async #processFailure(message: string, cause?: unknown): Promise<SdkError> {
    if (this.#child !== undefined && this.#child.exitCode === null) {
      return new SdkError("transport", message, { cause });
    }
    await this.#stderrDone;
    const detail = this.#stderr?.text().trim();
    return new SdkError("transport", detail === undefined || detail.length === 0 ? message : `${message}: ${detail}`, { cause });
  }

  #enqueue<T>(operation: () => Promise<T>, signal?: AbortSignal): Promise<T> {
    const work = this.#tail.then(async () => {
      if (signal?.aborted) throw new SdkError("aborted", "offline operation was aborted", { cause: signal.reason });
      return await operation();
    });
    this.#tail = work.then(() => undefined, () => undefined);
    return signal === undefined ? work : raceAbort(work, signal);
  }
}

class FrameReader {
  readonly #reader: ReadableStreamDefaultReader<Uint8Array>;
  #remaining: Uint8Array<ArrayBufferLike> = new Uint8Array();

  constructor(stream: ReadableStream<Uint8Array>) {
    this.#reader = stream.getReader();
  }

  release(): void {
    this.#reader.releaseLock();
  }

  async readFrame(): Promise<string> {
    const chunks: Uint8Array[] = [];
    let size = 0;
    for (;;) {
      const next = this.#remaining.length > 0 ? { done: false as const, value: this.#takeRemaining() } : await this.#reader.read();
      if (next.done) throw new Error("offline session closed stdout before a response frame");
      const newline = next.value.indexOf(10);
      const framePart = newline < 0 ? next.value : next.value.subarray(0, newline);
      size += framePart.byteLength;
      if (size > wireLimits.MAX_BRIDGE_FRAME_BYTES) throw malformedHarnessResponse("offline response exceeds the frame limit");
      chunks.push(framePart);
      if (newline >= 0) {
        this.#remaining = next.value.subarray(newline + 1);
        const bytes = joinChunks(chunks, size);
        const frame = bytes.at(-1) === 13 ? bytes.subarray(0, bytes.length - 1) : bytes;
        try {
          return new TextDecoder("utf-8", { fatal: true }).decode(frame);
        } catch (cause) {
          throw new SdkError("malformed-response", "offline response is not valid UTF-8", { cause });
        }
      }
    }
  }

  #takeRemaining(): Uint8Array {
    const remaining = this.#remaining;
    this.#remaining = new Uint8Array();
    return remaining;
  }
}

class BoundedCapture {
  readonly #limit: number;
  readonly #chunks: Uint8Array[] = [];
  #size = 0;

  constructor(limit: number) {
    this.#limit = limit;
  }

  append(value: Uint8Array): void {
    if (this.#size >= this.#limit) return;
    const chunk = value.subarray(0, this.#limit - this.#size);
    this.#chunks.push(chunk);
    this.#size += chunk.byteLength;
  }

  text(): string {
    return new TextDecoder().decode(joinChunks(this.#chunks, this.#size));
  }
}

async function drain(stream: ReadableStream<Uint8Array>, capture: BoundedCapture): Promise<void> {
  const reader = stream.getReader();
  try {
    for (;;) {
      const next = await reader.read();
      if (next.done) return;
      capture.append(next.value);
    }
  } finally {
    reader.releaseLock();
  }
}

function commandInput(command: Command): SessionInput {
  const intent = command.intent;
  if ("act" in intent) {
    return validateSessionInputWire({ act: {
      actor: command.actor,
      generation: command.generation,
      opportunity: intent.act.opportunity,
      turn: intent.act.turn,
    } });
  }
  if ("move" in intent) {
    return validateSessionInputWire({ "move-to": {
      actor: command.actor,
      generation: command.generation,
      scene: intent.move.scene,
      to: intent.move.to,
    } });
  }
  return validateSessionInputWire({ "set-plan": {
    actor: command.actor,
    generation: command.generation,
    plan: intent["set-plan"].plan,
  } });
}

function receipt(item: AcceptedCommand): Receipt {
  return validateReceiptWire({
    request_id: item.requestId,
    state: item.state,
    normalized_order: item.order ?? null,
    position: null,
    reason: item.reason,
    result: item.result,
  });
}

function identity(response: HarnessResponse, value: HarnessIdentity): BridgeIdentity {
  validatePlayerIdWire(value.actor);
  const generation = validateAuthorityGenerationWire(value.generation);
  return { release: response.release, actor: value.actor, generation, position: value.position };
}

function sameIdentity(left: BridgeIdentity, right: BridgeIdentity): boolean {
  return left.release === right.release && left.actor === right.actor && left.generation === right.generation && left.position === right.position;
}

function expectIdentity(response: HarnessResponse): HarnessIdentity {
  if (response.identity === null) throw malformedHarnessResponse("response has no actor identity");
  return response.identity;
}

function decodeIdentity(value: unknown): HarnessIdentity {
  if (!isRecord(value) || !hasOnlyKeys(value, ["actor", "generation", "position"])) {
    throw malformedHarnessResponse("response identity fields differ from the Rust harness");
  }
  if (typeof value.position !== "string") throw malformedHarnessResponse("response position is not a string");
  return {
    actor: validatePlayerIdWire(value.actor),
    generation: validateAuthorityGenerationWire(value.generation),
    position: value.position,
  };
}

function expectObservation(value: unknown): ReturnType<typeof validateObservationWire> {
  return validateTagged(value, "observation", validateObservationWire);
}

function expectNormalizedInput(value: unknown): NormalizedInput {
  return validateTagged(value, "input", validateNormalizedInputWire);
}

function expectAdvance(value: unknown): AdvanceResult {
  return validateTagged(value, "advance", validateAdvanceResultWire);
}

function expectStringTag(value: unknown, tag: string, label: string): string {
  const result = validateTagged(value, tag, (item) => {
    if (typeof item !== "string") throw malformedHarnessResponse(`${label} is not a string`);
    return item;
  });
  return result;
}

function expectArrayTag<T>(value: unknown, tag: string, validate: (item: unknown) => T): ReadonlyArray<T> {
  return validateTagged(value, tag, (items) => {
    if (!Array.isArray(items)) throw malformedHarnessResponse(`${tag} payload is not an array`);
    return items.map(validate);
  });
}

function validateTagged<T>(value: unknown, tag: string, validate: (item: unknown) => T): T {
  if (!isRecord(value) || !hasOnlyKeys(value, [tag]) || !(tag in value)) {
    throw malformedHarnessResponse(`response result does not contain the ${tag} variant`);
  }
  return validate(value[tag]);
}

function decodeHarnessError(value: unknown): HarnessError {
  if (!isRecord(value) || !hasOnlyKeys(value, ["category", "message"]) || typeof value.message !== "string") {
    throw malformedHarnessResponse("harness error does not match the Rust wire contract");
  }
  if (value.category !== "invalid-input" && value.category !== "incompatible-version" && value.category !== "internal") {
    throw malformedHarnessResponse("harness error category is unknown");
  }
  return { category: value.category, message: value.message };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function hasOnlyKeys(value: Record<string, unknown>, allowed: ReadonlyArray<string>): boolean {
  return Object.keys(value).every((key) => allowed.includes(key));
}

function requireInteger(value: unknown, label: string): number {
  if (typeof value !== "number" || !Number.isInteger(value)) throw malformedHarnessResponse(`${label} is not an integer`);
  return value;
}

function joinChunks(chunks: ReadonlyArray<Uint8Array>, total: number): Uint8Array {
  const output = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    output.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return output;
}

function compareInstant(left: SimInstant, right: SimInstant): number {
  if (left.minute < right.minute) return -1;
  if (left.minute > right.minute) return 1;
  return Math.sign(left.subminute_millis - right.subminute_millis);
}

function validateIdentity(value: string): void {
  if (value.length === 0 || value.length > 128 || !/^[A-Za-z0-9._-]+$/.test(value)) {
    throw new SdkError("invalid-input", "identity must be 1..=128 ASCII letters, digits, dot, dash, or underscore");
  }
}

function isOkResult(value: InputOutcome["result"]): value is { readonly ok: TurnReport | null } {
  return "ok" in value;
}

function resultError(outcome: InputOutcome): string | undefined {
  return "err" in outcome.result ? outcome.result.err : undefined;
}

function canonicalJson(value: unknown): string {
  if (value === null || typeof value === "boolean" || typeof value === "string") return JSON.stringify(value);
  if (typeof value === "number") {
    if (!Number.isSafeInteger(value)) throw new Error("Rust wire numbers must be safe integers");
    return String(value);
  }
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  if (isRecord(value)) {
    const entries = Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canonicalJson(value[key])}`);
    return `{${entries.join(",")}}`;
  }
  throw new Error("value cannot be encoded as canonical Rust wire JSON");
}

function parseEventCursor(cursor: EventCursor | null): EventPosition {
  if (cursor === null) return { position: 0, ordinal: -1 };
  const parts = cursor.split(":");
  if (parts.length !== 2) throw new SdkError("invalid-input", "event cursor has an invalid shape");
  const position = Number(parts[0]);
  const ordinal = Number(parts[1]);
  if (!Number.isSafeInteger(position) || position < 0) throw new SdkError("invalid-input", "event cursor position is invalid");
  if (!Number.isSafeInteger(ordinal) || ordinal < 0) throw new SdkError("invalid-input", "event cursor ordinal is invalid");
  return { position, ordinal };
}

function parseEventId(id: string): EventPosition {
  const parts = id.split(":");
  if (parts.length < 3) throw malformedHarnessResponse("offline event id has an invalid shape");
  const position = Number(parts.at(-2));
  const ordinal = Number(parts.at(-1));
  if (!Number.isSafeInteger(position) || position < 0 || !Number.isSafeInteger(ordinal) || ordinal < 0) {
    throw malformedHarnessResponse("offline event id has invalid cursor values");
  }
  return { position, ordinal };
}

function compareEventPosition(left: EventPosition, right: EventPosition): number {
  return left.position === right.position ? Math.sign(left.ordinal - right.ordinal) : Math.sign(left.position - right.position);
}

function eventCursor(event: Event): EventCursor {
  const position = parseEventId(event.id);
  return validateEventCursorWire(`${position.position}:${position.ordinal}`);
}

function assertNever(value: never): never {
  throw new SdkError("malformed-response", `unsupported offline operation ${JSON.stringify(value)}`);
}

function malformedHarnessResponse(message: string): SdkError {
  return new SdkError("malformed-response", message);
}

function normalizeOfflineFailure(error: unknown): SdkError {
  if (error instanceof SdkError) return error;
  return new SdkError("transport", "offline session transport failed", { cause: error });
}

function raceAbort<T>(work: Promise<T>, signal: AbortSignal): Promise<T> {
  if (signal.aborted) return Promise.reject(new SdkError("aborted", "offline operation was aborted", { cause: signal.reason }));
  return new Promise<T>((resolve, reject) => {
    const onAbort = () => reject(new SdkError("aborted", "offline operation was aborted", { cause: signal.reason }));
    signal.addEventListener("abort", onAbort, { once: true });
    work.then(resolve, reject).finally(() => signal.removeEventListener("abort", onAbort));
  });
}

async function withTimeout<T>(promise: Promise<T>, milliseconds: number, message: string): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      promise,
      new Promise<never>((_, reject) => {
        timer = setTimeout(() => reject(new SdkError("transport", message, { retryable: true })), milliseconds);
      }),
    ]);
  } finally {
    if (timer !== undefined) clearTimeout(timer);
  }
}

async function childExited(child: ChildProcessByStdio<Writable, Readable, Readable>): Promise<[number | null, NodeJS.Signals | null]> {
  if (child.exitCode !== null || child.signalCode !== null) return [child.exitCode, child.signalCode];
  return await once(child, "close") as [number | null, NodeJS.Signals | null];
}

function writeAll(stream: Writable, chunk: Uint8Array): Promise<void> {
  return new Promise((resolve, reject) => {
    stream.write(chunk, (error) => error ? reject(error) : resolve());
  });
}

function endStream(stream: Writable): Promise<void> {
  return new Promise((resolve, reject) => {
    stream.end((error?: Error | null) => error ? reject(error) : resolve());
  });
}

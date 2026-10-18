import {
  type ActionOutcome,
  type BridgeErrorCategory,
  type BridgeIdentity,
  type BridgeOperation,
  type BridgePayload,
  type Command,
  type Event,
  type EventCursor,
  type LifecycleEvent,
  type LifecycleInterruption,
  type LifecyclePage,
  type LifecycleRefusal,
  type JoinReceipt,
  type Observation,
  type Opportunity,
  type Receipt,
  type SimInstant,
  type TurnReport,
  type SessionOpportunity,
  type StandingPlan,
  type Turn,
  validateCommandWire,
  validateLifecyclePageWire,
  validateLifecycleEventWire,
  validateSimInstantWire,
  validateBridgeOperationWire,
  wireLimits,
} from "./generated";
import { SdkError } from "./errors";

export interface RequestOptions {
  readonly signal?: AbortSignal;
}

export interface EventPageOptions extends RequestOptions {
  readonly cursor?: EventCursor;
  readonly limit?: number;
}

export interface CompletionOptions extends RequestOptions {
  readonly cursor?: EventCursor | null;
  readonly afterSequence?: number;
  readonly expiresAt?: SimInstant;
}

export type LifecycleHistoryResult =
  | { readonly status: "page"; readonly page: LifecyclePage }
  | { readonly status: "history-unavailable"; readonly after: number; readonly oldestSequence: number };

type CompletionCursor = { readonly cursor: EventCursor | null; readonly afterSequence: number };

export type CompletionResult = CompletionCursor & (
  | { readonly status: "pending"; readonly receipt: Receipt }
  | { readonly status: "completed"; readonly receipt: Receipt; readonly event: LifecycleEvent; readonly evidence: ActionOutcome }
  | { readonly status: "immediate"; readonly receipt: Receipt; readonly event: LifecycleEvent; readonly report: TurnReport }
  | { readonly status: "refused"; readonly receipt: Receipt; readonly event?: LifecycleEvent; readonly reason: LifecycleRefusal }
  | { readonly status: "interrupted"; readonly receipt: Receipt; readonly event: LifecycleEvent; readonly reason: LifecycleInterruption }
  | { readonly status: "expired"; readonly receipt: Receipt }
  | { readonly status: "history-unavailable"; readonly receipt: Receipt; readonly after: number; readonly oldestSequence: number }
);

export interface SubmitTurnInput {
  readonly requestId: string;
  readonly command: Command;
  readonly signal?: AbortSignal;
}

export interface JoinInput extends RequestOptions {
  readonly requestId: string;
}

export interface SetStandingPlanInput {
  readonly requestId: string;
  readonly command: Command;
  readonly signal?: AbortSignal;
}

export interface SdkTransport {
  request(operation: BridgeOperation, options?: RequestOptions): Promise<BridgePayload>;
  lifecycleHistory?(after: number, options?: RequestOptions): Promise<LifecycleHistoryResult>;
  close(): Promise<void>;
}

export interface ProfileView {
  readonly identity: BridgeIdentity;
  readonly active: boolean;
}

export interface ObservationView {
  readonly identity: BridgeIdentity;
  readonly observation: Observation;
  readonly opportunities: ReadonlyArray<SessionOpportunity>;
}

export interface OpportunityView {
  readonly identity: BridgeIdentity;
  readonly opportunities: ReadonlyArray<SessionOpportunity>;
}

export interface ReceiptView {
  readonly identity: BridgeIdentity;
  readonly receipt: Receipt;
}

export interface EventView {
  readonly identity: BridgeIdentity;
  readonly events: ReadonlyArray<Event>;
  readonly cursor?: EventCursor | null;
}

export interface JoinView {
  readonly receipt: JoinReceipt;
}

export interface RawSdkOptions {
  readonly transport: SdkTransport;
  readonly profile: string;
}

export class RawSdk {
  readonly profile: string;
  readonly #transport: SdkTransport;
  readonly #uncertainCommands = new Map<string, { readonly operation: "submit-turn" | "set-standing-plan"; readonly wire: string; readonly command: Command }>();
  #identity: BridgeIdentity | undefined;
  #closed = false;
  #needsObservation = false;

  constructor(options: RawSdkOptions) {
    this.#transport = options.transport;
    this.profile = options.profile;
  }

  async getProfile(options: RequestOptions = {}): Promise<ProfileView> {
    const payload = await this.#request({ profile: { profile: this.profile } }, options);
    const result = expectPayload(payload, "profile");
    this.#trackIdentity(result.identity, true);
    return result;
  }

  async join(input: JoinInput): Promise<JoinView> {
    const payload = await this.#request({ join: { profile: this.profile, request_id: input.requestId } }, { signal: input.signal });
    const result = expectPayload(payload, "join");
    if ("admitted" in result.receipt) {
      this.#trackReadIdentity(result.receipt.admitted.identity);
      this.#needsObservation = true;
    }
    return result;
  }

  async observe(options: RequestOptions = {}): Promise<ObservationView> {
    const payload = await this.#request({ observe: { profile: this.profile } }, options);
    const result = expectPayload(payload, "observation");
    this.#trackIdentity(result.identity, true);
    return result;
  }

  async opportunities(options: RequestOptions = {}): Promise<OpportunityView> {
    const payload = await this.#request({ opportunities: { profile: this.profile } }, options);
    const result = expectPayload(payload, "opportunities");
    this.#trackIdentity(result.identity, false);
    return result;
  }

  async submitTurn(input: SubmitTurnInput): Promise<ReceiptView> {
    const command = validateSubmissionCommand(input.command);
    if (!("act" in command.intent)) {
      throw new SdkError("invalid-input", "submitTurn requires an act command");
    }
    return await this.#submitCommand("submit-turn", input.requestId, command, input.signal);
  }

  async setStandingPlan(input: SetStandingPlanInput): Promise<ReceiptView> {
    const command = validateSubmissionCommand(input.command);
    if (!("set-plan" in command.intent)) {
      throw new SdkError("invalid-input", "setStandingPlan requires a set-plan command");
    }
    return await this.#submitCommand("set-standing-plan", input.requestId, command, input.signal);
  }

  async getReceipt(requestId: string, options: RequestOptions = {}): Promise<ReceiptView> {
    const payload = await this.#request({ "get-receipt": { profile: this.profile, request_id: requestId } }, options);
    const result = expectPayload(payload, "receipt");
    this.#trackReadIdentity(result.identity);
    return result;
  }

  async events(options: EventPageOptions = {}): Promise<EventView> {
    const limit = options.limit ?? wireLimits.MAX_EVENT_PAGE;
    if (!Number.isInteger(limit) || limit < 1 || limit > wireLimits.MAX_EVENT_PAGE) {
      throw new SdkError("invalid-input", `event limit must be an integer from 1 through ${wireLimits.MAX_EVENT_PAGE}`);
    }
    const payload = await this.#request({
      events: { profile: this.profile, cursor: options.cursor ?? null, limit },
    }, { signal: options.signal });
    const result = expectPayload(payload, "events");
    this.#trackReadIdentity(result.identity);
    return result;
  }

  async completed(requestId: string, options: CompletionOptions = {}): Promise<CompletionResult> {
    const receiptView = await this.getReceipt(requestId, options);
    const receipt = receiptView.receipt;
    const afterSequence = validateSequence(options.afterSequence ?? 0);
    let cursor = options.cursor ?? null;
    if (receipt.state === "expired") return { status: "expired", receipt, cursor, afterSequence };
    if (receipt.normalized_order == null) {
      if (receipt.state === "rejected") {
        if (receipt.reason === null || receipt.reason === undefined) {
          throw new SdkError("malformed-response", "rejected receipt has no refusal reason");
        }
        return {
          status: "refused",
          receipt,
          reason: { input: { reason: receipt.reason } },
          cursor,
          afterSequence,
        };
      }
      if (receipt.state !== "received" && receipt.state !== "accepted") {
        throw new SdkError("malformed-response", `${receipt.state} receipt has no normalized order`);
      }
      if (receipt.state === "received" && await completionExpired(this, options)) {
        return { status: "expired", receipt, cursor, afterSequence };
      }
      return { status: "pending", receipt, cursor, afterSequence };
    }

    let lifecycleEvents: ReadonlyArray<LifecycleEvent>;
    let nextAfterSequence = afterSequence;
    if (this.#transport.lifecycleHistory !== undefined) {
      const query = await this.#transport.lifecycleHistory(afterSequence, { signal: options.signal });
      if (query.status === "history-unavailable") {
        return { status: "history-unavailable", receipt, after: query.after, oldestSequence: query.oldestSequence, cursor, afterSequence };
      }
      lifecycleEvents = query.page.events;
      nextAfterSequence = Math.max(afterSequence, query.page.next_sequence);
    } else {
      const page = await this.events({ cursor: cursor ?? undefined, limit: wireLimits.MAX_EVENT_PAGE, signal: options.signal });
      cursor = page.cursor ?? cursor;
      lifecycleEvents = page.events.flatMap((event) => lifecyclePayload(event.payload) ?? []);
      for (const event of lifecycleEvents) nextAfterSequence = Math.max(nextAfterSequence, event.sequence);
    }

    const matchingEvents = lifecycleEvents.filter((candidate) =>
      candidate.normalized_order === receipt.normalized_order && candidate.actor === receiptView.identity.actor,
    );
    const event = matchingEvents.find((candidate) =>
      "completed" in candidate.outcome || "immediate" in candidate.outcome || "interrupted" in candidate.outcome || "refused" in candidate.outcome,
    );
    if (event !== undefined && "completed" in event.outcome) {
      return { status: "completed", receipt, event, evidence: event.outcome.completed.evidence, cursor, afterSequence: nextAfterSequence };
    }
    if (event !== undefined && "immediate" in event.outcome) {
      return { status: "immediate", receipt, event, report: event.outcome.immediate.report, cursor, afterSequence: nextAfterSequence };
    }
    if (event !== undefined && "interrupted" in event.outcome) {
      return { status: "interrupted", receipt, event, reason: event.outcome.interrupted.reason, cursor, afterSequence: nextAfterSequence };
    }
    if (event !== undefined && "refused" in event.outcome) {
      return { status: "refused", receipt, event, reason: event.outcome.refused.reason, cursor, afterSequence: nextAfterSequence };
    }
    return { status: "pending", receipt, cursor, afterSequence: nextAfterSequence };
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    this.#uncertainCommands.clear();
    await this.#transport.close();
  }

  async #submitCommand(
    operation: "submit-turn" | "set-standing-plan",
    requestId: string,
    command: Command,
    signal: AbortSignal | undefined,
  ): Promise<ReceiptView> {
    if (signal?.aborted) throw new SdkError("aborted", "SDK operation was aborted", { cause: signal.reason });
    const wire = JSON.stringify(command);
    const previous = this.#uncertainCommands.get(requestId);
    let submitted: Command;
    if (previous !== undefined) {
      if (previous.operation !== operation || previous.wire !== wire) {
        throw new SdkError("conflict", "request-id conflict: original command bytes differ");
      }
      submitted = previous.command;
    } else {
      this.#assertCommandIdentity(command);
      if (this.#uncertainCommands.size >= wireLimits.MAX_PENDING) {
        throw new SdkError("busy", `uncertain command cache is full at ${wireLimits.MAX_PENDING} entries`, { retryable: true });
      }
      submitted = JSON.parse(wire) as Command;
      this.#uncertainCommands.set(requestId, { operation, wire, command: submitted });
    }
    const body = operation === "submit-turn"
      ? { "submit-turn": { profile: this.profile, request_id: requestId, command: submitted } }
      : { "set-standing-plan": { profile: this.profile, request_id: requestId, command: submitted } };
    try {
      const payload = await this.#request(body, { signal });
      const result = expectPayload(payload, "receipt");
      this.#trackReadIdentity(result.identity);
      this.#uncertainCommands.delete(requestId);
      return result;
    } catch (error) {
      if (!this.#isUncertainCommandFailure(error)) this.#uncertainCommands.delete(requestId);
      throw error;
    }
  }

  #isUncertainCommandFailure(error: unknown): boolean {
    return error instanceof SdkError && (
      (error.category === "transport" && error.retryable)
      || error.category === "aborted"
      || (error.category === "unavailable-writer" && error.retryable)
    );
  }

  #assertCommandIdentity(command: Command): void {
    if (this.#needsObservation) {
      throw new SdkError("stale-control", "profile control changed; observe again before acting");
    }
    if (this.#identity === undefined) return;
    if (command.actor !== this.#identity.actor || command.generation !== this.#identity.generation) {
      throw new SdkError("stale-control", "command uses an actor or generation from an older observation");
    }
  }

  async #request(operation: BridgeOperation, options: RequestOptions): Promise<BridgePayload> {
    if (this.#closed) throw new SdkError("transport", "SDK client is closed");
    if (options.signal?.aborted) throw new SdkError("aborted", "SDK operation was aborted", { cause: options.signal.reason });
    let validated: BridgeOperation;
    try {
      validated = validateBridgeOperationWire(operation);
    } catch (cause) {
      throw new SdkError("invalid-input", "operation does not match the Rust wire contract", { cause });
    }
    return await this.#transport.request(validated, options);
  }

  #trackIdentity(identity: BridgeIdentity, acceptGenerationChange: boolean): void {
    const previous = this.#identity;
    if (previous !== undefined) {
      if (previous.release !== identity.release) {
        throw new SdkError("release-mismatch", "profile response changed release identity");
      }
      if (previous.actor !== identity.actor) {
        throw new SdkError("actor-mismatch", "profile response changed actor identity");
      }
      if (!acceptGenerationChange && previous.generation !== identity.generation) {
        this.#needsObservation = true;
        throw new SdkError("stale-control", "profile control changed; observe again before acting");
      }
    }
    this.#identity = identity;
    if (acceptGenerationChange) this.#needsObservation = false;
  }

  #trackReadIdentity(identity: BridgeIdentity): void {
    const previous = this.#identity;
    if (previous !== undefined) {
      if (previous.release !== identity.release) {
        throw new SdkError("release-mismatch", "profile response changed release identity");
      }
      if (previous.actor !== identity.actor) {
        throw new SdkError("actor-mismatch", "profile response changed actor identity");
      }
      if (previous.generation !== identity.generation) this.#needsObservation = true;
    }
    this.#identity = identity;
  }
}

function lifecyclePayload(payload: Event["payload"]): LifecycleEvent | undefined {
  if (typeof payload !== "object" || payload === null || !("lifecycle" in payload)) return undefined;
  return validateLifecycleEventWire(payload.lifecycle);
}

function validateSequence(value: number): number {
  try {
    return validateLifecyclePageWire({ events: [], oldest_sequence: value, next_sequence: value }).next_sequence;
  } catch (cause) {
    throw new SdkError("invalid-input", "lifecycle cursor must be an unsigned 32-bit integer", { cause });
  }
}

async function completionExpired(sdk: RawSdk, options: CompletionOptions): Promise<boolean> {
  if (options.expiresAt === undefined) return false;
  const observed = await sdk.observe({ signal: options.signal });
  const clock = observed.observation.time;
  const minute = clock.day * 1_440 + clock.minute_of_day;
  if (!Number.isSafeInteger(minute)) throw new SdkError("malformed-response", "observation clock cannot be represented as a simulation instant");
  try {
    return compareInstant(validateSimInstantWire({ minute, subminute_millis: 0 }), options.expiresAt) >= 0;
  } catch (cause) {
    throw new SdkError("malformed-response", "observation clock is outside the simulation instant range", { cause });
  }
}

function compareInstant(left: SimInstant, right: SimInstant): number {
  if (left.minute < right.minute) return -1;
  if (left.minute > right.minute) return 1;
  return Math.sign(left.subminute_millis - right.subminute_millis);
}

function validateSubmissionCommand(command: Command): Command {
  try {
    return validateCommandWire(command);
  } catch (cause) {
    throw new SdkError("invalid-input", "command does not match the Rust wire contract", { cause });
  }
}

type PayloadName = "profile" | "observation" | "opportunities" | "receipt" | "events" | "join";

function expectPayload<N extends PayloadName>(payload: BridgePayload, expected: N): Extract<BridgePayload, Record<N, unknown>>[N] {
  if (!(expected in payload)) throw new SdkError("malformed-response", `expected ${expected} payload`);
  return (payload as unknown as Record<string, unknown>)[expected] as Extract<BridgePayload, Record<N, unknown>>[N];
}

export type { BridgeErrorCategory, EventCursor, Observation, Opportunity, SessionOpportunity, StandingPlan, Turn };

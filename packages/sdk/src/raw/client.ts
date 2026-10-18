import {
  type BridgeErrorCategory,
  type BridgeIdentity,
  type BridgeOperation,
  type BridgePayload,
  type Command,
  type Event,
  type EventCursor,
  type Observation,
  type Opportunity,
  type Receipt,
  type SessionOpportunity,
  type StandingPlan,
  type Turn,
  validateCommandWire,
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

export interface SubmitTurnInput {
  readonly requestId: string;
  readonly command: Command;
  readonly signal?: AbortSignal;
}

export interface SetStandingPlanInput {
  readonly requestId: string;
  readonly command: Command;
  readonly signal?: AbortSignal;
}

export interface SdkTransport {
  request(operation: BridgeOperation, options?: RequestOptions): Promise<BridgePayload>;
  close(): Promise<void>;
}

export interface ProfileView {
  readonly identity: BridgeIdentity;
  readonly active: boolean;
}

export interface ObservationView {
  readonly identity: BridgeIdentity;
  readonly observation: Observation;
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

export interface RawSdkOptions {
  readonly transport: SdkTransport;
  readonly profile: string;
}

export class RawSdk {
  readonly profile: string;
  readonly #transport: SdkTransport;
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
    validateSubmissionCommand(input.command);
    if (!("act" in input.command.intent)) {
      throw new SdkError("invalid-input", "submitTurn requires an act command");
    }
    this.#assertCommandIdentity(input.command);
    const payload = await this.#request({
      "submit-turn": { profile: this.profile, request_id: input.requestId, command: input.command },
    }, { signal: input.signal });
    const result = expectPayload(payload, "receipt");
    this.#trackIdentity(result.identity, false);
    return result;
  }

  async setStandingPlan(input: SetStandingPlanInput): Promise<ReceiptView> {
    validateSubmissionCommand(input.command);
    if (!("set-plan" in input.command.intent)) {
      throw new SdkError("invalid-input", "setStandingPlan requires a set-plan command");
    }
    this.#assertCommandIdentity(input.command);
    const payload = await this.#request({
      "set-standing-plan": { profile: this.profile, request_id: input.requestId, command: input.command },
    }, { signal: input.signal });
    const result = expectPayload(payload, "receipt");
    this.#trackIdentity(result.identity, false);
    return result;
  }

  async getReceipt(requestId: string, options: RequestOptions = {}): Promise<ReceiptView> {
    const payload = await this.#request({ "get-receipt": { profile: this.profile, request_id: requestId } }, options);
    const result = expectPayload(payload, "receipt");
    this.#trackIdentity(result.identity, false);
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
    this.#trackIdentity(result.identity, false);
    return result;
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    await this.#transport.close();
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
}

function validateSubmissionCommand(command: Command): Command {
  try {
    return validateCommandWire(command);
  } catch (cause) {
    throw new SdkError("invalid-input", "command does not match the Rust wire contract", { cause });
  }
}

type PayloadName = "profile" | "observation" | "opportunities" | "receipt" | "events";

function expectPayload<N extends PayloadName>(payload: BridgePayload, expected: N): Extract<BridgePayload, Record<N, unknown>>[N] {
  if (!(expected in payload)) throw new SdkError("malformed-response", `expected ${expected} payload`);
  return (payload as unknown as Record<string, unknown>)[expected] as Extract<BridgePayload, Record<N, unknown>>[N];
}

export type { BridgeErrorCategory, EventCursor, Observation, Opportunity, SessionOpportunity, StandingPlan, Turn };

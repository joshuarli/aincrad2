import {
  type BridgeErrorCategory,
  type BridgeOperation,
  type BridgePayload,
  type Command,
  validateBridgeErrorCategoryWire,
  validateCommandWire,
  validateBridgePayloadWire,
  wireLimits,
} from "../raw/generated";
import { SdkError } from "../raw/errors";
import type { RequestOptions, SdkTransport } from "../raw/client";

const MAX_COMMAND_ATTEMPTS = 3;
const COMMAND_RETRY_WINDOW_MILLIS = 10_000;
const RETRY_DELAYS_MILLIS = [50, 100] as const;

export type Fetcher = (input: URL, init: RequestInit) => Promise<Response>;

export interface RetryClock {
  now(): number;
  sleep(milliseconds: number, signal?: AbortSignal): Promise<void>;
}

export interface HttpTransportOptions {
  readonly baseUrl: string | URL;
  readonly realm: string;
  readonly profile: string;
  readonly fetch?: Fetcher;
  readonly retryClock?: RetryClock;
}

type RequestDescription = {
  readonly method: "GET" | "POST";
  readonly path: string;
  readonly body?: string;
  readonly idempotencyKey?: string;
  readonly retryCommands: boolean;
};

type GatewayEnvelope = {
  readonly protocol: number;
  readonly realm?: string;
  readonly result: { readonly ok: unknown } | { readonly err: { readonly category: unknown; readonly message: unknown } };
};

export class HttpTransport implements SdkTransport {
  readonly #baseUrl: URL;
  readonly #realm: string;
  readonly #profile: string;
  readonly #fetch: Fetcher;
  readonly #retryClock: RetryClock;
  readonly #active = new Set<AbortController>();
  #closed = false;

  constructor(options: HttpTransportOptions) {
    this.#baseUrl = new URL(options.baseUrl);
    this.#realm = options.realm;
    this.#profile = options.profile;
    this.#fetch = options.fetch ?? globalThis.fetch;
    this.#retryClock = options.retryClock ?? defaultRetryClock;
  }

  async request(operation: BridgeOperation, options: RequestOptions = {}): Promise<BridgePayload> {
    if (this.#closed) throw new SdkError("transport", "HTTP transport is closed");
    const controller = new AbortController();
    this.#active.add(controller);
    const linked = linkSignals([options.signal, controller.signal]);
    try {
      const request = this.#describe(operation);
      const payload = await this.#send(request, linked.signal);
      return payload;
    } finally {
      linked.dispose();
      this.#active.delete(controller);
    }
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    for (const controller of this.#active) controller.abort(new Error("HTTP transport closed"));
  }

  #describe(operation: BridgeOperation): RequestDescription {
    const root = `/v1/realms/${encodeURIComponent(this.#realm)}/profiles/${encodeURIComponent(this.#profile)}`;
    if ("profile" in operation) {
      this.#assertProfile(operation.profile.profile);
      return { method: "GET", path: root, retryCommands: false };
    }
    if ("observe" in operation) {
      this.#assertProfile(operation.observe.profile);
      return { method: "GET", path: `${root}/observation`, retryCommands: false };
    }
    if ("opportunities" in operation) {
      this.#assertProfile(operation.opportunities.profile);
      return { method: "GET", path: `${root}/opportunities`, retryCommands: false };
    }
    if ("events" in operation) {
      this.#assertProfile(operation.events.profile);
      const query = new URLSearchParams();
      if (operation.events.cursor !== null && operation.events.cursor !== undefined) {
        query.set("cursor", operation.events.cursor);
      }
      query.set("limit", String(operation.events.limit));
      return { method: "GET", path: `${root}/events?${query.toString()}`, retryCommands: false };
    }
    if ("get-receipt" in operation) {
      this.#assertProfile(operation["get-receipt"].profile);
      return {
        method: "GET",
        path: `${root}/commands/${encodeURIComponent(operation["get-receipt"].request_id)}`,
        retryCommands: false,
      };
    }
    if ("submit-turn" in operation || "set-standing-plan" in operation) {
      const command = "submit-turn" in operation ? operation["submit-turn"] : operation["set-standing-plan"];
      this.#assertProfile(command.profile);
      const body = serializeCommand(command.command);
      return {
        method: "POST",
        path: `${root}/commands`,
        body,
        idempotencyKey: command.request_id,
        retryCommands: true,
      };
    }
    return assertNever(operation);
  }

  #assertProfile(profile: string): void {
    if (profile !== this.#profile) throw new SdkError("invalid-input", "operation profile differs from the configured profile");
  }

  async #send(request: RequestDescription, signal: AbortSignal): Promise<BridgePayload> {
    const started = this.#retryClock.now();
    let attempt = 0;
    for (;;) {
      if (signal.aborted) throw aborted(signal.reason);
      attempt += 1;
      try {
        const response = await this.#fetch(new URL(request.path, this.#baseUrl), {
          method: request.method,
          headers: headers(request),
          body: request.body,
          signal,
        });
        const envelope = await decodeEnvelope(response, this.#realm);
        if ("err" in envelope.result) {
          const category = validateCategory(envelope.result.err.category);
          const retryable = response.status === 503 && (category === "busy" || category === "unavailable-writer");
          throw new SdkError(category, requireMessage(envelope.result.err.message), { retryable, status: response.status });
        }
        if (!response.ok) {
          throw new SdkError("malformed-response", "gateway returned success data with an error status", { status: response.status });
        }
        try {
          return validateBridgePayloadWire(envelope.result.ok);
        } catch (cause) {
          throw new SdkError("malformed-response", "gateway payload does not match the Rust wire contract", { status: response.status, cause });
        }
      } catch (error) {
        const failure = normalizeFailure(error, signal);
        if (!request.retryCommands || !failure.retryable || attempt >= MAX_COMMAND_ATTEMPTS) throw failure;
        const elapsed = this.#retryClock.now() - started;
        const delay = RETRY_DELAYS_MILLIS[attempt - 1] ?? RETRY_DELAYS_MILLIS.at(-1)!;
        if (elapsed + delay >= COMMAND_RETRY_WINDOW_MILLIS) throw failure;
        await this.#retryClock.sleep(delay, signal).catch((sleepError: unknown) => {
          throw normalizeFailure(sleepError, signal);
        });
      }
    }
  }
}

function serializeCommand(command: Command): string {
  try {
    validateCommandWire(command);
  } catch (cause) {
    throw new SdkError("invalid-input", "command does not match the Rust wire contract", { cause });
  }
  let body: string;
  try {
    body = JSON.stringify({ protocol: wireLimits.PROTOCOL_VERSION, command });
  } catch (cause) {
    throw new SdkError("invalid-input", "command could not be encoded as JSON", { cause });
  }
  if (new TextEncoder().encode(body).byteLength > wireLimits.MAX_COMMAND_BYTES) {
    throw new SdkError("invalid-input", `command request exceeds ${wireLimits.MAX_COMMAND_BYTES} bytes`);
  }
  return body;
}

function headers(request: RequestDescription): HeadersInit {
  const result: Record<string, string> = {};
  if (request.body !== undefined) result["Content-Type"] = "application/json";
  if (request.idempotencyKey !== undefined) result["Idempotency-Key"] = request.idempotencyKey;
  return result;
}

async function decodeEnvelope(response: Response, expectedRealm: string): Promise<GatewayEnvelope> {
  const body = await responseBody(response);
  let value: unknown;
  try {
    value = JSON.parse(body);
  } catch (cause) {
    throw new SdkError("malformed-response", "gateway response is not valid JSON", { status: response.status, cause });
  }
  if (!isRecord(value) || !Number.isInteger(value.protocol) || !isRecord(value.result)) {
    throw new SdkError("malformed-response", "gateway response envelope has an invalid shape", { status: response.status });
  }
  if (value.protocol !== wireLimits.PROTOCOL_VERSION) {
    throw new SdkError("incompatible-version", `gateway protocol ${String(value.protocol)} differs from SDK protocol ${wireLimits.PROTOCOL_VERSION}`, { status: response.status });
  }
  if (value.realm !== undefined && value.realm !== expectedRealm) {
    throw new SdkError("internal", "gateway response names a different realm", { status: response.status });
  }
  const result = value.result;
  const keys = Object.keys(result);
  if (keys.length !== 1 || (keys[0] !== "ok" && keys[0] !== "err")) {
    throw new SdkError("malformed-response", "gateway result must have exactly one ok or err tag", { status: response.status });
  }
  if (keys[0] === "ok") {
    if (value.realm !== expectedRealm) {
      throw new SdkError("malformed-response", "successful gateway responses must identify their realm", { status: response.status });
    }
    return { protocol: value.protocol, realm: value.realm, result: { ok: result.ok } };
  }
  if (value.realm !== undefined && typeof value.realm !== "string") {
    throw new SdkError("malformed-response", "gateway error realm must be a string when present", { status: response.status });
  }
  if (!isRecord(result.err)) {
    throw new SdkError("malformed-response", "gateway error has an invalid shape", { status: response.status });
  }
  const error = result.err;
  if (!("category" in error) || !("message" in error)) {
    throw new SdkError("malformed-response", "gateway error is missing its category or message", { status: response.status });
  }
  return { protocol: value.protocol, ...(value.realm === undefined ? {} : { realm: value.realm }), result: { err: error as { readonly category: unknown; readonly message: unknown } } };
}

async function responseBody(response: Response): Promise<string> {
  const reader = response.body?.getReader();
  if (reader === undefined) return "";
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    for (;;) {
      const next = await reader.read();
      if (next.done) break;
      total += next.value.byteLength;
      if (total > wireLimits.MAX_BRIDGE_FRAME_BYTES) {
        throw new SdkError("malformed-response", `gateway response exceeds ${wireLimits.MAX_BRIDGE_FRAME_BYTES} bytes`, { status: response.status });
      }
      chunks.push(next.value);
    }
  } catch (cause) {
    const cleanup = await reader.cancel().then(() => undefined, (error: unknown) => error);
    if (cleanup !== undefined) throw new AggregateError([cause, cleanup], "reading gateway response and releasing its stream both failed");
    throw cause;
  } finally {
    reader.releaseLock();
  }
  const bytes = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.byteLength;
  }
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch (cause) {
    throw new SdkError("malformed-response", "gateway response is not valid UTF-8", { status: response.status, cause });
  }
}

function validateCategory(value: unknown): BridgeErrorCategory {
  try {
    return validateBridgeErrorCategoryWire(value);
  } catch (cause) {
    throw new SdkError("malformed-response", "gateway returned an unknown error category", { cause });
  }
}

function requireMessage(value: unknown): string {
  if (typeof value !== "string") throw new SdkError("malformed-response", "gateway error message is not a string");
  return value;
}

function normalizeFailure(error: unknown, signal: AbortSignal): SdkError {
  if (error instanceof SdkError) return error;
  if (signal.aborted || (error instanceof Error && error.name === "AbortError")) return aborted(signal.reason ?? error);
  return new SdkError("transport", "gateway request failed before a valid response arrived", { retryable: true, cause: error });
}

function aborted(cause: unknown): SdkError {
  return new SdkError("aborted", "gateway request was aborted", { cause });
}

function linkSignals(signals: readonly (AbortSignal | undefined)[]): { signal: AbortSignal; dispose(): void } {
  const controller = new AbortController();
  const listeners: Array<{ signal: AbortSignal; listener: () => void }> = [];
  for (const signal of signals) {
    if (signal === undefined) continue;
    if (signal.aborted) controller.abort(signal.reason);
    else {
      const listener = () => controller.abort(signal.reason);
      signal.addEventListener("abort", listener, { once: true });
      listeners.push({ signal, listener });
    }
  }
  return {
    signal: controller.signal,
    dispose() {
      for (const { signal, listener } of listeners) signal.removeEventListener("abort", listener);
    },
  };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const prototype = Object.getPrototypeOf(value);
  return prototype === Object.prototype || prototype === null;
}

function assertNever(value: never): never {
  throw new SdkError("malformed-response", `unsupported operation ${JSON.stringify(value)}`);
}

const defaultRetryClock: RetryClock = {
  now: () => performance.now(),
  sleep: (milliseconds, signal) => sleep(milliseconds, signal),
};

function sleep(milliseconds: number, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(aborted(signal.reason));
      return;
    }
    const timer = setTimeout(() => {
      signal?.removeEventListener("abort", onAbort);
      resolve();
    }, milliseconds);
    const onAbort = () => {
      clearTimeout(timer);
      signal?.removeEventListener("abort", onAbort);
      reject(aborted(signal?.reason));
    };
    signal?.addEventListener("abort", onAbort, { once: true });
  });
}

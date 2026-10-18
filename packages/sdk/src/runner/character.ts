import type { SimInstant, SessionOpportunity, Turn } from "../raw/generated";
import { validateSimInstantWire, wireLimits } from "../raw/generated";
import { RawSdk, type CompletionResult, type ObservationView, type OpportunityView } from "../raw/client";
import { SdkError } from "../raw/errors";

const MAX_CHARACTER_STEPS = 16;
const EVENT_POLL_MILLIS = 250;

export interface CharacterDecisionContext {
  readonly observation: ObservationView["observation"];
  readonly opportunity: SessionOpportunity;
  readonly signal?: AbortSignal;
}

export interface CharacterStep {
  readonly requestId: string;
  readonly opportunity: SessionOpportunity;
  readonly receipt: Awaited<ReturnType<RawSdk["getReceipt"]>>["receipt"];
  readonly completion: Exclude<CompletionResult, { readonly status: "pending" | "expired" | "history-unavailable" }>;
}

export type CharacterRunStatus = "max-steps" | "expired" | "run-ended" | "actor-dead" | "aborted" | "indeterminate" | "history-unavailable";

export interface CharacterRunResult {
  readonly status: CharacterRunStatus;
  readonly steps: ReadonlyArray<CharacterStep>;
  readonly cursor: string | null;
  readonly afterSequence: number;
  readonly pendingRequestId?: string;
}

export interface RunnerClock {
  sleep(milliseconds: number, signal?: AbortSignal): Promise<void>;
}

export interface RunCharacterOptions {
  readonly sdk: RawSdk;
  readonly decide: (context: CharacterDecisionContext) => Turn | Promise<Turn>;
  readonly maxSteps?: number;
  readonly expiresAt: SimInstant;
  readonly cursor?: string;
  readonly afterSequence?: number;
  readonly signal?: AbortSignal;
  readonly createRequestId?: () => string;
  readonly clock?: RunnerClock;
}

export async function runCharacter(options: RunCharacterOptions): Promise<CharacterRunResult> {
  const steps: CharacterStep[] = [];
  let cursor = options.cursor ?? null;
  let afterSequence = options.afterSequence ?? 0;
  let pendingRequestId: string | undefined;
  let primaryFailure: unknown;
  try {
    const expiresAt = (options as { readonly expiresAt?: unknown }).expiresAt;
    if (expiresAt === undefined) throw new SdkError("invalid-input", "runCharacter requires expiresAt");
    try {
      validateSimInstantWire(expiresAt);
    } catch (cause) {
      throw new SdkError("invalid-input", "expiresAt must be a valid SimInstant", { cause });
    }
    const maxSteps = options.maxSteps ?? MAX_CHARACTER_STEPS;
    if (!Number.isInteger(maxSteps) || maxSteps < 1 || maxSteps > MAX_CHARACTER_STEPS) {
      throw new SdkError("invalid-input", `maxSteps must be an integer from 1 through ${MAX_CHARACTER_STEPS}`);
    }
    const result = await runLoop(options, steps, {
      maxSteps,
      get cursor() { return cursor; },
      set cursor(value: string | null) { cursor = value; },
      get afterSequence() { return afterSequence; },
      set afterSequence(value: number) { afterSequence = value; },
      get pendingRequestId() { return pendingRequestId; },
      set pendingRequestId(value: string | undefined) { pendingRequestId = value; },
    });
    return result;
  } catch (error) {
    primaryFailure = error;
    throw error;
  } finally {
    try {
      await options.sdk.close();
    } catch (cleanupError) {
      if (primaryFailure !== undefined) {
        throw new AggregateError([primaryFailure, cleanupError], "character run and SDK cleanup both failed");
      }
      throw cleanupError;
    }
  }
}

interface RunState {
  readonly maxSteps: number;
  cursor: string | null;
  afterSequence: number;
  pendingRequestId: string | undefined;
}

async function runLoop(
  options: RunCharacterOptions,
  steps: CharacterStep[],
  state: RunState,
): Promise<CharacterRunResult> {
  const clock = options.clock ?? defaultRunnerClock;
  const createRequestId = options.createRequestId ?? (() => crypto.randomUUID());
  for (;;) {
    if (options.signal?.aborted) return result("aborted", steps, state);
    if (steps.length >= state.maxSteps) return result("max-steps", steps, state);
    let observed: ObservationView;
    let opportunityView: OpportunityView;
    try {
      observed = await options.sdk.observe({ signal: options.signal });
      if (observed.observation.run_end !== null) return result("run-ended", steps, state);
      if (!observed.observation["self"].alive) return result("actor-dead", steps, state);
      if (expiredAtObservation(observed, options.expiresAt)) return result("expired", steps, state);
      opportunityView = await options.sdk.opportunities({ signal: options.signal });
    } catch (error) {
      if (isAborted(error, options.signal)) return result("aborted", steps, state);
      if (error instanceof SdkError && error.category === "stale-control") continue;
      throw error;
    }
    let current: SessionOpportunity | undefined;
    try {
      current = matchingOpportunity(opportunityView, observed);
    } catch (error) {
      if (error instanceof SdkError && error.category === "stale-control") continue;
      throw error;
    }
    if (current === undefined) {
      try {
        const page = await options.sdk.events({ cursor: state.cursor ?? undefined, limit: wireLimits.MAX_EVENT_PAGE, signal: options.signal });
        state.cursor = page.cursor ?? state.cursor;
        await clock.sleep(EVENT_POLL_MILLIS, options.signal);
      } catch (error) {
        if (isAborted(error, options.signal)) return result("aborted", steps, state);
        if (error instanceof SdkError && error.category === "stale-control") continue;
        throw error;
      }
      continue;
    }
    if (options.expiresAt !== undefined && compareInstant(current.opened, options.expiresAt) >= 0) {
      return result("expired", steps, state);
    }
    let turn: Turn;
    try {
      turn = await decideWithAbort(options.decide, {
        observation: observed.observation,
        opportunity: current,
        signal: options.signal,
      }, options.signal);
    } catch (error) {
      if (isAborted(error, options.signal)) return result("aborted", steps, state);
      throw error;
    }
    if (options.signal?.aborted) return result("aborted", steps, state);
    if (options.expiresAt !== undefined && compareInstant(current.opened, options.expiresAt) >= 0) {
      return result("expired", steps, state);
    }
    const requestId = createRequestId();
    state.pendingRequestId = requestId;
    try {
      const submitted = await options.sdk.submitTurn({
        requestId,
        command: {
          actor: observed.identity.actor,
          generation: observed.identity.generation,
          not_before: current.opened,
          expires: options.expiresAt ?? null,
          intent: { act: { opportunity: current.id, turn } },
        },
        signal: options.signal,
      });
      const settled = await waitForReceipt(options, requestId, submitted.receipt, clock);
      if ("status" in settled) return result(settled.status, steps, state);
      const completion = await waitForCompletion(options, requestId, state, clock);
      state.cursor = completion.cursor;
      state.afterSequence = completion.afterSequence;
      if (completion.status === "expired") {
        state.pendingRequestId = undefined;
        return result("expired", steps, state);
      }
      if (completion.status === "runner-expired") return result("expired", steps, state);
      if (completion.status === "history-unavailable") return result("history-unavailable", steps, state);
      if (completion.status === "run-ended" || completion.status === "actor-dead") return result(completion.status, steps, state);
      steps.push({ requestId, opportunity: current, receipt: completion.receipt, completion });
      state.pendingRequestId = undefined;
    } catch (error) {
      if (isAborted(error, options.signal)) return result("aborted", steps, state);
      if (error instanceof SdkError && (error.category === "stale-control" || error.category === "expired-opportunity")) {
        state.pendingRequestId = undefined;
        continue;
      }
      if (error instanceof SdkError && error.retryable) return result("indeterminate", steps, state);
      throw error;
    }
  }
}

async function waitForReceipt(
  options: RunCharacterOptions,
  requestId: string,
  initial: CharacterStep["receipt"],
  clock: RunnerClock,
): Promise<{ readonly receipt: CharacterStep["receipt"] } | { readonly status: "expired" | "run-ended" | "actor-dead" | "aborted" }> {
  let receipt = initial;
  while (!isTerminal(receipt.state)) {
    if (options.signal?.aborted) return { status: "aborted" };
    try {
      receipt = (await options.sdk.getReceipt(requestId, { signal: options.signal })).receipt;
      if (isTerminal(receipt.state)) break;
      const observed = await options.sdk.observe({ signal: options.signal });
      if (observed.observation.run_end !== null) return { status: "run-ended" };
      if (!observed.observation["self"].alive) return { status: "actor-dead" };
      if (receipt.state === "received" && expiredAtObservation(observed, options.expiresAt)) {
        receipt = (await options.sdk.getReceipt(requestId, { signal: options.signal })).receipt;
        if (receipt.state === "received") return { status: "expired" };
      }
      if (!isTerminal(receipt.state)) await clock.sleep(EVENT_POLL_MILLIS, options.signal);
    } catch (error) {
      if (isAborted(error, options.signal)) return { status: "aborted" };
      if (error instanceof SdkError && error.category === "stale-control") {
        await options.sdk.observe({ signal: options.signal });
        continue;
      }
      throw error;
    }
  }
  return { receipt };
}

async function waitForCompletion(
  options: RunCharacterOptions,
  requestId: string,
  state: RunState,
  clock: RunnerClock,
): Promise<Exclude<CompletionResult, { readonly status: "pending" }> | {
  readonly status: "runner-expired";
  readonly cursor: string | null;
  readonly afterSequence: number;
} | {
  readonly status: "run-ended";
  readonly cursor: string | null;
  readonly afterSequence: number;
} | {
  readonly status: "actor-dead";
  readonly cursor: string | null;
  readonly afterSequence: number;
}> {
  for (;;) {
    if (options.signal?.aborted) throw new SdkError("aborted", "character run was aborted", { cause: options.signal.reason });
    const completion = await options.sdk.completed(requestId, {
      cursor: state.cursor,
      afterSequence: state.afterSequence,
      expiresAt: options.expiresAt,
      signal: options.signal,
    });
    state.cursor = completion.cursor;
    state.afterSequence = completion.afterSequence;
    if (completion.status !== "pending") return completion;
    const observed = await options.sdk.observe({ signal: options.signal });
    if (observed.observation.run_end !== null) return { status: "run-ended", cursor: state.cursor, afterSequence: state.afterSequence };
    if (!observed.observation["self"].alive) return { status: "actor-dead", cursor: state.cursor, afterSequence: state.afterSequence };
    if (expiredAtObservation(observed, options.expiresAt)) return { status: "runner-expired", cursor: state.cursor, afterSequence: state.afterSequence };
    await clock.sleep(EVENT_POLL_MILLIS, options.signal);
  }
}

function matchingOpportunity(view: OpportunityView, observed: ObservationView): SessionOpportunity | undefined {
  if (view.identity.actor !== observed.identity.actor || view.identity.generation !== observed.identity.generation || view.identity.release !== observed.identity.release || view.identity.position !== observed.identity.position) {
    throw new SdkError("stale-control", "observation and opportunity identities differ; read the current observation again");
  }
  const matches = view.opportunities.filter((opportunity) => opportunity.actor === observed.identity.actor && opportunity.generation === observed.identity.generation);
  if (matches.length > 1) throw new SdkError("malformed-response", "profile has multiple current decision opportunities");
  return matches[0];
}

function expiredAtObservation(observed: ObservationView, expiresAt: SimInstant | undefined): boolean {
  if (expiresAt === undefined) return false;
  const time = observed.observation.time;
  const minute = time.day * 1_440 + time.minute_of_day;
  if (!Number.isSafeInteger(minute)) throw new SdkError("malformed-response", "observation clock cannot be represented as SimInstant");
  try {
    return compareInstant(validateSimInstantWire({ minute, subminute_millis: 0 }), expiresAt) >= 0;
  } catch (cause) {
    throw new SdkError("malformed-response", "observation clock is outside the SimInstant range", { cause });
  }
}

function compareInstant(left: SimInstant, right: SimInstant): number {
  if (left.minute < right.minute) return -1;
  if (left.minute > right.minute) return 1;
  return Math.sign(left.subminute_millis - right.subminute_millis);
}

function isTerminal(state: CharacterStep["receipt"]["state"]): boolean {
  return state === "applied" || state === "rejected" || state === "superseded" || state === "expired";
}

function isAborted(error: unknown, signal: AbortSignal | undefined): boolean {
  return signal?.aborted === true || (error instanceof SdkError && error.category === "aborted");
}

async function decideWithAbort(
  decide: RunCharacterOptions["decide"],
  context: CharacterDecisionContext,
  signal: AbortSignal | undefined,
): Promise<Turn> {
  if (signal === undefined) return await decide(context);
  if (signal.aborted) throw new SdkError("aborted", "character decision was aborted", { cause: signal.reason });
  let onAbort: (() => void) | undefined;
  const aborted = new Promise<never>((_, reject) => {
    onAbort = () => reject(new SdkError("aborted", "character decision was aborted", { cause: signal.reason }));
    signal.addEventListener("abort", onAbort, { once: true });
  });
  try {
    return await Promise.race([Promise.resolve(decide(context)), aborted]);
  } finally {
    if (onAbort !== undefined) signal.removeEventListener("abort", onAbort);
  }
}

function result(status: CharacterRunStatus, steps: CharacterStep[], state: RunState): CharacterRunResult {
  return {
    status,
    steps: [...steps],
    cursor: state.cursor,
    afterSequence: state.afterSequence,
    ...(state.pendingRequestId === undefined ? {} : { pendingRequestId: state.pendingRequestId }),
  };
}

const defaultRunnerClock: RunnerClock = {
  sleep: (milliseconds, signal) => new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(new SdkError("aborted", "character run was aborted", { cause: signal.reason }));
      return;
    }
    const timer = setTimeout(() => {
      signal?.removeEventListener("abort", onAbort);
      resolve();
    }, milliseconds);
    const onAbort = () => {
      clearTimeout(timer);
      signal?.removeEventListener("abort", onAbort);
      reject(new SdkError("aborted", "character run was aborted", { cause: signal?.reason }));
    };
    signal?.addEventListener("abort", onAbort, { once: true });
  }),
};

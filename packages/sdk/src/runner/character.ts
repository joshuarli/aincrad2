import type { SimInstant, SessionOpportunity, Turn } from "../raw/generated";
import { wireLimits } from "../raw/generated";
import { RawSdk, type EventView, type ObservationView, type OpportunityView } from "../raw/client";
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
}

export type CharacterRunStatus = "max-steps" | "expired" | "run-ended" | "actor-dead" | "aborted" | "indeterminate";

export interface CharacterRunResult {
  readonly status: CharacterRunStatus;
  readonly steps: ReadonlyArray<CharacterStep>;
  readonly cursor: string | null;
  readonly pendingRequestId?: string;
}

export interface RunnerClock {
  sleep(milliseconds: number, signal?: AbortSignal): Promise<void>;
}

export interface RunCharacterOptions {
  readonly sdk: RawSdk;
  readonly decide: (context: CharacterDecisionContext) => Turn | Promise<Turn>;
  readonly maxSteps?: number;
  readonly expiresAt?: SimInstant;
  readonly cursor?: string;
  readonly signal?: AbortSignal;
  readonly createRequestId?: () => string;
  readonly clock?: RunnerClock;
}

export async function runCharacter(options: RunCharacterOptions): Promise<CharacterRunResult> {
  const steps: CharacterStep[] = [];
  let cursor = options.cursor ?? null;
  let pendingRequestId: string | undefined;
  let primaryFailure: unknown;
  try {
    const maxSteps = options.maxSteps ?? MAX_CHARACTER_STEPS;
    if (!Number.isInteger(maxSteps) || maxSteps < 1 || maxSteps > MAX_CHARACTER_STEPS) {
      throw new SdkError("invalid-input", `maxSteps must be an integer from 1 through ${MAX_CHARACTER_STEPS}`);
    }
    const result = await runLoop(options, steps, {
      maxSteps,
      get cursor() { return cursor; },
      set cursor(value: string | null) { cursor = value; },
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
        state.cursor = nextCursor(page, state.cursor);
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
      const settled = await waitForReceipt(options, requestId, submitted.receipt, state, clock);
      if ("status" in settled) return result(settled.status, steps, state);
      steps.push({ requestId, opportunity: current, receipt: settled.receipt });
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
  state: RunState,
  clock: RunnerClock,
): Promise<{ readonly receipt: CharacterStep["receipt"] } | { readonly status: "expired" | "run-ended" | "actor-dead" | "aborted" }> {
  let receipt = initial;
  while (!isTerminal(receipt.state)) {
    if (options.signal?.aborted) return { status: "aborted" };
    try {
      if (options.expiresAt !== undefined) {
        const observed = await options.sdk.observe({ signal: options.signal });
        if (observed.observation.run_end !== null) return { status: "run-ended" };
        if (!observed.observation["self"].alive) return { status: "actor-dead" };
        if (expiredAtObservation(observed, options.expiresAt)) return { status: "expired" };
      }
      const page = await options.sdk.events({ cursor: state.cursor ?? undefined, limit: wireLimits.MAX_EVENT_PAGE, signal: options.signal });
      state.cursor = nextCursor(page, state.cursor);
      receipt = (await options.sdk.getReceipt(requestId, { signal: options.signal })).receipt;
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
  if (!Number.isSafeInteger(minute) || minute > 0xffff_ffff) {
    throw new SdkError("malformed-response", "observation clock cannot be represented as SimInstant");
  }
  return compareInstant({ minute: minute as SimInstant["minute"], subminute_millis: 0 }, expiresAt) >= 0;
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

function nextCursor(page: EventView, previous: string | null): string | null {
  return page.cursor ?? previous;
}

function result(status: CharacterRunStatus, steps: CharacterStep[], state: RunState): CharacterRunResult {
  return {
    status,
    steps: [...steps],
    cursor: state.cursor,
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

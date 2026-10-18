import { describe, expect, test } from "bun:test";
import type { BridgeOperation, BridgePayload, Command, Observation, SessionOpportunity, Turn } from "../../src/raw/generated";
import { validateLifecycleEventWire, validateSimInstantWire, wireLimits } from "../../src/raw/generated";
import { RawSdk, type SdkTransport } from "../../src/raw/client";
import { SdkError } from "../../src/raw/errors";
import { runCharacter, type RunCharacterOptions, type RunnerClock } from "../../src/runner/character";

const release = "0".repeat(64);
const TEST_EXPIRY = validateSimInstantWire({ minute: 100, subminute_millis: 0 });

function identity(generation: number, position: string) {
  return { release, actor: 4, generation, position };
}

function opportunity(id: number, generation: number, minute: number): SessionOpportunity {
  return {
    id: id as never,
    actor: 4 as never,
    generation: generation as never,
    opened: { minute: minute as never, subminute_millis: 0 },
    cutoff: { minute: (minute + 1) as never, subminute_millis: 0 },
    revision: 1,
    category: null,
    encounter: null,
  };
}

function observation(minute: number): Observation {
  return {
    protocol: wireLimits.PROTOCOL_VERSION,
    run_end: null,
    time: { day: 0, minute_of_day: minute },
    self: { alive: true },
    opportunities: [],
  } as unknown as Observation;
}

function completedEvent(order: number, opportunityId: number) {
  return validateLifecycleEventWire({
    sequence: order,
    normalized_order: order,
    actor: 4,
    generation: 3,
    opportunity: opportunityId,
    at: { minute: 4, subminute_millis: 0 },
    outcome: { completed: {
      episode: 2,
      participants: [4],
      report: { act_failures: [] },
      evidence: {
        action: { wait: { minutes: 1 } },
        minutes: 1,
        encounters_won: 0,
        damage_taken: 0,
        remedies_used: 0,
        col: 0,
        xp: 0,
        loot: [],
        learned: [],
        events: [],
      },
    } },
  });
}

function payload<T extends BridgePayload>(value: unknown): T {
  return value as T;
}

class JourneyTransport implements SdkTransport {
  readonly requests: BridgeOperation[] = [];
  readonly commands: Command[] = [];
  closed = false;
  #observations = [
    payload<BridgePayload>({ observation: { identity: identity(3, "1"), observation: observation(0) } }),
    payload<BridgePayload>({ observation: { identity: identity(3, "2"), observation: observation(1) } }),
  ];
  #opportunities = [
    payload<BridgePayload>({ opportunities: { identity: identity(3, "1"), opportunities: [opportunity(10, 3, 0)] } }),
    payload<BridgePayload>({ opportunities: { identity: identity(3, "2"), opportunities: [opportunity(11, 3, 1)] } }),
  ];
  #submissions = 0;

  async request(operation: BridgeOperation): Promise<BridgePayload> {
    this.requests.push(operation);
    if ("observe" in operation) return this.#observations.shift()!;
    if ("opportunities" in operation) return this.#opportunities.shift()!;
    if ("submit-turn" in operation) {
      this.#submissions += 1;
      this.commands.push(operation["submit-turn"].command);
      if (this.#submissions === 1) throw new SdkError("expired-opportunity", "decision slot expired");
      return payload<BridgePayload>({ receipt: {
        identity: identity(3, "2"),
        receipt: { request_id: operation["submit-turn"].request_id, state: "received", position: null, reason: null, result: null },
      } });
    }
    if ("events" in operation) return payload<BridgePayload>({ events: { identity: identity(3, "2"), events: [{ id: "harbor:3:0", payload: { lifecycle: completedEvent(2, 11) } }], cursor: "cursor-2" } });
    if ("get-receipt" in operation) return payload<BridgePayload>({ receipt: {
      identity: identity(3, "2"),
      receipt: { request_id: operation["get-receipt"].request_id, state: "applied", normalized_order: 2, position: "3", reason: null, result: null },
    } });
    throw new Error("unexpected operation");
  }

  async close(): Promise<void> {
    this.closed = true;
  }
}

class EmptyTransport implements SdkTransport {
  readonly requests: BridgeOperation[] = [];
  closed = false;

  async request(operation: BridgeOperation): Promise<BridgePayload> {
    this.requests.push(operation);
    if ("observe" in operation) return payload<BridgePayload>({ observation: {
      identity: identity(3, "1"),
      observation: observation(0),
    } });
    if ("opportunities" in operation) return payload<BridgePayload>({ opportunities: { identity: identity(3, "1"), opportunities: [] } });
    if ("events" in operation) return payload<BridgePayload>({ events: { identity: identity(3, "1"), events: [], cursor: null } });
    throw new Error("unexpected operation");
  }

  async close(): Promise<void> {
    this.closed = true;
  }
}

class PositionRaceTransport implements SdkTransport {
  readonly requests: BridgeOperation[] = [];
  readonly commands: Command[] = [];
  closed = false;
  #observations = 0;
  #opportunities = 0;

  async request(operation: BridgeOperation): Promise<BridgePayload> {
    this.requests.push(operation);
    if ("observe" in operation) {
      this.#observations += 1;
      const position = this.#observations === 1 ? "1" : "2";
      return payload<BridgePayload>({ observation: { identity: { ...identity(3, position) }, observation: observation(this.#observations - 1) } });
    }
    if ("opportunities" in operation) {
      this.#opportunities += 1;
      const position = this.#opportunities === 1 ? "2" : "2";
      const id = this.#opportunities === 1 ? 10 : 11;
      const minute = this.#opportunities === 1 ? 0 : 1;
      return payload<BridgePayload>({ opportunities: { identity: { ...identity(3, position) }, opportunities: [opportunity(id, 3, minute)] } });
    }
    if ("submit-turn" in operation) {
      this.commands.push(operation["submit-turn"].command);
      return payload<BridgePayload>({ receipt: {
        identity: identity(3, "2"),
        receipt: { request_id: operation["submit-turn"].request_id, state: "received", position: null, reason: null, result: null },
      } });
    }
    if ("events" in operation) return payload<BridgePayload>({ events: { identity: identity(3, "2"), events: [{ id: "harbor:3:0", payload: { lifecycle: completedEvent(1, 11) } }], cursor: null } });
    if ("get-receipt" in operation) return payload<BridgePayload>({ receipt: {
      identity: identity(3, "2"),
      receipt: { request_id: operation["get-receipt"].request_id, state: "applied", normalized_order: 1, position: "3", reason: null, result: null },
    } });
    throw new Error("unexpected operation");
  }

  async close(): Promise<void> {
    this.closed = true;
  }
}

class AdmittedPastDeadlineTransport implements SdkTransport {
  readonly requests: BridgeOperation[] = [];
  closed = false;
  #observations = 0;
  #eventReads = 0;

  async request(operation: BridgeOperation): Promise<BridgePayload> {
    this.requests.push(operation);
    if ("observe" in operation) {
      this.#observations += 1;
      return payload<BridgePayload>({ observation: {
        identity: identity(3, this.#observations === 1 ? "1" : "2"),
        observation: observation(this.#observations === 1 ? 0 : 1),
      } });
    }
    if ("opportunities" in operation) return payload<BridgePayload>({ opportunities: {
      identity: identity(3, "1"),
      opportunities: [opportunity(12, 3, 0)],
    } });
    if ("submit-turn" in operation) return payload<BridgePayload>({ receipt: {
      identity: identity(3, "2"),
      receipt: { request_id: operation["submit-turn"].request_id, state: "accepted", normalized_order: 2, position: "2", reason: null, result: null },
    } });
    if ("get-receipt" in operation) {
      return payload<BridgePayload>({ receipt: {
        identity: identity(3, "2"),
        receipt: { request_id: operation["get-receipt"].request_id, state: "applied", normalized_order: 2, position: "2", reason: null, result: null },
      } });
    }
    if ("events" in operation) {
      this.#eventReads += 1;
      const events = this.#eventReads === 1
        ? []
        : [{ id: "harbor:2:0", payload: { lifecycle: completedEvent(2, 12) } }];
      return payload<BridgePayload>({ events: { identity: identity(3, "2"), events, cursor: null } });
    }
    throw new Error("unexpected operation");
  }

  async close(): Promise<void> {
    this.closed = true;
  }
}

describe("character_runner", () => {
  test("resume_never_replays_stale_choice", async () => {
    const transport = new JourneyTransport();
    const decisions: Array<{ minute: number; opportunity: number }> = [];
    let request = 0;
    const result = await runCharacter({
      sdk: new RawSdk({ transport, profile: "alice" }),
      maxSteps: 1,
      expiresAt: TEST_EXPIRY,
      createRequestId: () => `turn-${++request}`,
      decide: ({ observation: view, opportunity: slot }) => {
        decisions.push({ minute: view.time.minute_of_day, opportunity: Number(slot.id) });
        return { acts: [], action: { wait: { minutes: Number(slot.id) } } } as unknown as Turn;
      },
    });

    expect(result.status).toBe("max-steps");
    expect(result.steps).toHaveLength(1);
    expect(decisions).toEqual([{ minute: 0, opportunity: 10 }, { minute: 1, opportunity: 11 }]);
    expect(transport.commands).toHaveLength(2);
    expect((transport.commands[0]!.intent as { act: { opportunity: number } }).act.opportunity).toBe(10);
    expect((transport.commands[1]!.intent as { act: { opportunity: number } }).act.opportunity).toBe(11);
    expect(result.steps[0]!.requestId).toBe("turn-2");
    expect(result.steps[0]!.receipt.state).toBe("applied");
    expect(result.steps[0]!.completion.status).toBe("completed");
    expect(result.cursor).toBe("cursor-2");
    expect(transport.closed).toBe(true);
  });

  test("a position change between observation and opportunity forces a fresh decision", async () => {
    const transport = new PositionRaceTransport();
    const decisions: Array<{ minute: number; opportunity: number }> = [];
    const result = await runCharacter({
      sdk: new RawSdk({ transport, profile: "alice" }),
      maxSteps: 1,
      expiresAt: TEST_EXPIRY,
      createRequestId: () => "turn-fresh",
      decide: ({ observation: view, opportunity: slot }) => {
        decisions.push({ minute: view.time.minute_of_day, opportunity: Number(slot.id) });
        return { acts: [], action: { wait: { minutes: 1 } } } as unknown as Turn;
      },
    });

    expect(result.status).toBe("max-steps");
    expect(decisions).toEqual([{ minute: 1, opportunity: 11 }]);
    expect(transport.commands).toHaveLength(1);
    expect((transport.commands[0]!.intent as { act: { opportunity: number } }).act.opportunity).toBe(11);
    expect(transport.closed).toBe(true);
  });

  test("runner expiry stops waiting while an admitted action remains pending", async () => {
    const transport = new AdmittedPastDeadlineTransport();
    const result = await runCharacter({
      sdk: new RawSdk({ transport, profile: "alice" }),
      maxSteps: 1,
      expiresAt: { minute: 1 as never, subminute_millis: 0 },
      createRequestId: () => "turn-admitted",
      decide: () => ({ acts: [], action: { wait: { minutes: 1 } } } as unknown as Turn),
      clock: { sleep: async () => {} },
    });

    expect(result.status).toBe("expired");
    expect(result.steps).toHaveLength(0);
    expect(result.pendingRequestId).toBe("turn-admitted");
    expect(transport.requests.filter((request) => "submit-turn" in request)).toHaveLength(1);
    expect(transport.requests.filter((request) => "events" in request)).toHaveLength(1);
    expect(transport.requests.filter((request) => "observe" in request)).toHaveLength(2);
    expect(transport.closed).toBe(true);
  });

  test("abort during an idle wait returns without submitting a turn", async () => {
    const transport = new EmptyTransport();
    const abort = new AbortController();
    const clock: RunnerClock = {
      sleep: async (_milliseconds, signal) => {
        expect(signal).toBe(abort.signal);
        abort.abort("test stop");
        throw new SdkError("aborted", "test stop");
      },
    };
    const result = await runCharacter({
      sdk: new RawSdk({ transport, profile: "alice" }),
      decide: () => ({ acts: [], action: "explore" }),
      expiresAt: TEST_EXPIRY,
      signal: abort.signal,
      clock,
    });

    expect(result.status).toBe("aborted");
    expect(transport.requests.some((operation) => "submit-turn" in operation)).toBe(false);
    expect(transport.closed).toBe(true);
  });

  test("invalid step bounds close the owned SDK", async () => {
    const transport = new EmptyTransport();
    await expect(runCharacter({
      sdk: new RawSdk({ transport, profile: "alice" }),
      decide: () => ({ acts: [], action: "explore" }),
      expiresAt: TEST_EXPIRY,
      maxSteps: 17,
    })).rejects.toMatchObject({ category: "invalid-input" });
    expect(transport.closed).toBe(true);
  });

  test("missing simulation expiry fails before network access and closes the SDK", async () => {
    const transport = new EmptyTransport();
    const options = {
      sdk: new RawSdk({ transport, profile: "alice" }),
      decide: () => ({ acts: [], action: "explore" }),
    } as unknown as RunCharacterOptions;

    await expect(runCharacter(options)).rejects.toMatchObject({ category: "invalid-input" });
    expect(transport.requests).toEqual([]);
    expect(transport.closed).toBe(true);
  });
});

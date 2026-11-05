import { describe, test } from "node:test";
import { expect } from "expect";
import type { BridgeOperation, BridgePayload, Command } from "../../src/raw/generated";
import { validateLifecycleEventWire, validateSimInstantWire } from "../../src/raw/generated";
import { RawSdk, type SdkTransport } from "../../src/raw/client";
import { SdkError } from "../../src/raw/errors";

const identity = (generation = 3) => ({
  release: "0".repeat(64) as never,
  actor: 4 as never,
  generation: generation as never,
  position: "12",
});

class ScriptedTransport implements SdkTransport {
  readonly requests: BridgeOperation[] = [];
  readonly responses: BridgePayload[];
  closed = false;

  constructor(responses: BridgePayload[]) {
    this.responses = responses;
  }

  async request(operation: BridgeOperation): Promise<BridgePayload> {
    this.requests.push(operation);
    const response = this.responses.shift();
    if (response === undefined) throw new Error("scripted transport has no response");
    return response;
  }

  async close(): Promise<void> {
    this.closed = true;
  }
}

class UncertainRetryTransport implements SdkTransport {
  readonly requests: BridgeOperation[] = [];
  closed = false;
  #submissions = 0;

  async request(operation: BridgeOperation): Promise<BridgePayload> {
    this.requests.push(operation);
    if ("profile" in operation) return { profile: { identity: identity(), active: true } };
    if ("observe" in operation) return { observation: { identity: identity(4), now: { minute: 0 as never, subminute_millis: 0 }, observation: {} as never, opportunities: [] } };
    if ("submit-turn" in operation) {
      this.#submissions += 1;
      if (this.#submissions === 1) throw new SdkError("transport", "response was lost", { retryable: true });
      return { receipt: {
        identity: identity(4),
        receipt: { request_id: operation["submit-turn"].request_id, state: "received", position: null, reason: null, result: null },
      } };
    }
    if ("get-receipt" in operation) return { receipt: {
      identity: identity(5),
      receipt: { request_id: operation["get-receipt"].request_id, state: "received", position: null, reason: null, result: null },
    } };
    throw new Error("unexpected operation");
  }

  async close(): Promise<void> {
    this.closed = true;
  }
}

function command(generation = 3): Command {
  return {
    actor: 4 as never,
    generation: generation as never,
    not_before: { minute: 0 as never, subminute_millis: 0 },
    expires: null,
    intent: { act: { opportunity: 11, turn: { acts: [], action: "explore" } } },
  };
}

function lifecycleEvent(outcome: unknown) {
  return validateLifecycleEventWire({
    sequence: 7,
    normalized_order: 19,
    actor: 4,
    generation: 3,
    opportunity: 11,
    at: { minute: 4, subminute_millis: 0 },
    outcome,
  });
}

function appliedReceipt(requestId: string, normalizedOrder: number | null = 19) {
  return {
    request_id: requestId,
    state: "applied" as const,
    normalized_order: normalizedOrder,
    position: "31",
    reason: null,
    result: null,
  };
}

describe("raw_sdk", () => {
  test("join preserves admitted identity and requires an observation before acting", async () => {
    const transport = new ScriptedTransport([
      { join: { receipt: { admitted: { request_id: "join-1", identity: identity() } } } },
      { observation: { identity: identity(), now: { minute: 0 as never, subminute_millis: 0 }, observation: {} as never, opportunities: [] } },
      { receipt: { identity: identity(), receipt: appliedReceipt("turn-after-join") } },
    ]);
    const sdk = new RawSdk({ transport, profile: "alice" });

    const joined = await sdk.join({ requestId: "join-1" });

    expect(joined.receipt).toEqual({ admitted: { request_id: "join-1", identity: identity() } });
    await expect(sdk.submitTurn({ requestId: "turn-before-observe", command: command() }))
      .rejects.toMatchObject({ category: "stale-control" });
    await sdk.observe();
    const submitted = await sdk.submitTurn({ requestId: "turn-after-join", command: command() });
    expect(submitted.receipt.request_id).toBe("turn-after-join");
    expect(transport.requests).toEqual([
      { join: { profile: "alice", request_id: "join-1" } },
      { observe: { profile: "alice" } },
      { "submit-turn": { profile: "alice", request_id: "turn-after-join", command: command() } },
    ]);
  });

  test("join returns typed refusal without assigning an actor", async () => {
    const transport = new ScriptedTransport([
      { join: { receipt: { refused: { request_id: "join-used", reason: "profile-used" } } } },
    ]);
    const sdk = new RawSdk({ transport, profile: "alice" });

    await expect(sdk.join({ requestId: "join-used" })).resolves.toEqual({
      receipt: { refused: { request_id: "join-used", reason: "profile-used" } },
    });
  });

  test("request methods bind the configured profile and keep receipt identity nested", async () => {
    const transport = new ScriptedTransport([
      { profile: { identity: identity(), active: true } },
      { receipt: {
        identity: identity(),
        receipt: { request_id: "turn-1", state: "received", position: null, reason: null, result: null },
      } },
    ]);
    const sdk = new RawSdk({ transport, profile: "alice" });
    const profile = await sdk.getProfile();
    const receipt = await sdk.submitTurn({ requestId: "turn-1", command: command() });

    expect(Number(profile.identity.actor)).toBe(4);
    expect(receipt.receipt.request_id).toBe("turn-1");
    expect(transport.requests[0]).toEqual({ profile: { profile: "alice" } });
    expect(transport.requests[1]).toEqual({
      "submit-turn": { profile: "alice", request_id: "turn-1", command: command() },
    });
  });

  test("changed generation forces a fresh observation before the next act", async () => {
    const transport = new ScriptedTransport([
      { profile: { identity: identity(), active: true } },
      { opportunities: { identity: identity(4), opportunities: [] } },
    ]);
    const sdk = new RawSdk({ transport, profile: "alice" });
    await sdk.getProfile();

    await expect(sdk.opportunities()).rejects.toMatchObject({ category: "stale-control" });
    await expect(sdk.submitTurn({ requestId: "turn-2", command: command() })).rejects.toMatchObject({ category: "stale-control" });
    expect(transport.requests).toHaveLength(2);
  });

  test("an uncertain command can be retried byte-for-byte after control changes", async () => {
    const transport = new UncertainRetryTransport();
    const sdk = new RawSdk({ transport, profile: "alice" });
    const original = command();
    await sdk.getProfile();
    await expect(sdk.submitTurn({ requestId: "turn-uncertain", command: original })).rejects.toMatchObject({ category: "transport" });

    const changed: Command = {
      ...original,
      intent: { act: { opportunity: 11, turn: { acts: [], action: { wait: { minutes: 2 } } } } },
    };
    await expect(sdk.submitTurn({ requestId: "turn-uncertain", command: changed })).rejects.toMatchObject({ category: "conflict" });

    await sdk.observe();
    const retried = await sdk.submitTurn({ requestId: "turn-uncertain", command: original });
    expect(retried.receipt.request_id).toBe("turn-uncertain");
    const submissions = transport.requests.filter((operation) => "submit-turn" in operation);
    expect(submissions).toHaveLength(2);
    expect(submissions[0]).toEqual(submissions[1]);
    await expect(sdk.getReceipt("turn-uncertain")).resolves.toMatchObject({ identity: { generation: 5 } });
    await expect(sdk.submitTurn({ requestId: "turn-new", command: command(5) })).rejects.toMatchObject({ category: "stale-control" });
  });

  test("completion correlates lifecycle evidence by normalized order", async () => {
    const lifecycle = lifecycleEvent({ completed: {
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
      } });
    const transport = new ScriptedTransport([
      { receipt: { identity: identity(), receipt: {
        request_id: "turn-completed",
        state: "applied",
        normalized_order: 19,
        position: "31",
        reason: null,
        result: null,
      } } },
      { events: { identity: identity(), events: [{ id: "harbor:31:0", payload: { lifecycle } }], cursor: "harbor:31:0" as never } },
    ]);
    const sdk = new RawSdk({ transport, profile: "alice" });
    const result = await sdk.completed("turn-completed");
    expect(result.status).toBe("completed");
    if (result.status !== "completed") throw new Error("expected completed lifecycle evidence");
    expect(result.event.normalized_order).toBe(19);
    expect(result.evidence.action).toEqual({ wait: { minutes: 1 } });
    expect(result.receipt.request_id).toBe("turn-completed");
  });

  test("completion preserves admission refusal and does not expire an admitted action", async () => {
    const rejected = new ScriptedTransport([{ receipt: { identity: identity(), receipt: {
      request_id: "turn-rejected",
      state: "rejected",
      normalized_order: null,
      position: "31",
      reason: "control grant revoked",
      result: null,
    } } }]);
    const rejectedSdk = new RawSdk({ transport: rejected, profile: "alice" });
    const refused = await rejectedSdk.completed("turn-rejected");
    expect(refused.status).toBe("refused");
    if (refused.status !== "refused") throw new Error("expected admission refusal");
    expect(refused.reason).toEqual({ input: { reason: "control grant revoked" } });
    expect(refused.event).toBeUndefined();
    await rejectedSdk.close();

    const expired = new ScriptedTransport([{ receipt: { identity: identity(), receipt: {
      request_id: "turn-expired",
      state: "expired",
      normalized_order: null,
      position: "31",
      reason: "command deadline elapsed",
      result: null,
    } } }]);
    const expiredSdk = new RawSdk({ transport: expired, profile: "alice" });
    expect((await expiredSdk.completed("turn-expired")).status).toBe("expired");
    await expiredSdk.close();

    const admitted = new ScriptedTransport([
      { receipt: { identity: identity(), receipt: appliedReceipt("turn-admitted") } },
      { events: { identity: identity(), events: [], cursor: null } },
    ]);
    const admittedSdk = new RawSdk({ transport: admitted, profile: "alice" });
    const pending = await admittedSdk.completed("turn-admitted", {
      expiresAt: { minute: 0 as never, subminute_millis: 0 },
    });
    expect(pending.status).toBe("pending");
    expect(pending.afterSequence).toBe(0);
    await admittedSdk.close();
  });

  test("received-command expiry uses exact simulation time, including subminute boundaries", async () => {
    const run = async (now: number, subminuteMillis: number, expiresAt: number, expiresSubminuteMillis: number) => {
      const transport = new ScriptedTransport([
        { receipt: { identity: identity(), receipt: {
          request_id: "turn-pending",
          state: "received",
          normalized_order: null,
          position: null,
          reason: null,
          result: null,
        } } },
        { observation: {
          identity: identity(),
          now: validateSimInstantWire({ minute: now, subminute_millis: subminuteMillis }),
          observation: { time: { day: 0, minute_of_day: 1_080 } } as never,
          opportunities: [],
        } },
      ]);
      const sdk = new RawSdk({ transport, profile: "alice" });
      const result = await sdk.completed("turn-pending", {
        expiresAt: validateSimInstantWire({ minute: expiresAt, subminute_millis: expiresSubminuteMillis }),
      });
      await sdk.close();
      return result.status;
    };

    await expect(run(0, 0, 5, 0)).resolves.toBe("pending");
    await expect(run(5, 250, 5, 250)).resolves.toBe("expired");
    await expect(run(5, 250, 5, 251)).resolves.toBe("pending");
  });

  test("completion reports immediate refusal and interruption evidence", async () => {
    const cases = [
      { outcome: { immediate: { episode: null, report: { act_failures: [] } } }, status: "immediate" },
      { outcome: { refused: { reason: "superseded" } }, status: "refused" },
      { outcome: { interrupted: { episode: 2, participants: [4], report: { act_failures: [] }, reason: "death" } }, status: "interrupted" },
    ] as const;
    for (const [index, item] of cases.entries()) {
      const transport = new ScriptedTransport([
        { receipt: { identity: identity(), receipt: appliedReceipt(`turn-terminal-${index}`) } },
        { events: { identity: identity(), events: [{ id: `harbor:31:${index}`, payload: { lifecycle: lifecycleEvent(item.outcome) } }], cursor: `harbor:31:${index}` as never } },
      ]);
      const sdk = new RawSdk({ transport, profile: "alice" });
      const result = await sdk.completed(`turn-terminal-${index}`);
      expect(result.status).toBe(item.status);
      if (item.status === "immediate" && result.status === "immediate") {
        expect(result.report).toEqual({ act_failures: [] });
      } else if (item.status === "refused" && result.status === "refused") {
        expect(result.reason).toBe("superseded");
      } else if (item.status === "interrupted" && result.status === "interrupted") {
        expect(result.reason).toBe("death");
      }
      await sdk.close();
    }
  });

  test("completion returns bounded offline history gaps", async () => {
    class UnavailableHistoryTransport extends ScriptedTransport {
      async lifecycleHistory(after: number) {
        return { status: "history-unavailable" as const, after, oldestSequence: 8 };
      }
    }
    const transport = new UnavailableHistoryTransport([
      { receipt: { identity: identity(), receipt: appliedReceipt("turn-old") } },
    ]);
    const sdk = new RawSdk({ transport, profile: "alice" });
    const result = await sdk.completed("turn-old", { afterSequence: 4 });
    expect(result).toMatchObject({ status: "history-unavailable", after: 4, oldestSequence: 8 });
    await sdk.close();
  });

  test("client close is idempotent and stops future operations", async () => {
    const transport = new ScriptedTransport([]);
    const sdk = new RawSdk({ transport, profile: "alice" });
    await sdk.close();
    await sdk.close();
    await expect(sdk.getProfile()).rejects.toBeInstanceOf(SdkError);
    expect(transport.closed).toBe(true);
  });

  test("standing plan submissions reject fields discarded by Rust serde reserialization", async () => {
    const transport = new ScriptedTransport([]);
    const sdk = new RawSdk({ transport, profile: "alice" });
    const plan = {
      mode: "authorized-autonomy",
      allowed_activities: [],
      destinations: [],
      allowed_acts: [],
      spending_limit: 0,
      resources: [],
      expires: { minute: 10, subminute_millis: 0 },
      commitments: [],
      combat: {
        potion_below: 300,
        retreat_below: 200,
        tavern_talk: 1,
        share: "open",
        fights: "habit",
        encounters: "avoid-stronger",
        lodging: "bunk",
      },
      fallback: "explore",
    };
    const makeCommand = (value: unknown) => ({
      actor: 4,
      generation: 3,
      not_before: { minute: 0, subminute_millis: 0 },
      expires: null,
      intent: { "set-plan": { plan: value } },
    }) as unknown as Command;

    await expect(sdk.setStandingPlan({
      requestId: "bad-plan",
      command: makeCommand({ ...plan, unknown_plan_field: true }),
    })).rejects.toMatchObject({ category: "invalid-input" });
    await expect(sdk.setStandingPlan({
      requestId: "bad-combat",
      command: makeCommand({
        ...plan,
        combat: { ...plan.combat, unknown_combat_field: true },
      }),
    })).rejects.toMatchObject({ category: "invalid-input" });
    expect(transport.requests).toEqual([]);
  });
});

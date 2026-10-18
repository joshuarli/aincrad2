import { describe, expect, test } from "bun:test";
import type { BridgeOperation, BridgePayload, Command } from "../../src/raw/generated";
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
    if ("observe" in operation) return { observation: { identity: identity(4), observation: {} as never } };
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

describe("raw_sdk", () => {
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

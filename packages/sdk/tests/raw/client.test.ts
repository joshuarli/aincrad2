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

  test("client close is idempotent and stops future operations", async () => {
    const transport = new ScriptedTransport([]);
    const sdk = new RawSdk({ transport, profile: "alice" });
    await sdk.close();
    await sdk.close();
    await expect(sdk.getProfile()).rejects.toBeInstanceOf(SdkError);
    expect(transport.closed).toBe(true);
  });
});

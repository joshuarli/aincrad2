import { describe, test } from "node:test";
import { expect } from "expect";
import type { BridgeOperation, BridgePayload, Command } from "../../src/raw/generated";
import { wireLimits } from "../../src/raw/generated";
import { RawSdk, type SdkTransport } from "../../src/raw/client";
import { SdkError } from "../../src/raw/errors";

const identity = (generation = 3) => ({
  release: "0".repeat(64) as never,
  actor: 4 as never,
  generation: generation as never,
  position: "12",
});

function command(generation = 3): Command {
  return {
    actor: 4 as never,
    generation: generation as never,
    not_before: { minute: 0 as never, subminute_millis: 0 },
    expires: null,
    intent: { act: { opportunity: 11, turn: { acts: [], action: "explore" } } },
  };
}

class BoundedUncertainTransport implements SdkTransport {
  readonly requests: BridgeOperation[] = [];
  readonly attempts = new Map<string, number>();

  async request(operation: BridgeOperation): Promise<BridgePayload> {
    this.requests.push(operation);
    if ("profile" in operation) return { profile: { identity: identity(), active: true } };
    if ("observe" in operation) return { observation: { identity: identity(4), now: { minute: 0 as never, subminute_millis: 0 }, observation: {} as never, opportunities: [] } };
    if ("submit-turn" in operation) {
      const requestId = operation["submit-turn"].request_id;
      const attempts = (this.attempts.get(requestId) ?? 0) + 1;
      this.attempts.set(requestId, attempts);
      if (requestId === "definitive") throw new SdkError("invalid-input", "rejected command");
      if (requestId === "pending-0" && attempts === 2) return { receipt: {
        identity: identity(4),
        receipt: { request_id: requestId, state: "received", position: null, reason: null, result: null },
      } };
      throw new SdkError("transport", "response was lost", { retryable: true });
    }
    throw new Error("unexpected operation");
  }

  async close(): Promise<void> {}
}

describe("raw_sdk_retry_cache", () => {
  test("uncertain commands are bounded while definitive failures release entries", async () => {
    const transport = new BoundedUncertainTransport();
    const sdk = new RawSdk({ transport, profile: "alice" });
    await sdk.getProfile();
    const commandValue = command();
    await expect(sdk.submitTurn({ requestId: "definitive", command: commandValue })).rejects.toMatchObject({ category: "invalid-input" });
    await expect(sdk.submitTurn({ requestId: "definitive", command: commandValue })).rejects.toMatchObject({ category: "invalid-input" });

    for (let index = 0; index < wireLimits.MAX_PENDING; index += 1) {
      await expect(sdk.submitTurn({ requestId: `pending-${index}`, command: commandValue })).rejects.toMatchObject({ category: "transport" });
    }
    const callsAtCapacity = transport.requests.length;
    await expect(sdk.submitTurn({ requestId: "overflow", command: commandValue })).rejects.toMatchObject({ category: "busy" });
    expect(transport.requests).toHaveLength(callsAtCapacity);

    await expect(sdk.submitTurn({ requestId: "pending-0", command: commandValue })).resolves.toMatchObject({ receipt: { request_id: "pending-0" } });
    await expect(sdk.submitTurn({ requestId: "new-decision", command: commandValue })).rejects.toMatchObject({ category: "stale-control" });
    await sdk.observe();
    await expect(sdk.submitTurn({ requestId: "overflow", command: command(4) })).rejects.toMatchObject({ category: "transport" });
    await sdk.close();
  });
});

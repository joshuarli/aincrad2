import { describe, test } from "node:test";
import { expect } from "expect";
import {
  validateBridgePayloadWire,
  validateBridgeRequestWire,
  validateBridgeResponseWire,
} from "../../src/raw/generated";

import { readFile } from "node:fs/promises";

const fixturePath = (name: string) => new URL(`../../../../tests/conformance/${name}`, import.meta.url);

async function fixture(name: string): Promise<unknown> {
  return JSON.parse(await readFile(fixturePath(name), "utf8"));
}

function expectWire(validated: unknown, source: unknown): void {
  expect(validated).toEqual(source);
}

describe("bridge_protocol_parity", () => {
  test("Rust bridge request and response fixtures preserve native Result tags", async () => {
    const request = await fixture("bridge-request.json");
    expectWire(validateBridgeRequestWire(request), request);

    const response = await fixture("bridge-response.json");
    expectWire(validateBridgeResponseWire(response), response);
  });

  test("bridge opportunity payload uses the session opportunity alias", () => {
    const opportunity = {
      id: 11,
      actor: 4,
      generation: 3,
      opened: { minute: 90, subminute_millis: 100 },
      cutoff: { minute: 91, subminute_millis: 0 },
      revision: 2,
      category: null,
      encounter: null,
    };
    const payload = {
      opportunities: {
        identity: {
          release: "0".repeat(64),
          actor: 4,
          generation: 3,
          position: "12",
        },
        opportunities: [opportunity],
      },
    };

    expectWire(validateBridgePayloadWire(payload), payload);
  });

  test("bridge opportunities reject storylet offers in the session slot", () => {
    const payload = {
      opportunities: {
        identity: {
          release: "0".repeat(64),
          actor: 4,
          generation: 3,
          position: "12",
        },
        opportunities: [{ storylet: 8, description: "offer", cast: [4], act: "leave-party" }],
      },
    };

    expect(() => validateBridgePayloadWire(payload)).toThrow();
  });
});

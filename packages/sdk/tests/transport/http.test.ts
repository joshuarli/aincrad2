import { describe, test } from "node:test";
import { expect } from "expect";
import { HttpTransport, type Fetcher, type RetryClock } from "../../src/transport/http";
import { validateCommandWire, validateGatewayEnvelopeWire, wireLimits, type BridgeOperation, type Command } from "../../src/raw/generated";
import { SdkError } from "../../src/raw/errors";

const realm = "harbor";
const profile = "alice";
const actor = 4;
const generation = 3;
const release = "0".repeat(64);

function command(): Command {
  return validateCommandWire({
    actor,
    generation,
    not_before: { minute: 0, subminute_millis: 0 },
    expires: null,
    intent: { act: { opportunity: 11, turn: { acts: [], action: "explore" } } },
  });
}

function receiptPayload() {
  return {
    receipt: {
      identity: { release, actor, generation, position: "12" },
      receipt: { request_id: "turn-1", state: "received", position: null, reason: null, result: null },
    },
  };
}

function gatewayResponse(result: unknown, status = 200, responseRealm: string | null | undefined = realm): Response {
  return new Response(JSON.stringify({
    protocol: wireLimits.PROTOCOL_VERSION,
    ...(responseRealm === undefined ? {} : { realm: responseRealm }),
    result,
  }), { status, headers: { "Content-Type": "application/json" } });
}

function expectWire(actual: unknown, expected: unknown): void {
  expect(actual).toEqual(expected);
}

function testClock(): { clock: RetryClock; sleeps: number[]; fireTimers(): void } {
  let now = 0;
  const sleeps: number[] = [];
  const timers = new Set<() => void>();
  return {
    sleeps,
    fireTimers() {
      for (const timer of [...timers]) timer();
      timers.clear();
    },
    clock: {
      now: () => now,
      sleep: async (milliseconds, signal) => {
        if (signal?.aborted) throw new DOMException("Aborted", "AbortError");
        sleeps.push(milliseconds);
        now += milliseconds;
      },
      schedule: (_milliseconds, callback) => {
        const timer = () => callback();
        timers.add(timer);
        return () => timers.delete(timer);
      },
    },
  };
}

function transport(fetch: Fetcher, retryClock = testClock().clock): HttpTransport {
  return new HttpTransport({ baseUrl: "http://127.0.0.1:4090", realm, profile, fetch, retryClock });
}

describe("http_transport", () => {
  test("read paths decode Rust payloads and preserve opaque event cursors", async () => {
    const calls: Array<{ url: URL; init: RequestInit }> = [];
    const http = transport(async (input, init = {}) => {
      calls.push({ url: new URL(input.toString()), init });
      return gatewayResponse({ ok: { events: {
        identity: { release, actor, generation, position: "12" },
        events: [],
        cursor: "opaque:cursor/7",
      } } });
    });
    const operation: BridgeOperation = {
      events: { profile, cursor: "opaque:cursor/7", limit: 12 },
    };

    const payload = await http.request(operation);

    expectWire(payload, { events: {
      identity: { release, actor, generation, position: "12" },
      events: [],
      cursor: "opaque:cursor/7",
    } });
    expect(calls[0]!.url.pathname).toBe(`/v1/realms/${realm}/profiles/${profile}/events`);
    expect(calls[0]!.url.searchParams.get("cursor")).toBe("opaque:cursor/7");
    expect(calls[0]!.url.searchParams.get("limit")).toBe("12");
  });

  test("profile join retries the same HTTP admission request", async () => {
    const attempts: Array<{ url: URL; body: BodyInit | null | undefined; headers: Headers }> = [];
    const clock = testClock();
    let count = 0;
    const http = transport(async (input, init = {}) => {
      attempts.push({ url: new URL(input.toString()), body: init.body, headers: new Headers(init.headers) });
      count += 1;
      if (count === 1) return gatewayResponse({ err: { category: "busy", message: "capacity is full" } }, 503);
      return gatewayResponse({ ok: { join: { receipt: { admitted: {
        request_id: "join-1",
        identity: { release, actor, generation, position: "12" },
      } } } } });
    }, clock.clock);

    const payload = await http.request({ join: { profile, request_id: "join-1" } });
    const body = JSON.stringify({ protocol: wireLimits.PROTOCOL_VERSION });

    expectWire(payload, { join: { receipt: { admitted: {
      request_id: "join-1",
      identity: { release, actor, generation, position: "12" },
    } } } });
    expect(attempts).toHaveLength(2);
    expect(attempts.every((attempt) => attempt.url.pathname === `/v1/realms/${realm}/profiles/${profile}/join`)).toBe(true);
    expect(attempts.map((attempt) => attempt.headers.get("Idempotency-Key"))).toEqual(["join-1", "join-1"]);
    expect(attempts.map((attempt) => attempt.body)).toEqual([body, body]);
    expect(attempts.every((attempt) => attempt.headers.get("Content-Type") === "application/json")).toBe(true);
    expect(clock.sleeps).toEqual([50]);
  });

  test("join refusal remains a typed receipt in a successful response", async () => {
    const http = transport(async () => gatewayResponse({ ok: { join: { receipt: {
      refused: { request_id: "join-capacity", reason: "capacity" },
    } } } }));

    const payload = await http.request({ join: { profile, request_id: "join-capacity" } });

    expectWire(payload, { join: { receipt: {
      refused: { request_id: "join-capacity", reason: "capacity" },
    } } });
  });

  test("command retries reuse the exact request id and serialized body", async () => {
    const attempts: Array<{ url: URL; body: BodyInit | null | undefined; headers: Headers }> = [];
    const clock = testClock();
    let count = 0;
    const http = transport(async (input, init = {}) => {
      attempts.push({ url: new URL(input.toString()), body: init.body, headers: new Headers(init.headers) });
      count += 1;
      if (count < 3) {
        return gatewayResponse({ err: { category: "busy", message: "capacity is full" } }, 503);
      }
      return gatewayResponse({ ok: receiptPayload() });
    }, clock.clock);
    const turn = command();
    const operation: BridgeOperation = { "submit-turn": { profile, request_id: "same-request", command: turn } };

    const payload = await http.request(operation);
    const encoded = JSON.stringify({ protocol: wireLimits.PROTOCOL_VERSION, command: turn });

    expectWire(payload, receiptPayload());
    expect(attempts).toHaveLength(3);
    expect(attempts.map((attempt) => attempt.headers.get("Idempotency-Key"))).toEqual([
      "same-request", "same-request", "same-request",
    ]);
    expect(attempts.map((attempt) => attempt.body)).toEqual([encoded, encoded, encoded]);
    expect(attempts.every((attempt) => attempt.url.pathname === `/v1/realms/${realm}/profiles/${profile}/commands`)).toBe(true);
    expect(clock.sleeps).toEqual([50, 100]);
  });

  test("direct HTTP submissions reject nested fields Rust discards", async () => {
    let attempts = 0;
    const http = transport(async () => {
      attempts += 1;
      return gatewayResponse({ ok: receiptPayload() });
    });
    const command = {
      actor,
      generation,
      not_before: { minute: 0, subminute_millis: 0 },
      expires: null,
      intent: {
        "set-plan": {
          plan: {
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
              future_field: true,
            },
            fallback: "explore",
          },
        },
      },
    } as unknown as Command;

    await expect(http.request({
      "set-standing-plan": { profile, request_id: "unknown-field", command },
    })).rejects.toMatchObject({ category: "invalid-input" });
    expect(attempts).toBe(0);
  });

  test("stale opportunities do not retry an idempotent command", async () => {
    let attempts = 0;
    const http = transport(async () => {
      attempts += 1;
      return gatewayResponse({ err: { category: "expired-opportunity", message: "observe again" } }, 409);
    });

    await expect(http.request({ "submit-turn": { profile, request_id: "stale-turn", command: command() } }))
      .rejects.toMatchObject({ category: "expired-opportunity", retryable: false });
    expect(attempts).toBe(1);
  });

  test("protocol and realm mismatches are typed failures", async () => {
    const wrongVersion = transport(async () => new Response(JSON.stringify({ protocol: 1, realm, result: { ok: receiptPayload() } })));
    await expect(wrongVersion.request({ profile: { profile } })).rejects.toMatchObject({ category: "incompatible-version" });

    const wrongRealm = transport(async () => gatewayResponse({ ok: { profile: { identity: { release, actor, generation, position: "12" }, active: true } } }, 200, "other"));
    await expect(wrongRealm.request({ profile: { profile } })).rejects.toMatchObject({ category: "internal" });
  });

  test("generated gateway envelope accepts serde's omitted and null error realms", async () => {
    const http = transport(async () => gatewayResponse({ err: { category: "missing-profile", message: "profile does not exist" } }, 404, undefined));
    await expect(http.request({ profile: { profile } })).rejects.toMatchObject({ category: "missing-profile", status: 404 });
    const nullRealm = transport(async () => gatewayResponse({ err: { category: "missing-profile", message: "profile does not exist" } }, 404, null));
    await expect(nullRealm.request({ profile: { profile } })).rejects.toMatchObject({ category: "missing-profile", status: 404 });
    expect(validateGatewayEnvelopeWire({
      protocol: wireLimits.PROTOCOL_VERSION,
      realm: null,
      result: { err: { category: "missing-profile", message: "profile does not exist" } },
    }).realm).toBeNull();
  });

  test("direct transport calls reject event limits outside the Rust bound", async () => {
    let attempts = 0;
    const http = transport(async () => {
      attempts += 1;
      return gatewayResponse({ ok: receiptPayload() });
    });

    await expect(http.request({ events: { profile, cursor: null, limit: wireLimits.MAX_EVENT_PAGE + 1 } }))
      .rejects.toMatchObject({ category: "invalid-input" });
    expect(attempts).toBe(0);
  });

  test("response frames over the Rust bridge limit are rejected before parsing", async () => {
    const oversized = transport(async () => new Response(new Uint8Array(wireLimits.MAX_BRIDGE_FRAME_BYTES + 1)));
    await expect(oversized.request({ profile: { profile } })).rejects.toMatchObject({
      category: "malformed-response",
      status: 200,
    });
  });

  test("close cancels an in-flight request and releases the transport", async () => {
    let markEntered: () => void = () => {};
    const entered = new Promise<void>((resolve) => { markEntered = resolve; });
    const http = transport((_input, init = {}) => new Promise<Response>((_resolve, reject) => {
      markEntered();
      init.signal?.addEventListener("abort", () => reject(new DOMException("Aborted", "AbortError")), { once: true });
    }));
    const pending = http.request({ profile: { profile } });
    await entered;
    await http.close();

    await expect(pending).rejects.toBeInstanceOf(SdkError);
    await expect(http.request({ profile: { profile } })).rejects.toMatchObject({ category: "transport" });
  });

  test("command retry deadline aborts both a pending fetch and a pending response body", async () => {
    const fetchClock = testClock();
    let fetchEntered: () => void = () => {};
    const fetchStarted = new Promise<void>((resolve) => { fetchEntered = resolve; });
    const pendingFetch = transport((_input, init = {}) => new Promise<Response>((_resolve, reject) => {
      fetchEntered();
      init.signal?.addEventListener("abort", () => reject(new DOMException("Aborted", "AbortError")), { once: true });
    }), fetchClock.clock);
    const fetchRequest = pendingFetch.request({ "submit-turn": { profile, request_id: "fetch-timeout", command: command() } });
    await fetchStarted;
    fetchClock.fireTimers();
    await expect(fetchRequest).rejects.toMatchObject({ category: "transport", retryable: true });

    const bodyClock = testClock();
    let bodyEntered: () => void = () => {};
    const bodyStarted = new Promise<void>((resolve) => { bodyEntered = resolve; });
    const pendingBody = transport(async (_input, init = {}) => new Response(new ReadableStream<Uint8Array>({
      start() { bodyEntered(); },
    })), bodyClock.clock);
    const bodyRequest = pendingBody.request({ "submit-turn": { profile, request_id: "body-timeout", command: command() } });
    await bodyStarted;
    bodyClock.fireTimers();
    await expect(bodyRequest).rejects.toMatchObject({ category: "transport", retryable: true });
  });
});

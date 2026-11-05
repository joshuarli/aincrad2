import { describe, test } from "node:test";
import { expect } from "expect";
import * as generated from "../../src/raw/generated";
import {
  normalizeCommandForRust,
  validateActionWire,
  validateActWire,
  validateAnswersWire,
  validateArmorStatusWire,
  validateCounterQuoteWire,
  validateDigestWire,
  validateGenderWire,
  validateImpressionWire,
  validateIncidentWire,
  validateInputOutcomeWire,
  validateIntentionStatusWire,
  validateLarderStatusWire,
  validateMakingStatusWire,
  validateNerveStatusWire,
  validatePermilleWire,
  validatePerceivedPlayerWire,
  validatePresumedWire,
  validateProposalWire,
  validateRegistryStatusWire,
  validateRomanceStatusWire,
  validateRouteStatusWire,
  validateSimInstantWire,
  validateSignedWire,
  validateTurnWire,
  validateCommandWire,
  type Command,
} from "../../src/raw/generated";

import { readFile } from "node:fs/promises";

const fixturePath = (name: string) => new URL(`../../../../tests/conformance/${name}`, import.meta.url);

async function fixture(name: string): Promise<unknown> {
  return JSON.parse(await readFile(fixturePath(name), "utf8"));
}

function object(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new TypeError("fixture value is not an object");
  }
  return value as Record<string, unknown>;
}

function expectWire(validated: unknown, source: unknown): void {
  expect(validated).toEqual(source);
}

describe("protocol_parity", () => {
  test("every generated enum variant round-trips through Rust serde and TypeScript", async () => {
    const corpus = object(await fixture("sdk-enum-variants.json"));
    for (const definition of corpus["enums"] as unknown[]) {
      const item = object(definition);
      const name = item["name"] as string;
      const validator = (generated as Record<string, unknown>)[`validate${name}Wire`];
      expect(typeof validator).toBe("function");
      for (const variant of item["variants"] as unknown[]) {
        const witness = object(variant);
        const wire = witness["wire"];
        expect((validator as (value: unknown) => unknown)(wire)).toEqual(wire);
        const serialized = witness["serialized"];
        expect(serialized).toBeDefined();
        expect((validator as (value: unknown) => unknown)(serialized)).toEqual(serialized);
      }
    }
  });

  test("Rust Turn fixtures retain their externally tagged shapes", async () => {
    for (const name of ["turn.json", "battle-move.json", "tell-incident.json", "meal.json", "apprenticeship.json", "counter.json", "bar.json"]) {
      const value = await fixture(name);
      expectWire(validateTurnWire(value), value);
    }
  });

  test("Rust observation components retain enums, defaults and bounded collections", async () => {
    const incidents = await fixture("incidents.json");
    expect(Array.isArray(incidents)).toBe(true);
    for (const item of incidents as unknown[]) expectWire(validateIncidentWire(item), item);

    const impressions = await fixture("impressions.json");
    expect(Array.isArray(impressions)).toBe(true);
    for (const item of impressions as unknown[]) expectWire(validateImpressionWire(item), item);

    const routes = await fixture("routes.json");
    expect(Array.isArray(routes)).toBe(true);
    for (const item of routes as unknown[]) expectWire(validateRouteStatusWire(item), item);

    const nerve = await fixture("nerve-status.json");
    expectWire(validateNerveStatusWire(nerve), nerve);

    const larderStatus = await fixture("larder-status.json");
    expectWire(validateLarderStatusWire(larderStatus), larderStatus);

    const armor = await fixture("armor-status.json");
    expectWire(validateArmorStatusWire(armor), armor);

    const larder = await fixture("larder.json");
    expectWire(validateLarderStatusWire(larder), larder);

    const garden = object(await fixture("garden.json"));
    expectWire(validateTurnWire(garden["turn"]), garden["turn"]);
    expectWire(validateMakingStatusWire(garden["making"]), garden["making"]);

    const patronage = object(await fixture("patronage.json"));
    expectWire(validateTurnWire(patronage["turn"]), patronage["turn"]);
    expectWire(validateRegistryStatusWire(patronage["registry"]), patronage["registry"]);
  });

  test("Rust relationship and mind fixtures retain their tagged variants", async () => {
    const relationships = object(await fixture("relationships.json"));
    const genders = relationships["genders"] as unknown[];
    for (const gender of genders) expectWire(validateGenderWire(gender), gender);
    expectWire(validatePerceivedPlayerWire(relationships["present"]), relationships["present"]);

    const identity = object(relationships["own_identity"]);
    expectWire(validateRomanceStatusWire(identity["romance"]), identity["romance"]);
    for (const proposal of relationships["proposals"] as unknown[]) expectWire(validateProposalWire(proposal), proposal);
    for (const action of relationships["actions"] as unknown[]) expectWire(validateActionWire(action), action);
    for (const act of relationships["acts"] as unknown[]) expectWire(validateActWire(act), act);

    const minds = object(await fixture("minds.json"));
    for (const presumed of minds["presumed"] as unknown[]) expectWire(validatePresumedWire(presumed), presumed);
    expectWire(validateAnswersWire(minds["answers"]), minds["answers"]);
  });

  test("wire validation preserves omission and Rust command normalization applies serde defaults", async () => {
    const source = object(structuredClone(await fixture("turn.json")) as unknown);
    const acts = source["acts"] as unknown[];
    const tell = object(acts[1]);
    const facts = object(tell["tell"])["facts"] as unknown[];
    const fact = object(facts[0]);
    delete fact["cite_source"];
    delete fact["value"];
    const validated = object(validateTurnWire(source));
    const validatedActs = validated["acts"] as unknown[];
    const validatedTell = object(object(validatedActs[1])["tell"]);
    const validatedFact = object((validatedTell["facts"] as unknown[])[0]);
    expect(Object.hasOwn(validatedFact, "cite_source")).toBe(false);

    const commandDefaults = object(await fixture("command-defaults.json"));
    expect(normalizeCommandForRust(commandDefaults["input"])).toEqual(commandDefaults["normalized"] as Command);

    const olderQuote = {
      keeper: 3,
      kind: "stall",
      servings: [{ kind: 9, grade: 2, qty: 1, price: 4 }],
      places: 6,
    };
    expect(validateCounterQuoteWire(olderQuote) as unknown).toBe(olderQuote);
    expect(Object.hasOwn(olderQuote.servings[0]!, "mixed")).toBe(false);
    expect(Object.hasOwn(olderQuote, "rumours")).toBe(false);
  });

  test("custom serde codecs keep Rust-checked boundary values", async () => {
    const digest = await fixture("digest.json");
    expect(validateDigestWire(digest) as unknown).toBe(digest);

    const permille = await fixture("permille.json");
    for (const value of permille as number[]) expect(validatePermilleWire(value) as unknown).toBe(value);

    const signed = await fixture("signed.json");
    for (const value of signed as number[]) expect(validateSignedWire(value) as unknown).toBe(value);

    const instant = await fixture("sim-instant.json");
    expectWire(validateSimInstantWire(instant), instant);

    const outcome = await fixture("input-outcome.json");
    expectWire(validateInputOutcomeWire(outcome), outcome);
  });

  test("command ingress rejects fields Rust would discard during reserialization", async () => {
    const fixtureTurn = object(await fixture("turn.json"));
    const policy = object(object(object((fixtureTurn["acts"] as unknown[])[2])["set-policy"])["policy"]);
    const plan = {
      mode: "authorized-autonomy",
      allowed_activities: [],
      destinations: [],
      allowed_acts: [],
      spending_limit: 0,
      resources: [],
      expires: { minute: 10, subminute_millis: 0 },
      commitments: [],
      combat: policy,
      fallback: "explore",
    };
    const submission = (value: unknown) => ({
      actor: 3,
      generation: 1,
      not_before: { minute: 10, subminute_millis: 0 },
      expires: null,
      intent: { "set-plan": { plan: value } },
    });

    expect(() => validateCommandWire(submission({ ...plan, unknown_plan_field: true }))).toThrow();
    expect(() => validateCommandWire(submission({
      ...plan,
      combat: { ...(policy as Record<string, unknown>), unknown_combat_field: true },
    }))).toThrow();
  });

  test("wire validation rejects values Rust serde rejects", async () => {
    expect(() => validatePermilleWire(-1)).toThrow();
    expect(() => validatePermilleWire(1001)).toThrow();
    expect(() => validatePermilleWire(1.5)).toThrow();
    expect(() => validateSignedWire(-1001)).toThrow();
    expect(() => validateSignedWire(1001)).toThrow();
    expect(() => validateDigestWire("A".repeat(64))).toThrow();

    const instant = object(await fixture("sim-instant.json"));
    expect(() => validateSimInstantWire({ ...instant, subminute_millis: 60_000 })).toThrow();
    expectWire(validateSimInstantWire({ ...instant, external_extension: true }), { ...instant, external_extension: true });

    const outcome = object(await fixture("input-outcome.json"));
    expect(() => validateInputOutcomeWire({ ...outcome, result: { Err: "revoked" } })).toThrow();

    const turn = object(await fixture("turn.json"));
    expect(() => validateTurnWire({ ...turn, extra: true })).toThrow();
    expect(() => validateTurnWire({ acts: [] })).toThrow();
    expect(() => validateActionWire({ "unknown-variant": {} })).toThrow();

    const battleMove = object(structuredClone(await fixture("battle-move.json")) as unknown);
    const move = object(object(battleMove["action"])["battle-move"]);
    delete move["instance"];
    expect(() => validateTurnWire(battleMove)).toThrow();

    const nerve = object(await fixture("nerve-status.json"));
    expectWire(validateNerveStatusWire({ ...nerve, external_extension: true }), { ...nerve, external_extension: true });

    const garden = object(await fixture("garden.json"));
    const making = object(garden["making"]);
    expect(() => validateMakingStatusWire({ ...making, stocks: [0, 0, 0, 0] })).toThrow();

    expect(() => validateIntentionStatusWire({
      goal: 1,
      method: 1,
      step: 0,
      steps: Array(9).fill(null),
      last_step_at: 0,
      assumptions: [],
      utility: 0,
      started: 0,
      protected_until: 0,
      failures: 0,
      reasons: [],
    })).toThrow();
  });
});

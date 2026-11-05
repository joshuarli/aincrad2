import { describe, test } from "node:test";
import { expect } from "expect";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { BeliefStatus, Incident, Observation, PlayerId, Turn } from "../../src/raw/generated";
import {
  acceptRaidInvitation,
  answerProposal,
  buyFromVisibleVendor,
  chooseBattleMove,
  chooseSurvivalAction,
  chooseUncertainRoute,
  craftKnownRecipe,
  lookupBelief,
  lookupIncident,
  navigateKnownMap,
  sellToVisibleVendor,
  tellHeldFact,
} from "../../src/bot";
import {
  validateBattleRequestWire,
  validateBeliefStatusWire,
  validateEvidenceStatusWire,
  validateFactRefWire,
  validateIncidentRefWire,
  validateIncidentWire,
  validateInboxMessageWire,
  validateInventoryEntryWire,
  validateLocationIdWire,
  validateMapWayWire,
  validateMessageIdWire,
  validateObservationWire,
  validatePermilleWire,
  validatePlayerIdWire,
  validateRecipeIdWire,
  validateMonsterIdWire,
  validateSimTimeWire,
  validateStationQuoteWire,
  validateTurnWire,
  validateVendorStatusWire,
  validateVendorIdWire,
  validateItemKindIdWire,
} from "../../src/raw/generated";

type ObservationOverrides = Omit<Partial<Observation>, "self" | "here" | "map"> & {
  readonly self?: Omit<Partial<Observation["self"]>, "making"> & { readonly making?: Partial<Observation["self"]["making"]> };
  readonly here?: Omit<Partial<Observation["here"]>, "life"> & { readonly life?: Partial<Observation["here"]["life"]> };
  readonly map?: Partial<Observation["map"]>;
};

const repository = resolve(import.meta.dirname, "../../../..");
const rustObservation = validateObservationWire(readJson(resolve(repository, "tests/conformance/full-observation-v49.json")));
const pairedHiddenWorlds = readPairedHiddenWorlds(resolve(repository, "tests/conformance/paired-hidden-worlds-v43.json"));

function observation(overrides: ObservationOverrides = {}): Observation {
  return validateObservationWire({
    ...rustObservation,
    ...overrides,
    self: {
      ...rustObservation.self,
      ...overrides.self,
      making: { ...rustObservation.self.making, ...overrides.self?.making },
    },
    here: {
      ...rustObservation.here,
      ...overrides.here,
      life: { ...rustObservation.here.life, ...overrides.here?.life },
    },
    map: { ...rustObservation.map, ...overrides.map },
  });
}

function belief(value = 12): BeliefStatus {
  const knownOrigin = { actor: validatePlayerIdWire(7), at: validateSimTimeWire(20) };
  const evidence = validateEvidenceStatusWire({
    known_origin: knownOrigin,
    observed_at: null,
    received: { actor: validatePlayerIdWire(8), at: validateSimTimeWire(30) },
    prior_receipts: [null, null, null, null],
    support: [null, knownOrigin, null, null],
    repetitions: 3,
    observed_remainder: 2,
  });
  return validateBeliefStatusWire({
    retained_confidence: 810,
    evidence,
    fact: validateFactRefWire({ kind: 9, a: 2, b: 1 }),
    value,
    confidence: 640,
    source: { told: { source: validatePlayerIdWire(8) } },
    learned: validateSimTimeWire(30),
    last_confirmed: validateSimTimeWire(20),
    hops: 2,
  });
}

function readPairedHiddenWorlds(path: string): {
  readonly actor: PlayerId;
  readonly hiddenTruths: ReadonlyArray<{ readonly monster: number; readonly routeTo: number; readonly rumorValue: number }>;
  readonly observation: Observation;
  readonly preAction: Turn;
  readonly protocol: number;
  readonly saveFormat: number;
} {
  const fixture = record(readJson(path));
  const hiddenTruths = array(fixture.hidden_truths).map((item) => {
    const truth = record(item);
    return {
      monster: validateMonsterIdWire(truth.monster),
      routeTo: validateLocationIdWire(truth.route_to),
      rumorValue: requireNumber(truth.rumor_value),
    };
  });
  return {
    actor: validatePlayerIdWire(fixture.actor),
    hiddenTruths,
    observation: validateObservationWire(fixture.observation),
    preAction: validateTurnWire(fixture.pre_action),
    protocol: requireNumber(fixture.protocol),
    saveFormat: requireNumber(fixture.save_format),
  };
}

function readJson(path: string): unknown {
  return JSON.parse(readFileSync(path, "utf8"));
}

function record(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error("conformance fixture entry is not an object");
  return value as Record<string, unknown>;
}

function array(value: unknown): ReadonlyArray<unknown> {
  if (!Array.isArray(value)) throw new Error("conformance fixture entry is not an array");
  return value;
}

function requireNumber(value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value)) throw new Error("conformance fixture integer is invalid");
  return value;
}

describe("bot_helpers", () => {
  test("rust_full_and_paired_observations_keep_helper_decisions_inside_the_visible_view", () => {
    const hidden = pairedHiddenWorlds.hiddenTruths[0];
    expect(hidden).toBeDefined();
    const hiddenDestination = validateLocationIdWire(hidden!.routeTo);
    const restored = validateObservationWire(JSON.parse(JSON.stringify(pairedHiddenWorlds.observation)) as unknown);
    const proposedRumor = belief(hidden!.rumorValue);
    const originalDecision = navigateKnownMap(pairedHiddenWorlds.observation, hiddenDestination);
    const restoredDecision = navigateKnownMap(restored, hiddenDestination);

    expect(rustObservation.protocol).toBe(49);
    expect(pairedHiddenWorlds.protocol).toBe(43);
    expect(pairedHiddenWorlds.saveFormat).toBe(77);
    expect(pairedHiddenWorlds.hiddenTruths).toHaveLength(2);
    expect(pairedHiddenWorlds.hiddenTruths[0]?.routeTo).not.toBe(pairedHiddenWorlds.hiddenTruths[1]?.routeTo);
    expect(pairedHiddenWorlds.hiddenTruths[0]?.monster).not.toBe(pairedHiddenWorlds.hiddenTruths[1]?.monster);
    expect(pairedHiddenWorlds.hiddenTruths[0]?.rumorValue).not.toBe(pairedHiddenWorlds.hiddenTruths[1]?.rumorValue);
    expect(pairedHiddenWorlds.observation.self.id).toBe(pairedHiddenWorlds.actor);
    expect(pairedHiddenWorlds.observation.map.places).not.toContain(hiddenDestination);
    expect(originalDecision).toEqual(restoredDecision);
    expect(originalDecision).toMatchObject({ status: "refused", failure: { kind: "destination-unknown" } });
    expect(lookupBelief(restored, proposedRumor.fact)).toMatchObject({ status: "not-held" });
    expect(chooseUncertainRoute(restored, {
      destination: hiddenDestination,
      belief: proposedRumor,
    }, "explore")).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
    expect(validateTurnWire(pairedHiddenWorlds.preAction)).toEqual(pairedHiddenWorlds.preAction);
    expect(pairedHiddenWorlds.preAction.action).toEqual({ wait: { minutes: 60 } });
    expect(pairedHiddenWorlds.preAction.acts).toHaveLength(5);
  });

  test("knowledge_keeps_subjective_provenance_and_status", () => {
    const known = belief();
    const contested: Incident = validateIncidentWire({
      kind: 2,
      doer: validatePlayerIdWire(7),
      target: validatePlayerIdWire(8),
      day: 3,
      place: validateLocationIdWire(1),
      source: { told: { by: validatePlayerIdWire(9) } },
      evidence: known.evidence,
      confidence: validatePermilleWire(540),
      hops: 1,
      learned: validateSimTimeWire(31),
      status: "contested",
    });
    const view = observation({ beliefs: [known], self: { incidents: [contested] } });

    const result = lookupBelief(view, known.fact);
    expect(result.status).toBe("known");
    if (result.status === "known") {
      expect(result.belief).toBe(known);
      expect(result.belief.evidence).toEqual(known.evidence);
      expect(Number(result.belief.retained_confidence)).toBe(810);
      expect(Number(result.belief.confidence)).toBe(640);
      expect(result.belief.source).toEqual({ told: { source: validatePlayerIdWire(8) } });
      expect(result.belief.hops).toBe(2);
      expect(Number(result.belief.learned)).toBe(30);
      expect(Number(result.belief.last_confirmed)).toBe(20);
    }
    expect(lookupBelief(view, validateFactRefWire({ kind: 9, a: 2, b: 3 }))).toMatchObject({ status: "not-held" });
    const incidentRef = validateIncidentRefWire({ kind: 2, doer: 7, target: 8, day: 3 });
    expect(lookupIncident(view, incidentRef)).toMatchObject({ status: "contested" });
    expect(lookupIncident(view, { ...incidentRef, day: 4 })).toMatchObject({ status: "not-held" });
  });

  test("navigation_uses_known_map_and_requires_an_explicit_belief_lead_choice", () => {
    const routeView = observation({
      map: {
        places: [0, 1, 2].map(validateLocationIdWire),
        ways: [
          validateMapWayWire({ from: 0, to: 1, minutes: 3, open: true }),
          validateMapWayWire({ from: 1, to: 2, minutes: 2, open: true }),
          validateMapWayWire({ from: 0, to: 2, minutes: 20, open: true }),
          validateMapWayWire({ from: 2, to: 3, minutes: 1, open: true }),
        ],
      },
    });

    const route = navigateKnownMap(routeView, validateLocationIdWire(2));
    expect(route).toMatchObject({ status: "ready", value: { action: { travel: { to: 1 } } } });
    if (route.status === "ready") expect(route.evidence.observation.route.minutes).toBe(5);
    expect(navigateKnownMap(routeView, validateLocationIdWire(3))).toMatchObject({ status: "refused", failure: { kind: "destination-unknown" } });

    const leadBelief = belief(3);
    const leadView = observation({ beliefs: [leadBelief] });
    const lead = { destination: validateLocationIdWire(3), belief: leadBelief };
    expect(chooseUncertainRoute(leadView, lead, "explore")).toMatchObject({ status: "ready", value: { action: "explore" } });
    expect(chooseUncertainRoute(leadView, lead, "decline")).toMatchObject({ status: "declined" });
    expect(chooseUncertainRoute(observation(), lead, "explore")).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
    expect(chooseUncertainRoute(leadView, { ...lead, belief: { ...leadBelief, source: "observed" } }, "explore")).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
    const alteredEvidence = validateEvidenceStatusWire({
      ...leadBelief.evidence,
      support: [null, null, { actor: validatePlayerIdWire(7), at: validateSimTimeWire(20) }, null],
    });
    expect(chooseUncertainRoute(leadView, {
      ...lead,
      belief: { ...leadBelief, evidence: alteredEvidence },
    }, "explore")).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
  });

  test("combat_rejects_sources_targets_groups_and_aims_not_offered", () => {
    const combatView = observation({
      battle: validateBattleRequestWire({
        encounter: 12,
        actor: 4,
        tick: 7,
        self: {
          clock: 1,
          order_scope: "side",
          orders: [],
          gauges: [],
          statuses: [],
          part_statuses: [],
          hurt_parts: [],
          morale: "steady",
          band: 0,
        },
        allies: [],
        enemies: [],
        intents: [],
        target_groups: [[{ actor: 30, parts: [{ id: 0, name: "head" }], aims: ["head"] }]],
        options: [{ sources: [{ instance: 2, generation: 5, clock: 1, part: 0, hands: 1 }], ability: "slash", target_group: 0 }],
      }),
    });
    const choice = { option: 0, source: { instance: 2, generation: 5 }, targetGroup: 0, target: { actor: 30, aim: "head" } };
    const selected = chooseBattleMove(combatView, choice);
    expect(selected).toMatchObject({ status: "ready", value: { action: { "battle-move": { option: 0, instance: 2, target: 30, aim: "head" } } } });
    expect(chooseBattleMove(combatView, { ...choice, source: { instance: 2, generation: 4 } })).toMatchObject({ status: "refused", failure: { kind: "unoffered-source" } });
    expect(chooseBattleMove(combatView, { ...choice, option: 1 })).toMatchObject({ status: "refused", failure: { kind: "unoffered-option" } });
    expect(chooseBattleMove(combatView, { ...choice, targetGroup: 1 })).toMatchObject({ status: "refused", failure: { kind: "unoffered-target-group" } });
    expect(chooseBattleMove(combatView, { ...choice, target: { actor: 31 } })).toMatchObject({ status: "refused", failure: { kind: "unoffered-target" } });
    expect(chooseBattleMove(combatView, { ...choice, target: { actor: 30, aim: "torso" } })).toMatchObject({ status: "refused", failure: { kind: "unoffered-aim" } });
  });

  test("survival_uses_current_health_and_refuses_when_no_recovery_is_needed", () => {
    expect(chooseSurvivalAction(observation({ self: { hp: 8, hp_max: 10, fatigue: 2 } }))).toMatchObject({ status: "ready", value: { action: { "rest-to-heal": { hours: 4 } } }, evidence: { observation: { health: { current: 8, maximum: 10 } } } });
    expect(chooseSurvivalAction(observation({ self: { hp: 10, hp_max: 10, fatigue: 0 } }))).toMatchObject({ status: "refused", failure: { kind: "no-survival-action-needed" } });
    expect(chooseSurvivalAction(observation({ self: { alive: false } }))).toMatchObject({ status: "refused", failure: { kind: "actor-dead" } });
  });

  test("social_only_replies_to_current_visible_proposals", () => {
    const proposal = validateInboxMessageWire({ id: 5, from: 7, time: 30, content: { proposal: "friend" }, appeal: 100 });
    const socialView = observation({ inbox: [proposal] });
    expect(answerProposal(socialView, { messageId: validateMessageIdWire(5), decision: "accept" })).toMatchObject({ status: "ready", value: { acts: [{ reply: { message: 5, accept: true } }] } });
    expect(answerProposal(socialView, { messageId: validateMessageIdWire(5), decision: "decline" })).toMatchObject({ status: "ready", value: { acts: [{ reply: { message: 5, accept: false } }] }, evidence: { observation: { decision: "decline" } } });
    expect(answerProposal(socialView, { messageId: validateMessageIdWire(6), decision: "decline" })).toMatchObject({ status: "refused", failure: { kind: "message-not-found" } });
    const reply = validateInboxMessageWire({ id: 5, from: 7, time: 30, content: { reply: { message: 2, accept: true } }, appeal: 100 });
    expect(answerProposal(observation({ inbox: [reply] }), { messageId: validateMessageIdWire(5), decision: "accept" })).toMatchObject({ status: "refused", failure: { kind: "message-not-a-proposal" } });
  });

  test("social_shares_only_a_held_fact_with_a_visible_person", () => {
    const held = belief();
    const socialView = observation({ beliefs: [held] });
    const recipient = rustObservation.here.players[0]!.player;
    expect(tellHeldFact(socialView, recipient, held.fact)).toMatchObject({
      status: "ready",
      value: { acts: [{ tell: { to: recipient, facts: [{ fact: held.fact, value: null, cite_source: true }], incidents: [] } }] },
      evidence: { observation: { belief: held, recipient: { player: recipient } } },
    });
    expect(tellHeldFact(socialView, rustObservation.self.id, held.fact)).toMatchObject({ status: "refused", failure: { kind: "player-not-visible" } });
    expect(tellHeldFact(socialView, recipient, validateFactRefWire({ kind: 9, a: 2, b: 3 }))).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
  });

  test("economy_uses_current_quotes_and_refuses_unaffordable_or_unquoted_trade", () => {
    const shop = observation({
      here: { vendors: [validateVendorStatusWire({ vendor: 3, stock: [{ kind: 9, buy_price: 12, sell_price: 4 }], buyback: [], services: [] })] },
      self: { col: 50, inventory: [validateInventoryEntryWire({ kind: 9, qty: 2, plus: 0, durability: 100, grade: 1 })] },
    });
    const vendor = validateVendorIdWire(3);
    const item = validateItemKindIdWire(9);
    expect(buyFromVisibleVendor(shop, vendor, item, 2)).toMatchObject({ status: "ready", evidence: { observation: { totalPrice: 24 } } });
    expect(buyFromVisibleVendor(shop, vendor, item, 5)).toMatchObject({ status: "refused", failure: { kind: "unaffordable" } });
    expect(buyFromVisibleVendor(shop, vendor, validateItemKindIdWire(8), 1)).toMatchObject({ status: "refused", failure: { kind: "quote-not-offered" } });
    expect(sellToVisibleVendor(shop, vendor, item, 3)).toMatchObject({ status: "refused", failure: { kind: "insufficient-items" } });
    expect(sellToVisibleVendor(shop, vendor, item, 2)).toMatchObject({ status: "ready", evidence: { observation: { totalPrice: 8 } } });
  });

  test("crafting_requires_a_known_recipe_and_a_visible_station", () => {
    const maker = observation({
      self: { making: { recipes: [validateRecipeIdWire(6)] } },
      here: { life: { stations: [validateStationQuoteWire({ station: "forge", fee: 0, shift: 0 })] } },
    });
    const recipe = validateRecipeIdWire(6);
    expect(craftKnownRecipe(maker, recipe, "forge")).toMatchObject({ status: "ready", value: { action: { make: { recipe: 6 } } } });
    expect(craftKnownRecipe(maker, validateRecipeIdWire(7), "forge")).toMatchObject({ status: "refused", failure: { kind: "recipe-not-known" } });
    expect(craftKnownRecipe(maker, recipe, "kitchen")).toMatchObject({ status: "refused", failure: { kind: "station-not-offered" } });
  });

  test("raid_only_accepts_an_offered_raid_signup", () => {
    const invitation = observation({ inbox: [validateInboxMessageWire({ id: 5, from: 7, time: 30, content: { proposal: { "raid-signup": { boss: 2 } } }, appeal: 100 })] });
    expect(acceptRaidInvitation(invitation, validateMessageIdWire(5))).toMatchObject({ status: "ready", evidence: { observation: { boss: 2, organizer: 7 } } });
    const otherProposal = observation({ inbox: [validateInboxMessageWire({ id: 5, from: 7, time: 30, content: { proposal: "friend" }, appeal: 100 })] });
    expect(acceptRaidInvitation(otherProposal, validateMessageIdWire(5))).toMatchObject({ status: "refused", failure: { kind: "not-a-raid-invitation" } });
  });
});

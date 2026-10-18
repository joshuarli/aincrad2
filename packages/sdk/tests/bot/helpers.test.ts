import { describe, expect, test } from "bun:test";
import type { BeliefStatus, Incident, Observation } from "../../src/raw/generated";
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

function observation(overrides: Partial<Observation> = {}): Observation {
  const base = {
    protocol: 43,
    run_end: null,
    time: { day: 3, minute_of_day: 75 },
    self: {
      id: 4,
      alive: true,
      location: 0,
      hp: 8,
      hp_max: 10,
      fatigue: 2,
      col: 50,
      inventory: [],
      making: { recipes: [] },
      incidents: [],
    },
    here: { location: 0, players: [], vendors: [], life: { stations: [] } },
    map: { places: [0, 1, 2], ways: [] },
    beliefs: [],
    inbox: [],
  } as unknown as Observation;
  return {
    ...base,
    ...overrides,
    self: { ...base.self, ...overrides.self },
    here: { ...base.here, ...overrides.here, life: { ...base.here.life, ...overrides.here?.life } },
    map: { ...base.map, ...overrides.map },
  } as Observation;
}

function belief(value = 12): BeliefStatus {
  return {
    retained_confidence: 810 as never,
    evidence: {
      known_origin: { actor: 7 as never, at: 20 as never },
      observed_at: null,
      received: { actor: 8 as never, at: 30 as never },
      prior_receipts: [null, null, null, null],
      support: [null, { actor: 7 as never, at: 20 as never }, null, null],
      repetitions: 3,
      observed_remainder: 2,
    },
    fact: { kind: 9 as never, a: 2, b: 1 },
    value,
    confidence: 640 as never,
    source: { told: { source: 8 as never } },
    learned: 30 as never,
    last_confirmed: 20 as never,
    hops: 2,
  };
}

describe("bot_helpers", () => {
  test("knowledge_keeps_subjective_provenance_and_status", () => {
    const known = belief();
    const contested: Incident = {
      kind: 2 as never,
      doer: 7 as never,
      target: 8 as never,
      day: 3,
      place: 1 as never,
      source: { told: { by: 9 as never } },
      evidence: known.evidence,
      confidence: 540 as never,
      hops: 1,
      learned: 31 as never,
      status: "contested",
    };
    const view = observation({ beliefs: [known], self: { incidents: [contested] } as never });

    const result = lookupBelief(view, known.fact);
    expect(result.status).toBe("known");
    if (result.status === "known") {
      expect(result.belief).toBe(known);
      expect(result.belief.evidence).toEqual(known.evidence);
      expect(Number(result.belief.retained_confidence)).toBe(810);
      expect(Number(result.belief.confidence)).toBe(640);
      expect(result.belief.source).toEqual({ told: { source: 8 as never } });
      expect(result.belief.hops).toBe(2);
      expect(Number(result.belief.learned)).toBe(30);
      expect(Number(result.belief.last_confirmed)).toBe(20);
    }
    expect(lookupBelief(view, { kind: 9 as never, a: 2, b: 3 })).toMatchObject({ status: "not-held" });
    expect(lookupIncident(view, { kind: 2 as never, doer: 7 as never, target: 8 as never, day: 3 })).toMatchObject({ status: "contested" });
    expect(lookupIncident(view, { kind: 2 as never, doer: 7 as never, target: 8 as never, day: 4 })).toMatchObject({ status: "not-held" });
  });

  test("navigation_uses_known_map_and_requires_an_explicit_belief_lead_choice", () => {
    const routeView = observation({
      map: {
        places: [0, 1, 2],
        ways: [
          { from: 0, to: 1, minutes: 3, open: true },
          { from: 1, to: 2, minutes: 2, open: true },
          { from: 0, to: 2, minutes: 20, open: true },
          { from: 2, to: 3, minutes: 1, open: true },
        ],
      } as never,
    });

    const route = navigateKnownMap(routeView, 2 as never);
    expect(route).toMatchObject({ status: "ready", value: { action: { travel: { to: 1 } } } });
    if (route.status === "ready") expect(route.evidence.observation.route.minutes).toBe(5);
    expect(navigateKnownMap(routeView, 3 as never)).toMatchObject({ status: "refused", failure: { kind: "destination-unknown" } });

    const leadBelief = belief(3);
    const leadView = observation({ beliefs: [leadBelief] });
    const lead = { destination: 3 as never, belief: leadBelief };
    expect(chooseUncertainRoute(leadView, lead, "explore")).toMatchObject({ status: "ready", value: { action: "explore" } });
    expect(chooseUncertainRoute(leadView, lead, "decline")).toMatchObject({ status: "declined" });
    expect(chooseUncertainRoute(observation(), lead, "explore")).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
    expect(chooseUncertainRoute(leadView, { ...lead, belief: { ...leadBelief, source: "observed" } }, "explore")).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
    expect(chooseUncertainRoute(leadView, {
      ...lead,
      belief: { ...leadBelief, evidence: { ...leadBelief.evidence, support: [null] as never } },
    }, "explore")).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
  });

  test("combat_rejects_sources_targets_groups_and_aims_not_offered", () => {
    const combatView = observation({
      battle: {
        encounter: 12,
        actor: 4,
        tick: 7,
        self: {},
        allies: [],
        enemies: [],
        intents: [],
        target_groups: [[{ actor: 30, parts: [{ name: "head", part: 0 }], aims: ["head"] }]],
        options: [{ sources: [{ instance: 2, generation: 5, clock: 1, part: 0, hands: 1 }], ability: "slash", target_group: 0 }],
      } as never,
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
    expect(chooseSurvivalAction(observation())).toMatchObject({ status: "ready", value: { action: { "rest-to-heal": { hours: 1 } } }, evidence: { observation: { health: { current: 8, maximum: 10 } } } });
    expect(chooseSurvivalAction(observation({ self: { hp: 10, hp_max: 10, fatigue: 0 } as never }))).toMatchObject({ status: "refused", failure: { kind: "no-survival-action-needed" } });
    expect(chooseSurvivalAction(observation({ self: { alive: false } as never }))).toMatchObject({ status: "refused", failure: { kind: "actor-dead" } });
  });

  test("social_only_replies_to_current_visible_proposals", () => {
    const socialView = observation({ inbox: [{ id: 5, from: 7, time: 30, content: { proposal: "friend" }, appeal: 100 }] as never });
    expect(answerProposal(socialView, { messageId: 5 as never, decision: "accept" })).toMatchObject({ status: "ready", value: { acts: [{ reply: { message: 5, accept: true } }] } });
    expect(answerProposal(socialView, { messageId: 5 as never, decision: "decline" })).toMatchObject({ status: "ready", value: { acts: [{ reply: { message: 5, accept: false } }] }, evidence: { observation: { decision: "decline" } } });
    expect(answerProposal(socialView, { messageId: 6 as never, decision: "decline" })).toMatchObject({ status: "refused", failure: { kind: "message-not-found" } });
    expect(answerProposal(observation({ inbox: [{ id: 5, from: 7, time: 30, content: { reply: { message: 2, accept: true } }, appeal: 100 }] as never }), { messageId: 5 as never, decision: "accept" })).toMatchObject({ status: "refused", failure: { kind: "message-not-a-proposal" } });
  });

  test("social_shares_only_a_held_fact_with_a_visible_person", () => {
    const held = belief();
    const socialView = observation({
      beliefs: [held],
      here: { players: [{ player: 8 }] } as never,
    });
    expect(tellHeldFact(socialView, 8 as never, held.fact)).toMatchObject({
      status: "ready",
      value: { acts: [{ tell: { to: 8, facts: [{ fact: held.fact, value: null, cite_source: true }], incidents: [] } }] },
      evidence: { observation: { belief: held, recipient: { player: 8 } } },
    });
    expect(tellHeldFact(socialView, 9 as never, held.fact)).toMatchObject({ status: "refused", failure: { kind: "player-not-visible" } });
    expect(tellHeldFact(socialView, 8 as never, { kind: 9 as never, a: 2, b: 3 })).toMatchObject({ status: "refused", failure: { kind: "belief-not-held" } });
  });

  test("economy_uses_current_quotes_and_refuses_unaffordable_or_unquoted_trade", () => {
    const shop = observation({
      here: { vendors: [{ vendor: 3, stock: [{ kind: 9, buy_price: 12, sell_price: 4 }], buyback: [], services: [] }] } as never,
      self: { col: 50, inventory: [{ kind: 9, qty: 2, grade: 1 }] } as never,
    });
    expect(buyFromVisibleVendor(shop, 3 as never, 9 as never, 2)).toMatchObject({ status: "ready", evidence: { observation: { totalPrice: 24 } } });
    expect(buyFromVisibleVendor(shop, 3 as never, 9 as never, 5)).toMatchObject({ status: "refused", failure: { kind: "unaffordable" } });
    expect(buyFromVisibleVendor(shop, 3 as never, 8 as never, 1)).toMatchObject({ status: "refused", failure: { kind: "quote-not-offered" } });
    expect(sellToVisibleVendor(shop, 3 as never, 9 as never, 3)).toMatchObject({ status: "refused", failure: { kind: "insufficient-items" } });
    expect(sellToVisibleVendor(shop, 3 as never, 9 as never, 2)).toMatchObject({ status: "ready", evidence: { observation: { totalPrice: 8 } } });
  });

  test("crafting_requires_a_known_recipe_and_a_visible_station", () => {
    const maker = observation({
      self: { making: { recipes: [6] } } as never,
      here: { life: { stations: [{ station: "forge", fee: 0, shift: 0 }] } } as never,
    });
    expect(craftKnownRecipe(maker, 6 as never, "forge")).toMatchObject({ status: "ready", value: { action: { make: { recipe: 6 } } } });
    expect(craftKnownRecipe(maker, 7 as never, "forge")).toMatchObject({ status: "refused", failure: { kind: "recipe-not-known" } });
    expect(craftKnownRecipe(maker, 6 as never, "kitchen")).toMatchObject({ status: "refused", failure: { kind: "station-not-offered" } });
  });

  test("raid_only_accepts_an_offered_raid_signup", () => {
    const invitation = observation({ inbox: [{ id: 5, from: 7, time: 30, content: { proposal: { "raid-signup": { boss: 2 } } }, appeal: 100 }] as never });
    expect(acceptRaidInvitation(invitation, 5 as never)).toMatchObject({ status: "ready", evidence: { observation: { boss: 2, organizer: 7 } } });
    const otherProposal = observation({ inbox: [{ id: 5, from: 7, time: 30, content: { proposal: "friend" }, appeal: 100 }] as never });
    expect(acceptRaidInvitation(otherProposal, 5 as never)).toMatchObject({ status: "refused", failure: { kind: "not-a-raid-invitation" } });
  });
});

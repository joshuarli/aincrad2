import { dirname, join, resolve } from "node:path";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { test } from "node:test";
import { expect } from "expect";
import {
  acceptRaidInvitation,
  answerProposal,
  buyFromVisibleVendor,
  chooseSurvivalAction,
  craftKnownRecipe,
  lookupBelief,
  navigateKnownMap,
  tellHeldFact,
} from "../../src/bot";
import { RawSdk } from "../../src/raw/client";
import type { Observation, Proposal, SimInstant, Turn } from "../../src/raw/generated";
import { validateSimInstantWire, wireLimits } from "../../src/raw/generated";
import { runCharacter, type CharacterRunResult, type RunnerClock } from "../../src/runner/character";
import { OfflineTransport } from "../../src/transport/offline";
import type { BotResult } from "../../src/bot/types";
import { runProcess } from "../support/process";

const worldlab = process.env.A2_WORLDLAB_BIN;
const release = process.env.A2_TEST_RELEASE;
const fixtureBinary = process.env.A2_DOMAIN_FIXTURE_BIN
  ?? (worldlab === undefined ? undefined : join(dirname(resolve(worldlab)), "sdk-domain-fixtures"));

if (worldlab === undefined || release === undefined || fixtureBinary === undefined) {
  test.skip("Rust-backed SDK domain decisions replay through the offline harness", () => {});
} else {
  for (const domain of ["knowledge", "navigation", "survival", "social", "economy", "crafting", "raid"] as const) {
    test(`${domain} helper produces an actor-visible effect and replayable completion`, { timeout: 90_000 }, async () => {
      const root = resolve(import.meta.dirname, "../../../../");
      const scratch = join(root, ".work/tmp/sdk-server");
      await mkdir(scratch, { recursive: true });
      const directory = await mkdtemp(join(scratch, `sdk-${domain}-`));

      try {
        const fixtureDirectory = join(directory, "fixtures");
        await mkdir(fixtureDirectory);
        await emitFixtures(fixtureBinary, release, fixtureDirectory);
        const archive = join(directory, `${domain}.archive`);
        const transport = new OfflineTransport({
          worldlab,
          release,
          checkpoint: join(fixtureDirectory, "sdk-domains.checkpoint"),
          archive,
          actor: 0,
          profile: `sdk-${domain}`,
        });
        try {
          const sdk = new RawSdk({ transport, profile: `sdk-${domain}` });
          const before = await sdk.observe();
          const decision = chooseDomainAction(domain, before.observation);
          expect(decision.status).toBe("ready");
          if (decision.status !== "ready") throw new Error(`${domain} helper refused: ${decision.failure.kind}`);
          const opportunity = before.opportunities.find((candidate) =>
            candidate.actor === before.identity.actor && candidate.generation === before.identity.generation,
          );
          if (opportunity === undefined) throw new Error(`${domain} fixture has no coherent actor opportunity`);
          const requestId = `sdk-${domain}-decision`;
          await sdk.submitTurn({
            requestId,
            command: {
              actor: before.identity.actor,
              generation: before.identity.generation,
              not_before: opportunity.opened,
              expires: null,
              intent: { act: { opportunity: opportunity.id, turn: decision.value } },
            },
          });
          const completion = await completeOfflineAction(sdk, transport, requestId, decision.value, before.observation);
          expect(completion.receipt.state).toBe("applied");
          const normalizedOrder = completion.receipt.normalized_order;
          if (normalizedOrder == null) throw new Error(`${domain} applied receipt has no normalized order`);
          if (completion.status === "completed") {
            const expectedAction = decision.value.action;
            if (typeof expectedAction === "string") expect(completion.evidence.action).toBe(expectedAction);
            else expect(completion.evidence.action).toMatchObject(expectedAction);
            if (!("completed" in completion.event.outcome)) throw new Error(`${domain} event is not completed`);
            expect(completion.event.outcome.completed.report.action_failure ?? null).toBeNull();
            expect(completion.event.outcome.completed.report.act_failures).toEqual([]);
          } else if (completion.status === "immediate") {
            expect(completion.report.action_failure ?? null).toBeNull();
            expect(completion.report.act_failures).toEqual([]);
          }
          expect(Number(completion.event.actor)).toBe(0);
          expect(completion.event.normalized_order).toBe(normalizedOrder);
          const after = domain === "social"
            ? await waitForPartyMembership(sdk, transport, before.observation.self.id)
            : (await sdk.observe()).observation;
          expectDomainEffect(domain, before.observation, after, decision.value, completion);
        } finally {
          await transport.close();
        }
        await verifyArchive(worldlab, archive);
      } finally {
        await rm(directory, { recursive: true, force: true });
      }
    });
  }

  test("paired hidden beliefs preserve decisions and completion across pre-action reconnects", { timeout: 90_000 }, async () => {
    const root = resolve(import.meta.dirname, "../../../../");
    const scratch = join(root, ".work/tmp/sdk-server");
    await mkdir(scratch, { recursive: true });
    const directory = await mkdtemp(join(scratch, "sdk-hidden-pair-"));
    const fixtureDirectory = join(directory, "fixtures");
    await mkdir(fixtureDirectory);
    await emitFixtures(fixtureBinary, release, fixtureDirectory);

    try {
      const outcomes: Array<{
        readonly observation: Observation;
        readonly decision: BotResult<Turn, unknown>;
        readonly completion: CharacterRunResult["steps"][number]["completion"];
      }> = [];
      for (const suffix of ["a", "b"] as const) {
        const captureTransport = new OfflineTransport({
          worldlab,
          release,
          checkpoint: join(fixtureDirectory, `sdk-hidden-${suffix}.checkpoint`),
          actor: 0,
          profile: `sdk-hidden-capture-${suffix}`,
        });
        const captureSdk = new RawSdk({ transport: captureTransport, profile: `sdk-hidden-capture-${suffix}` });
        let initialObservation: Observation;
        let initialDecision: BotResult<Turn, unknown>;
        let checkpoint: string;
        try {
          const first = await captureSdk.observe();
          initialObservation = first.observation;
          initialDecision = chooseDomainAction("knowledge", first.observation);
          expect(initialDecision.status).toBe("ready");
          if (initialDecision.status !== "ready") throw new Error("initial knowledge helper refused");
          checkpoint = await captureTransport.checkpoint();
        } finally {
          await captureSdk.close();
        }

        const reconnectedCheckpoint = join(fixtureDirectory, `sdk-hidden-${suffix}-reconnected.checkpoint`);
        await writeFile(reconnectedCheckpoint, Buffer.from(checkpoint, "hex"));
        const archive = join(directory, `hidden-${suffix}.archive`);
        const transport = new OfflineTransport({
          worldlab,
          release,
          checkpoint: reconnectedCheckpoint,
          archive,
          actor: 0,
          profile: `sdk-hidden-${suffix}`,
        });
        let reconnectedObservation: Observation | undefined;
        let reconnectedDecision: BotResult<Turn, unknown> | undefined;
        const start = await transport.currentInstant();
        let result: CharacterRunResult;
        try {
          result = await runCharacter({
            sdk: new RawSdk({ transport, profile: `sdk-hidden-${suffix}` }),
            maxSteps: 1,
            expiresAt: addMinutes(start, 2_880),
            createRequestId: () => "sdk-hidden-fact",
            decide: ({ observation }) => {
              reconnectedObservation = observation;
              const decision = chooseDomainAction("knowledge", observation);
              reconnectedDecision = decision;
              if (decision.status === "refused") throw new Error(`reconnected knowledge helper refused: ${decision.failure.kind}`);
              return decision.value;
            },
            clock: advancingClock(transport),
          });
        } finally {
          await transport.close();
        }
        expect(result.status).toBe("max-steps");
        expect(result.steps).toHaveLength(1);
        if (reconnectedObservation === undefined || reconnectedDecision === undefined) {
          throw new Error("runner made no knowledge decision after reconnect");
        }
        expect(reconnectedObservation).toEqual(initialObservation);
        expect(reconnectedDecision).toEqual(initialDecision);
        const step = result.steps[0]!;
        expect(step.receipt.state).toBe("applied");
        if (step.completion.status !== "completed" && step.completion.status !== "immediate") {
          throw new Error(`reconnected knowledge action ended as ${step.completion.status}`);
        }
        const normalizedOrder = step.receipt.normalized_order;
        if (normalizedOrder == null) throw new Error("reconnected knowledge receipt has no normalized order");
        expect(step.completion.event.normalized_order).toBe(normalizedOrder);
        outcomes.push({ observation: reconnectedObservation, decision: reconnectedDecision, completion: step.completion });
        await verifyArchive(worldlab, archive);
      }

      expect(outcomes[0]?.observation).toEqual(outcomes[1]?.observation);
      expect(outcomes[0]?.decision).toEqual(outcomes[1]?.decision);
      expect(outcomes[0]?.completion).toEqual(outcomes[1]?.completion);
    } finally {
      await rm(directory, { recursive: true, force: true });
    }
  });
}

async function completeOfflineAction(
  sdk: RawSdk,
  transport: OfflineTransport,
  requestId: string,
  turn: Turn,
  observation: Observation,
): Promise<Extract<Awaited<ReturnType<RawSdk["completed"]>>, { readonly status: "completed" | "immediate" }>> {
  const increment = actionMinutes(turn, observation);
  let completion = await sdk.completed(requestId);
  for (let step = 0; completion.status === "pending" && step < 2_880; step += 1) {
    const now = await transport.currentInstant();
    const through = addMinutes(now, increment);
    for (let work = 0; work < 8; work += 1) {
      const result = await transport.advance({ through, budget: wireLimits.MAX_WORK });
      if (!result.more_due) break;
      if (work === 7) throw new Error("offline domain advance did not drain within its work bound");
    }
    completion = await sdk.completed(requestId, { afterSequence: completion.afterSequence });
  }
  if (completion.status === "pending") throw new Error("offline domain action did not complete within its simulation bound");
  if (completion.status !== "completed" && completion.status !== "immediate") {
    throw new Error(`offline domain action ended as ${completion.status}`);
  }
  return completion;
}

async function waitForPartyMembership(sdk: RawSdk, transport: OfflineTransport, actor: Observation["self"]["id"]): Promise<Observation> {
  let observation = (await sdk.observe()).observation;
  for (let minute = 0; minute < 2_880 && !observation.self.party?.members.includes(actor); minute += 1) {
    const now = await transport.currentInstant();
    const through = addMinutes(now, 1);
    for (let work = 0; work < 8; work += 1) {
      const result = await transport.advance({ through, budget: wireLimits.MAX_WORK });
      if (!result.more_due) break;
      if (work === 7) throw new Error("social membership advance did not drain within its work bound");
    }
    observation = (await sdk.observe()).observation;
  }
  if (!observation.self.party?.members.includes(actor)) throw new Error("accepted party invite did not become visible membership within the simulation bound");
  return observation;
}

function actionMinutes(turn: Turn, observation: Observation): number {
  const action = turn.action;
  if (typeof action === "string") return 1;
  if ("wait" in action) return Math.max(1, action.wait.minutes);
  if ("travel" in action) {
    return Math.max(1, observation.map.ways.find((way) => way.from === observation.self.location && way.to === action.travel.to)?.minutes ?? 1);
  }
  if ("rest" in action) return Math.max(1, action.rest.hours * 60);
  if ("rest-to-heal" in action) return Math.max(1, action["rest-to-heal"].hours * 60);
  return 1;
}

function expectDomainEffect(
  domain: "knowledge" | "navigation" | "survival" | "social" | "economy" | "crafting" | "raid",
  before: Observation,
  after: Observation,
  turn: Turn,
  completion: Extract<Awaited<ReturnType<RawSdk["completed"]>>, { readonly status: "completed" | "immediate" }>,
): void {
  if (domain === "knowledge") {
    if (completion.status === "immediate") expect(completion.report.act_failures).toEqual([]);
    else {
      const outcome = completion.event.outcome;
      if (!("completed" in outcome)) throw new Error("knowledge lifecycle event has no completed report");
      expect(outcome.completed.report.act_failures).toEqual([]);
    }
    return;
  }
  if (domain === "navigation") {
    if (typeof turn.action === "string" || !("travel" in turn.action)) throw new Error("navigation helper did not choose travel");
    if (after.self.location !== turn.action.travel.to) {
      throw new Error(`travel from ${before.self.location} to ${turn.action.travel.to} left observation at ${after.self.location}: ${JSON.stringify(completion.event.outcome)}`);
    }
    return;
  }
  if (domain === "survival") {
    expect(after.self.hp > before.self.hp || after.self.fatigue < before.self.fatigue).toBe(true);
    return;
  }
  if (domain === "social") {
    expect(after.self.party?.members).toContain(before.self.id);
    expect(after.self.party?.members.length).toBeGreaterThanOrEqual(2);
    return;
  }
  if (domain === "economy") {
    const purchase = turn.acts.find((act) => typeof act !== "string" && "buy" in act);
    if (purchase === undefined || typeof purchase === "string" || !("buy" in purchase)) throw new Error("economy helper did not choose a purchase");
    expect(after.self.col).toBeLessThan(before.self.col);
    expect(ownedQuantity(after)).toBeGreaterThan(ownedQuantity(before));
    return;
  }
  if (domain === "crafting") {
    const kinds = new Set([
      ...before.self.inventory.map((item) => Number(item.kind)),
      ...after.self.inventory.map((item) => Number(item.kind)),
      ...before.self.larder.pantry.map((item) => Number(item.kind)),
      ...after.self.larder.pantry.map((item) => Number(item.kind)),
    ]);
    expect([...kinds].some((kind) => edibleQuantity(after, kind) > edibleQuantity(before, kind))).toBe(true);
    return;
  }
  const signup = after.commitments.find((commitment) =>
    commitment.recipient === before.self.id
      && typeof commitment.proposal !== "string"
      && "raid-signup" in commitment.proposal,
  );
  if (signup === undefined) throw new Error("accepted raid invitation is absent from the actor's commitments");
  expect(signup.state).toBe("active");
  expect(signup.obligations).toContainEqual({ player: before.self.id, duty: "attend", state: "pending" });
}

function inventoryQuantity(observation: Observation, kind: number): number {
  return observation.self.inventory
    .filter((item) => Number(item.kind) === kind)
    .reduce((total, item) => total + item.qty, 0);
}

function edibleQuantity(observation: Observation, kind: number): number {
  return inventoryQuantity(observation, kind)
    + observation.self.larder.pantry
      .filter((item) => Number(item.kind) === kind)
      .reduce((total, item) => total + item.qty, 0);
}

function ownedQuantity(observation: Observation): number {
  return observation.self.inventory.reduce((total, item) => total + item.qty, 0)
    + observation.self.larder.pantry.reduce((total, item) => total + item.qty, 0)
    + observation.self.making.stocks.reduce((total, amount) => total + amount, 0)
    + observation.self.making.parts.reduce((total, amount) => total + amount, 0);
}

function chooseDomainAction(
  domain: "knowledge" | "navigation" | "survival" | "social" | "economy" | "crafting" | "raid",
  observation: Observation,
): BotResult<Turn, unknown> {
  if (domain === "knowledge") {
    const belief = observation.beliefs[0];
    const recipient = observation.here.players.find((person) => person.player !== observation.self.id)?.player;
    if (belief === undefined || recipient === undefined) throw new Error("knowledge fixture lacks a held fact or visible recipient");
    return tellHeldFact(observation, recipient, belief.fact);
  }
  if (domain === "navigation") {
    const way = observation.map.ways.find((candidate) => candidate.from === observation.self.location && candidate.open);
    if (way === undefined) throw new Error("navigation fixture lacks a known open route");
    return navigateKnownMap(observation, way.to);
  }
  if (domain === "survival") return chooseSurvivalAction(observation);
  if (domain === "social") {
    const message = observation.inbox.find((candidate) =>
      "proposal" in candidate.content && !isRaidProposal(candidate.content.proposal),
    );
    if (message === undefined) throw new Error("social fixture lacks a non-raid proposal");
    return answerProposal(observation, { messageId: message.id, decision: "accept" });
  }
  if (domain === "economy") {
    for (const vendor of observation.here.vendors) {
      const quote = vendor.stock.find((candidate) => candidate.buy_price <= observation.self.col);
      if (quote !== undefined) return buyFromVisibleVendor(observation, vendor.vendor, quote.kind, 1);
    }
    throw new Error("economy fixture lacks an affordable visible quote");
  }
  if (domain === "crafting") {
    const recipe = observation.self.making.recipes[0];
    const station = observation.here.life.stations.find((candidate) => candidate.station === "kitchen");
    if (recipe === undefined || station === undefined) throw new Error("crafting fixture lacks a known recipe and offered station");
    return craftKnownRecipe(observation, recipe, station.station);
  }
  const invitation = observation.inbox.find((candidate) =>
    "proposal" in candidate.content && isRaidProposal(candidate.content.proposal),
  );
  if (invitation === undefined) throw new Error("raid fixture lacks a signup invitation");
  return acceptRaidInvitation(observation, invitation.id);
}

function isRaidProposal(proposal: Proposal): boolean {
  return typeof proposal !== "string" && "raid-signup" in proposal;
}

function addMinutes(now: SimInstant, minutes: number): SimInstant {
  return validateSimInstantWire({ minute: now.minute + minutes, subminute_millis: now.subminute_millis });
}

function advancingClock(transport: OfflineTransport): RunnerClock {
  return {
    sleep: async (_milliseconds, signal) => {
      const now = await transport.currentInstant({ signal });
      const through = addMinutes(now, 240);
      for (let work = 0; work < 8; work += 1) {
        const result = await transport.advance({ through, budget: wireLimits.MAX_WORK, signal });
        if (!result.more_due) return;
      }
      throw new Error("offline SDK domain advance did not drain within its work bound");
    },
  };
}

async function emitFixtures(fixtureBinary: string, release: string, output: string): Promise<void> {
  const result = await runProcess(
    [fixtureBinary, "--release", release, "--output", output, "--seed", "6103", "--actor", "0"],
    { timeoutMillis: 30_000 },
  );
  if (result.status !== 0) throw new Error(`SDK domain fixture failed (${result.status}): ${result.stdout}${result.stderr}`);
}

async function verifyArchive(worldlab: string, archive: string): Promise<void> {
  const result = await runProcess([worldlab, "sdk-session-verify", archive], { timeoutMillis: 15_000 });
  if (result.status !== 0) throw new Error(`Rust archive replay failed (${result.status}): ${result.stdout}${result.stderr}`);
}

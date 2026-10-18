import { dirname, join, resolve } from "node:path";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { expect, test } from "bun:test";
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

const worldlab = Bun.env.A2_WORLDLAB_BIN;
const release = Bun.env.A2_TEST_RELEASE;
const fixtureBinary = Bun.env.A2_DOMAIN_FIXTURE_BIN
  ?? (worldlab === undefined ? undefined : join(dirname(resolve(worldlab)), "sdk-domain-fixtures"));

if (worldlab === undefined || release === undefined || fixtureBinary === undefined) {
  test.skip("Rust-backed SDK domain decisions replay through the offline harness", () => {});
} else {
  test("subjective helpers produce replayable, actor-correlated outcomes across game domains", { timeout: 180_000 }, async () => {
    const root = resolve(import.meta.dir, "../../../../");
    const scratch = join(root, ".work/tmp/sdk-server");
    await mkdir(scratch, { recursive: true });
    const directory = await mkdtemp(join(scratch, "sdk-domains-"));
    const fixtureDirectory = join(directory, "fixtures");
    await mkdir(fixtureDirectory);
    await emitFixtures(fixtureBinary, release, fixtureDirectory);
    const checkpoint = join(fixtureDirectory, "sdk-domains.checkpoint");

    try {
      for (const domain of ["knowledge", "navigation", "survival", "social", "economy", "crafting", "raid"] as const) {
        const archive = join(directory, `${domain}.archive`);
        const transport = new OfflineTransport({
          worldlab,
          release,
          checkpoint,
          archive,
          actor: 0,
          profile: `sdk-${domain}`,
        });
        try {
          const start = await transport.currentInstant();
          const decisions: Array<BotResult<Turn, unknown>> = [];
          const result = await runCharacter({
            sdk: new RawSdk({ transport, profile: `sdk-${domain}` }),
            maxSteps: 1,
            expiresAt: addMinutes(start, 2_880),
            createRequestId: () => `sdk-${domain}-decision`,
            decide: ({ observation }) => {
              const decision = chooseDomainAction(domain, observation);
              decisions.push(decision);
              if (decision.status === "refused") throw new Error(`${domain} helper refused: ${decision.failure.kind}`);
              return decision.value;
            },
            clock: advancingClock(transport),
          });

          expect(result.status).toBe("max-steps");
          expect(result.steps).toHaveLength(1);
          expect(decisions).toHaveLength(1);
          expect(decisions[0]?.status).toBe("ready");
          const decision = decisions[0];
          if (decision === undefined || decision.status !== "ready") throw new Error(`${domain} helper did not produce a ready decision`);
          const step = result.steps[0]!;
          expect(step.receipt.state).toBe("applied");
          const normalizedOrder = step.receipt.normalized_order;
          if (normalizedOrder == null) throw new Error(`${domain} applied receipt has no normalized order`);
          if (step.completion.status === "completed") {
            const expectedAction = decision.value.action;
            if (typeof expectedAction === "string") expect(step.completion.evidence.action).toBe(expectedAction);
            else expect(step.completion.evidence.action).toMatchObject(expectedAction);
          } else if (step.completion.status === "immediate") {
            expect(step.completion.report.act_failures).toEqual([]);
          } else {
            throw new Error(`${domain} helper ended as ${step.completion.status}`);
          }
          expect(Number(step.completion.event.actor)).toBe(0);
          expect(step.completion.event.normalized_order).toBe(normalizedOrder);
        } finally {
          await transport.close();
        }
        await verifyArchive(worldlab, archive);
      }
    } finally {
      await rm(directory, { recursive: true, force: true });
    }
  });

  test("paired hidden beliefs preserve decisions and completion across pre-action reconnects", { timeout: 90_000 }, async () => {
    const root = resolve(import.meta.dir, "../../../../");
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

import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { expect } from "expect";
import { RawSdk } from "../../src/raw/client";
import { OfflineTransport } from "../../src/transport/offline";
import type { Command, Observation } from "../../src/raw/generated";
import { validateAuthorityGenerationWire, validateObservationWire, validateSimInstantWire, wireLimits } from "../../src/raw/generated";
import { chooseBattleMove } from "../../src/bot/combat";
import { runProcess } from "../support/process";

const worldlab = process.env.A2_WORLDLAB_BIN;
const release = process.env.A2_TEST_RELEASE;
const battleCheckpoint = process.env.A2_BATTLE_CHECKPOINT;

if (worldlab === undefined || release === undefined) {
  test.skip("offline session replays through the Rust worldlab harness", () => {});
} else {
  test("offline startup applies only control ingress before exposing the first cutoff", { timeout: 30_000 }, async () => {
    const root = resolve(import.meta.dirname, "../../../../");
    const scratch = join(root, ".work/tmp/sdk-server");
    await mkdir(scratch, { recursive: true });
    const directory = await mkdtemp(join(scratch, "offline-sdk-startup-"));
    const archive = join(directory, "archive");
    let sdk: RawSdk | undefined;
    try {
      const initialObservation = await observeSeed(worldlab, release, "51", 0);
      const transport = new OfflineTransport({
        worldlab,
        release,
        seed: "51",
        archive,
        actor: 0,
        profile: "offline-startup",
      });
      sdk = new RawSdk({ transport, profile: "offline-startup" });
      const observed = await sdk.observe();
      const now = observed.now;
      const opportunity = observed.opportunities.find((item) => item.actor === observed.identity.actor);
      expect(opportunity).toBeDefined();
      expect(opportunity?.cutoff).toEqual(now);
      expect(observed.identity.generation).toBe(validateAuthorityGenerationWire(1));
      expect(opportunity?.generation).toBe(observed.identity.generation);
      expect(observed.observation).toEqual(initialObservation);
      await sdk.close();

      const archiveLog = JSON.parse(await readFile(join(archive, "archive.json"), "utf8")) as {
        readonly steps: ReadonlyArray<{
          readonly input?: { readonly input: { readonly input: unknown } };
        }>;
      };
      const normalizedInputs = archiveLog.steps.flatMap((step) => step.input === undefined ? [] : [step.input.input.input]);
      expect(normalizedInputs).toEqual([{ "take-control": { actor: 0, generation: 1 } }]);
      await verifyArchive(worldlab, archive);
    } finally {
      await sdk?.close();
      await rm(directory, { recursive: true, force: true });
    }
  });

  test("offline runtime preserves a refused turn as typed completion evidence", { timeout: 30_000 }, async () => {
    const root = resolve(import.meta.dirname, "../../../../");
    const scratch = join(root, ".work/tmp/sdk-server");
    await mkdir(scratch, { recursive: true });
    const directory = await mkdtemp(join(scratch, "offline-sdk-refusal-"));
    const archive = join(directory, "archive");
    const transport = new OfflineTransport({
      worldlab,
      release,
      seed: "51",
      archive,
      actor: 0,
      profile: "offline-refusal",
    });
    const sdk = new RawSdk({ transport, profile: "offline-refusal" });
    try {
      try {
        const observed = await sdk.observe();
        const opportunity = observed.opportunities.find((item) => item.actor === observed.identity.actor);
        expect(opportunity).toBeDefined();
        if (opportunity === undefined) throw new Error("offline refusal fixture has no current opportunity");
        const receipt = await sdk.submitTurn({
          requestId: "offline-invalid-wait",
          command: {
            actor: observed.identity.actor,
            generation: observed.identity.generation,
            not_before: opportunity.opened,
            expires: validateSimInstantWire({
              minute: opportunity.opened.minute + 1,
              subminute_millis: opportunity.opened.subminute_millis,
            }),
            intent: { act: { opportunity: opportunity.id, turn: { acts: [], action: { wait: { minutes: 0 } } } } },
          },
        });
        const advanced = await transport.advance({ through: opportunity.cutoff, budget: wireLimits.MAX_WORK });
        const completion = await sdk.completed("offline-invalid-wait");

        expect(advanced.outcomes.some((outcome) => outcome.stage === "applied")).toBe(true);
        expect(receipt.receipt.state).toBe("received");
        const normalizedOrder = completion.receipt.normalized_order;
        if (normalizedOrder == null) throw new Error("offline refusal receipt has no normalized order");
        expect(completion.status).toBe("refused");
        if (completion.status !== "refused") throw new Error("invalid wait did not produce typed refusal evidence");
        if (completion.event === undefined) throw new Error("runtime refusal has no correlated lifecycle event");
        if (typeof completion.reason !== "object" || !("turn" in completion.reason)) {
          throw new Error("runtime refusal did not preserve its TurnReport");
        }
        expect(completion.reason.turn.report.action_failure).not.toBeNull();
        expect(completion.event.normalized_order).toBe(normalizedOrder);
      } finally {
        await sdk.close();
      }
      await verifyArchive(worldlab, archive);
    } finally {
      await rm(directory, { recursive: true, force: true });
    }
  });

  test("offline session replays through the Rust worldlab harness", { timeout: 30_000 }, async () => {
    const root = resolve(import.meta.dirname, "../../../../");
    const scratch = join(root, ".work/tmp/sdk-server");
    await mkdir(scratch, { recursive: true });
    const directory = await mkdtemp(join(scratch, "offline-sdk-"));
    const archive = join(directory, "archive");
    const transport = new OfflineTransport({
      worldlab,
      release,
      seed: "51",
      archive,
      actor: 0,
      profile: "offline",
    });
    const sdk = new RawSdk({ transport, profile: "offline" });
    try {
      const profile = await sdk.getProfile();
      const observed = await sdk.observe();
      const opportunities = await sdk.opportunities();
      const now = await transport.currentInstant();
      const opportunity = observed.opportunities[0];
      expect(opportunity).toBeDefined();
      const malformedPlan = {
        actor: observed.identity.actor,
        generation: observed.identity.generation,
        not_before: now,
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
              expires: now,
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
      await expect(transport.request({
        "set-standing-plan": { profile: "offline", request_id: "bad-plan", command: malformedPlan },
      })).rejects.toMatchObject({ category: "invalid-input" });
      const command: Command = {
        actor: observed.identity.actor,
        generation: observed.identity.generation,
        not_before: now,
        expires: null,
        intent: { act: { opportunity: opportunity!.id, turn: { acts: [], action: { wait: { minutes: 1 } } } } },
      };
      const receipt = await sdk.submitTurn({ requestId: "offline-travel", command });
      const reorderedRetry = reorderKeys(JSON.parse(JSON.stringify(command))) as Command;
      delete (reorderedRetry as { expires?: Command["expires"] }).expires;
      const retry = await sdk.submitTurn({ requestId: "offline-travel", command: reorderedRetry });
      expect(retry.receipt.state).toBe(receipt.receipt.state);

      const callerOwned = command as unknown as { intent: { act: { turn: { action: unknown } } } };
      callerOwned.intent.act.turn.action = "explore";
      const through = opportunity!.cutoff;
      const advanced = await transport.advance({ through, budget: wireLimits.MAX_WORK });
      const settled = await sdk.getReceipt("offline-travel");
      const firstPage = await sdk.events({ limit: wireLimits.MAX_EVENT_PAGE });
      const resumedPage = await sdk.events({ cursor: firstPage.cursor ?? undefined, limit: wireLimits.MAX_EVENT_PAGE });
      await sdk.close();
      const archiveLog = JSON.parse(await readFile(join(archive, "archive.json"), "utf8")) as {
        readonly steps: ReadonlyArray<{
          readonly input?: {
            readonly input: {
              readonly at: { readonly minute: number; readonly subminute_millis: number };
              readonly input: { readonly act?: { readonly turn: { readonly action: unknown } } };
            };
          };
        }>;
      };
      const normalized = archiveLog.steps.find((step) => step.input?.input.input.act !== undefined)?.input?.input;

      expect(profile.active).toBe(true);
      expect(observed.observation.protocol).toBe(wireLimits.PROTOCOL_VERSION);
      expect(observed.opportunities).toEqual(opportunities.opportunities);
      expect(opportunities.identity.actor).toBe(profile.identity.actor);
      expect(normalized?.at).toEqual(now);
      expect(normalized?.input.act?.turn.action).toEqual({ wait: { minutes: 1 } });
      expect(advanced.outcomes.some((outcome) => outcome.stage === "applied")).toBe(true);
      expect(settled.receipt.state).toBe("applied");
      expect(settled.receipt.result).not.toBeNull();
      expect(firstPage.events.some((event) => "receipt" in event.payload && event.payload.receipt.request_id === "offline-travel")).toBe(true);
      expect(resumedPage.events).toEqual([]);
      expect(resumedPage.cursor).toBe(firstPage.cursor);
    } finally {
      await sdk.close();
    }

    await verifyArchive(worldlab, archive);
    await rm(directory, { recursive: true, force: true });
  });

  if (battleCheckpoint === undefined) {
    test.skip("SDK battle response is replayable through the Rust worldlab harness", () => {});
  } else {
    test("SDK battle response is replayable through the Rust worldlab harness", { timeout: 30_000 }, async () => {
      const root = resolve(import.meta.dirname, "../../../../");
      const scratch = join(root, ".work/tmp/sdk-server");
      await mkdir(scratch, { recursive: true });
      const directory = await mkdtemp(join(scratch, "offline-sdk-battle-"));
      const archive = join(directory, "archive");
      try {
        const transport = new OfflineTransport({
          worldlab,
          release,
          checkpoint: battleCheckpoint,
          archive,
          actor: 0,
          profile: "offline-battle",
        });
        const sdk = new RawSdk({ transport, profile: "offline-battle" });
        try {
          const observed = await sdk.observe();
          const battle = observed.observation.battle;
          expect(battle).not.toBeNull();
          if (battle == null) throw new Error("battle checkpoint did not expose a battle request");
          expect(battle.intents.some((intent) => intent.ability == null || intent.lands_in == null)).toBe(true);
          const optionIndex = battle.options.findIndex((option) => /guard|brace|dodge|block|parry|evade|counter/i.test(option.ability));
          expect(optionIndex).toBeGreaterThanOrEqual(0);
          const option = battle.options[optionIndex]!;
          const source = option.sources[0];
          const target = battle.target_groups[option.target_group]?.[0];
          expect(source).toBeDefined();
          expect(target).toBeDefined();
          if (source === undefined || target === undefined) throw new Error("offered defensive move has no source or target");
          const decision = chooseBattleMove(observed.observation, {
            option: optionIndex,
            source: { instance: source.instance, generation: source.generation },
            targetGroup: option.target_group,
            target: { actor: target.actor ?? null, ...(target.aims[0] === undefined ? {} : { aim: target.aims[0] }) },
          });
          expect(decision.status).toBe("ready");
          if (decision.status !== "ready") throw new Error("offered defensive battle move was rejected by the SDK helper");
          if (typeof decision.value.action === "string" || !("battle-move" in decision.value.action)) {
            throw new Error("combat helper did not return a battle move");
          }

          const opportunity = observed.opportunities[0];
          expect(opportunity).toBeDefined();
          if (opportunity === undefined) throw new Error("battle checkpoint did not expose a command opportunity");
          const now = await transport.currentInstant();
          const command: Command = {
            actor: observed.identity.actor,
            generation: observed.identity.generation,
            not_before: opportunity.opened,
            expires: null,
            intent: { act: { opportunity: opportunity.id, turn: decision.value } },
          };
          await sdk.submitTurn({ requestId: "offline-battle-response", command });
          const advanced = await transport.advance({
            through: validateSimInstantWire({ minute: now.minute + 1, subminute_millis: now.subminute_millis }),
            budget: wireLimits.MAX_WORK,
          });
          const receipt = await sdk.getReceipt("offline-battle-response");
          const after = await sdk.observe();
          const completion = await sdk.completed("offline-battle-response");
          await sdk.close();
          const archiveLog = JSON.parse(await readFile(join(archive, "archive.json"), "utf8")) as {
            readonly steps: ReadonlyArray<{
              readonly input?: {
                readonly input: {
                  readonly at: { readonly minute: number; readonly subminute_millis: number };
                  readonly input: { readonly act?: { readonly turn: { readonly action: unknown } } };
                };
              };
            }>;
          };
          const normalized = archiveLog.steps.find((step) => step.input?.input.input.act !== undefined)?.input?.input;

          expect(now).toEqual(opportunity.opened);
          expect(advanced.outcomes.map((outcome) => outcome.stage)).toContain("applied");
          expect(receipt.receipt.state).toBe("applied");
          expect(receipt.receipt.normalized_order).not.toBeNull();
          expect(after.observation.self.alive).toBe(true);
          expect(completion.status).toBe("immediate");
          if (completion.status !== "immediate") throw new Error("battle response did not produce immediate lifecycle evidence");
          const normalizedOrder = receipt.receipt.normalized_order;
          if (normalizedOrder == null) throw new Error("applied battle receipt has no normalized order");
          expect(completion.receipt.normalized_order).toBe(normalizedOrder);
          expect(completion.event.normalized_order).toBe(normalizedOrder);
          expect("immediate" in completion.event.outcome).toBe(true);
          expect(completion.event.sequence).toBeGreaterThan(0);
          expect(normalized?.at).toEqual(now);
          expect(normalized?.input.act?.turn.action).toEqual({
            "battle-move": { ...decision.value.action["battle-move"], aim: decision.value.action["battle-move"].aim ?? null },
          });
        } finally {
          await sdk.close();
        }

        await verifyArchive(worldlab, archive);
      } finally {
        await rm(directory, { recursive: true, force: true });
      }
    });
  }
}

async function observeSeed(worldlab: string, release: string, seed: string, actor: number): Promise<Observation> {
  const result = await runProcess([worldlab, "sdk-session", "--release", release, "--seed", seed], {
    timeoutMillis: 15_000,
    input: [
      JSON.stringify({ protocol: wireLimits.PROTOCOL_VERSION, operation: { observe: { actor } } }),
      JSON.stringify({ protocol: wireLimits.PROTOCOL_VERSION, operation: { close: {} } }),
    ].join("\n") + "\n",
  });
  if (result.status !== 0) throw new Error(`worldlab baseline observation failed (${result.status}): ${result.stderr}`);
  const firstFrame = result.stdout.split("\n")[0];
  if (firstFrame === undefined || firstFrame.length === 0) throw new Error("worldlab returned no baseline observation");
  const response = JSON.parse(firstFrame) as { readonly result?: { readonly observation?: unknown } };
  if (response.result?.observation === undefined) throw new Error("worldlab baseline response has no observation");
  return validateObservationWire(response.result.observation);
}

function reorderKeys(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(reorderKeys);
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(Object.entries(value).reverse().map(([key, nested]) => [key, reorderKeys(nested)]));
}

async function verifyArchive(worldlab: string, archive: string): Promise<void> {
  const result = await runProcess([worldlab, "sdk-session-verify", archive], { timeoutMillis: 15_000 });
  expect(result.status).toBe(0);
}

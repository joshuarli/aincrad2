import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { expect, test } from "bun:test";
import { RawSdk } from "../../src/raw/client";
import { OfflineTransport } from "../../src/transport/offline";
import type { Command } from "../../src/raw/generated";
import { wireLimits } from "../../src/raw/generated";

const worldlab = Bun.env.A2_WORLDLAB_BIN;
const release = Bun.env.A2_TEST_RELEASE;

if (worldlab === undefined || release === undefined) {
  test.skip("offline session replays through the Rust worldlab harness", () => {});
} else {
  test("offline session replays through the Rust worldlab harness", async () => {
    const root = resolve(import.meta.dir, "../../../../");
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
      const opportunity = opportunities.opportunities[0];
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
      const checkpoint = await transport.checkpoint();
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
      expect(opportunities.identity.actor).toBe(profile.identity.actor);
      expect(normalized?.at).toEqual(now);
      expect(normalized?.input.act?.turn.action).toEqual({ wait: { minutes: 1 } });
      expect(advanced.outcomes.some((outcome) => outcome.stage === "applied")).toBe(true);
      expect(settled.receipt.state).toBe("applied");
      expect(settled.receipt.result).not.toBeNull();
      expect(firstPage.events.some((event) => "receipt" in event.payload && event.payload.receipt.request_id === "offline-travel")).toBe(true);
      expect(resumedPage.events).toEqual([]);
      expect(resumedPage.cursor).toBe(firstPage.cursor);
      expect(checkpoint.length).toBeGreaterThan(0);
    } finally {
      await sdk.close();
    }

    const verifier = Bun.spawn({ cmd: [worldlab, "sdk-session-verify", archive], stdout: "pipe", stderr: "pipe" });
    const [status, stdout, stderr] = await Promise.all([
      verifier.exited,
      new Response(verifier.stdout).text(),
      new Response(verifier.stderr).text(),
    ]);
    expect(status, stderr || stdout).toBe(0);
    await rm(directory, { recursive: true, force: true });
  });
}

function reorderKeys(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(reorderKeys);
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(Object.entries(value).reverse().map(([key, nested]) => [key, reorderKeys(nested)]));
}

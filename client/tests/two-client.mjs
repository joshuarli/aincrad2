import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const realm = process.env.A2_MVP_REALM ?? "tolbana-mvp";
const primary = process.env.A2_MVP_PROFILE ?? "mvp-kirito";
const peer = process.env.A2_MVP_PROFILE_2 ?? "mvp-guest";
const client = process.env.A2_CLIENT_URL ?? "http://127.0.0.1:5173";
const gateway = process.env.A2_GATEWAY_URL ?? "http://127.0.0.1:8787";
const evidence = path.join(root, ".work/mvp-evidence");
mkdirSync(evidence, { recursive: true });

const chrome = [
  process.env.A2_CHROME,
  path.join(homedir(), "Library/Caches/ms-playwright/chromium-1248/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"),
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
].filter((candidate) => candidate !== undefined).find((candidate) => existsSync(candidate));
if (chrome === undefined) throw new Error("no Chrome executable; set A2_CHROME");

function millis(at) {
  return at.minute * 60_000 + at.subminute_millis;
}

function neighbour(map, from) {
  return [
    { x: from.x, y: from.y - 1 },
    { x: from.x + 1, y: from.y },
    { x: from.x - 1, y: from.y },
    { x: from.x, y: from.y + 1 },
  ].find((point) => {
    if (point.x < 0 || point.y < 0 || point.x >= map.width || point.y >= map.height) return false;
    return ["floor", "grass", "door"].includes(map.tiles[point.y * map.width + point.x]);
  });
}

function walkableLine(map, from, direction, steps) {
  let point = { ...from };
  for (let step = 0; step < steps; step += 1) {
    const next = { x: point.x + direction.x, y: point.y + direction.y };
    if (next.x < 0 || next.y < 0 || next.x >= map.width || next.y >= map.height) return null;
    const tile = map.tiles[next.y * map.width + next.x];
    if (tile === "blocked" || tile === "water" || tile === "gate") return null;
    point = next;
  }
  return point;
}

function snapshot(page) {
  return page.evaluate(() => window.__tolbana?.snapshot() ?? null);
}

async function until(label, probe, timeout = 20_000) {
  const started = Date.now();
  let last = "nothing";
  while (Date.now() - started < timeout) {
    try {
      const value = await probe();
      if (value) return value;
      last = "not yet";
    } catch (error) {
      last = error instanceof Error ? error.message : String(error);
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`${label} timed out after ${timeout} ms: ${last}`);
}

async function ensurePeer() {
  const profile = await fetch(`${gateway}/v1/realms/${realm}/profiles/${peer}`).catch(() => null);
  if (profile?.ok) {
    const body = await profile.json();
    if (body.result?.ok?.profile?.active === true) return;
  }
  execFileSync("bash", [path.join(root, "scripts/mvp/realm.sh"), "claim", peer], { cwd: root, stdio: "inherit" });
}

function roster() {
  return JSON.parse(execFileSync("bash", [path.join(root, "scripts/mvp/realm.sh"), "roster-json"], { cwd: root, encoding: "utf8" }));
}

function assertCanonical(label, external) {
  const players = roster().players;
  assert.equal(players.length, 20, `${label}: the canonical population is twenty`);
  assert.equal(new Set(players.map((player) => player.name)).size, 20, `${label}: every canonical actor has a distinct name`);
  assert.equal(new Set(players.map((player) => player.id)).size, 20, `${label}: every canonical actor has a distinct id`);
  assert.equal(players.filter((player) => player.controller === "external").length, external, `${label}: ${external} external actors`);
  assert.equal(players.filter((player) => player.controller === "heuristic").length, 20 - external, `${label}: ${20 - external} heuristic actors`);
}

async function waitForHud(page, profile) {
  await page.goto(`${client}/?profile=${profile}`, { waitUntil: "domcontentloaded" });
  await page.waitForSelector("#hud:not([hidden])", { timeout: 30_000 });
}

const externalBefore = roster().players.filter((player) => player.controller === "external").length;
assert.ok(externalBefore === 1 || externalBefore === 2, `before the second claim: one or two external actors (${externalBefore})`);
await ensurePeer();
assertCanonical("after both claims", 2);

const browser = await chromium.launch({ headless: true, executablePath: chrome });
const contextA = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
const contextB = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
const pageA = await contextA.newPage();
const pageB = await contextB.newPage();
pageA.on("pageerror", (error) => console.log("A pageerror:", error.message));
pageB.on("pageerror", (error) => console.log("B pageerror:", error.message));

try {
  await waitForHud(pageA, primary);
  await waitForHud(pageB, peer);
  const firstA = await until("A snapshot", () => snapshot(pageA));
  const firstB = await until("B snapshot", () => snapshot(pageB));
  assert.notEqual(firstA.observation.self.id, firstB.observation.self.id, "profiles claim different actors");
  assert.ok(firstA.observation.scene, "A stands in the town");
  assert.ok(firstB.observation.scene, "B stands in the town");
  assert.ok(firstA.observation.scene.actors.some((actor) => actor.actor === firstB.observation.self.id), "A perceives B");
  assert.ok(firstB.observation.scene.actors.some((actor) => actor.actor === firstA.observation.self.id), "B perceives A");
  console.log("actors:", firstA.observation.self.name, "and", firstB.observation.self.name);

  const oldPosition = firstB.identity.position;
  const oldEnvelope = await (await fetch(`${gateway}/v1/realms/${realm}/profiles/${peer}/observation`)).text();
  const catalog = await (await fetch(`${client}/scene/catalog.json`)).json();
  const map = catalog.scenes.find((scene) => scene.scene === firstA.observation.scene.scene);
  assert.ok(map, "the client catalog has the scene");
  const selfA = firstA.observation.scene.self.position;
  const targetA = neighbour(map, selfA);
  assert.ok(targetA, "the primary actor has a walkable neighbour");
  await pageA.evaluate((to) => window.__tolbana.move(to), targetA);
  const movedA = await until("A reaches the target", async () => {
    const current = await snapshot(pageA);
    return current?.observation.scene?.self.position.x === targetA.x && current?.observation.scene?.self.position.y === targetA.y ? current : null;
  });
  const seenByB = await until("B sees A move", async () => {
    const current = await snapshot(pageB);
    const actor = current?.observation.scene?.actors.find((candidate) => candidate.actor === firstA.observation.self.id);
    return actor?.position.x === targetA.x && actor?.position.y === targetA.y && actor.motion === null ? current : null;
  });
  assert.equal(seenByB.observation.scene.actors.filter((actor) => actor.actor === firstA.observation.self.id).length, 1, "A appears once in B's view");

  const selfB = seenByB.observation.scene.self.position;
  const targetB = neighbour(map, selfB);
  assert.ok(targetB, "the peer actor has a walkable neighbour");
  await pageB.evaluate((to) => window.__tolbana.move(to), targetB);
  const movedB = await until("B reaches the target", async () => {
    const current = await snapshot(pageB);
    return current?.observation.scene?.self.position.x === targetB.x && current?.observation.scene?.self.position.y === targetB.y ? current : null;
  });
  const seenByA = await until("A sees B move", async () => {
    const current = await snapshot(pageA);
    const actor = current?.observation.scene?.actors.find((candidate) => candidate.actor === firstB.observation.self.id);
    return actor?.position.x === targetB.x && actor?.position.y === targetB.y && actor.motion === null ? current : null;
  });
  assert.equal(seenByA.observation.scene.actors.filter((actor) => actor.actor === firstB.observation.self.id).length, 1, "B appears once in A's view");

  const cross = (page, base, protocol, commandActor, generation, notBefore, scene, to) => page.evaluate(async ({ base, protocol, commandActor, generation, notBefore, scene, to }) => {
    const send = async (intent, requestId) => {
      const response = await fetch(`${base}/commands`, {
        method: "POST",
        headers: { "Content-Type": "application/json", "Idempotency-Key": requestId },
        body: JSON.stringify({ protocol, command: { actor: commandActor, generation, not_before: notBefore, expires: null, intent } }),
      });
      return { status: response.status, body: await response.json() };
    };
    return {
      move: await send({ move: { scene, to } }, `cross-move-${Date.now()}`),
      act: await send({ act: { opportunity: 0, turn: { acts: [], action: { wait: { minutes: 1 } } } } }, `cross-act-${Date.now()}`),
    };
  }, { base, protocol, commandActor, generation, notBefore, scene, to });
  const fromA = await cross(pageA, `/v1/realms/${realm}/profiles/${primary}`, movedA.observation.protocol, firstB.observation.self.id, firstB.identity.generation, movedA.now, movedA.observation.scene.scene, targetA);
  const fromB = await cross(pageB, `/v1/realms/${realm}/profiles/${peer}`, movedB.observation.protocol, firstA.observation.self.id, firstA.identity.generation, movedB.now, movedB.observation.scene.scene, targetB);
  for (const [side, attempts] of [["A", fromA], ["B", fromB]]) {
    for (const [label, attempt] of Object.entries(attempts)) {
      assert.ok(attempt.status >= 400 || attempt.body.result?.err !== undefined, `${side} cannot ${label} for the other actor`);
      console.log(`cross-${side}-${label}:`, attempt.status, attempt.body.result?.err?.message ?? "refused");
    }
  }

  const beforeReload = await snapshot(pageB);
  await pageB.reload({ waitUntil: "domcontentloaded" });
  await pageB.waitForSelector("#hud:not([hidden])", { timeout: 30_000 });
  const afterReload = await until("B reloads", () => snapshot(pageB));
  assert.equal(afterReload.observation.self.id, beforeReload.observation.self.id, "reload keeps identity");
  assert.equal(afterReload.observation.scene.self.position.x, beforeReload.observation.scene.self.position.x, "reload keeps the real x");
  assert.equal(afterReload.observation.scene.self.position.y, beforeReload.observation.scene.self.position.y, "reload keeps the real y");
  assert.ok(BigInt(afterReload.identity.position) >= BigInt(beforeReload.identity.position), "reload is not older than the last view");

  const savedKey = `tolbana.move.${peer}`;
  assert.equal(await pageB.evaluate((key) => localStorage.getItem(key), savedKey), null, "no pending move is left from the earlier walk");
  let delayedReceipts = 0;
  await pageB.route("**/commands/**", async (route) => {
    if (route.request().method() !== "GET") return route.continue();
    delayedReceipts += 1;
    await new Promise((resolve) => setTimeout(resolve, 1_500));
    await route.continue().catch(() => {});
  });
  const walkFrom = afterReload.observation.scene.self.position;
  const walkTarget = [
    { x: 1, y: 0 },
    { x: -1, y: 0 },
    { x: 0, y: 1 },
    { x: 0, y: -1 },
  ].map((direction) => walkableLine(map, walkFrom, direction, 3)).find((point) => point !== undefined && point !== null);
  assert.ok(walkTarget, "the peer actor has a straight three-tile walk");
  await pageB.evaluate((to) => window.__tolbana.move(to), walkTarget);
  const savedRaw = await until("B remembers the pending move", () => pageB.evaluate((key) => localStorage.getItem(key), savedKey));
  const savedMove = JSON.parse(savedRaw);
  assert.equal(typeof savedMove.requestId, "string");
  assert.ok(savedMove.requestId.length > 0, "the receipt is saved under its request id");
  assert.deepEqual(savedMove.target, walkTarget, "the saved move names the target tile");
  await until("the realm records the pending move", async () => {
    const response = await fetch(`${gateway}/v1/realms/${realm}/profiles/${peer}/commands/${encodeURIComponent(savedMove.requestId)}`);
    if (!response.ok) return null;
    const body = await response.json();
    const record = body.result?.ok?.receipt?.receipt;
    return record === undefined ? null : record;
  });
  await pageB.reload({ waitUntil: "domcontentloaded" });
  await pageB.waitForSelector("#hud:not([hidden])", { timeout: 30_000 });
  await until("the reloaded client forgets the reconciled move", async () => (await pageB.evaluate((key) => localStorage.getItem(key), savedKey)) === null, 30_000);
  const walked = await until("B finishes the saved walk", async () => {
    const current = await snapshot(pageB);
    return current?.observation.scene?.self.position.x === walkTarget.x && current?.observation.scene?.self.position.y === walkTarget.y ? current : null;
  }, 30_000);
  await pageB.unroute("**/commands/**");
  assert.ok(delayedReceipts > 0, "the client had not read the receipt before the reload");
  console.log("pending move reconciles:", walkFrom, "->", walked.observation.scene.self.position);

  const beforeStale = walked;
  const oldObserved = JSON.parse(oldEnvelope).result.ok.observation;
  assert.ok(BigInt(oldObserved.identity.position) < BigInt(beforeStale.identity.position), "the replayed observation is older than the current view");
  let staleServed = 0;
  await pageB.route("**/observation", async (route) => {
    staleServed += 1;
    await route.fulfill({ status: 200, contentType: "application/json", body: oldEnvelope });
  });
  let duringStale = beforeStale;
  for (let sample = 0; sample < 15; sample += 1) {
    await pageB.waitForTimeout(100);
    duringStale = await snapshot(pageB);
    assert.ok(BigInt(duringStale.identity.position) >= BigInt(beforeStale.identity.position), "a replayed observation never moves the realm position back");
    assert.ok(millis(duringStale.now) >= millis(beforeStale.now), "a replayed observation never moves the clock back");
  }
  assert.ok(staleServed >= 2, "every observation in the stale window was replayed");
  await pageB.unroute("**/observation");
  const afterStale = await until("B recovers from the stale window", async () => {
    const current = await snapshot(pageB);
    return current !== null && millis(current.now) > millis(duringStale.now) ? current : null;
  }, 30_000);
  assert.ok(BigInt(afterStale.identity.position) >= BigInt(duringStale.identity.position), "the next real observation never moves the view back");

  const beforeLoss = await snapshot(pageB);
  await pageB.route("**/observation", (route) => route.abort());
  await pageB.waitForFunction(() => {
    const notice = document.getElementById("notice");
    return notice !== null && !notice.hidden && notice.textContent !== null && notice.textContent.startsWith("Lost the realm connection");
  }, { timeout: 15_000 });
  const duringLoss = await snapshot(pageB);
  assert.ok(duringLoss !== null, "the last authoritative snapshot remains");
  assert.equal(duringLoss.identity.position, beforeLoss.identity.position, "no fake state replaces the last snapshot");
  assert.ok(await pageB.locator("#hud").isVisible(), "the town stays visible while disconnected");
  await pageB.unroute("**/observation");
  const recovered = await until("B reconnects", async () => {
    const current = await snapshot(pageB);
    return current !== null && millis(current.now) > millis(beforeLoss.now) ? current : null;
  }, 30_000);
  assert.equal(recovered.observation.self.id, beforeLoss.observation.self.id, "reconnect keeps identity");

  const beforeRestart = await snapshot(pageB);
  execFileSync("bash", [path.join(root, "scripts/mvp/realm.sh"), "restart"], { cwd: root, stdio: "inherit", timeout: 180_000 });
  const afterRestart = await until("B survives the writer restart", async () => {
    const current = await snapshot(pageB);
    return current !== null && current.observation.scene !== null && millis(current.now) > millis(beforeRestart.now) ? current : null;
  }, 60_000);
  assert.equal(afterRestart.observation.self.id, beforeRestart.observation.self.id, "recovery keeps identity");
  assert.equal(afterRestart.observation.scene.self.position.x, beforeRestart.observation.scene.self.position.x, "recovery keeps the spatial x");
  assert.equal(afterRestart.observation.scene.self.position.y, beforeRestart.observation.scene.self.position.y, "recovery keeps the spatial y");
  const afterB = await until("A sees B after recovery", async () => {
    const current = await snapshot(pageA);
    return current?.observation.scene?.actors.some((actor) => actor.actor === beforeRestart.observation.self.id) ? current : null;
  }, 30_000);
  assert.ok(afterB.observation.scene.actors.filter((actor) => actor.actor === beforeRestart.observation.self.id).length === 1, "B appears once in A's view after recovery");
  assertCanonical("after the run", 2);
  console.log("recovered:", afterRestart.observation.self.name, afterRestart.observation.scene.self.position, "at", afterRestart.now);

  for (const [width, height] of [[1280, 720], [1440, 900], [1920, 1080]]) {
    await pageB.setViewportSize({ width, height });
    await pageB.waitForTimeout(500);
    await pageB.screenshot({ path: path.join(evidence, `m8-recovered-${width}x${height}.png`) });
  }

  const square = map.spawns[0].at;
  await pageB.evaluate((to) => window.__tolbana.move(to), square);
  await until("B walks back to the square", async () => {
    const current = await snapshot(pageB);
    return current?.observation.scene?.self.position.x === square.x && current?.observation.scene?.self.position.y === square.y ? current : null;
  }, 60_000);
  const together = await until("both clients see each other in the square", async () => {
    const [a, b] = await Promise.all([snapshot(pageA), snapshot(pageB)]);
    const aSeesB = a?.observation.scene?.actors.find((actor) => actor.actor === b?.observation.self.id);
    const bSeesA = b?.observation.scene?.actors.find((actor) => actor.actor === a?.observation.self.id);
    return aSeesB !== undefined && bSeesA !== undefined ? { a, b } : null;
  }, 30_000);
  assert.equal(together.b.observation.scene.self.position.x, square.x, "B stands on the square tile");
  for (const [width, height] of [[1280, 720], [1440, 900], [1920, 1080]]) {
    await pageA.setViewportSize({ width, height });
    await pageB.setViewportSize({ width, height });
    await pageA.waitForTimeout(500);
    for (const page of [pageA, pageB]) {
      const camera = await page.evaluate(() => window.__tolbana.camera());
      assert.equal(camera.zoom, 2, `${width}x${height}: the two-client view uses the JRPG scale`);
      assert.ok(camera.selfX >= 0 && camera.selfY >= 0, `${width}x${height}: the camera holds the actor`);
    }
    await pageA.screenshot({ path: path.join(evidence, `m8-two-client-a-${width}x${height}.png`) });
    await pageB.screenshot({ path: path.join(evidence, `m8-two-client-b-${width}x${height}.png`) });
  }
  console.log("two clients together:", together.a.observation.self.name, "and", together.b.observation.self.name, "at", square);
  console.log("screenshots:", evidence);
  console.log("stale positions:", oldPosition, afterReload.identity.position, afterStale.identity.position);
} finally {
  await contextA.close();
  await contextB.close();
  await browser.close();
}

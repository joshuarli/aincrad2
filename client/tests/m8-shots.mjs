import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import { chromium } from "playwright-core";

const root = path.resolve(import.meta.dirname, "../..");
const realm = process.env.A2_MVP_REALM ?? "tolbana-mvp";
const profile = process.env.A2_MVP_PROFILE ?? "mvp-kirito";
const client = process.env.A2_CLIENT_URL ?? "http://127.0.0.1:5173";
const gateway = process.env.A2_GATEWAY_URL ?? "http://127.0.0.1:8787";
const evidence = path.join(root, ".work/mvp-evidence");
const sizes = [[1280, 720], [1440, 900], [1920, 1080]];
mkdirSync(evidence, { recursive: true });

const chrome = [
  process.env.A2_CHROME,
  path.join(homedir(), "Library/Caches/ms-playwright/chromium-1248/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"),
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
].filter((candidate) => candidate !== undefined).find((candidate) => existsSync(candidate));
if (chrome === undefined) throw new Error("no Chrome executable; set A2_CHROME");

function snapshot(page) {
  return page.evaluate(() => window.__tolbana?.snapshot() ?? null);
}

function camera(page) {
  return page.evaluate(() => window.__tolbana?.camera() ?? null);
}

async function until(label, probe, timeout = 30_000) {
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

function span(left, right) {
  return Math.max(Math.abs(left.x - right.x), Math.abs(left.y - right.y));
}

function screenPosition(state) {
  const left = state.scrollX + (state.width - state.viewWidth) / 2;
  const top = state.scrollY + (state.height - state.viewHeight) / 2;
  return { x: (state.selfX - left) * state.zoom, y: (state.selfY - top) * state.zoom };
}

const browser = await chromium.launch({ headless: true, executablePath: chrome });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
const page = await context.newPage();
page.on("pageerror", (error) => console.log("pageerror:", error.message));
try {
  await page.goto(`${client}/?profile=${profile}`, { waitUntil: "domcontentloaded" });
  await page.waitForSelector("#hud:not([hidden])", { timeout: 30_000 });
  const first = await until("the first snapshot", () => snapshot(page));
  const catalog = await (await fetch(`${client}/scene/catalog.json`)).json();
  const map = catalog.scenes.find((scene) => scene.scene === first.observation.scene.scene);
  assert.ok(map, "the catalog has the scene");
  const tileAt = (point) => map.tiles[point.y * map.width + point.x];
  const walkable = (point) => point.x >= 0 && point.y >= 0 && point.x < map.width && point.y < map.height
    && ["floor", "grass", "door"].includes(tileAt(point));

  const walkTo = async (target, label) => {
    const current = (await snapshot(page)).observation.scene.self.position;
    if (current.x === target.x && current.y === target.y) return;
    await page.evaluate((to) => window.__tolbana.move(to), target);
    await until(label, async () => {
      const here = (await snapshot(page))?.observation.scene?.self.position;
      return here !== undefined && here.x === target.x && here.y === target.y;
    });
  };

  const assertFraming = async (label, width, height) => {
    const state = await until("the camera", () => camera(page));
    assert.equal(state.zoom, 2, `${label}: the default view is 2x`);
    const at = screenPosition(state);
    assert.ok(at.x >= 0 && at.x <= width, `${label} ${width}x${height}: the actor's x ${at.x} is on screen`);
    assert.ok(at.y >= 0 && at.y <= height, `${label} ${width}x${height}: the actor's y ${at.y} is on screen`);
    if (label === "town") {
      assert.ok(Math.abs(at.x - width / 2) <= 8, `${label} ${width}x${height}: the camera holds the actor at x ${at.x}, not ${width / 2}`);
    }
    if (label === "npc" || label === "shop") {
      assert.ok(state.anchorY < 0.44, `${label} ${width}x${height}: the open window lifts the actor (anchor ${state.anchorY.toFixed(3)})`);
      const panel = await page.locator("#panel").boundingBox();
      assert.ok(panel !== null, `${label} ${width}x${height}: the window is drawn`);
      const head = { x: at.x, y: at.y - 20 };
      const covered = head.x >= panel.x && head.x <= panel.x + panel.width && head.y >= panel.y && head.y <= panel.y + panel.height;
      assert.ok(!covered, `${label} ${width}x${height}: the actor at ${at.x.toFixed(0)},${at.y.toFixed(0)} is not under the window at ${panel.x.toFixed(0)},${panel.y.toFixed(0)}`);
    }
    return { at, state };
  };

  const shoot = async (label, prepare, close = true) => {
    for (const [width, height] of sizes) {
      await page.setViewportSize({ width, height });
      await page.waitForTimeout(450);
      await prepare();
      await page.waitForTimeout(350);
      await assertFraming(label, width, height);
      await page.screenshot({ path: path.join(evidence, `m8-${label}-${width}x${height}.png`) });
      if (close) await page.evaluate(() => window.__tolbana.close());
    }
  };

  const spawn = map.spawns[0];
  assert.ok(spawn, "the scene has an arrival spawn");
  await walkTo(spawn.at, "walking to the square");
  await shoot("town", async () => {
    await page.evaluate(() => window.__tolbana.close());
  }, false);

  for (const [width, height] of sizes) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(450);
    const from = (await snapshot(page)).observation.scene.self.position;
    const directions = [[1, 0], [-1, 0], [0, 1], [0, -1]];
    const line = (dx, dy) => {
      for (let step = 1; step <= 4; step += 1) {
        if (!walkable({ x: from.x + dx * step, y: from.y + dy * step })) return null;
      }
      return { x: from.x + dx * 4, y: from.y + dy * 4 };
    };
    const target = directions.map(([dx, dy]) => line(dx, dy)).find((point) => point !== null);
    assert.ok(target, `${width}x${height}: the actor has a four-tile walk`);
    await page.evaluate((to) => window.__tolbana.move(to), target);
    await page.waitForTimeout(140);
    await assertFraming("walk", width, height);
    await page.screenshot({ path: path.join(evidence, `m8-walk-${width}x${height}.png`) });
    await until("the walk finishes", async () => {
      const here = (await snapshot(page))?.observation.scene?.self.position;
      return here !== undefined && here.x === target.x && here.y === target.y;
    });
    await walkTo(from, "walking back from the walk frame");
  }

  const nearest = async () => {
    const current = await snapshot(page);
    const here = current.observation.scene.self.position;
    return [...current.observation.scene.actors]
      .filter((candidate) => candidate.motion === null || candidate.motion === undefined)
      .sort((left, right) => span(left.position, here) - span(right.position, here) || left.actor - right.actor)[0];
  };
  const actor = await nearest();
  assert.ok(actor, "someone stands in the square");
  const beside = [
    { x: actor.position.x, y: actor.position.y - 1 },
    { x: actor.position.x + 1, y: actor.position.y },
    { x: actor.position.x - 1, y: actor.position.y },
    { x: actor.position.x, y: actor.position.y + 1 },
  ].filter(walkable).sort((left, right) => span(left, first.observation.scene.self.position) - span(right, first.observation.scene.self.position))[0];
  assert.ok(beside, "the resident has a walkable neighbour");
  await walkTo(beside, "walking beside the resident");
  await page.evaluate((id) => window.__tolbana.openActor(id), actor.actor);
  await page.waitForTimeout(400);
  await shoot("npc", async () => {
    await page.evaluate((id) => window.__tolbana.openActor(id), actor.actor);
  });

  await page.waitForTimeout(1_200);
  const closedCamera = await camera(page);
  assert.ok(closedCamera.anchorY > 0.48, `the camera eases back after the window closes (anchor ${closedCamera.anchorY.toFixed(3)})`);

  await page.setViewportSize({ width: 1440, height: 900 });
  await page.waitForTimeout(300);
  const fps = await page.evaluate(() => new Promise((resolve) => {
    let frames = 0;
    const started = performance.now();
    const tick = (now) => {
      frames += 1;
      if (now - started < 2000) requestAnimationFrame(tick);
      else resolve((frames / (now - started)) * 1000);
    };
    requestAnimationFrame(tick);
  }));
  const payload = await (await fetch(`${gateway}/v1/realms/${realm}/profiles/${profile}/observation`)).text();
  console.log("presentation:", fps.toFixed(1), "fps at 1440x900 ·", payload.length, "byte observation");
  console.log("inspected resident:", actor.name, "at", actor.position);
  console.log("screenshots:", evidence);
} finally {
  await context.close();
  await browser.close();
}

import assert from "node:assert/strict";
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
  const walkable = (point) => point.x >= 0 && point.y >= 0 && point.x < map.width && point.y < map.height
    && ["floor", "grass", "door"].includes(map.tiles[point.y * map.width + point.x]);

  const nearestActor = async () => {
    const current = await until("a snapshot for the resident", () => snapshot(page));
    const here = current.observation.scene.self.position;
    return [...current.observation.scene.actors]
      .filter((candidate) => candidate.motion === null || candidate.motion === undefined)
      .sort((left, right) => span(left.position, here) - span(right.position, here) || left.actor - right.actor)[0];
  };

  const beside = (actor) => [
    { x: actor.position.x, y: actor.position.y - 1 },
    { x: actor.position.x + 1, y: actor.position.y },
    { x: actor.position.x - 1, y: actor.position.y },
    { x: actor.position.x, y: actor.position.y + 1 },
  ].filter(walkable).sort((left, right) => {
    const here = first.observation.scene.self.position;
    return span(left, here) - span(right, here);
  })[0];

  const walkTo = async (target, label) => {
    await page.evaluate((to) => window.__tolbana.move(to), target);
    await until(label, async () => {
      const current = await snapshot(page);
      const here = current?.observation.scene?.self.position;
      return here !== undefined && here.x === target.x && here.y === target.y ? current : null;
    });
  };

  const shoot = async (label, prepare, close = true) => {
    for (const [width, height] of [[1280, 720], [1440, 900], [1920, 1080]]) {
      await page.setViewportSize({ width, height });
      await page.waitForTimeout(450);
      await prepare();
      await page.waitForTimeout(250);
      await page.screenshot({ path: path.join(evidence, `m7-${label}-${width}x${height}.png`) });
      if (close) await page.evaluate(() => window.__tolbana.close());
    }
  };

  const spawn = map.spawns[0];
  assert.ok(spawn, "the scene has an arrival spawn");
  await walkTo(spawn.at, "walking to the square");
  await shoot("town", async () => {
    await page.evaluate(() => window.__tolbana.close());
  }, false);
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

  const start = (await snapshot(page)).observation.scene.self.position;
  const straight = (dx, dy, length) => {
    for (let step = 1; step <= length; step += 1) {
      if (!walkable({ x: start.x + dx * step, y: start.y + dy * step })) return null;
    }
    return { x: start.x + dx * length, y: start.y + dy * length };
  };
  const walkTarget = [[1, 0], [-1, 0], [0, -1], [0, 1]]
    .map(([dx, dy]) => straight(dx, dy, 6))
    .find((point) => point !== null);
  assert.ok(walkTarget, "the avatar has a straight six-tile walk");
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.evaluate((to) => window.__tolbana.move(to), walkTarget);
  await page.waitForTimeout(120);
  await page.screenshot({ path: path.join(evidence, "m7-walk-1440x900.png") });
  await until("the walk finishes", async () => {
    const current = await snapshot(page);
    const here = current?.observation.scene?.self.position;
    return here !== undefined && here.x === walkTarget.x && here.y === walkTarget.y ? current : null;
  });
  await page.evaluate(() => window.__tolbana.close());

  const actor = await nearestActor();
  assert.ok(actor, "someone stands in the square");
  const target = beside(actor);
  assert.ok(target, "the actor has a walkable neighbour");
  await walkTo(target, "walking beside the resident");
  await page.evaluate((id) => window.__tolbana.openActor(id), actor.actor);
  await page.waitForTimeout(400);
  await shoot("dialogue", async () => {
    await page.evaluate((id) => window.__tolbana.openActor(id), actor.actor);
  });

  const vendorAnchor = map.anchors.find((anchor) => anchor.kind === "vendor" && anchor.target_id !== null);
  assert.ok(vendorAnchor, "the scene has a vendor anchor");
  const vendorId = vendorAnchor.target_id;
  await walkTo(vendorAnchor.at, "walking to the vendor");
  await shoot("shop", async () => {
    await page.evaluate((id) => window.__tolbana.openShop(id), vendorId);
  });

  await page.setViewportSize({ width: 1440, height: 900 });
  await page.evaluate(() => window.__tolbana.setDev(true));
  await page.evaluate((id) => window.__tolbana.openActor(id), actor.actor);
  await page.waitForTimeout(300);
  await page.screenshot({ path: path.join(evidence, "m7-dev-1440x900.png") });
  await page.evaluate(() => window.__tolbana.setDev(false));
  await page.evaluate(() => window.__tolbana.close());

  const here = (await snapshot(page)).observation.scene.self.position;
  const trees = [];
  for (let y = 0; y < map.height; y += 1) for (let x = 0; x < map.width; x += 1) {
    if (map.tiles[y * map.width + x] === "tree") trees.push({ x, y });
  }
  const candidates = trees
    .map((point) => ({ tree: point, stand: { x: point.x, y: point.y - 1 } }))
    .filter((entry) => walkable(entry.stand))
    .sort((left, right) => span(left.stand, here) - span(right.stand, here));
  const tree = candidates.find((entry) => entry.tree.x >= 8 && entry.tree.x <= 16 && entry.tree.y >= 16 && entry.tree.y <= 24) ?? candidates[0];
  assert.ok(tree, "a tree has a walkable northern tile");
  await walkTo(tree.stand, "walking behind a tree");
  await page.waitForTimeout(300);
  await page.screenshot({ path: path.join(evidence, "m7-depth-1440x900.png") });

  console.log("inspected resident:", actor.name, "at", actor.position, "and vendor:", vendorAnchor.label, "at", vendorAnchor.at);
  console.log("walk target:", walkTarget, "depth tile:", tree.stand, "tree:", tree.tree);
  console.log("screenshots:", evidence);
} finally {
  await context.close();
  await browser.close();
}

import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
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

async function until(label, probe, timeout = 30_000) {
  const started = Date.now();
  while (Date.now() - started < timeout) {
    const value = await probe();
    if (value) return value;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`${label} timed out after ${timeout} ms`);
}

function envelope(body) {
  return body?.result?.ok?.observation ?? null;
}

function held(state, kind) {
  const self = state.observation.self;
  return self.larder.pantry.filter((entry) => entry.kind === kind).reduce((total, entry) => total + entry.qty, 0)
    + self.inventory.filter((entry) => entry.kind === kind).reduce((total, entry) => total + entry.qty, 0);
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
  const vendor = map.anchors.find((anchor) => anchor.kind === "vendor" && anchor.target_id !== null);
  assert.ok(vendor, "the scene has a vendor anchor");
  const vendorId = vendor.target_id;
  await page.evaluate((to) => window.__tolbana.move(to), vendor.at);
  await until("walking to the vendor", async () => {
    const here = (await snapshot(page))?.observation.scene?.self.position;
    return here !== undefined && here.x === vendor.at.x && here.y === vendor.at.y;
  }, 60_000);
  await page.evaluate((id) => window.__tolbana.openShop(id), vendorId);
  await page.waitForTimeout(400);

  const resuming = process.env.A2_PURCHASE_REQUEST ?? null;
  const current = await snapshot(page);
  const baselinePath = process.env.A2_PURCHASE_BASELINE ?? path.join(root, ".work/mvp/smoke/observation.json");
  const baseline = existsSync(baselinePath) ? envelope(JSON.parse(readFileSync(baselinePath, "utf8"))) : null;
  const shop = current.observation.here.vendors.find((line) => line.vendor === vendorId);
  assert.ok(shop, "the observation lists the vendor's stock");
  let rowText = "the open purchase";
  let requestId = resuming;
  let item = null;
  let price = 0;
  if (resuming === null) {
    const buy = page.locator("#panel button.buy-button:not([disabled])").first();
    await buy.waitFor({ state: "visible", timeout: 10_000 });
    rowText = await buy.evaluate((button) => button.closest(".stock-row")?.innerText.replaceAll("\n", " · ") ?? "the first purchase");
    await buy.click();
    requestId = await until("the pending purchase is remembered", async () => {
      const raw = await page.evaluate((key) => localStorage.getItem(key), `tolbana.pending.${profile}`);
      return raw === null ? null : JSON.parse(raw).requestId;
    }, 15_000);
    console.log("purchase submitted:", rowText, "request", requestId, "· world", current.now);
  } else {
    assert.ok(baseline !== null, "a resumed purchase needs the clean-realm observation for its before state");
    assert.equal(baseline.identity.release, current.identity.release, "the baseline is from the same release");
    assert.equal(baseline.observation.self.id, current.observation.self.id, "the baseline is the same actor");
    const bought = shop.stock.filter((line) => held(current, line.kind) === held(baseline, line.kind) + 1)
      .map((line) => ({ line, entry: catalog.items.find((candidate) => candidate.kind === line.kind) }))
      .filter((candidate) => candidate.entry !== undefined);
    assert.equal(bought.length, 1, `the baseline and the live realm show one purchase at this vendor: ${JSON.stringify(bought.map((candidate) => candidate.entry.name))}`);
    item = bought[0].entry;
    price = bought[0].line.buy_price;
    rowText = `${item.name} · ${price} col`;
    console.log("resuming the submitted purchase:", requestId, "·", rowText, "· world", current.now);
  }

  if (item === null) {
    const itemName = rowText.split(" · ")[0].trim();
    item = catalog.items.find((entry) => entry.name === itemName)
      ?? catalog.items.find((entry) => rowText.startsWith(entry.name));
    assert.ok(item, `the catalog names the purchased item: ${rowText}`);
    price = Number((rowText.match(/(\d+) col/) ?? [])[1]);
  }
  assert.ok(item !== undefined, `the purchase names an item: ${rowText}`);
  assert.ok(Number.isInteger(price) && price > 0, `the row quotes a price: ${rowText}`);

  const receiptOf = async () => {
    if (requestId === null) return null;
    const body = await (await fetch(`${gateway}/v1/realms/${realm}/profiles/${profile}/commands/${requestId}`)).json();
    return body.result?.ok?.receipt ?? null;
  };
  const durable = await receiptOf();
  const already = durable?.receipt?.state === "applied";
  assert.ok(!already || baseline !== null, "an applied purchase needs the clean-realm observation for its before state");
  const before = already ? baseline : current;
  assert.ok(before !== null, "the purchase has a before state");
  const beforeCol = before.observation.self.col;
  const beforeGoods = held(before, item.kind);

  let applied = already ? current : null;
  if (applied === null) {
    applied = await until("the purchase applies at the actor's next decision", async () => {
      let now = await snapshot(page);
      if (now !== null && now.observation.self.col < beforeCol) return now;
      const error = await page.locator("#notice.error").count();
      if (error > 0) {
        await page.reload({ waitUntil: "domcontentloaded" });
        await page.waitForSelector("#hud:not([hidden])", { timeout: 30_000 });
        now = await snapshot(page);
      }
      return now !== null && now.observation.self.col < beforeCol ? now : null;
    }, 40 * 60_000);
  }
  const appliedReceipt = (await receiptOf())?.receipt ?? durable?.receipt ?? null;
  assert.equal(appliedReceipt?.state, "applied", "the durable receipt applied");
  const afterGoods = held(applied, item.kind);
  assert.equal(applied.observation.self.col, beforeCol - price, `${item.name} costs the quoted ${price} col`);
  assert.ok(afterGoods === beforeGoods + 1, `${item.name} adds one to the larder or pack (${beforeGoods} -> ${afterGoods})`);
  const receipt = (await page.locator("#receipt").innerText()).replaceAll("\n", " · ");
  console.log("purchase applied:", beforeCol, "->", applied.observation.self.col, "col ·", item.name, `${beforeGoods} -> ${afterGoods}`, "·", receipt, "· durable", appliedReceipt.state);

  await page.evaluate((id) => window.__tolbana.openShop(id), vendorId);
  await page.waitForTimeout(400);
  for (const [width, height] of sizes) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(500);
    await page.screenshot({ path: path.join(evidence, `m8-shop-${width}x${height}.png`) });
  }

  await page.reload({ waitUntil: "domcontentloaded" });
  await page.waitForSelector("#hud:not([hidden])", { timeout: 30_000 });
  const refreshed = await until("the refreshed snapshot", () => snapshot(page), 30_000);
  assert.equal(refreshed.observation.self.col, applied.observation.self.col, "the refreshed purse keeps the purchase");
  assert.equal(held(refreshed, item.kind), afterGoods, `the refreshed larder keeps the ${item.name}`);
  assert.equal(await page.evaluate((key) => localStorage.getItem(key), `tolbana.pending.${profile}`), null, "no pending purchase is left");
  for (const [width, height] of sizes) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(500);
    await page.screenshot({ path: path.join(evidence, `m8-refresh-${width}x${height}.png`) });
  }
  const record = {
    request_id: requestId,
    item: item.name,
    item_kind: item.kind,
    price,
    col_before: beforeCol,
    col_after: applied.observation.self.col,
    goods_before: beforeGoods,
    goods_after: afterGoods,
    receipt,
    gateway_receipt: appliedReceipt,
    baseline: already ? baselinePath : "the live shop before the click",
    applied_at: applied.now,
    refreshed_at: refreshed.now,
  };
  writeFileSync(path.join(evidence, "m8-purchase.json"), `${JSON.stringify(record, null, 2)}\n`);
  console.log("purchase persisted across refresh:", JSON.stringify(record));
} finally {
  await context.close();
  await browser.close();
}

import type { Action, Assertion, PerceivedPlayer, RelationshipStatus, SceneActor, SceneSocial, Turn, VendorId, VendorStock } from "@aincrad/sdk/protocol";

import type { CatalogItem, SceneAnchor, SceneCatalog, SceneDescription, TilePoint } from "./catalog";
import { readReceipt, submitAct, type Receipt, type Snapshot } from "./gateway";
import { drawAvatarPortrait } from "./textures";

const TERMINAL: ReadonlyArray<Receipt["state"]> = ["applied", "rejected", "superseded", "expired"];
const POLL_MILLIS = 750;
const POLL_LIMIT = 3_600;

export interface InteractionHost {
  realm: string;
  profile: string;
  catalog: SceneCatalog;
  current(): Snapshot | null;
  refresh(): Promise<void>;
  report(text: string, error?: boolean): void;
  receipt(text: string, error?: boolean): void;
  walk(to: TilePoint): void;
}

type Mode = { kind: "actor"; actor: number } | { kind: "shop"; vendor: number };
type Target = { kind: "actor"; actor: SceneActor } | { kind: "shop"; vendor: number; label: string };

interface BuyDetail {
  name: string;
  price: number;
  walletBefore: number;
}

interface PendingRecord {
  requestId: string;
  label: string;
  kind: "tell" | "confide" | "buy";
  detail: BuyDetail | null;
}

function element<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (found === null) throw new Error(`missing #${id}`);
  return found as T;
}

function node<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string, text?: string): HTMLElementTagNameMap[K] {
  const made = document.createElement(tag);
  if (className !== undefined) made.className = className;
  if (text !== undefined) made.textContent = text;
  return made;
}

function distance(left: TilePoint, right: TilePoint): number {
  return Math.max(Math.abs(left.x - right.x), Math.abs(left.y - right.y));
}

function delay(milliseconds: number): Promise<void> {
  return new Promise((resolve) => window.setTimeout(resolve, milliseconds));
}

function words(value: unknown): string {
  return String(value).replaceAll("-", " ");
}

function condition(player: PerceivedPlayer): string {
  const hurt = player.hurt;
  const parts: string[] = [];
  if (hurt.bleeding) parts.push("bleeding");
  if (hurt.open > 0) parts.push(`${hurt.open} open ${hurt.open === 1 ? "wound" : "wounds"}`);
  if (hurt.unset) parts.push("a wound that wants setting");
  if (hurt.infection > 0) parts.push(`infection at stage ${hurt.infection}`);
  if (hurt.dressing > 0) parts.push("dressed");
  return parts.length === 0 ? "Unhurt" : parts.join(", ");
}

function reading(player: PerceivedPlayer | undefined): string {
  if (player === undefined) return "You cannot read how they are from here.";
  const hurt = player.hurt;
  if (hurt.bleeding || hurt.open > 0 || hurt.unset || hurt.infection > 0) return "They carry an injury plainly.";
  if (hurt.dressing > 0) return "They move carefully around a dressed wound.";
  return "They look whole and unhurried.";
}

function acquaintance(relation: RelationshipStatus | undefined): string {
  if (relation === undefined) return "You do not know them yet.";
  if (relation.friend) return "A friend, by the small things you remember together.";
  if (relation.familiarity > 0 || relation.affinity > 0) return "You have spoken before, though the tie is still thin.";
  return "A stranger, though not an unfriendly one.";
}

function tie(relation: RelationshipStatus | undefined): string {
  if (relation === undefined) return "A stranger; you hold no tie to them";
  const parts = [
    relation.friend ? "Friend" : "Not yet a friend",
    `affinity ${relation.affinity}`,
    `trust ${relation.trust}`,
    `respect ${relation.respect}`,
    `familiarity ${relation.familiarity}`,
  ];
  if (relation.occupation !== null && relation.occupation !== undefined) parts.push("a trade on record");
  if (relation.dead) parts.push("counted dead");
  return parts.join(" · ");
}

function refusal(failure: string | null | undefined, kind: "tell" | "confide" | "buy"): string {
  switch (failure) {
    case "too-far": return "You are too far away.";
    case "target-unavailable": return kind === "buy" ? "The counter is not open to you." : "They are no longer available.";
    case "not-at-location": return "You are in the wrong place.";
    case "not-allowed-here": return kind === "confide" ? "They are not ready to take a confidence." : "You cannot do that here.";
    case "invalid-params": return kind === "confide" ? "You have not earned their confidence." : "The world will not allow that yet.";
    case "insufficient-col": return "You do not have enough col.";
    case "missing-items": return "The store no longer has that.";
    case "no-room": return "You have no room for that.";
    case "route-barred": return "The way is not open.";
    default: return failure === null || failure === undefined ? "The world will not allow that yet." : `The realm refused it (${words(failure)}).`;
  }
}

function carried(snapshot: Snapshot, kind: number): number {
  const inventory = snapshot.observation.self.inventory
    .filter((entry) => entry.kind === kind)
    .reduce((total, entry) => total + entry.qty, 0);
  const pantry = snapshot.observation.self.larder.pantry
    .filter((entry) => entry.kind === kind)
    .reduce((total, entry) => total + entry.qty, 0);
  return inventory + pantry;
}

function receiptOutcome(receipt: Receipt, kind: "tell" | "confide" | "buy", detail: BuyDetail | null, after: number | undefined): string {
  if (receipt.state === "rejected") return `Refused: ${receipt.reason === null || receipt.reason === undefined ? "the realm refused it" : words(receipt.reason)}.`;
  if (receipt.state === "superseded") return "A later decision replaced this one before it settled.";
  if (receipt.state === "expired") return "The decision expired before the world settled it.";
  const failure = receipt.result?.act_failures[0]?.[1];
  if (failure !== undefined) return refusal(failure, kind);
  if (kind === "buy" && detail !== null) {
    const paid = after === undefined ? null : detail.walletBefore - after;
    if (paid !== null && paid !== detail.price) return `Bought ${detail.name}; the counter charged ${paid} col, not the quoted ${detail.price}.`;
    return `Bought ${detail.name} for ${detail.price} col.`;
  }
  return kind === "tell" ? "You told them what you know." : "You confided in them.";
}

export class InteractionPanel {
  private readonly host: InteractionHost;
  private readonly root: HTMLElement;
  private readonly place: HTMLElement;
  private readonly name: HTMLElement;
  private readonly hp: HTMLElement;
  private readonly hpText: HTMLElement;
  private readonly devLine: HTMLElement;
  private readonly prompt: HTMLElement;
  private readonly promptText: HTMLElement;
  private mode: Mode | null = null;
  private lastActor: SceneActor | null = null;
  private status = "";
  private pending = false;
  private dev = new URLSearchParams(window.location.search).has("dev");
  private hudSignature = "";
  private panelSignature = "";

  constructor(host: InteractionHost) {
    this.host = host;
    this.root = element<HTMLElement>("panel");
    this.place = element<HTMLElement>("hud-place");
    this.name = element<HTMLElement>("hud-name");
    this.hp = element<HTMLElement>("hud-hp");
    this.hpText = element<HTMLElement>("hud-hp-text");
    this.devLine = element<HTMLElement>("hud-dev");
    this.prompt = element<HTMLElement>("prompt");
    this.promptText = element<HTMLElement>("prompt-text");
    document.body.classList.toggle("dev", this.dev);
    const saved = this.savedPending();
    if (saved !== null) {
      this.pending = true;
      this.status = `Settling ${saved.label}…`;
      this.host.receipt(`Pending — ${saved.label}`);
      this.render();
      void this.settleSaved(saved);
    }
  }

  selectedActor(): number | null {
    return this.mode?.kind === "actor" ? this.mode.actor : null;
  }

  isOpen(): boolean {
    return this.mode !== null;
  }

  placeWindow(top: boolean): void {
    document.body.classList.toggle("panel-top", top);
  }

  setDev(dev: boolean): void {
    this.dev = dev;
    document.body.classList.toggle("dev", dev);
    this.panelSignature = "";
    this.hudSignature = "";
    this.render();
  }

  openActor(actor: number): void {
    const snapshot = this.host.current();
    this.lastActor = snapshot?.observation.scene?.actors.find((candidate) => candidate.actor === actor) ?? null;
    this.mode = { kind: "actor", actor };
    this.status = "";
    this.render();
  }

  openShop(vendor: number): void {
    this.mode = { kind: "shop", vendor };
    this.status = "";
    this.prompt.hidden = true;
    this.render();
  }

  close(): void {
    this.mode = null;
    this.status = "";
    this.render();
  }

  interact(): boolean {
    const snapshot = this.host.current();
    if (snapshot === null || this.mode !== null) return false;
    const target = this.target(snapshot);
    if (target === null) return false;
    if (target.kind === "actor") this.openActor(target.actor.actor);
    else this.openShop(target.vendor);
    return true;
  }

  handleKey(event: KeyboardEvent): boolean {
    if (event.key === "F2") {
      this.setDev(!this.dev);
      return true;
    }
    if (event.key === "Escape" && this.mode !== null) {
      this.close();
      return true;
    }
    if ((event.key === "e" || event.key === "E") && !event.repeat && this.mode === null) {
      return this.interact();
    }
    return false;
  }

  update(): void {
    this.render();
  }

  private scene(snapshot: Snapshot): SceneDescription | null {
    const here = snapshot.observation.scene;
    if (here === null || here === undefined) return null;
    return this.host.catalog.scenes.find((candidate) => candidate.scene === here.scene) ?? null;
  }

  private opportunity(snapshot: Snapshot): number | null {
    const slot = snapshot.opportunities.find((candidate) => candidate.actor === snapshot.observation.self.id);
    return slot === undefined ? null : slot.id;
  }

  private storageKey(): string {
    return `tolbana.pending.${this.host.profile}`;
  }

  private savedPending(): PendingRecord | null {
    try {
      const raw = localStorage.getItem(this.storageKey());
      if (raw === null) return null;
      const record = JSON.parse(raw) as PendingRecord;
      if (typeof record.requestId !== "string" || typeof record.label !== "string" || !["tell", "confide", "buy"].includes(record.kind)) return null;
      return record;
    } catch {
      return null;
    }
  }

  private remember(record: PendingRecord): void {
    try {
      localStorage.setItem(this.storageKey(), JSON.stringify(record));
    } catch {
      // The receipt still settles; only reconciliation after a reload is lost.
    }
  }

  private forget(requestId: string): void {
    try {
      if (this.savedPending()?.requestId === requestId) localStorage.removeItem(this.storageKey());
    } catch {
      // A storage failure never changes what the world did.
    }
  }

  private async settleSaved(record: PendingRecord): Promise<void> {
    try {
      let receipt = await readReceipt(this.host.realm, this.host.profile, record.requestId);
      for (let attempt = 0; attempt < POLL_LIMIT && !TERMINAL.includes(receipt.state); attempt += 1) {
        this.status = `Settling ${record.label} (${receipt.state})…`;
        this.renderStatus();
        await delay(POLL_MILLIS);
        receipt = await readReceipt(this.host.realm, this.host.profile, record.requestId);
      }
      if (!TERMINAL.includes(receipt.state)) {
        this.status = `${record.label} is still pending; the world has not settled it yet.`;
        this.host.receipt(`Pending — ${this.status}`);
        return;
      }
      this.forget(record.requestId);
      await this.host.refresh();
      const after = this.host.current()?.observation.self.col;
      this.status = receiptOutcome(receipt, record.kind, record.detail, after);
      const failed = receipt.state !== "applied" || (receipt.result?.act_failures.length ?? 0) > 0;
      this.host.receipt(`${failed ? "Refused" : "Applied"} — ${this.status}`, failed);
      this.host.report(this.status, failed);
    } catch (error) {
      if (error instanceof Error && /HTTP 4\d\d/.test(error.message)) this.forget(record.requestId);
      this.status = error instanceof Error ? error.message : String(error);
      this.host.receipt(`Pending — ${this.status}`, true);
      this.host.report(this.status, true);
    } finally {
      this.pending = false;
      this.render();
    }
  }

  private target(snapshot: Snapshot): Target | null {
    const scene = snapshot.observation.scene;
    const compiled = this.scene(snapshot);
    if (scene === null || scene === undefined || compiled === null) return null;
    const here = scene.self.position;
    const near = scene.actors
      .map((actor) => ({ actor, span: distance(actor.position, here) }))
      .filter((entry) => entry.span <= scene.reach)
      .sort((left, right) => left.span - right.span || left.actor.actor - right.actor.actor);
    const shops = compiled.anchors
      .filter((anchor) => anchor.kind === "vendor" && anchor.target_id !== null && snapshot.observation.here.vendors.some((vendor) => vendor.vendor === anchor.target_id))
      .map((anchor) => ({ anchor, span: distance(anchor.at, here) }))
      .filter((entry) => entry.span <= scene.reach)
      .sort((left, right) => left.span - right.span || (left.anchor.target_id ?? 0) - (right.anchor.target_id ?? 0));
    const actor = near[0];
    const shop = shops[0];
    if (actor !== undefined && (shop === undefined || actor.span <= shop.span)) return { kind: "actor", actor: actor.actor };
    if (shop !== undefined && shop.anchor.target_id !== null) return { kind: "shop", vendor: shop.anchor.target_id, label: shop.anchor.label };
    return null;
  }

  private render(): void {
    const snapshot = this.host.current();
    this.renderHud(snapshot);
    if (this.mode === null) {
      this.root.hidden = true;
      this.panelSignature = "closed";
      return;
    }
    const signature = this.signature(snapshot);
    if (signature === this.panelSignature) {
      this.renderStatus();
      return;
    }
    this.panelSignature = signature;
    this.root.hidden = false;
    this.prompt.hidden = true;
    this.root.replaceChildren();
    const close = node("button", "panel-close", "×");
    close.setAttribute("aria-label", "Close");
    close.addEventListener("click", () => this.close());
    this.root.append(close);
    if (this.mode.kind === "actor") this.renderActor(snapshot, this.mode.actor);
    else this.renderShop(snapshot, this.mode.vendor);
    const status = node("p", "panel-status", this.status);
    status.id = "panel-status";
    status.setAttribute("role", "status");
    this.root.append(status);
  }

  private signature(snapshot: Snapshot | null): string {
    const mode = this.mode;
    if (mode === null) return "closed";
    const name = mode.kind === "actor" ? `actor:${mode.actor}` : `shop:${mode.vendor}`;
    if (snapshot === null) return `${name}|none|${this.pending}|${this.status}|${this.dev}`;
    const scene = snapshot.observation.scene;
    const self = scene?.self;
    const base = `${name}|${this.pending}|${this.status}|${this.dev}|${snapshot.observation.self.col}|${self?.position.x},${self?.position.y}|${this.opportunity(snapshot)}`;
    if (mode.kind === "actor") {
      const actor = scene?.actors.find((candidate) => candidate.actor === mode.actor) ?? null;
      const perceived = snapshot.observation.here.players.find((candidate) => candidate.player === actor?.actor);
      const relation = snapshot.observation.relationships.find((candidate) => candidate.player === actor?.actor);
      const social = actor?.social.map((action) => `${action.kind}:${action.available}:${action.refusal ?? ""}:${action.tell?.fact.kind ?? ""},${action.tell?.fact.a ?? ""},${action.tell?.fact.b ?? ""}`).join(",") ?? "";
      return `${base}|${actor?.name}|${actor?.appearance.variant},${actor?.appearance.weapon}|${actor?.position.x},${actor?.position.y}|${social}|${perceived === undefined ? "" : condition(perceived)}|${relation?.affinity},${relation?.trust},${relation?.friend},${relation?.familiarity}`;
    }
    const vendor = snapshot.observation.here.vendors.find((candidate) => candidate.vendor === mode.vendor);
    const stock = vendor?.stock.map((line) => `${line.kind}:${line.buy_price}`).join(",") ?? "";
    return `${base}|${vendor?.vendor}|${stock}|${scene?.reach}`;
  }

  private renderHud(snapshot: Snapshot | null): void {
    if (snapshot === null) {
      if (this.hudSignature !== "none") {
        this.hudSignature = "none";
        this.name.textContent = "";
        this.place.textContent = "";
        this.hp.style.width = "0%";
        this.hpText.textContent = "";
        this.devLine.textContent = "";
        this.prompt.hidden = true;
      }
      return;
    }
    const scene = snapshot.observation.scene;
    const compiled = this.scene(snapshot);
    const place = scene === null || scene === undefined ? "On the road" : compiled?.location_name ?? "Tolbana";
    const self = snapshot.observation.self;
    const hpShare = self.hp_max === 0 ? 0 : Math.round((self.hp / self.hp_max) * 100);
    const target = this.mode === null ? this.target(snapshot) : null;
    const prompt = target === null ? "" : target.kind === "actor" ? `Talk to ${target.actor.name}` : `Browse the ${target.label}`;
    const signature = `${place}|${self.name}|${self.hp}|${self.hp_max}|${prompt}|${this.dev}|${self.col}|${self.level}|${scene?.self.position.x},${scene?.self.position.y}`;
    if (signature === this.hudSignature) return;
    this.hudSignature = signature;
    this.place.textContent = place;
    this.name.textContent = self.name;
    this.hp.style.width = `${hpShare}%`;
    this.hp.classList.toggle("hurt", hpShare < 60);
    this.hp.classList.toggle("low", hpShare < 30);
    this.hpText.textContent = `${self.hp}/${self.hp_max}`;
    this.devLine.textContent = this.dev
      ? `Lv ${self.level} · ${self.col} col · ${scene === null || scene === undefined ? "no scene" : `${scene.self.position.x},${scene.self.position.y}`}`
      : "";
    this.prompt.hidden = prompt.length === 0;
    this.promptText.textContent = prompt;
  }

  private renderActor(snapshot: Snapshot | null, id: number): void {
    const body = node("div", "dialogue-body");
    const portrait = document.createElement("canvas");
    portrait.className = "portrait";
    body.append(portrait);
    const copy = node("div", "dialogue-copy");
    body.append(copy);
    this.root.append(body);
    if (snapshot === null) {
      copy.append(node("h2", "dialogue-name", "No realm"), node("p", "dialogue-line", "The realm is not connected."));
      return;
    }
    const scene = snapshot.observation.scene;
    const actor = scene?.actors.find((candidate) => candidate.actor === id) ?? (this.lastActor?.actor === id ? this.lastActor : null);
    if (actor === null) {
      copy.append(node("h2", "dialogue-name", "Out of view"), node("p", "dialogue-line", "They are no longer in this scene."));
      return;
    }
    drawAvatarPortrait(portrait, { variant: actor.appearance.variant, weapon: actor.appearance.weapon ?? null });
    const perceived = snapshot.observation.here.players.find((candidate) => candidate.player === actor.actor);
    const relation = snapshot.observation.relationships.find((candidate) => candidate.player === actor.actor);
    copy.append(node("h2", "dialogue-name", actor.name));
    const line = node("p", "dialogue-line");
    line.append(node("span", undefined, `${reading(perceived)} ${acquaintance(relation)}`));
    copy.append(line);

    const list = node("dl", "panel-dev dev-only");
    const fact = (label: string, value: string): void => {
      list.append(node("dt", undefined, label), node("dd", undefined, value));
    };
    fact("Condition", perceived === undefined ? "Not plainly visible" : condition(perceived));
    fact("Tie", tie(relation));
    if (perceived?.spouse !== null && perceived?.spouse !== undefined) fact("Spouse", "Married");
    if (perceived?.party !== null && perceived?.party !== undefined) fact("Company", "In a party");
    if (perceived?.mark !== undefined && perceived.mark !== "clear") fact("Mark", words(perceived.mark));
    copy.append(list);

    const social = actor.social.length > 0 ? actor.social : this.lastActor?.social ?? [];
    const outOfReach = scene === null || scene === undefined || distance(scene.self.position, actor.position) > scene.reach;
    const slot = this.opportunity(snapshot);
    const box = node("div", "dialogue-actions");
    for (const action of social) box.append(this.socialAction(actor, action, outOfReach, slot));
    if (social.length === 0) box.append(node("p", "dialogue-line muted", "The world offers no social act with them here."));
    copy.append(box);
  }

  private socialAction(actor: SceneActor, action: SceneSocial, outOfReach: boolean, slot: number | null): HTMLElement {
    const row = node("div", "social-row");
    const label = node("span", "social-label", action.kind === "tell" ? "Tell them what you know" : "Confide in them");
    row.append(label);
    if (!action.available) {
      const why = action.refusal !== null && action.refusal !== undefined
        ? refusal(action.refusal, action.kind)
        : action.kind === "tell" ? "You have nothing to tell them." : "They will not take a confidence.";
      row.append(node("span", "social-refusal", why));
      return row;
    }
    if (outOfReach) {
      row.append(node("span", "social-refusal", "You are too far away."));
      return row;
    }
    if (slot === null) {
      row.append(node("span", "social-refusal", "You have no open decision moment; wait for the next."));
      return row;
    }
    if (action.kind === "tell" && (action.tell === null || action.tell === undefined)) {
      row.append(node("span", "social-refusal", "You have nothing to tell them."));
      return row;
    }
    const button = node("button", "social-button", action.kind === "tell" ? "Tell" : "Confide");
    button.disabled = this.pending;
    button.addEventListener("click", () => {
      let turn: Turn;
      if (action.kind === "tell") {
        const tell = action.tell as Assertion;
        turn = { acts: [{ tell: { to: actor.actor, facts: [tell], incidents: [], via: null } }], action: { wait: { minutes: 1 } } };
      } else {
        const action_: Action = { confide: { to: actor.actor } };
        turn = { acts: [], action: action_ };
      }
      void this.submit(turn, action.kind === "tell" ? "Telling them" : "Confiding in them", action.kind, null);
    });
    row.append(button);
    return row;
  }

  private renderShop(snapshot: Snapshot | null, vendorId: number): void {
    const copy = node("div", "dialogue-copy shop-copy");
    this.root.append(copy);
    const title = node("h2", "dialogue-name", "Shop");
    copy.append(title);
    if (snapshot === null) {
      copy.append(node("p", "dialogue-line", "The realm is not connected."));
      return;
    }
    const compiled = this.scene(snapshot);
    const scene = snapshot.observation.scene;
    const anchor = compiled?.anchors.find((candidate) => candidate.kind === "vendor" && candidate.target_id === vendorId);
    const vendor = snapshot.observation.here.vendors.find((candidate) => candidate.vendor === vendorId);
    const named = this.host.catalog.vendors.find((candidate) => candidate.vendor === vendorId);
    title.textContent = anchor?.label ?? named?.name ?? "Shop";
    if (anchor === undefined || vendor === undefined || scene === null || scene === undefined) {
      copy.append(node("p", "dialogue-line", "This store is not open here."));
      return;
    }
    const self = scene.self;
    const span = distance(self.position, anchor.at);
    const inReach = span <= scene.reach;
    const purse = node("p", "dialogue-purse", `${snapshot.observation.self.col} col · ${inReach ? "at the counter" : `${span} tiles from the counter`}`);
    copy.append(purse);
    if (!inReach) {
      const walk = node("button", "walk-button", "Walk to the counter");
      walk.addEventListener("click", () => {
        this.status = "Walking to the counter…";
        this.host.walk(anchor.at);
        this.render();
      });
      copy.append(walk);
      copy.append(node("p", "dialogue-line muted", `The world lets you trade within ${scene.reach} tiles of a stall.`));
    }
    const slot = this.opportunity(snapshot);
    const items = new Map<number, CatalogItem>(this.host.catalog.items.map((item) => [item.kind, item]));
    const stock = [...vendor.stock].sort((left, right) => (items.get(left.kind)?.name ?? "").localeCompare(items.get(right.kind)?.name ?? ""));
    const table = node("div", "shop-stock");
    for (const line of stock) {
      table.append(this.stockRow(snapshot, vendor.vendor, anchor, line, items.get(line.kind)?.name ?? `Item ${line.kind}`, inReach, slot));
    }
    copy.append(table);
    if (stock.length === 0) copy.append(node("p", "dialogue-line muted", "The shelves are empty."));
  }

  private stockRow(snapshot: Snapshot, vendor: VendorId, anchor: SceneAnchor, line: VendorStock, name: string, inReach: boolean, slot: number | null): HTMLElement {
    const row = node("div", "stock-row");
    const identity = node("div", "stock-identity");
    identity.append(node("span", "stock-name", name), node("span", "stock-price", `${line.buy_price} col`));
    const held = carried(snapshot, line.kind);
    if (held > 0) identity.append(node("span", "stock-carried", `carrying ${held}`));
    row.append(identity);
    if (!inReach || slot === null || this.pending || snapshot.observation.self.col < line.buy_price) {
      const why = !inReach ? "Walk closer." : slot === null ? "No decision moment." : this.pending ? "Settling the last sale…" : `Need ${line.buy_price - snapshot.observation.self.col} more col.`;
      row.append(node("span", "stock-refusal", why));
      return row;
    }
    const quoted = line.buy_price;
    const button = node("button", "buy-button", "Buy");
    button.disabled = this.pending;
    button.addEventListener("click", () => this.buy(vendor, line, name, quoted, anchor));
    row.append(button);
    return row;
  }

  private buy(vendor: VendorId, line: VendorStock, name: string, quoted: number, anchor: SceneAnchor): void {
    if (this.pending) return;
    const snapshot = this.host.current();
    if (snapshot === null) return;
    const current = snapshot.observation.here.vendors.find((candidate) => candidate.vendor === vendor)?.stock.find((candidate) => candidate.kind === line.kind);
    if (current === undefined) {
      this.status = `The store no longer lists ${name}.`;
      this.host.report(this.status, true);
      this.render();
      return;
    }
    if (current.buy_price !== quoted) {
      this.status = `The price of ${name} changed from ${quoted} to ${current.buy_price} col; review the new quote.`;
      this.host.report(this.status, true);
      this.render();
      return;
    }
    const col = snapshot.observation.self.col;
    if (col < current.buy_price) {
      this.status = `You need ${current.buy_price - col} more col for ${name}.`;
      this.host.report(this.status, true);
      this.render();
      return;
    }
    const self = snapshot.observation.scene?.self;
    if (self === null || self === undefined) {
      this.status = "You are not standing in the town.";
      this.host.report(this.status, true);
      this.render();
      return;
    }
    const span = distance(self.position, anchor.at);
    const reach = snapshot.observation.scene?.reach ?? 0;
    if (span > reach) {
      this.status = `You are ${span} tiles from the counter; walk within ${reach}.`;
      this.host.report(this.status, true);
      this.render();
      return;
    }
    const turn: Turn = { acts: [{ buy: { vendor, item: line.kind, qty: 1 } }], action: { wait: { minutes: 1 } } };
    void this.submit(turn, `Buying ${name}`, "buy", { name, price: current.buy_price, walletBefore: col });
  }

  private async submit(turn: Turn, label: string, kind: "tell" | "confide" | "buy", detail: BuyDetail | null): Promise<void> {
    if (this.pending) return;
    const snapshot = this.host.current();
    if (snapshot === null) return;
    const slot = this.opportunity(snapshot);
    if (slot === null) {
      this.status = "You have no open decision moment; wait for the next one.";
      this.host.report(this.status, true);
      this.render();
      return;
    }
    this.pending = true;
    this.status = `${label}…`;
    this.host.receipt(`Pending — ${label}`);
    this.render();
    const requestId = crypto.randomUUID();
    this.remember({ requestId, label, kind, detail });
    try {
      let receipt = await submitAct(this.host.realm, this.host.profile, snapshot.identity.actor, snapshot.identity.generation, slot, turn, snapshot.now, requestId);
      for (let attempt = 0; attempt < POLL_LIMIT && !TERMINAL.includes(receipt.state); attempt += 1) {
        this.status = `Accepted — waiting for the world to settle (${receipt.state}).`;
        this.renderStatus();
        await delay(POLL_MILLIS);
        receipt = await readReceipt(this.host.realm, this.host.profile, requestId);
      }
      if (!TERMINAL.includes(receipt.state)) {
        this.status = "Still pending: the world has not settled this decision yet.";
        this.host.receipt(`Pending — ${this.status}`, true);
        this.host.report(this.status, true);
      } else {
        this.forget(requestId);
        await this.host.refresh();
        const after = this.host.current()?.observation.self.col;
        this.status = receiptOutcome(receipt, kind, detail, after);
        const failed = receipt.state !== "applied" || (receipt.result?.act_failures.length ?? 0) > 0;
        this.host.receipt(`${failed ? "Refused" : "Applied"} — ${this.status}`, failed);
        this.host.report(this.status, failed);
      }
    } catch (error) {
      if (error instanceof Error && /HTTP 4\d\d/.test(error.message)) this.forget(requestId);
      this.status = error instanceof Error ? error.message : String(error);
      this.host.receipt(`Pending — ${this.status}`, true);
      this.host.report(this.status, true);
    } finally {
      this.pending = false;
      this.render();
    }
  }

  private renderStatus(): void {
    const status = document.getElementById("panel-status");
    if (status !== null) status.textContent = this.status;
  }
}

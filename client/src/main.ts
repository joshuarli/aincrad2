import Phaser from "phaser";

import { loadCatalog } from "./catalog";
import { realm, profile } from "./config";
import { instantMillis, loadRealm, readObservation, readReceipt, submitMove, type Receipt, type Snapshot } from "./gateway";
import { InteractionPanel } from "./interaction";
import { TownScene, type TownSession } from "./town";

const TERMINAL: ReadonlyArray<Receipt["state"]> = ["applied", "rejected", "superseded", "expired"];
const MOVE_POLL_MILLIS = 750;
const MOVE_POLL_LIMIT = 120;

function element<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (found === null) throw new Error(`missing #${id}`);
  return found as T;
}

function failure(error: unknown): string {
  if (error instanceof TypeError) {
    return "Lost the realm connection. The town on screen is the last authoritative snapshot and will not advance until the gateway returns. Start the realm with `make mvp-dev` and keep this page on the Vite server.";
  }
  if (error instanceof Error) return error.message;
  return String(error);
}

function delay(milliseconds: number): Promise<void> {
  return new Promise((resolve) => window.setTimeout(resolve, milliseconds));
}

function supersedes(fresh: Snapshot, current: Snapshot): boolean {
  const freshNow = instantMillis(fresh.now);
  const currentNow = instantMillis(current.now);
  if (freshNow !== currentNow) return freshNow > currentNow;
  try {
    return BigInt(fresh.identity.position) >= BigInt(current.identity.position);
  } catch {
    return false;
  }
}

async function boot(): Promise<void> {
  const status = element<HTMLDivElement>("status");
  const hud = element<HTMLElement>("hud");
  const receiptLine = element<HTMLDivElement>("receipt");
  const notice = element<HTMLDivElement>("notice");
  const noticeTimer = { current: 0 };

  const report = (text: string, error = false): void => {
    window.clearTimeout(noticeTimer.current);
    notice.textContent = text;
    notice.classList.toggle("error", error);
    notice.hidden = text.length === 0;
    if (!error) noticeTimer.current = window.setTimeout(() => {
      notice.hidden = true;
    }, 4_000);
  };

  let connectionError: string | null = null;
  const closeConnectionError = (): void => {
    if (connectionError === null) return;
    if (notice.textContent === connectionError) report("");
    connectionError = null;
  };

  const receiptKey = `tolbana.receipt.${profile}`;
  const receipt = (text: string, error = false): void => {
    receiptLine.textContent = text;
    receiptLine.classList.toggle("error", error);
    receiptLine.hidden = text.length === 0;
    try {
      if (text.startsWith("Applied") || text.startsWith("Refused")) localStorage.setItem(receiptKey, JSON.stringify({ text, error }));
      else if (text.length === 0) localStorage.removeItem(receiptKey);
    } catch {
      // A storage failure only costs the line across a reload.
    }
  };

  try {
    const saved = localStorage.getItem(receiptKey);
    if (saved !== null) {
      const line = JSON.parse(saved) as { text: string; error: boolean };
      if (typeof line.text === "string" && line.text.length > 0) receipt(line.text, line.error === true);
    }
  } catch {
    // A corrupt receipt line is left blank rather than blocking the realm.
  }

  const moveKey = `tolbana.move.${profile}`;
  const savedMove = (): { requestId: string; target: { x: number; y: number } } | null => {
    try {
      const raw = localStorage.getItem(moveKey);
      if (raw === null) return null;
      const record = JSON.parse(raw) as { requestId: string; target: { x: number; y: number } };
      if (typeof record.requestId !== "string" || typeof record.target?.x !== "number" || typeof record.target?.y !== "number") return null;
      return record;
    } catch {
      return null;
    }
  };
  const rememberMove = (requestId: string, target: { x: number; y: number }): void => {
    try {
      localStorage.setItem(moveKey, JSON.stringify({ requestId, target }));
    } catch {
      // The walk still settles; only reconciliation after a reload is lost.
    }
  };
  const forgetMove = (requestId: string): void => {
    try {
      const held = savedMove();
      if (held?.requestId === requestId) localStorage.removeItem(moveKey);
    } catch {
      // A storage failure never changes what the world did.
    }
  };

  try {
    const [catalog, first] = await Promise.all([loadCatalog(), loadRealm(realm, profile)]);
    if (catalog.release !== first.identity.release) {
      throw new Error(`scene catalog release ${catalog.release.slice(0, 12)} differs from the realm release ${first.identity.release.slice(0, 12)}; run make mvp-client`);
    }
    const observed = first.observation.scene;
    const location = observed?.location ?? first.observation.self.location;
    const scene = catalog.scenes.find((candidate) => candidate.location === location);
    if (scene === undefined) {
      throw new Error(`${first.observation.self.name} is at location ${location}, which has no compiled scene yet`);
    }
    if (observed != null && observed.map_digest !== scene.map_digest) {
      throw new Error(`the realm's scene digest ${observed.map_digest.slice(0, 12)} differs from the loaded map ${scene.map_digest.slice(0, 12)}`);
    }

    hud.hidden = false;
    status.hidden = true;

    let panel: InteractionPanel | null = null;
    let town: TownScene | null = null;
    const session: TownSession = {
      snapshot: first,
      receivedAt: performance.now(),
      move: requestMove,
      inspect: (actor) => panel?.openActor(actor),
      shop: (vendor) => panel?.openShop(vendor),
      report,
      selected: () => panel?.selectedActor() ?? null,
      windowOpen: () => panel?.isOpen() ?? false,
      placeWindow: (top) => panel?.placeWindow(top),
    };
    if (import.meta.env.DEV) {
      (window as unknown as { __tolbana?: unknown }).__tolbana = {
        realm,
        profile,
        snapshot: () => session.snapshot,
        move: (to: { x: number; y: number }) => session.move(to),
        interact: () => panel?.interact(),
        openActor: (actor: number) => panel?.openActor(actor),
        openShop: (vendor: number) => panel?.openShop(vendor),
        close: () => panel?.close(),
        setDev: (dev: boolean) => panel?.setDev(dev),
        camera: () => town?.cameraState() ?? null,
      };
    }

    let pending: { x: number; y: number } | null = null;
    let busy = false;
    const pump = async (): Promise<void> => {
      const snapshot = session.snapshot;
      if (busy || pending === null || snapshot === null) return;
      const observedNow = snapshot.observation.scene;
      if (observedNow === null || observedNow === undefined) {
        pending = null;
        report("You are not standing in a scene.", true);
        return;
      }
      const target = pending;
      pending = null;
      busy = true;
      let requestId: string | null = null;
      try {
        requestId = crypto.randomUUID();
        rememberMove(requestId, target);
        let receipt = await submitMove(realm, profile, snapshot.identity.actor, snapshot.identity.generation, observedNow.scene, target, snapshot.now, requestId);
        for (let attempt = 0; attempt < 25 && !TERMINAL.includes(receipt.state); attempt += 1) {
          await delay(80);
          receipt = await readReceipt(realm, profile, requestId);
        }
        if (TERMINAL.includes(receipt.state)) forgetMove(requestId);
        if (receipt.state === "rejected") {
          report(`Cannot walk there: ${receipt.reason ?? "refused"}`, true);
        } else if (receipt.state === "expired") {
          report("The walk expired before it was admitted.", true);
        } else if (receipt.state === "superseded") {
          report("A later walk replaced that one.", true);
        }
      } catch (error) {
        if (requestId !== null && error instanceof Error && /HTTP 4\d\d/.test(error.message)) forgetMove(requestId);
        report(failure(error), true);
      } finally {
        busy = false;
      }
      if (pending !== null) void pump();
    };
    function requestMove(to: { x: number; y: number }): void {
      if (session.snapshot === null) return;
      pending = to;
      void pump();
    }

    const ingest = (fresh: Snapshot): void => {
      const current = session.snapshot;
      if (current !== null && !supersedes(fresh, current)) return;
      session.snapshot = fresh;
      session.receivedAt = performance.now();
      panel?.update();
    };
    const refresh = async (): Promise<void> => {
      try {
        ingest(await readObservation(realm, profile));
        closeConnectionError();
      } catch (error) {
        const text = failure(error);
        connectionError = error instanceof TypeError || /returned HTTP 5\d\d/.test(text) ? text : null;
        report(text, true);
      }
    };
    const reconcileMove = async (): Promise<void> => {
      const saved = savedMove();
      if (saved === null) return;
      try {
        let receipt = await readReceipt(realm, profile, saved.requestId);
        for (let attempt = 0; attempt < MOVE_POLL_LIMIT && !TERMINAL.includes(receipt.state); attempt += 1) {
          await delay(MOVE_POLL_MILLIS);
          receipt = await readReceipt(realm, profile, saved.requestId);
        }
        if (!TERMINAL.includes(receipt.state)) return;
        forgetMove(saved.requestId);
        await refresh();
        if (receipt.state === "rejected") report(`Cannot walk there: ${receipt.reason ?? "refused"}`, true);
        else if (receipt.state === "expired") report("The last walk expired before it was admitted.", true);
        else if (receipt.state === "superseded") report("A later walk replaced that one.", true);
      } catch (error) {
        if (error instanceof Error && /HTTP 4\d\d/.test(error.message)) forgetMove(saved.requestId);
      }
    };
    void reconcileMove();

    panel = new InteractionPanel({ realm, profile, catalog, current: () => session.snapshot, refresh, report, receipt, walk: requestMove });
    panel.update();
    window.addEventListener("keydown", (event) => {
      if (panel?.handleKey(event) === true) event.preventDefault();
    });
    element<HTMLElement>("prompt").addEventListener("click", () => panel?.interact());

    town = new TownScene({ scene, actorName: first.observation.self.name, session });
    new Phaser.Game({
      type: Phaser.AUTO,
      parent: "game",
      backgroundColor: "#171410",
      pixelArt: true,
      render: { antialias: false },
      scale: { mode: Phaser.Scale.RESIZE, autoCenter: Phaser.Scale.CENTER_BOTH, width: window.innerWidth, height: window.innerHeight },
      scene: [town],
    });

    const poll = async (): Promise<void> => {
      await refresh();
      window.setTimeout(() => void poll(), busy || pending !== null ? 150 : 400);
    };
    window.setTimeout(() => void poll(), 400);
  } catch (error) {
    status.hidden = false;
    status.classList.add("error");
    status.textContent = `${failure(error)}\n\nRealm ${realm} · profile ${profile}\nStart the realm with make mvp-dev, then generate the scene with make mvp-client.`;
  }
}

void boot();

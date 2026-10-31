import Phaser from "phaser";

import { loadCatalog } from "./catalog";
import { realm, profile } from "./config";
import { loadRealm } from "./gateway";
import { TownScene } from "./town";

function element<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (found === null) throw new Error(`missing #${id}`);
  return found as T;
}

function failure(error: unknown): string {
  if (error instanceof TypeError) {
    return "The gateway is not reachable at /v1. Start the realm with `make mvp-dev` and keep this page on the Vite server.";
  }
  if (error instanceof Error) return error.message;
  return String(error);
}

async function boot(): Promise<void> {
  const status = element<HTMLDivElement>("status");
  const hud = element<HTMLElement>("hud");
  const detail = element<HTMLDivElement>("hud-detail");
  try {
    const [catalog, state] = await Promise.all([loadCatalog(), loadRealm(realm, profile)]);
    if (catalog.release !== state.identity.release) {
      throw new Error(`scene catalog release ${catalog.release.slice(0, 12)} differs from the realm release ${state.identity.release.slice(0, 12)}; run make mvp-client`);
    }
    const scene = catalog.scenes.find((candidate) => candidate.location === state.observation.self.location);
    if (scene === undefined) {
      throw new Error(`${state.observation.self.name} is at location ${state.observation.self.location}, which has no compiled scene yet`);
    }
    detail.textContent = `${scene.location_name} · ${state.observation.self.name} · release ${catalog.release.slice(0, 12)} · map ${scene.map_digest.slice(0, 12)} · revision ${scene.revision}`;
    hud.hidden = false;
    status.hidden = true;
    new Phaser.Game({
      type: Phaser.AUTO,
      parent: "game",
      backgroundColor: "#171410",
      pixelArt: true,
      render: { antialias: false },
      scale: { mode: Phaser.Scale.RESIZE, autoCenter: Phaser.Scale.CENTER_BOTH, width: window.innerWidth, height: window.innerHeight },
      scene: [new TownScene({ scene, actorName: state.observation.self.name })],
    });
  } catch (error) {
    status.hidden = false;
    status.classList.add("error");
    status.textContent = `${failure(error)}\n\nRealm ${realm} · profile ${profile}\nStart the realm with make mvp-dev, then generate the scene with make mvp-client.`;
  }
}

void boot();

import Phaser from "phaser";
import type { SceneActor, SceneMotion, SceneStatus } from "@aincrad/sdk/protocol";

import type { SceneDescription, TilePoint } from "./catalog";
import { instantMillis, type Snapshot } from "./gateway";
import { AVATAR, AVATAR_WALK, TILE, TILE_ATLAS, createAvatar, createTileAtlas, tileIndex } from "./textures";

export interface TownSession {
  snapshot: Snapshot | null;
  receivedAt: number;
  move(to: TilePoint): void;
  report(text: string, error?: boolean): void;
}

export interface TownData {
  scene: SceneDescription;
  actorName: string;
  session: TownSession;
}

const ZOOMS = [1, 2, 3] as const;

const ANCHOR_COLOUR: Record<string, string> = {
  tavern: "#f0c879",
  inn: "#e6b46a",
  smith: "#d59062",
  vendor: "#d8c18c",
  quest: "#9fd0b5",
  dwelling: "#c9b99a",
};

interface View {
  actor: SceneActor;
  scene: SceneStatus;
  x: number;
  y: number;
  walking: boolean;
  step: number;
}

function tiles(motion: SceneMotion, at: number): { x: number; y: number; step: number } | null {
  const path = motion.path;
  if (path.length === 0) return null;
  const started = instantMillis(motion.started);
  const arrival = instantMillis(motion.arrival);
  if (at <= started || path.length === 1) return { ...path[0], step: 0 };
  if (at >= arrival) return { ...path[path.length - 1], step: path.length - 2 };
  const steps = path.length - 1;
  const progress = ((at - started) / (arrival - started)) * steps;
  const index = Math.min(Math.floor(progress), steps - 1);
  const part = progress - index;
  const from = path[index];
  const to = path[index + 1];
  return { x: from.x + (to.x - from.x) * part, y: from.y + (to.y - from.y) * part, step: index };
}

export class TownScene extends Phaser.Scene {
  private readonly town: TownData;
  private readonly worldWidth: number;
  private readonly worldHeight: number;
  private avatar!: Phaser.GameObjects.Image;
  private namePlate!: Phaser.GameObjects.Text;
  private cursors!: Phaser.Types.Input.Keyboard.CursorKeys;
  private wasd!: Record<string, Phaser.Input.Keyboard.Key>;
  private zoomIndex = 1;

  constructor(town: TownData) {
    super("tolbana");
    this.town = town;
    this.worldWidth = town.scene.width * TILE;
    this.worldHeight = town.scene.height * TILE;
  }

  create(): void {
    createTileAtlas(this);
    createAvatar(this);
    this.buildMap();
    this.addAnchorLabels();
    this.addExitLabels();
    this.addAvatar();
    this.bindCamera();
    this.bindInput();
    this.scale.on(Phaser.Scale.Events.RESIZE, () => {
      this.cameras.main.setSize(this.scale.width, this.scale.height);
      this.applyBounds();
    });
  }

  update(): void {
    const view = this.view();
    if (view === null) {
      this.avatar.setVisible(false);
      this.namePlate.setVisible(false);
      return;
    }
    const pixelX = (view.x + 0.5) * TILE;
    const pixelY = (view.y + 0.5) * TILE;
    this.avatar.setVisible(true).setTexture(view.walking && view.step % 2 === 1 ? AVATAR_WALK : AVATAR).setPosition(pixelX, pixelY);
    this.namePlate.setVisible(true).setPosition(pixelX, pixelY + 10);
    this.cameras.main.centerOn(Math.round(pixelX), Math.round(pixelY));
  }

  private view(): View | null {
    const snapshot = this.town.session.snapshot;
    if (snapshot === null) return null;
    const scene = snapshot.observation.scene;
    if (scene === null || scene === undefined || scene.scene !== this.town.scene.scene) return null;
    const actor = scene.self;
    const at = instantMillis(snapshot.now) + (performance.now() - this.town.session.receivedAt);
    const motion = actor.motion ?? null;
    const walk = motion === null ? null : tiles(motion, at);
    const position = walk ?? actor.position;
    const walking = motion !== null && walk !== null && at < instantMillis(motion.arrival);
    return { actor, scene, x: position.x, y: position.y, walking, step: walk?.step ?? 0 };
  }

  private buildMap(): void {
    const scene = this.town.scene;
    const data: number[][] = [];
    for (let y = 0; y < scene.height; y += 1) {
      const row: number[] = [];
      for (let x = 0; x < scene.width; x += 1) row.push(tileIndex(scene.tiles[y * scene.width + x]));
      data.push(row);
    }
    const map = this.make.tilemap({ data, tileWidth: TILE, tileHeight: TILE });
    const tileset = map.addTilesetImage(TILE_ATLAS, TILE_ATLAS, TILE, TILE, 0, 0);
    if (tileset === null) throw new Error("could not make the town tileset");
    const layer = map.createLayer(0, tileset, 0, 0);
    if (layer === null) throw new Error("could not make the town layer");
    layer.setDepth(0);
  }

  private addAnchorLabels(): void {
    for (const anchor of this.town.scene.anchors) {
      const x = anchor.at.x * TILE + TILE / 2;
      const y = anchor.at.y * TILE - 5 + (anchor.kind === "inn" ? 32 : 0);
      const label = this.add.text(x, y, anchor.label, {
        fontFamily: "Palatino Linotype, Book Antiqua, Georgia, serif",
        fontSize: "12px",
        color: ANCHOR_COLOUR[anchor.kind] ?? "#e8d6b4",
        backgroundColor: "#21180fdd",
        padding: { x: 4, y: 2 },
      });
      label.setOrigin(0.5, 1).setDepth(8);
    }
  }

  private addExitLabels(): void {
    for (const exit of this.town.scene.exits) {
      let x = exit.at.x * TILE + TILE / 2;
      let y = exit.at.y * TILE - 4;
      let originY = 1;
      if (exit.at.y === 0) {
        y = TILE + 5;
        originY = 0;
      } else if (exit.at.x === 0) {
        x = TILE + 5;
      } else if (exit.at.x + 1 === this.town.scene.width) {
        x = this.worldWidth - TILE - 5;
      }
      const label = this.add.text(x, y, `→ ${exit.to_name}`, {
        fontFamily: "Palatino Linotype, Book Antiqua, Georgia, serif",
        fontSize: "11px",
        color: "#b9d5c0",
        backgroundColor: "#182019dd",
        padding: { x: 4, y: 2 },
      });
      label.setOrigin(0.5, originY).setDepth(8);
    }
  }

  private addAvatar(): void {
    const spawn = this.town.scene.spawns[0];
    const x = spawn.at.x * TILE + TILE / 2;
    const y = spawn.at.y * TILE + TILE / 2;
    this.avatar = this.add.image(x, y, AVATAR).setDepth(10).setOrigin(0.5, 0.86);
    this.namePlate = this.add
      .text(x, y + 10, this.town.actorName, {
        fontFamily: "Palatino Linotype, Book Antiqua, Georgia, serif",
        fontSize: "11px",
        color: "#f4e3bd",
        backgroundColor: "#17120ccc",
        padding: { x: 4, y: 1 },
      })
      .setOrigin(0.5, 0)
      .setDepth(11);
  }

  private bindCamera(): void {
    const camera = this.cameras.main;
    camera.setZoom(ZOOMS[this.zoomIndex]);
    camera.roundPixels = true;
    this.applyBounds();
    const spawn = this.town.scene.spawns[0];
    camera.centerOn(spawn.at.x * TILE + TILE / 2, spawn.at.y * TILE + TILE / 2);
    this.input.on("wheel", (_pointer: Phaser.Input.Pointer, _objects: Phaser.GameObjects.GameObject[], _dx: number, dy: number) => {
      const next = Phaser.Math.Clamp(this.zoomIndex + (dy > 0 ? -1 : 1), 0, ZOOMS.length - 1);
      if (next === this.zoomIndex) return;
      this.zoomIndex = next;
      camera.setZoom(ZOOMS[this.zoomIndex]);
      this.applyBounds();
    });
  }

  private bindInput(): void {
    if (this.input.keyboard === null) throw new Error("the keyboard is unavailable");
    this.cursors = this.input.keyboard.createCursorKeys();
    this.wasd = this.input.keyboard.addKeys("W,A,S,D") as Record<string, Phaser.Input.Keyboard.Key>;
    const steps: ReadonlyArray<[Phaser.Input.Keyboard.Key, number, number]> = [
      [this.cursors.up, 0, -1],
      [this.cursors.down, 0, 1],
      [this.cursors.left, -1, 0],
      [this.cursors.right, 1, 0],
      [this.wasd.W, 0, -1],
      [this.wasd.S, 0, 1],
      [this.wasd.A, -1, 0],
      [this.wasd.D, 1, 0],
    ];
    for (const [key, dx, dy] of steps) {
      key.on("down", () => this.step(dx, dy));
    }
    this.input.on("pointerup", (pointer: Phaser.Input.Pointer) => {
      const world = this.cameras.main.getWorldPoint(pointer.x, pointer.y);
      const tile = { x: Math.floor(world.x / TILE), y: Math.floor(world.y / TILE) };
      if (tile.x < 0 || tile.y < 0 || tile.x >= this.town.scene.width || tile.y >= this.town.scene.height) return;
      this.town.session.move(tile);
    });
  }

  private step(dx: number, dy: number): void {
    const snapshot = this.town.session.snapshot;
    if (snapshot === null) return;
    const scene = snapshot.observation.scene;
    if (scene === null || scene === undefined) return;
    const actor = scene.self;
    const from = actor.motion === null || actor.motion === undefined ? actor.position : actor.motion.path[actor.motion.path.length - 1];
    const target = { x: from.x + dx, y: from.y + dy };
    if (target.x < 0 || target.y < 0 || target.x >= this.town.scene.width || target.y >= this.town.scene.height) return;
    this.town.session.move(target);
  }

  private applyBounds(): void {
    const camera = this.cameras.main;
    const padX = Math.max(0, (camera.width / camera.zoom - this.worldWidth) / 2);
    const padY = Math.max(0, (camera.height / camera.zoom - this.worldHeight) / 2);
    camera.setBounds(-padX, -padY, this.worldWidth + padX * 2, this.worldHeight + padY * 2);
  }
}

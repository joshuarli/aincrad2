import Phaser from "phaser";
import type { SceneActor, SceneMotion } from "@aincrad/sdk/protocol";

import type { SceneDescription, TilePoint } from "./catalog";
import { instantMillis, type Snapshot } from "./gateway";
import {
  TILE,
  TILE_ATLAS,
  avatarTexture,
  bushVariant,
  createTownArt,
  decorationFrame,
  decorationOffset,
  flowerVariant,
  tileFrame,
  treeVariant,
  wantsBush,
  wantsFlowers,
  wantsWindow,
  windowVariant,
  type AvatarDirection,
  type AvatarLook,
} from "./textures";

export interface TownSession {
  snapshot: Snapshot | null;
  receivedAt: number;
  move(to: TilePoint): void;
  inspect(actor: number): void;
  shop(vendor: number): void;
  report(text: string, error?: boolean): void;
  selected(): number | null;
  windowOpen(): boolean;
  placeWindow(top: boolean): void;
}

export interface TownData {
  scene: SceneDescription;
  actorName: string;
  session: TownSession;
}

const ZOOMS = [1, 2, 3] as const;
const DEFAULT_ZOOM_INDEX = 1;
const OPEN_WINDOW_ANCHOR = 0.36;
const LIGHT_STOPS: ReadonlyArray<{ at: number; color: [number, number, number]; alpha: number }> = [
  { at: 0, color: [14, 22, 44], alpha: 0.4 },
  { at: 300, color: [54, 45, 80], alpha: 0.28 },
  { at: 390, color: [214, 132, 88], alpha: 0.14 },
  { at: 480, color: [255, 238, 210], alpha: 0.02 },
  { at: 1020, color: [255, 238, 210], alpha: 0 },
  { at: 1110, color: [222, 128, 76], alpha: 0.15 },
  { at: 1200, color: [72, 50, 82], alpha: 0.3 },
  { at: 1320, color: [14, 22, 44], alpha: 0.4 },
  { at: 1440, color: [14, 22, 44], alpha: 0.4 },
];

// Sub-tile fan for actors whose authoritative tiles agree. The tile stays the truth;
// the offset only keeps a crowd of real people from drawing as one.
const FAN: ReadonlyArray<{ x: number; y: number }> = [
  { x: -23, y: -19 },
  { x: 0, y: -19 },
  { x: 23, y: -19 },
  { x: -23, y: 0 },
  { x: 0, y: 0 },
  { x: 23, y: 0 },
  { x: -23, y: 19 },
  { x: 0, y: 19 },
  { x: 23, y: 19 },
];

interface Sprite {
  image: Phaser.GameObjects.Image;
  label: Phaser.GameObjects.Text | null;
  ring: Phaser.GameObjects.Ellipse;
  look: AvatarLook;
}

interface AnchorLabel {
  text: Phaser.GameObjects.Text;
  at: TilePoint;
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

function direction(from: TilePoint, to: TilePoint): AvatarDirection {
  if (to.x > from.x) return "east";
  if (to.x < from.x) return "west";
  if (to.y < from.y) return "north";
  return "south";
}

function facingOf(actor: SceneActor, walk: { step: number } | null): AvatarDirection {
  if (walk !== null && actor.motion !== null && actor.motion !== undefined) {
    const from = actor.motion.path[walk.step];
    const to = actor.motion.path[walk.step + 1];
    if (from !== undefined && to !== undefined) return direction(from, to);
  }
  return actor.facing as AvatarDirection;
}

function distance(left: TilePoint, right: TilePoint): number {
  return Math.max(Math.abs(left.x - right.x), Math.abs(left.y - right.y));
}

export class TownScene extends Phaser.Scene {
  private readonly town: TownData;
  private readonly worldWidth: number;
  private readonly worldHeight: number;
  private readonly sprites = new Map<number, Sprite>();
  private readonly anchorLabels: AnchorLabel[] = [];
  private readonly water: TilePoint[] = [];
  private layer: Phaser.Tilemaps.TilemapLayer | null = null;
  private overlay: Phaser.GameObjects.Rectangle | null = null;
  private cursors!: Phaser.Types.Input.Keyboard.CursorKeys;
  private wasd!: Record<string, Phaser.Input.Keyboard.Key>;
  private zoomIndex = DEFAULT_ZOOM_INDEX;
  private anchorY = 0.5;
  private padX = -1;
  private padY = -1;
  private hovered: number | null = null;
  private focus = { x: 0, y: 0 };
  private waterPhase = 0;
  private waterAt = 0;
  private minute = -1;
  private windowWasOpen = false;

  constructor(town: TownData) {
    super("tolbana");
    this.town = town;
    this.worldWidth = town.scene.width * TILE;
    this.worldHeight = town.scene.height * TILE;
  }

  create(): void {
    createTownArt(this);
    this.buildGround();
    this.buildOverhead();
    this.buildDecorations();
    this.addAnchorSigns();
    this.addExitLabels();
    this.createLighting();
    this.bindCamera();
    this.bindInput();
    this.scale.on(Phaser.Scale.Events.RESIZE, () => {
      this.cameras.main.setSize(this.scale.width, this.scale.height);
      this.overlay?.setSize(this.scale.width, this.scale.height);
      this.focusCamera(true);
    });
  }

  update(time: number): void {
    const snapshot = this.town.session.snapshot;
    if (snapshot === null) {
      this.clearSprites();
      return;
    }
    const scene = snapshot.observation.scene;
    if (scene === null || scene === undefined || scene.scene !== this.town.scene.scene) {
      this.clearSprites();
      return;
    }
    this.updateHover(scene.self.position);
    this.applyLight(snapshot.observation.time.minute_of_day);
    this.animateWater(time);
    const at = instantMillis(scene.cursor) + (performance.now() - this.town.session.receivedAt);
    const visible = [scene.self, ...scene.actors];
    const shared = new Map<string, SceneActor[]>();
    for (const actor of visible) {
      if (actor.motion !== null && actor.motion !== undefined) continue;
      const key = `${actor.position.x},${actor.position.y}`;
      const group = shared.get(key);
      if (group === undefined) shared.set(key, [actor]);
      else group.push(actor);
    }
    const offsets = new Map<number, { x: number; y: number }>();
    for (const group of shared.values()) {
      if (group.length < 2) continue;
      const others = group.filter((actor) => actor.actor !== scene.self.actor).sort((left, right) => left.actor - right.actor);
      const slots = group.some((actor) => actor.actor === scene.self.actor) ? FAN.filter((slot) => slot.x !== 0 || slot.y !== 0) : FAN;
      others.forEach((actor, index) => offsets.set(actor.actor, slots[index % slots.length]));
    }
    const selected = this.town.session.selected();
    const seen = new Set<number>();
    for (const actor of visible) {
      seen.add(actor.actor);
      const isSelf = actor.actor === scene.self.actor;
      const emphasized = !isSelf && (actor.actor === this.hovered || actor.actor === selected);
      this.drawActor(actor, at, isSelf, emphasized, offsets.get(actor.actor) ?? { x: 0, y: 0 });
    }
    for (const [id, sprite] of this.sprites) {
      if (seen.has(id)) continue;
      sprite.image.destroy();
      sprite.label?.destroy();
      sprite.ring.destroy();
      this.sprites.delete(id);
    }
    this.showAnchorLabels(scene.self.position);
    this.placeWindowIfChanged();
    this.focusCamera(false);
  }

  private placeWindowIfChanged(): void {
    const open = this.town.session.windowOpen();
    if (open === this.windowWasOpen) return;
    this.windowWasOpen = open;
    this.town.session.placeWindow(open && this.projectedWindowY() > this.cameras.main.height - 330);
  }

  private projectedWindowY(): number {
    const camera = this.cameras.main;
    const self = this.sprites.get(this.town.session.snapshot?.observation.scene?.self.actor ?? -1);
    if (self === undefined) return 0;
    const viewH = camera.height / camera.zoom;
    const minScroll = (viewH - camera.height) / 2;
    const maxScroll = minScroll + this.worldHeight - viewH;
    const desired = self.image.y + (0.5 - OPEN_WINDOW_ANCHOR) * viewH - camera.height / 2;
    const scroll = Phaser.Math.Clamp(desired, minScroll, maxScroll);
    return (self.image.y - (scroll + (camera.height - viewH) / 2)) * camera.zoom;
  }

  private drawActor(actor: SceneActor, at: number, isSelf: boolean, emphasized: boolean, offset: { x: number; y: number }): void {
    const look = {
      variant: actor.appearance.variant,
      weapon: actor.appearance.weapon ?? null,
    };
    let sprite = this.sprites.get(actor.actor);
    if (sprite === undefined) {
      const spawn = this.town.scene.spawns[0];
      const startX = spawn.at.x * TILE + TILE / 2;
      const startY = spawn.at.y * TILE + TILE / 2;
      sprite = {
        image: this.add.image(startX, startY, avatarTexture(this, look, "south", 0)).setOrigin(0.5, 0.9),
        label: null,
        ring: this.add.ellipse(startX, startY + 10, 24, 8, 0xf0d9a7, 0.14).setStrokeStyle(1, 0xf0d9a7, 0.75),
        look,
      };
      this.sprites.set(actor.actor, sprite);
    }
    sprite.look = look;
    if (isSelf && sprite.label === null) {
      sprite.label = this.add.text(0, 0, this.town.actorName, {
        fontFamily: '"Palatino Linotype", "Book Antiqua", Georgia, serif',
        fontSize: "11px",
        color: "#f7e8c3",
      }).setOrigin(0.5, 1).setStroke("#120d08", 3);
    }
    if (sprite.label !== null) {
      sprite.label.setText(isSelf ? this.town.actorName : actor.name);
      sprite.label.setVisible(isSelf || emphasized);
    }
    const motion = actor.motion ?? null;
    const walk = motion === null ? null : tiles(motion, at);
    const position = walk ?? actor.position;
    const walking = motion !== null && walk !== null && at < instantMillis(motion.arrival);
    const frame = walking ? 1 + ((walk?.step ?? 0) % 2) : 0;
    const facing = facingOf(actor, walk);
    const idle = walking ? 0 : Math.round(Math.sin((performance.now() + actor.actor * 173) / 900));
    const pixelX = (position.x + 0.5) * TILE + offset.x;
    const pixelY = (position.y + 0.5) * TILE + offset.y - idle;
    const depth = pixelY + 0.5;
    sprite.image.setVisible(true).setTexture(avatarTexture(this, sprite.look, facing, frame)).setPosition(pixelX, pixelY).setDepth(depth);
    sprite.ring.setVisible(emphasized).setPosition(pixelX, pixelY + 10).setDepth(depth - 0.2);
    if (sprite.label !== null) {
      sprite.label.setPosition(pixelX, pixelY - 30).setDepth(4500);
    }
  }

  private clearSprites(): void {
    for (const sprite of this.sprites.values()) {
      sprite.image.destroy();
      sprite.label?.destroy();
      sprite.ring.destroy();
    }
    this.sprites.clear();
  }

  private updateHover(self: TilePoint): void {
    const pointer = this.input.activePointer;
    if (!pointer.active || pointer.x < 0 || pointer.y < 0 || pointer.x > this.scale.width || pointer.y > this.scale.height) {
      this.hovered = null;
      return;
    }
    const world = this.cameras.main.getWorldPoint(pointer.x, pointer.y);
    const tile = { x: Math.floor(world.x / TILE), y: Math.floor(world.y / TILE) };
    if (tile.x === self.x && tile.y === self.y) {
      this.hovered = null;
      return;
    }
    const actor = this.town.session.snapshot?.observation.scene?.actors.find((candidate) => candidate.position.x === tile.x && candidate.position.y === tile.y);
    this.hovered = actor?.actor ?? null;
  }

  private buildGround(): void {
    const scene = this.town.scene;
    const data: number[][] = [];
    for (let y = 0; y < scene.height; y += 1) {
      const row: number[] = [];
      for (let x = 0; x < scene.width; x += 1) {
        const name = scene.tiles[y * scene.width + x];
        const under = name === "roof" ? "floor" : name === "tree" ? "grass" : name;
        row.push(decorationFrame(under, x, y));
        if (name === "water") this.water.push({ x, y });
      }
      data.push(row);
    }
    const map = this.make.tilemap({ data, tileWidth: TILE, tileHeight: TILE });
    const tileset = map.addTilesetImage(TILE_ATLAS, TILE_ATLAS, TILE, TILE, 0, 0);
    if (tileset === null) throw new Error("could not make the town tileset");
    const layer = map.createLayer(0, tileset, 0, 0);
    if (layer === null) throw new Error("could not make the town layer");
    layer.setDepth(0);
    this.layer = layer;
  }

  private buildOverhead(): void {
    const scene = this.town.scene;
    const isRoof = (x: number, y: number): boolean => x >= 0 && y >= 0 && x < scene.width && y < scene.height && scene.tiles[y * scene.width + x] === "roof";
    for (let y = 0; y < scene.height; y += 1) {
      for (let x = 0; x < scene.width; x += 1) {
        const name = scene.tiles[y * scene.width + x];
        if (name === "roof") {
          const variant = (isRoof(x, y - 1) ? 0 : 1) | (isRoof(x, y + 1) ? 0 : 2);
          this.add.image((x + 0.5) * TILE, (y + 1) * TILE, `roof-${variant}`).setOrigin(0.5, 1).setDepth((y + 1) * TILE + 0.2);
        } else if (name === "tree") {
          this.add.image((x + 0.5) * TILE, (y + 1) * TILE - 2, `tree-${treeVariant(x, y)}`).setOrigin(0.5, 1).setDepth((y + 1) * TILE);
        }
      }
    }
  }

  private buildDecorations(): void {
    const scene = this.town.scene;
    const reserved = new Set<string>();
    for (const spawn of scene.spawns) reserved.add(`${spawn.at.x},${spawn.at.y}`);
    for (const anchor of scene.anchors) reserved.add(`${anchor.at.x},${anchor.at.y}`);
    for (const exit of scene.exits) reserved.add(`${exit.at.x},${exit.at.y}`);
    const tileAt = (x: number, y: number): string | null => x >= 0 && y >= 0 && x < scene.width && y < scene.height ? scene.tiles[y * scene.width + x] : null;
    for (let y = 0; y < scene.height; y += 1) {
      for (let x = 0; x < scene.width; x += 1) {
        const name = scene.tiles[y * scene.width + x];
        const south = tileAt(x, y + 1);
        const north = tileAt(x, y - 1);
        if (name === "wall" && south !== "wall" && south !== "roof" && north === "roof" && wantsWindow(x, y)) {
          this.add.image((x + 0.5) * TILE, (y + 1) * TILE - 4, `window-${windowVariant(x, y)}`).setOrigin(0.5, 1).setDepth((y + 1) * TILE + 0.3);
        }
        if (name !== "grass" || reserved.has(`${x},${y}`)) continue;
        const offset = decorationOffset(x, y);
        if (wantsBush(x, y)) {
          this.add.image((x + 0.5) * TILE + offset.x, (y + 1) * TILE + offset.y, `bush-${bushVariant(x, y)}`).setOrigin(0.5, 1).setDepth((y + 1) * TILE + offset.y);
        } else if (wantsFlowers(x, y)) {
          this.add.image((x + 0.5) * TILE + offset.x, (y + 1) * TILE - 1, `flowers-${flowerVariant(x, y)}`).setOrigin(0.5, 1).setDepth((y + 1) * TILE - 1);
        }
      }
    }
  }

  private addAnchorSigns(): void {
    for (const anchor of this.town.scene.anchors) {
      const x = (anchor.at.x + 0.5) * TILE;
      const bottom = (anchor.at.y + 0.55) * TILE;
      const vendor = anchor.kind === "vendor";
      const texture = vendor ? "market-stall" : `sign-${anchor.kind}`;
      this.add.image(x, bottom, texture).setOrigin(0.5, 1).setDepth(bottom);
      const label = this.add.text(x, bottom - (vendor ? 50 : 34), anchor.label, {
        fontFamily: '"Palatino Linotype", "Book Antiqua", Georgia, serif',
        fontSize: "11px",
        color: "#f0d9a7",
      }).setOrigin(0.5, 1).setStroke("#17110b", 3).setDepth(4500);
      this.anchorLabels.push({ text: label, at: anchor.at });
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
      this.add.text(x, y, `→ ${exit.to_name}`, {
        fontFamily: '"Palatino Linotype", "Book Antiqua", Georgia, serif',
        fontSize: "10px",
        color: "#b9d5c0",
      }).setOrigin(0.5, originY).setStroke("#101812", 3).setDepth(4500);
    }
  }

  private showAnchorLabels(self: TilePoint): void {
    const sorted = [...this.anchorLabels].sort((left, right) => distance(left.at, self) - distance(right.at, self));
    for (const [index, label] of sorted.entries()) {
      const near = distance(label.at, self) <= 6;
      label.text.setVisible(near || index < 2);
    }
  }

  private createLighting(): void {
    this.overlay = this.add.rectangle(0, 0, this.scale.width, this.scale.height, 0x0e162c, 0).setOrigin(0, 0).setScrollFactor(0).setDepth(4000);
  }

  private applyLight(minute: number): void {
    if (minute === this.minute || this.overlay === null) return;
    this.minute = minute;
    const normalized = ((minute % 1440) + 1440) % 1440;
    let before = LIGHT_STOPS[0];
    let after = LIGHT_STOPS[LIGHT_STOPS.length - 1];
    for (let index = 0; index < LIGHT_STOPS.length - 1; index += 1) {
      if (normalized >= LIGHT_STOPS[index].at && normalized <= LIGHT_STOPS[index + 1].at) {
        before = LIGHT_STOPS[index];
        after = LIGHT_STOPS[index + 1];
        break;
      }
    }
    const span = Math.max(1, after.at - before.at);
    const t = Math.min(1, Math.max(0, (normalized - before.at) / span));
    const mix = (from: number, to: number): number => Math.round(from + (to - from) * t);
    const color = Phaser.Display.Color.GetColor(mix(before.color[0], after.color[0]), mix(before.color[1], after.color[1]), mix(before.color[2], after.color[2]));
    const alpha = before.alpha + (after.alpha - before.alpha) * t;
    this.overlay.setFillStyle(color, alpha).setVisible(alpha > 0.005);
  }

  private animateWater(time: number): void {
    if (this.layer === null || this.water.length === 0 || time - this.waterAt < 900) return;
    this.waterAt = time;
    this.waterPhase = this.waterPhase === 0 ? 1 : 0;
    for (const cell of this.water) this.layer.putTileAt(tileFrame("water", this.waterPhase), cell.x, cell.y);
  }

  private bindCamera(): void {
    const camera = this.cameras.main;
    camera.setZoom(ZOOMS[this.zoomIndex]);
    camera.setBounds(0, 0, this.worldWidth, this.worldHeight);
    camera.roundPixels = true;
    camera.setSize(this.scale.width, this.scale.height);
    const spawn = this.town.scene.spawns[0];
    this.focus = { x: spawn.at.x * TILE + TILE / 2, y: spawn.at.y * TILE + TILE / 2 };
    this.focusCamera(true);
    this.input.on("wheel", (_pointer: Phaser.Input.Pointer, _objects: Phaser.GameObjects.GameObject[], _dx: number, dy: number) => {
      const next = Phaser.Math.Clamp(this.zoomIndex + (dy > 0 ? -1 : 1), 0, ZOOMS.length - 1);
      if (next === this.zoomIndex) return;
      this.zoomIndex = next;
      camera.setZoom(ZOOMS[this.zoomIndex]);
      this.focusCamera(true);
    });
  }

  cameraState(): { zoom: number; scrollX: number; scrollY: number; focusX: number; focusY: number; selfX: number; selfY: number; anchorY: number; width: number; height: number; viewWidth: number; viewHeight: number } {
    const camera = this.cameras.main;
    const self = this.sprites.get(this.town.session.snapshot?.observation.scene?.self.actor ?? -1);
    return {
      zoom: camera.zoom,
      scrollX: camera.scrollX,
      scrollY: camera.scrollY,
      focusX: this.focus.x,
      focusY: this.focus.y,
      selfX: self?.image.x ?? -1,
      selfY: self?.image.y ?? -1,
      anchorY: this.anchorY,
      width: camera.width,
      height: camera.height,
      viewWidth: camera.width / camera.zoom,
      viewHeight: camera.height / camera.zoom,
    };
  }

  private focusCamera(immediate: boolean): void {
    const camera = this.cameras.main;
    const self = this.sprites.get(this.town.session.snapshot?.observation.scene?.self.actor ?? -1);
    const desired = self === undefined ? this.focus : { x: self.image.x, y: self.image.y };
    this.focus = immediate
      ? desired
      : { x: Phaser.Math.Linear(this.focus.x, desired.x, 0.16), y: Phaser.Math.Linear(this.focus.y, desired.y, 0.16) };
    const desiredAnchor = this.town.session.windowOpen() ? OPEN_WINDOW_ANCHOR : 0.5;
    this.anchorY = immediate ? desiredAnchor : Phaser.Math.Linear(this.anchorY, desiredAnchor, 0.12);
    const viewW = camera.width / camera.zoom;
    const viewH = camera.height / camera.zoom;
    const padX = Math.max(0, (viewW - this.worldWidth) / 2);
    const padY = Math.max(0, (viewH - this.worldHeight) / 2);
    if (padX !== this.padX || padY !== this.padY) {
      this.padX = padX;
      this.padY = padY;
      camera.setBounds(-padX, -padY, this.worldWidth + padX * 2, this.worldHeight + padY * 2);
    }
    camera.centerOn(this.focus.x, this.focus.y + (0.5 - this.anchorY) * viewH);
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
    for (const [key, dx, dy] of steps) key.on("down", () => this.step(dx, dy));
    this.input.on("pointerup", (pointer: Phaser.Input.Pointer) => {
      const world = this.cameras.main.getWorldPoint(pointer.x, pointer.y);
      const tile = { x: Math.floor(world.x / TILE), y: Math.floor(world.y / TILE) };
      if (tile.x < 0 || tile.y < 0 || tile.x >= this.town.scene.width || tile.y >= this.town.scene.height) return;
      const scene = this.town.session.snapshot?.observation.scene;
      const actor = scene?.actors.find((candidate) => candidate.position.x === tile.x && candidate.position.y === tile.y);
      if (actor !== undefined) {
        this.town.session.inspect(actor.actor);
        return;
      }
      const shop = this.town.scene.anchors.find((candidate) => candidate.kind === "vendor" && candidate.target_id !== null && candidate.at.x === tile.x && candidate.at.y === tile.y);
      if (shop !== undefined && shop.target_id !== null) {
        this.town.session.shop(shop.target_id);
        return;
      }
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
}

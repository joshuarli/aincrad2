import Phaser from "phaser";

export const TILE = 32;
export const TILE_ATLAS = "town-tiles";

export interface AvatarLook {
  variant: number;
  weapon: number | null;
}

export type AvatarDirection = "north" | "east" | "south" | "west";

const TILE_ORDER = [
  "floor",
  "grass",
  "wall",
  "roof",
  "door",
  "gate",
  "water",
  "stall",
  "workstation",
  "table",
  "bed",
  "tree",
] as const;

type TileName = (typeof TILE_ORDER)[number];

const VARIANTS: Record<TileName, number> = {
  floor: 4,
  grass: 4,
  wall: 2,
  roof: 4,
  door: 1,
  gate: 1,
  water: 2,
  stall: 1,
  workstation: 1,
  table: 1,
  bed: 1,
  tree: 1,
};

const FRAME_OFFSET = new Map<TileName, number>();
let nextFrame = TILE_ORDER.length;
for (const name of TILE_ORDER) {
  FRAME_OFFSET.set(name, nextFrame);
  nextFrame += VARIANTS[name];
}
const ATLAS_FRAMES = nextFrame;

export function tileIndex(name: string): number {
  const index = TILE_ORDER.indexOf(name as TileName);
  if (index < 0) throw new Error(`scene names an unknown tile ${name}`);
  return index;
}

export function tileFrame(name: string, variant = 0): number {
  const tile = name as TileName;
  const count = VARIANTS[tile];
  if (count === undefined) throw new Error(`scene names an unknown tile ${name}`);
  if (count <= 1) return TILE_ORDER.indexOf(tile);
  const offset = FRAME_OFFSET.get(tile);
  if (offset === undefined) throw new Error(`scene names an unknown tile ${name}`);
  return offset + ((variant % count) + count) % count;
}

function hash(x: number, y: number, salt = 0): number {
  let value = Math.imul(x, 0x1f123bb5) ^ Math.imul(y, 0x5f356495) ^ Math.imul(salt, 0x9e3779b1);
  value ^= value >>> 15;
  value = Math.imul(value, 0x2c1b3c6d);
  value ^= value >>> 12;
  return value >>> 0;
}

function fill(context: CanvasRenderingContext2D, color: string, x = 0, y = 0, width = TILE, height = TILE): void {
  context.fillStyle = color;
  context.fillRect(x, y, width, height);
}

function pixel(context: CanvasRenderingContext2D, color: string, x: number, y: number, width = 1, height = 1): void {
  context.fillStyle = color;
  context.fillRect(x, y, width, height);
}

function drawFloor(context: CanvasRenderingContext2D, variant: number): void {
  fill(context, "#857c6d");
  const stones = ["#948a79", "#8e8474", "#9a907f", "#80776a"];
  for (let row = 0; row < 4; row += 1) {
    const y = row * 8;
    const offset = ((row + variant) % 2) * 5;
    context.fillStyle = "#6b6458";
    context.fillRect(0, y, TILE, 1);
    let x = -offset;
    let index = (row * 3 + variant) % stones.length;
    while (x < TILE) {
      const width = 9 + ((index * 7 + variant * 3 + row) % 5);
      context.fillStyle = stones[index % stones.length];
      context.fillRect(x + 1, y + 1, width - 1, 6);
      context.fillStyle = "#a29887";
      context.fillRect(x + 2, y + 1, width - 3, 1);
      context.fillStyle = "#746c60";
      context.fillRect(x + 1, y + 6, width - 1, 1);
      x += width;
      index += 1;
    }
  }
  for (let step = 0; step < 3; step += 1) {
    const at = hash(variant, step, 4);
    pixel(context, "#b3a894", (at % 26) + 2, ((at >>> 8) % 24) + 3, 2, 1);
  }
  pixel(context, "#6e675b", 4 + variant * 3, 26, 3, 1);
}

function drawGrass(context: CanvasRenderingContext2D, variant: number): void {
  fill(context, "#4d6b3d");
  for (let step = 0; step < 9; step += 1) {
    const at = hash(variant, step, 11);
    pixel(context, step % 2 === 0 ? "#557546" : "#466236", (at % 28) + 2, ((at >>> 7) % 27) + 2, 4, 2);
  }
  const tufts = [
    [[4, 9], [11, 5], [19, 8], [26, 4], [7, 18], [15, 13], [24, 18], [28, 24], [3, 26], [18, 27]],
    [[6, 4], [14, 9], [22, 6], [29, 12], [3, 14], [11, 20], [20, 23], [27, 19], [8, 28], [16, 26]],
    [[3, 6], [9, 12], [17, 4], [25, 9], [30, 17], [6, 21], [13, 18], [21, 27], [28, 28], [11, 29]],
    [[5, 13], [13, 6], [20, 12], [27, 6], [2, 20], [9, 24], [18, 20], [25, 24], [31, 11], [15, 29]],
  ][variant % 4];
  for (const [x, y] of tufts) {
    fill(context, "#3e5b32", x, y, 2, 4);
    fill(context, "#668a52", x + 2, y + 1, 2, 3);
    fill(context, "#77995f", x + 1, y - 1, 1, 2);
  }
  if (variant === 3) {
    const blooms: ReadonlyArray<[number, number, string]> = [[8, 14, "#cdb97d"], [22, 20, "#b9a269"]];
    for (const [x, y, color] of blooms) {
      fill(context, "#3e5b32", x, y + 1, 1, 2);
      pixel(context, color, x, y, 1, 1);
    }
  }
}

function drawWall(context: CanvasRenderingContext2D, variant: number): void {
  if (variant === 1) {
    fill(context, "#4f4639");
    for (let row = 0; row < 4; row += 1) {
      const y = row * 8;
      fill(context, "#373128", 0, y, TILE, 1);
      const offset = row % 2 === 0 ? 3 : 9;
      let x = -offset;
      while (x < TILE) {
        const width = 10 + ((row * 3 + x) % 5);
        fill(context, "#5b5142", x + 1, y + 1, width - 1, 6);
        fill(context, "#665a49", x + 2, y + 1, width - 3, 1);
        fill(context, "#423b31", x + 1, y + 6, width - 1, 1);
        x += width;
      }
    }
    fill(context, "#3f5a37", 3, 22, 4, 2);
    fill(context, "#4c6b40", 21, 12, 3, 3);
    fill(context, "#344a2e", 24, 25, 4, 2);
    pixel(context, "#6b604f", 9, 4, 3, 1);
    fill(context, "#2a251e", 0, 30, TILE, 2);
    return;
  }
  fill(context, "#595044");
  for (let row = 0; row < 4; row += 1) {
    const y = row * 8;
    fill(context, "#3e382f", 0, y, TILE, 1);
    const offset = row % 2 === 0 ? 0 : 7;
    let x = -offset;
    while (x < TILE) {
      const width = 11 + ((row + x) % 4);
      fill(context, "#655a4b", x + 1, y + 1, width - 1, 6);
      fill(context, "#726655", x + 2, y + 1, width - 3, 1);
      fill(context, "#4e463a", x + 1, y + 6, width - 1, 1);
      x += width;
    }
  }
  fill(context, "#6d6150", 1, 1, TILE - 2, 2);
  fill(context, "#2a251e", 0, 30, TILE, 2);
  pixel(context, "#463f34", 8, 17, 4, 1);
  pixel(context, "#463f34", 20, 25, 5, 1);
}

function drawRoof(context: CanvasRenderingContext2D, variant: number): void {
  fill(context, "#8f3f30");
  for (let y = 0; y < TILE; y += 6) {
    const offset = ((y / 6) % 2) * 8;
    fill(context, "#bd5d46", 0, y, TILE, 4);
    fill(context, "#d1765a", 0, y, TILE, 1);
    fill(context, "#6a2c24", 0, y + 4, TILE, 2);
    for (let x = offset; x < TILE + 8; x += 16) {
      fill(context, "#793327", x, y + 1, 1, 4);
      fill(context, "#e08b68", x + 1, y + 1, 2, 1);
    }
  }
  if ((variant & 1) !== 0) {
    fill(context, "#5a251f", 0, 0, TILE, 7);
    fill(context, "#e0a07d", 0, 6, TILE, 1);
    fill(context, "#c46a50", 0, 1, TILE, 3);
    fill(context, "#7a3429", 0, 4, TILE, 2);
  }
  if ((variant & 2) !== 0) {
    fill(context, "#4a1f19", 0, 26, TILE, 6);
    fill(context, "#24100e", 0, 31, TILE, 1);
    fill(context, "#7a3429", 0, 25, TILE, 1);
    for (let x = 2; x < TILE; x += 10) fill(context, "#361612", x, 27, 2, 3);
  }
  for (let step = 0; step < 3; step += 1) {
    const at = hash(variant, step, 21);
    pixel(context, "#65713d", (at % 27) + 2, ((at >>> 9) % 22) + 3, 2, 1);
  }
}

function drawDoor(context: CanvasRenderingContext2D): void {
  fill(context, "#575044");
  fill(context, "#7b7262", 1, 1, TILE - 2, 3);
  fill(context, "#4a3220", 4, 5, TILE - 8, TILE - 7);
  context.beginPath();
  context.arc(TILE / 2, 10, 11, Math.PI, 0);
  context.fillStyle = "#6d4b2e";
  context.fill();
  fill(context, "#6d4b2e", 5, 10, TILE - 10, TILE - 13);
  for (let x = 8; x < TILE - 5; x += 6) fill(context, "#4d341f", x, 11, 1, 17);
  fill(context, "#3f2a19", 5, 16, TILE - 10, 2);
  fill(context, "#3f2a19", 5, 24, TILE - 10, 2);
  fill(context, "#d2b26d", 22, 20, 3, 3);
  fill(context, "#8e703f", 22, 23, 3, 1);
  fill(context, "#6b6254", 2, 29, TILE - 4, 2);
}

function drawGate(context: CanvasRenderingContext2D): void {
  fill(context, "#4a3a29");
  fill(context, "#695239", 2, 0, TILE - 4, TILE);
  context.strokeStyle = "#33261b";
  context.lineWidth = 2;
  for (let x = 6; x < TILE; x += 8) {
    context.beginPath();
    context.moveTo(x, 0);
    context.lineTo(x, TILE);
    context.stroke();
  }
  fill(context, "#2f2b27", 0, 8, TILE, 3);
  fill(context, "#2f2b27", 0, 22, TILE, 3);
  fill(context, "#8c7450", 0, 9, TILE, 1);
  fill(context, "#8c7450", 0, 23, TILE, 1);
  fill(context, "#b08b4f", 12, 14, 3, 4);
}

function drawWater(context: CanvasRenderingContext2D, variant: number): void {
  fill(context, "#2c5d6c");
  fill(context, "#356c7a", 0, 0, TILE, 2);
  context.strokeStyle = "#5c9199";
  context.lineWidth = 1;
  for (const [y, offset] of [[8, 2], [16, 9], [24, 4]]) {
    context.beginPath();
    context.moveTo(offset, y + variant * 2 + 0.5);
    context.bezierCurveTo(offset + 5, y - 2 + variant * 2, offset + 10, y + 2 + variant * 2, offset + 17, y + 0.5 + variant * 2);
    context.stroke();
  }
  fill(context, "#a5cfcf", 6 + variant * 5, 12 + variant * 3, 4, 1);
  fill(context, "#7fb2b8", 20, 20 + variant * 2, 3, 1);
  fill(context, "#234b58", 2, 27, 6, 2);
  if (variant === 1) {
    fill(context, "#9fd0cf", 14, 5, 2, 1);
    fill(context, "#9fd0cf", 25, 17, 2, 1);
  }
}

function drawStall(context: CanvasRenderingContext2D): void {
  fill(context, "#6b4a2f");
  fill(context, "#e3c58f", 0, 0, TILE, 9);
  for (let x = 0; x < TILE; x += 8) fill(context, x % 16 === 0 ? "#a34f3d" : "#e3c58f", x, 0, 5, 9);
  fill(context, "#7a3a2d", 0, 8, TILE, 2);
  fill(context, "#5a412c", 2, 10, TILE - 4, 4);
  fill(context, "#7d5a38", 3, 14, TILE - 6, 13);
  fill(context, "#5a412c", 3, 27, TILE - 6, 2);
  fill(context, "#c8a25f", 6, 17, 5, 3);
  fill(context, "#8ba35d", 15, 17, 4, 3);
  fill(context, "#b56b4b", 22, 17, 4, 3);
  fill(context, "#d7c59c", 7, 21, 4, 2);
  fill(context, "#9db36a", 16, 21, 3, 2);
  fill(context, "#d98a5b", 23, 21, 3, 2);
}

function drawWorkstation(context: CanvasRenderingContext2D): void {
  fill(context, "#4d463d");
  fill(context, "#6b6153", 2, 6, TILE - 4, TILE - 8);
  fill(context, "#3a342d", 7, 12, 14, 4);
  fill(context, "#29251f", 10, 8, 8, 4);
  fill(context, "#d9793a", 22, 20, 5, 4);
  fill(context, "#f0b25f", 23, 21, 2, 2);
  fill(context, "#4b443b", 4, 24, 20, 3);
  fill(context, "#a9b4bd", 13, 14, 9, 3);
  fill(context, "#c7ced8", 14, 13, 7, 1);
}

function drawTable(context: CanvasRenderingContext2D): void {
  fill(context, "#5e4c38");
  fill(context, "#8b6742", 2, 5, TILE - 4, 16);
  fill(context, "#a47b4f", 3, 6, TILE - 6, 3);
  fill(context, "#5c4129", 5, 21, 3, 7);
  fill(context, "#5c4129", 22, 21, 3, 7);
  fill(context, "#d7c59c", 8, 10, 5, 4);
  fill(context, "#8d3f34", 18, 10, 4, 4);
  fill(context, "#e8d9a8", 9, 9, 3, 1);
  fill(context, "#f0b25f", 18, 14, 2, 2);
}

function drawBed(context: CanvasRenderingContext2D): void {
  fill(context, "#5e4632");
  fill(context, "#8a5c3d", 1, 3, TILE - 2, TILE - 6);
  fill(context, "#e2d4b4", 4, 5, 11, 8);
  fill(context, "#a34b4b", 4, 13, TILE - 8, 12);
  fill(context, "#7d3636", 4, 20, TILE - 8, 2);
  fill(context, "#c1786f", 6, 15, 3, 5);
  fill(context, "#5d3a25", 0, 0, 3, TILE);
  fill(context, "#5d3a25", TILE - 3, 0, 3, TILE);
}

function drawTreeTile(context: CanvasRenderingContext2D): void {
  fill(context, "#4d6b3d");
  fill(context, "rgba(0,0,0,0.24)", 5, 27, 22, 4);
  fill(context, "#5d452c", 13, 18, 6, 12);
  fill(context, "#304d33", 4, 8, 24, 16);
  fill(context, "#3f643d", 3, 5, 20, 15);
  fill(context, "#547b4a", 9, 3, 18, 14);
  fill(context, "#668c55", 8, 5, 8, 6);
  fill(context, "#29432c", 12, 18, 9, 5);
}

const BASE_PAINTERS: ReadonlyArray<(context: CanvasRenderingContext2D) => void> = [
  (context) => drawFloor(context, 0),
  (context) => drawGrass(context, 0),
  (context) => drawWall(context, 0),
  (context) => drawRoof(context, 0),
  drawDoor,
  drawGate,
  (context) => drawWater(context, 0),
  drawStall,
  drawWorkstation,
  drawTable,
  drawBed,
  drawTreeTile,
];

function paint(context: CanvasRenderingContext2D, frame: number, painter: (context: CanvasRenderingContext2D) => void): void {
  context.save();
  context.translate(frame * TILE, 0);
  context.beginPath();
  context.rect(0, 0, TILE, TILE);
  context.clip();
  painter(context);
  context.restore();
}

export function createTileAtlas(scene: Phaser.Scene): void {
  if (scene.textures.exists(TILE_ATLAS)) return;
  const texture = scene.textures.createCanvas(TILE_ATLAS, ATLAS_FRAMES * TILE, TILE);
  if (texture === null) throw new Error("could not create the tile atlas");
  const context = texture.context;
  for (let index = 0; index < BASE_PAINTERS.length; index += 1) paint(context, index, BASE_PAINTERS[index]);
  for (let variant = 0; variant < VARIANTS.floor; variant += 1) paint(context, tileFrame("floor", variant), (ctx) => drawFloor(ctx, variant));
  for (let variant = 0; variant < VARIANTS.grass; variant += 1) paint(context, tileFrame("grass", variant), (ctx) => drawGrass(ctx, variant));
  for (let variant = 0; variant < VARIANTS.wall; variant += 1) paint(context, tileFrame("wall", variant), (ctx) => drawWall(ctx, variant));
  for (let variant = 0; variant < VARIANTS.roof; variant += 1) paint(context, tileFrame("roof", variant), (ctx) => drawRoof(ctx, variant));
  for (let variant = 0; variant < VARIANTS.water; variant += 1) paint(context, tileFrame("water", variant), (ctx) => drawWater(ctx, variant));
  texture.refresh();
}

function roofTexture(scene: Phaser.Scene, variant: number): string {
  const name = `roof-${variant}`;
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, TILE, TILE + 4);
  if (texture === null) throw new Error(`could not create ${name}`);
  drawRoof(texture.context, variant);
  fill(texture.context, "rgba(24,14,11,0.35)", 0, TILE, TILE, 4);
  texture.refresh();
  return name;
}

function treeTexture(scene: Phaser.Scene, variant: number): string {
  const name = `tree-${variant}`;
  if (scene.textures.exists(name)) return name;
  const width = 56;
  const height = 68;
  const texture = scene.textures.createCanvas(name, width, height);
  if (texture === null) throw new Error(`could not create ${name}`);
  const context = texture.context;
  fill(context, "rgba(0,0,0,0.3)", 9, 60, 38, 7);
  const canopy: ReadonlyArray<[number, number, number, number, string]> = [
    [22, 1, 12, 5, "#43683d"],
    [16, 4, 24, 8, "#3f643d"],
    [10, 9, 36, 10, "#375a36"],
    [6, 17, 44, 12, "#29432c"],
    [4, 27, 48, 12, "#375a36"],
    [8, 37, 40, 8, "#3f643d"],
    [14, 42, 28, 5, "#2d4a30"],
    [18, 8, 18, 6, "#4f7445"],
    [12, 15, 14, 8, "#557b4a"],
    [28, 22, 14, 8, "#44683d"],
    [18, 3, 14, 5, "#5d824d"],
    [10, 29, 12, 7, "#4a6f43"],
  ];
  for (const [x, y, w, h, color] of canopy) fill(context, color, x, y, w, h);
  for (const [x, y] of [[10, 13], [21, 7], [33, 15], [41, 24], [16, 33], [30, 34], [7, 27], [38, 36], [25, 21]]) {
    pixel(context, variant === 0 ? "#7a9d61" : "#71945a", x, y, 3, 2);
  }
  for (const [x, y] of [[14, 23], [26, 16], [36, 28], [20, 38], [5, 21], [44, 33], [32, 9]]) pixel(context, "#233b28", x, y, 3, 2);
  fill(context, "#4b3523", 24, 44, 8, 20);
  fill(context, "#674a2f", 26, 44, 3, 17);
  fill(context, "#332317", 22, 60, 13, 3);
  fill(context, "#3a2a1c", 20, 52, 5, 2);
  fill(context, "#3a2a1c", 33, 47, 6, 2);
  texture.refresh();
  return name;
}

function bushTexture(scene: Phaser.Scene, variant: number): string {
  const name = `bush-${variant}`;
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, 30, 24);
  if (texture === null) throw new Error(`could not create ${name}`);
  const context = texture.context;
  fill(context, "rgba(0,0,0,0.25)", 4, 20, 23, 4);
  fill(context, "#2f4d33", 4, 8, 23, 12);
  fill(context, "#3f643d", 1, 6, 20, 12);
  fill(context, "#547b4a", 7, 3, 20, 11);
  fill(context, "#668c55", 9, 5, 9, 6);
  fill(context, "#77995f", 19, 8, 6, 3);
  fill(context, "#29432c", 8, 17, 16, 3);
  if (variant === 1) {
    pixel(context, "#a34f3d", 21, 6, 2, 2);
    pixel(context, "#d1bb7d", 8, 10, 2, 1);
  }
  texture.refresh();
  return name;
}

function flowerTexture(scene: Phaser.Scene, variant: number): string {
  const name = `flowers-${variant}`;
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, 18, 12);
  if (texture === null) throw new Error(`could not create ${name}`);
  const context = texture.context;
  const blooms: ReadonlyArray<[number, number, string]> = variant === 0
    ? [[3, 5, "#cdb97d"], [9, 2, "#b9a269"], [14, 7, "#a34f3d"]]
    : [[2, 2, "#9aa9bd"], [8, 6, "#cdb97d"], [13, 3, "#a34f3d"]];
  for (const [x, y, color] of blooms) {
    fill(context, "#3e5b32", x, y + 2, 1, 3);
    pixel(context, color, x - 1, y, 2, 2);
  }
  texture.refresh();
  return name;
}

function signTexture(scene: Phaser.Scene, kind: string): string {
  const name = `sign-${kind}`;
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, 24, 32);
  if (texture === null) throw new Error(`could not create ${name}`);
  const context = texture.context;
  fill(context, "#4b3522", 10, 12, 4, 20);
  fill(context, "#6b4a2f", 11, 12, 2, 18);
  fill(context, "#3a2718", 3, 3, 18, 12);
  fill(context, "#8c6238", 4, 4, 16, 10);
  fill(context, "#a77b46", 4, 4, 16, 1);
  fill(context, "#5a3d24", 4, 13, 16, 1);
  if (kind === "vendor") {
    fill(context, "#e3c58f", 6, 6, 4, 3);
    fill(context, "#a34f3d", 7, 6, 1, 3);
    fill(context, "#8ba35d", 12, 7, 4, 2);
  } else if (kind === "smith") {
    fill(context, "#c7ced8", 7, 6, 3, 5);
    fill(context, "#8a6a3f", 9, 8, 4, 2);
  } else if (kind === "tavern" || kind === "inn") {
    fill(context, "#e8d9a8", 7, 5, 4, 5);
    fill(context, "#8a6a3f", 8, 9, 2, 2);
    fill(context, "#b45b4e", 13, 6, 3, 3);
  } else if (kind === "quest") {
    fill(context, "#e8d9a8", 6, 5, 10, 6);
    fill(context, "#7d6b53", 7, 6, 8, 1);
    fill(context, "#7d6b53", 7, 8, 6, 1);
  } else {
    fill(context, "#c9b99a", 7, 6, 8, 4);
    fill(context, "#7d6b53", 8, 10, 6, 1);
  }
  texture.refresh();
  return name;
}

function windowTexture(scene: Phaser.Scene, variant: number): string {
  const name = `window-${variant}`;
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, 18, 18);
  if (texture === null) throw new Error(`could not create ${name}`);
  const context = texture.context;
  fill(context, "#2a2117", 2, 2, 14, 14);
  fill(context, "#6b4e2d", 3, 3, 12, 12);
  fill(context, variant === 0 ? "#c9a35e" : "#b98b4c", 5, 5, 8, 8);
  fill(context, variant === 0 ? "#e8ca83" : "#d6a660", 6, 6, 3, 3);
  fill(context, "#3a2718", 8, 5, 1, 8);
  fill(context, "#3a2718", 5, 8, 8, 1);
  fill(context, "#2a2117", 2, 15, 14, 2);
  texture.refresh();
  return name;
}

function stallTexture(scene: Phaser.Scene): string {
  const name = "market-stall";
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, 56, 48);
  if (texture === null) throw new Error("could not create the market stall");
  const context = texture.context;
  fill(context, "rgba(0,0,0,0.22)", 6, 43, 46, 5);
  fill(context, "#5a412c", 3, 14, 4, 30);
  fill(context, "#5a412c", 49, 14, 4, 30);
  fill(context, "#6d5135", 5, 38, 46, 5);
  fill(context, "#8a6844", 7, 17, 42, 18);
  fill(context, "#a47b4f", 8, 18, 40, 3);
  fill(context, "#e3c58f", 1, 2, 54, 12);
  for (let x = 1; x < 55; x += 10) fill(context, "#a34f3d", x, 2, 5, 12);
  fill(context, "#7a3a2d", 1, 12, 54, 3);
  fill(context, "#f0d9a7", 2, 3, 52, 1);
  fill(context, "#8ba35d", 10, 22, 7, 5);
  fill(context, "#c8a25f", 20, 23, 6, 4);
  fill(context, "#b56b4b", 30, 22, 6, 5);
  fill(context, "#d7c59c", 40, 23, 5, 4);
  fill(context, "#9db36a", 11, 21, 4, 2);
  fill(context, "#d98a5b", 31, 21, 4, 2);
  texture.refresh();
  return name;
}

export function createTownArt(scene: Phaser.Scene): void {
  createTileAtlas(scene);
  for (let variant = 0; variant < VARIANTS.roof; variant += 1) roofTexture(scene, variant);
  for (let variant = 0; variant < 2; variant += 1) {
    treeTexture(scene, variant);
    bushTexture(scene, variant);
    flowerTexture(scene, variant);
  }
  for (const kind of ["vendor", "smith", "tavern", "inn", "quest", "dwelling"]) signTexture(scene, kind);
  for (let variant = 0; variant < 2; variant += 1) windowTexture(scene, variant);
  stallTexture(scene);
}

export function decorationFrame(name: string, x: number, y: number): number {
  if (name === "floor" || name === "grass" || name === "wall" || name === "water") {
    return tileFrame(name, hash(x, y) % VARIANTS[name]);
  }
  return tileIndex(name);
}

export function treeVariant(x: number, y: number): number {
  return hash(x, y, 3) % 2;
}

export function bushVariant(x: number, y: number): number {
  return hash(x, y, 6) % 2;
}

export function flowerVariant(x: number, y: number): number {
  return hash(x, y, 9) % 2;
}

export function decorationOffset(x: number, y: number): { x: number; y: number } {
  const at = hash(x, y, 12);
  return { x: (at % 9) - 4, y: ((at >>> 8) % 7) - 3 };
}

export function wantsFlowers(x: number, y: number): boolean {
  return hash(x, y, 15) % 37 === 0;
}

export function wantsBush(x: number, y: number): boolean {
  return hash(x, y, 18) % 53 === 0;
}

export function wantsWindow(x: number, y: number): boolean {
  return hash(x, y, 25) % 3 === 0;
}

export function windowVariant(x: number, y: number): number {
  return hash(x, y, 27) % 2;
}

interface Palette {
  coat: string;
  coatShade: string;
  coatLight: string;
  hair: string;
  hairLight: string;
  skin: string;
  skinShade: string;
  trouser: string;
  boot: string;
}

const PALETTES: ReadonlyArray<Palette> = [
  { coat: "#28324a", coatShade: "#1b2233", coatLight: "#3c4b6a", hair: "#1d1a19", hairLight: "#35302c", skin: "#c08a66", skinShade: "#9f6d4f", trouser: "#1b2233", boot: "#121722" },
  { coat: "#4a3528", coatShade: "#332218", coatLight: "#624732", hair: "#3a2118", hairLight: "#5a3928", skin: "#c99570", skinShade: "#a67555", trouser: "#2a1d14", boot: "#1a110b" },
  { coat: "#2f4432", coatShade: "#203021", coatLight: "#456149", hair: "#5a4630", hairLight: "#7a5f42", skin: "#a87455", skinShade: "#875a40", trouser: "#1e2a1f", boot: "#131c14" },
  { coat: "#44304a", coatShade: "#2f2034", coatLight: "#5d4364", hair: "#2b1d2d", hairLight: "#463149", skin: "#c08a66", skinShade: "#9f6d4f", trouser: "#2a1d2c", boot: "#1a111c" },
  { coat: "#4e3b22", coatShade: "#352715", coatLight: "#685330", hair: "#7a5a35", hairLight: "#9d7a4c", skin: "#d0a077", skinShade: "#ad7f5b", trouser: "#2d2012", boot: "#1d140b" },
  { coat: "#28464a", coatShade: "#1a3034", coatLight: "#3b6268", hair: "#20282b", hairLight: "#39464a", skin: "#b07b5a", skinShade: "#8f6044", trouser: "#18282b", boot: "#101d20" },
  { coat: "#503036", coatShade: "#362025", coatLight: "#6b424a", hair: "#4a2a24", hairLight: "#6b4138", skin: "#d6a37c", skinShade: "#b38260", trouser: "#2b1c20", boot: "#1c1114" },
  { coat: "#37433e", coatShade: "#252e2a", coatLight: "#4e5e56", hair: "#2e2d2a", hairLight: "#4a4843", skin: "#c58d6a", skinShade: "#a37152", trouser: "#232a26", boot: "#151b18" },
];

function weaponNumber(weapon: number | null): number | null {
  return weapon === null || weapon === undefined ? null : ((weapon % 4) + 4) % 4;
}

function drawWeapon(context: CanvasRenderingContext2D, weapon: number | null, back: boolean, side: boolean): void {
  if (weapon === null) return;
  if (weapon === 0) {
    if (back) {
      context.save();
      context.translate(14, 18);
      context.rotate(-0.6);
      fill(context, "#c7ced8", 0, -13, 2, 22);
      fill(context, "#8a6a3f", -2, 8, 6, 2);
      context.restore();
    } else if (side) {
      fill(context, "#c7ced8", 21, 11, 2, 16);
      fill(context, "#8a6a3f", 19, 25, 5, 2);
    } else {
      fill(context, "#c7ced8", 22, 12, 2, 16);
      fill(context, "#8a6a3f", 20, 27, 6, 2);
      fill(context, "#8a6a3f", 23, 24, 2, 4);
    }
  } else if (weapon === 1) {
    fill(context, "#8a6a3f", 22, 8, 2, 22);
    fill(context, "#a9b4bd", 18, 6, 10, 5);
    fill(context, "#6e7a84", 18, 10, 10, 2);
    fill(context, "#c7ced8", 19, 6, 8, 1);
  } else if (weapon === 2) {
    fill(context, "#8a6a3f", 23, 2, 2, 30);
    fill(context, "#c7ced8", 21, 1, 6, 5);
    fill(context, "#6e7a84", 21, 5, 6, 1);
  } else {
    context.strokeStyle = "#a77b46";
    context.lineWidth = 2;
    context.beginPath();
    context.arc(20, 18, 9, -Math.PI / 2.6, Math.PI / 2.6);
    context.stroke();
    context.strokeStyle = "#d8c9a4";
    context.lineWidth = 1;
    context.beginPath();
    context.moveTo(24, 10);
    context.lineTo(24, 26);
    context.stroke();
  }
}

function drawAvatar(context: CanvasRenderingContext2D, palette: Palette, weapon: number | null, direction: AvatarDirection, frame: number): void {
  context.clearRect(0, 0, 28, 36);
  const back = direction === "north";
  const side = direction === "east" || direction === "west";
  const flip = direction === "west";
  context.save();
  if (flip) {
    context.translate(28, 0);
    context.scale(-1, 1);
  }
  const walking = frame !== 0;
  const phase = frame === 2 ? 1 : 0;
  const leftLeg = walking && phase === 0 ? 2 : 0;
  const rightLeg = walking && phase === 1 ? 2 : 0;
  fill(context, "rgba(0,0,0,0.28)", 4, 31, 20, 4);
  fill(context, "#17130f", 5, 14, 18, 16);
  fill(context, "#17130f", 8, 4, 12, 12);
  if (side) {
    fill(context, palette.coat, 8, 15, 12, 14);
    fill(context, palette.coatShade, 9, 17, 9, 9);
    fill(context, palette.coatLight, 10, 15, 8, 2);
    fill(context, palette.trouser, 8, 25 - leftLeg, 5, 8);
    fill(context, palette.trouser, 15, 25 - rightLeg, 5, 8);
    fill(context, palette.boot, 8, 31 - leftLeg, 5, 2);
    fill(context, palette.boot, 15, 31 - rightLeg, 5, 2);
    fill(context, palette.skin, 9, 6, 9, 9);
    fill(context, palette.skinShade, 9, 12, 9, 3);
    fill(context, palette.hair, 8, 2, 11, 7);
    fill(context, palette.hairLight, 9, 3, 6, 2);
    fill(context, palette.hair, 8, 7, 3, 7);
    fill(context, palette.coatShade, 8, 15, 3, 9);
    if (!back) {
      fill(context, "#f4e7cf", 15, 10, 2, 2);
      fill(context, "#3a2620", 16, 10, 1, 1);
    } else {
      fill(context, palette.hair, 15, 6, 4, 7);
    }
    drawWeapon(context, weapon, back, true);
  } else {
    fill(context, palette.coat, 6, 14, 16, 15);
    fill(context, palette.coatShade, 7, 16, 14, 10);
    fill(context, palette.coatLight, 8, 14, 12, 2);
    if (back) fill(context, palette.coatShade, 6, 14, 16, 12);
    fill(context, palette.trouser, 8, 25 - leftLeg, 5, 8);
    fill(context, palette.trouser, 16, 25 - rightLeg, 5, 8);
    fill(context, palette.boot, 8, 31 - leftLeg, 5, 2);
    fill(context, palette.boot, 16, 31 - rightLeg, 5, 2);
    fill(context, palette.skin, 9, 6, 10, 9);
    fill(context, palette.skinShade, 9, 13, 10, 2);
    fill(context, palette.hair, 7, 2, 14, 7);
    fill(context, palette.hairLight, 8, 3, 9, 2);
    fill(context, palette.hair, 6, 4, 4, 9);
    fill(context, palette.hair, 19, 4, 4, 9);
    if (!back) {
      fill(context, "#f4e7cf", 11, 10, 2, 2);
      fill(context, "#f4e7cf", 17, 10, 2, 2);
      fill(context, "#3a2620", 11, 10, 1, 1);
      fill(context, "#3a2620", 18, 10, 1, 1);
      fill(context, palette.skinShade, 14, 12, 2, 1);
    }
    fill(context, palette.coatShade, 5, 17, 3, 11);
    fill(context, palette.coatShade, 22, 17, 3, 11);
    drawWeapon(context, weapon, back, false);
  }
  context.restore();
}

export function avatarTexture(scene: Phaser.Scene, look: AvatarLook, direction: AvatarDirection, frame: number): string {
  const variant = ((look.variant % PALETTES.length) + PALETTES.length) % PALETTES.length;
  const weapon = weaponNumber(look.weapon);
  const name = `avatar-${variant}-${weapon === null ? "none" : weapon}-${direction}-${frame}`;
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, 28, 36);
  if (texture === null) throw new Error(`could not create the ${name} texture`);
  drawAvatar(texture.context, PALETTES[variant], weapon, direction, frame);
  texture.refresh();
  return name;
}

export function drawAvatarPortrait(canvas: HTMLCanvasElement, look: AvatarLook): void {
  const width = 56;
  const height = 72;
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  if (context === null) return;
  context.imageSmoothingEnabled = false;
  const source = document.createElement("canvas");
  source.width = 28;
  source.height = 36;
  const sourceContext = source.getContext("2d");
  if (sourceContext === null) return;
  const variant = ((look.variant % PALETTES.length) + PALETTES.length) % PALETTES.length;
  drawAvatar(sourceContext, PALETTES[variant], weaponNumber(look.weapon), "south", 0);
  context.drawImage(source, 0, 0, 28, 36, 0, 0, width, height);
}

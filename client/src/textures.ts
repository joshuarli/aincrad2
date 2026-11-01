import Phaser from "phaser";

export const TILE = 32;
export const TILE_ATLAS = "town-tiles";

export interface AvatarLook {
  variant: number;
  weapon: number | null;
}

export const TILE_ORDER = [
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

export function tileIndex(name: string): number {
  const index = TILE_ORDER.indexOf(name as (typeof TILE_ORDER)[number]);
  if (index < 0) throw new Error(`scene names an unknown tile ${name}`);
  return index;
}

function fill(context: CanvasRenderingContext2D, color: string, x = 0, y = 0, width = TILE, height = TILE): void {
  context.fillStyle = color;
  context.fillRect(x, y, width, height);
}

function drawFloor(context: CanvasRenderingContext2D): void {
  fill(context, "#8d887b");
  context.strokeStyle = "#7b766a";
  context.lineWidth = 1;
  for (let row = 0; row < 4; row += 1) {
    const y = row * 8 + 0.5;
    context.beginPath();
    context.moveTo(0, y);
    context.lineTo(TILE, y);
    context.stroke();
    const offset = (row % 2) * 8;
    for (let x = offset; x < TILE; x += 16) {
      context.beginPath();
      context.moveTo(x + 0.5, y);
      context.lineTo(x + 0.5, y + 8);
      context.stroke();
    }
  }
  fill(context, "#a29d8f", 2, 3, 4, 2);
  fill(context, "#9b9587", 19, 12, 5, 2);
  fill(context, "#7f7a6e", 7, 21, 3, 2);
}

function drawGrass(context: CanvasRenderingContext2D): void {
  fill(context, "#557346");
  fill(context, "#5c7b4c", 0, 0, TILE, 5);
  for (const [x, y] of [[4, 8], [11, 5], [20, 9], [26, 4], [8, 18], [15, 14], [24, 19], [28, 25], [3, 27], [18, 27]]) {
    fill(context, "#49653b", x, y, 2, 5);
    fill(context, "#6b8a58", x + 3, y + 1, 2, 4);
  }
}

function drawWall(context: CanvasRenderingContext2D): void {
  fill(context, "#6f6658");
  context.strokeStyle = "#554e43";
  context.lineWidth = 1;
  for (let row = 0; row < 4; row += 1) {
    const y = row * 8;
    context.strokeRect(0.5, y + 0.5, TILE - 1, 8);
    const offset = row % 2 === 0 ? 0 : 8;
    for (let x = offset; x < TILE; x += 16) context.strokeRect(x + 0.5, y + 0.5, 16, 8);
  }
  fill(context, "#7e7464", 1, 1, TILE - 2, 3);
}

function drawRoof(context: CanvasRenderingContext2D): void {
  fill(context, "#9a4f3e");
  for (let y = 0; y < TILE; y += 8) {
    fill(context, "#b4614b", 0, y, TILE, 3);
    fill(context, "#783b30", 0, y + 7, TILE, 1);
    const offset = (y / 8) % 2 === 0 ? 0 : 8;
    for (let x = offset; x < TILE; x += 16) fill(context, "#864235", x, y + 3, 1, 5);
  }
  fill(context, "#c4745a", 1, 1, TILE - 2, 2);
}

function drawDoor(context: CanvasRenderingContext2D): void {
  fill(context, "#5b3f29");
  fill(context, "#7a5535", 3, 0, TILE - 6, TILE);
  context.strokeStyle = "#4a3220";
  context.lineWidth = 1;
  for (let x = 7; x < TILE; x += 6) {
    context.beginPath();
    context.moveTo(x + 0.5, 0);
    context.lineTo(x + 0.5, TILE);
    context.stroke();
  }
  fill(context, "#d2b26d", 22, 16, 3, 3);
  fill(context, "#9f7f48", 3, 4, TILE - 6, 2);
}

function drawGate(context: CanvasRenderingContext2D): void {
  fill(context, "#4a3a29");
  fill(context, "#6f5538", 2, 0, TILE - 4, TILE);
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
  fill(context, "#b08b4f", 12, 14, 3, 4);
}

function drawWater(context: CanvasRenderingContext2D): void {
  fill(context, "#37687e");
  fill(context, "#41788e", 0, 0, TILE, 4);
  context.strokeStyle = "#69a0ad";
  context.lineWidth = 1;
  for (const [y, offset] of [[9, 2], [17, 10], [25, 5]]) {
    context.beginPath();
    context.moveTo(offset, y + 0.5);
    context.bezierCurveTo(offset + 5, y - 2, offset + 10, y + 2, offset + 16, y + 0.5);
    context.stroke();
  }
  fill(context, "#2d596c", 3, 20, 5, 2);
}

function drawStall(context: CanvasRenderingContext2D): void {
  fill(context, "#77583a");
  fill(context, "#a35d42", 0, 0, TILE, 12);
  for (let x = 0; x < TILE; x += 8) {
    fill(context, x % 16 === 0 ? "#e0c28e" : "#9c4d39", x, 0, 4, 12);
  }
  fill(context, "#5a412c", 2, 12, TILE - 4, 4);
  fill(context, "#7d5a38", 3, 16, TILE - 6, 12);
  fill(context, "#c8a25f", 6, 19, 5, 3);
  fill(context, "#8ba35d", 15, 19, 4, 3);
  fill(context, "#b56b4b", 22, 19, 4, 3);
}

function drawWorkstation(context: CanvasRenderingContext2D): void {
  fill(context, "#5f584d");
  fill(context, "#736a5c", 2, 6, TILE - 4, TILE - 8);
  fill(context, "#34302b", 7, 12, 14, 4);
  fill(context, "#2a2723", 10, 8, 8, 4);
  fill(context, "#d9793a", 22, 20, 5, 4);
  fill(context, "#f0b25f", 23, 21, 2, 2);
  fill(context, "#4b443b", 4, 24, 20, 3);
}

function drawTable(context: CanvasRenderingContext2D): void {
  fill(context, "#6d5a43");
  fill(context, "#8b6742", 2, 5, TILE - 4, 16);
  fill(context, "#a47b4f", 3, 6, TILE - 6, 3);
  fill(context, "#5c4129", 5, 21, 3, 7);
  fill(context, "#5c4129", 22, 21, 3, 7);
  fill(context, "#d7c59c", 8, 10, 5, 4);
  fill(context, "#8d3f34", 18, 10, 4, 4);
}

function drawBed(context: CanvasRenderingContext2D): void {
  fill(context, "#6b4f37");
  fill(context, "#8a5c3d", 1, 3, TILE - 2, TILE - 6);
  fill(context, "#e2d4b4", 4, 5, 11, 8);
  fill(context, "#a34b4b", 4, 13, TILE - 8, 12);
  fill(context, "#7d3636", 4, 20, TILE - 8, 2);
  fill(context, "#5d3a25", 0, 0, 3, TILE);
  fill(context, "#5d3a25", TILE - 3, 0, 3, TILE);
}

function drawTree(context: CanvasRenderingContext2D): void {
  fill(context, "#4b663d");
  fill(context, "#5d452c", 13, 20, 6, 10);
  fill(context, "#304d33", 4, 8, 24, 16);
  fill(context, "#3f643d", 3, 5, 20, 15);
  fill(context, "#547b4a", 9, 3, 18, 14);
  fill(context, "#668c55", 8, 5, 8, 6);
  fill(context, "#29432c", 12, 18, 9, 5);
}

const DRAW: ReadonlyArray<(context: CanvasRenderingContext2D) => void> = [
  drawFloor,
  drawGrass,
  drawWall,
  drawRoof,
  drawDoor,
  drawGate,
  drawWater,
  drawStall,
  drawWorkstation,
  drawTable,
  drawBed,
  drawTree,
];

export function createTileAtlas(scene: Phaser.Scene): void {
  if (scene.textures.exists(TILE_ATLAS)) return;
  const texture = scene.textures.createCanvas(TILE_ATLAS, TILE_ORDER.length * TILE, TILE);
  if (texture === null) throw new Error("could not create the tile atlas");
  const context = texture.context;
  for (let index = 0; index < DRAW.length; index += 1) {
    context.save();
    context.translate(index * TILE, 0);
    context.beginPath();
    context.rect(0, 0, TILE, TILE);
    context.clip();
    DRAW[index](context);
    context.restore();
  }
  texture.refresh();
}

interface Palette {
  coat: string;
  coatShade: string;
  hair: string;
  skin: string;
  trouser: string;
  boot: string;
}

const PALETTES: ReadonlyArray<Palette> = [
  { coat: "#1f2530", coatShade: "#2c3442", hair: "#1c1a1a", skin: "#b98362", trouser: "#14181f", boot: "#0f1218" },
  { coat: "#3d2b24", coatShade: "#513a2f", hair: "#3a2118", skin: "#c99570", trouser: "#201712", boot: "#17100c" },
  { coat: "#2c3b2c", coatShade: "#3d513d", hair: "#5a4630", skin: "#a87455", trouser: "#182018", boot: "#111711" },
  { coat: "#3a2a3f", coatShade: "#513a58", hair: "#2b1d2d", skin: "#c08a66", trouser: "#221824", boot: "#181019" },
  { coat: "#4a3520", coatShade: "#62482c", hair: "#7a5a35", skin: "#d0a077", trouser: "#2a1d11", boot: "#1d140b" },
  { coat: "#243d43", coatShade: "#34545c", hair: "#20282b", skin: "#b07b5a", trouser: "#16272b", boot: "#0f1b1e" },
];

function drawWeapon(context: CanvasRenderingContext2D, weapon: number | null): void {
  if (weapon === 0) {
    fill(context, "#c7ced8", 22, 10, 2, 17);
    fill(context, "#8a6a3f", 20, 27, 6, 2);
    fill(context, "#8a6a3f", 23, 24, 2, 4);
  } else if (weapon === 1) {
    fill(context, "#8a6a3f", 23, 8, 2, 20);
    fill(context, "#a9b4bd", 19, 6, 10, 5);
    fill(context, "#6e7a84", 19, 10, 10, 2);
  } else if (weapon === 2) {
    fill(context, "#8a6a3f", 23, 4, 2, 26);
    fill(context, "#c7ced8", 22, 2, 4, 6);
  } else if (weapon === 3) {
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

function drawAvatar(context: CanvasRenderingContext2D, palette: Palette, weapon: number | null, frame: number): void {
  context.clearRect(0, 0, 28, 36);
  const walking = frame % 2 === 1;
  const phase = frame >= 2 ? 1 : 0;
  const bob = walking ? 0 : phase;
  fill(context, "rgba(0,0,0,0.28)", 3, 31, 22, 4);
  fill(context, palette.coat, 6, 15 + bob, 16, 15);
  fill(context, palette.coatShade, 7, 16 + bob, 14, 10);
  const left = walking ? (phase === 0 ? 24 : 25) : 25;
  const right = walking ? (phase === 0 ? 25 : 24) : 25;
  fill(context, palette.trouser, 8, left, 5, 8);
  fill(context, palette.trouser, 16, right, 5, 8);
  fill(context, palette.boot, 8, left + 6, 5, 2);
  fill(context, palette.boot, 16, right + 6, 5, 2);
  fill(context, palette.skin, 9, 6 + bob, 10, 10);
  fill(context, palette.hair, 7, 2 + bob, 14, 8);
  fill(context, palette.hair, 6, 4 + bob, 4, 10);
  fill(context, palette.hair, 19, 4 + bob, 4, 10);
  fill(context, "#d8c9a4", 11, 10 + bob, 2, 2);
  fill(context, "#d8c9a4", 17, 10 + bob, 2, 2);
  fill(context, palette.coat, 5, (walking && phase === 1 ? 18 : 17) + bob, 3, 12);
  drawWeapon(context, weapon);
}

export function avatarTexture(scene: Phaser.Scene, look: AvatarLook, frame: number): string {
  const variant = ((look.variant % PALETTES.length) + PALETTES.length) % PALETTES.length;
  const weapon = look.weapon === null || look.weapon === undefined ? "none" : String(look.weapon % 4);
  const name = `avatar-${variant}-${weapon}-${frame}`;
  if (scene.textures.exists(name)) return name;
  const texture = scene.textures.createCanvas(name, 28, 36);
  if (texture === null) throw new Error(`could not create the ${name} texture`);
  drawAvatar(texture.context, PALETTES[variant], weapon === "none" ? null : Number(weapon), frame);
  texture.refresh();
  return name;
}

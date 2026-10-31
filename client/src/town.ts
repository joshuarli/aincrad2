import Phaser from "phaser";

import type { SceneDescription } from "./catalog";
import { AVATAR, TILE, TILE_ATLAS, createAvatar, createTileAtlas, tileIndex } from "./textures";

export interface TownData {
  scene: SceneDescription;
  actorName: string;
}

const ANCHOR_COLOUR: Record<string, string> = {
  tavern: "#f0c879",
  inn: "#e6b46a",
  smith: "#d59062",
  vendor: "#d8c18c",
  quest: "#9fd0b5",
  dwelling: "#c9b99a",
};

export class TownScene extends Phaser.Scene {
  private readonly town: TownData;
  private readonly worldWidth: number;
  private readonly worldHeight: number;
  private avatar!: Phaser.GameObjects.Image;
  private cursors!: Phaser.Types.Input.Keyboard.CursorKeys;
  private wasd!: Record<string, Phaser.Input.Keyboard.Key>;
  private recenterKey!: Phaser.Input.Keyboard.Key;
  private fitKey!: Phaser.Input.Keyboard.Key;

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
    this.scale.on(Phaser.Scale.Events.RESIZE, () => {
      this.cameras.main.setSize(this.scale.width, this.scale.height);
      this.applyBounds();
    });
  }

  update(_time: number, delta: number): void {
    const camera = this.cameras.main;
    const speed = (540 * delta) / 1000 / camera.zoom;
    let dx = 0;
    let dy = 0;
    if (this.cursors.left.isDown || this.wasd.A.isDown) dx -= speed;
    if (this.cursors.right.isDown || this.wasd.D.isDown) dx += speed;
    if (this.cursors.up.isDown || this.wasd.W.isDown) dy -= speed;
    if (this.cursors.down.isDown || this.wasd.S.isDown) dy += speed;
    if (dx !== 0 || dy !== 0) {
      camera.scrollX += dx;
      camera.scrollY += dy;
    }
    if (Phaser.Input.Keyboard.JustDown(this.recenterKey)) this.recentre();
    if (Phaser.Input.Keyboard.JustDown(this.fitKey)) this.fit();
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
      const text = exit.to_name;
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
      const label = this.add.text(x, y, `→ ${text}`, {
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
    this.avatar = this.add.image(x, y, AVATAR).setDepth(6).setOrigin(0.5, 0.86);
    this.add
      .text(x, y + 7, this.town.actorName, {
        fontFamily: "Palatino Linotype, Book Antiqua, Georgia, serif",
        fontSize: "11px",
        color: "#f4e3bd",
        backgroundColor: "#17120ccc",
        padding: { x: 4, y: 1 },
      })
      .setOrigin(0.5, 0)
      .setDepth(7);
    this.tweens.add({ targets: this.avatar, y: y - 2, duration: 900, yoyo: true, repeat: -1, ease: "Sine.easeInOut" });
  }

  private bindCamera(): void {
    const camera = this.cameras.main;
    camera.setZoom(1);
    this.applyBounds();
    this.fit();
    camera.roundPixels = true;

    if (this.input.keyboard === null) throw new Error("the keyboard is unavailable");
    this.cursors = this.input.keyboard.createCursorKeys();
    this.wasd = this.input.keyboard.addKeys("W,A,S,D") as Record<string, Phaser.Input.Keyboard.Key>;
    this.recenterKey = this.input.keyboard.addKey(Phaser.Input.Keyboard.KeyCodes.R);
    this.fitKey = this.input.keyboard.addKey(Phaser.Input.Keyboard.KeyCodes.F);

    this.input.on(
      "wheel",
      (_pointer: Phaser.Input.Pointer, _objects: Phaser.GameObjects.GameObject[], _dx: number, dy: number) => {
        const zoom = Phaser.Math.Clamp(camera.zoom * (dy > 0 ? 0.9 : 1.1), 0.65, 2.5);
        camera.setZoom(zoom);
        this.applyBounds();
      },
    );
  }

  private applyBounds(): void {
    const camera = this.cameras.main;
    const padX = Math.max(0, (camera.width / camera.zoom - this.worldWidth) / 2);
    const padY = Math.max(0, (camera.height / camera.zoom - this.worldHeight) / 2);
    camera.setBounds(-padX, -padY, this.worldWidth + padX * 2, this.worldHeight + padY * 2);
  }

  private recentre(): void {
    this.cameras.main.setZoom(1);
    this.applyBounds();
    this.cameras.main.centerOn(this.avatar.x, this.avatar.y);
  }

  private fit(): void {
    const camera = this.cameras.main;
    camera.setZoom(Math.min(camera.width / this.worldWidth, camera.height / this.worldHeight) * 0.95);
    this.applyBounds();
    camera.centerOn(this.worldWidth / 2, this.worldHeight / 2);
  }
}

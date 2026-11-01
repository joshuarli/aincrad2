import type { Facing, TilePoint } from "@aincrad/sdk/protocol";

export type { Facing, TilePoint };

export interface SceneSpawn {
  name: string;
  at: TilePoint;
  facing: Facing;
}

export interface SceneAnchor {
  name: string;
  kind: "vendor" | "smith" | "tavern" | "inn" | "quest" | "dwelling";
  label: string;
  target: string;
  target_id: number | null;
  at: TilePoint;
}

export interface CatalogItem {
  kind: number;
  name: string;
}

export interface CatalogVendor {
  vendor: number;
  name: string;
  location: number;
}

export interface SceneExit {
  edge: number;
  to: number;
  to_name: string;
  at: TilePoint;
}

export interface SceneDescription {
  scene: number;
  location: number;
  location_name: string;
  revision: number;
  width: number;
  height: number;
  map_digest: string;
  tiles: string[];
  spawns: SceneSpawn[];
  anchors: SceneAnchor[];
  exits: SceneExit[];
}

export interface SceneCatalog {
  release: string;
  scenes: SceneDescription[];
  items: CatalogItem[];
  vendors: CatalogVendor[];
}

function record(value: unknown, label: string): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error(`${label} is not an object`);
  }
  return value as Record<string, unknown>;
}

function point(value: unknown, label: string): TilePoint {
  const source = record(value, label);
  if (typeof source.x !== "number" || typeof source.y !== "number") {
    throw new Error(`${label} has no tile point`);
  }
  return { x: source.x, y: source.y };
}

function scene(value: unknown, index: number): SceneDescription {
  const source = record(value, `scene ${index}`);
  if (typeof source.width !== "number" || typeof source.height !== "number" || !Array.isArray(source.tiles)) {
    throw new Error(`scene ${index} has no tile grid`);
  }
  if (source.tiles.length !== source.width * source.height) {
    throw new Error(`scene ${index} tile rows do not cover its bounds`);
  }
  if (typeof source.map_digest !== "string" || !/^[0-9a-f]{64}$/.test(source.map_digest)) {
    throw new Error(`scene ${index} has no map digest`);
  }
  if (!Array.isArray(source.spawns) || source.spawns.length === 0) {
    throw new Error(`scene ${index} has no spawn`);
  }
  const spawns = source.spawns.map((spawn, at) => {
    const item = record(spawn, `scene ${index} spawn ${at}`);
    if (typeof item.name !== "string" || typeof item.facing !== "string") {
      throw new Error(`scene ${index} spawn ${at} is incomplete`);
    }
    return { name: item.name, at: point(item.at, `scene ${index} spawn ${at}`), facing: item.facing as Facing };
  });
  const anchors = Array.isArray(source.anchors)
    ? source.anchors.map((anchor, at) => {
        const item = record(anchor, `scene ${index} anchor ${at}`);
        if (typeof item.name !== "string" || typeof item.kind !== "string" || typeof item.label !== "string" || typeof item.target !== "string") {
          throw new Error(`scene ${index} anchor ${at} is incomplete`);
        }
        if (item.target_id !== null && typeof item.target_id !== "number") {
          throw new Error(`scene ${index} anchor ${at} has no target id`);
        }
        return { name: item.name, kind: item.kind as SceneAnchor["kind"], label: item.label, target: item.target, target_id: item.target_id, at: point(item.at, `scene ${index} anchor ${at}`) };
      })
    : [];
  const exits = Array.isArray(source.exits)
    ? source.exits.map((exit, at) => {
        const item = record(exit, `scene ${index} exit ${at}`);
        if (typeof item.edge !== "number" || typeof item.to !== "number" || typeof item.to_name !== "string") {
          throw new Error(`scene ${index} exit ${at} is incomplete`);
        }
        return { edge: item.edge, to: item.to, to_name: item.to_name, at: point(item.at, `scene ${index} exit ${at}`) };
      })
    : [];
  if (typeof source.scene !== "number" || typeof source.location !== "number" || typeof source.location_name !== "string" || typeof source.revision !== "number") {
    throw new Error(`scene ${index} has no identity`);
  }
  return {
    scene: source.scene,
    location: source.location,
    location_name: source.location_name,
    revision: source.revision,
    width: source.width,
    height: source.height,
    map_digest: source.map_digest,
    tiles: source.tiles.map((tile, at) => {
      if (typeof tile !== "string") throw new Error(`scene ${index} tile ${at} is not named`);
      return tile;
    }),
    spawns,
    anchors,
    exits,
  };
}

export function parseCatalog(value: unknown): SceneCatalog {
  const source = record(value, "scene catalog");
  if (typeof source.release !== "string" || !Array.isArray(source.scenes) || source.scenes.length === 0) {
    throw new Error("scene catalog has no release or scenes");
  }
  if (!Array.isArray(source.items) || !Array.isArray(source.vendors)) {
    throw new Error("scene catalog has no item or vendor index");
  }
  const items = source.items.map((entry, index) => {
    const item = record(entry, `item ${index}`);
    if (typeof item.kind !== "number" || typeof item.name !== "string") {
      throw new Error(`item ${index} is incomplete`);
    }
    return { kind: item.kind, name: item.name };
  });
  const vendors = source.vendors.map((entry, index) => {
    const vendor = record(entry, `vendor ${index}`);
    if (typeof vendor.vendor !== "number" || typeof vendor.name !== "string" || typeof vendor.location !== "number") {
      throw new Error(`vendor ${index} is incomplete`);
    }
    return { vendor: vendor.vendor, name: vendor.name, location: vendor.location };
  });
  return { release: source.release, scenes: source.scenes.map(scene), items, vendors };
}

export async function loadCatalog(): Promise<SceneCatalog> {
  const response = await fetch(`${import.meta.env.BASE_URL}scene/catalog.json`, { headers: { accept: "application/json" } });
  if (!response.ok) {
    throw new Error(`scene catalog is missing (HTTP ${response.status}); run make mvp-client`);
  }
  return parseCatalog(await response.json());
}

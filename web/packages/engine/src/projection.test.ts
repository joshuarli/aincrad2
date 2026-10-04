import { PLAYER_STRIDE, PlayerField, PlayerFlags } from "@aincrad2/protocol";
import { describe, expect, it } from "vitest";
import { PlayerRows } from "./projection.js";

describe("PlayerRows", () => {
  const row = new Uint32Array(PLAYER_STRIDE);
  row[PlayerField.id] = 17;
  row[PlayerField.episodeStart] = 100;
  row[PlayerField.episodeEnd] = 200;
  row[PlayerField.flags] = PlayerFlags.ALIVE | (3 << PlayerFlags.HP_BAND_SHIFT);
  const rows = new PlayerRows(row);

  it("reads fields by generated layout", () => {
    expect(rows.count).toBe(1);
    expect(rows.field(0, PlayerField.id)).toBe(17);
    expect(rows.isAlive(0)).toBe(true);
    expect(rows.hpBand(0)).toBe(3);
  });

  it("interpolates episode progress", () => {
    expect(rows.progress(0, 150)).toBe(0.5);
    expect(rows.progress(0, 500)).toBe(1);
  });

  it("rejects misaligned buffers", () => {
    expect(() => new PlayerRows(new Uint32Array(PLAYER_STRIDE + 1))).toThrow(RangeError);
  });
});

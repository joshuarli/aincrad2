import { NONE, PLAYER_STRIDE, PlayerField, PlayerFlags } from "@aincrad2/protocol";

/**
 * Zero-copy accessor over projection rows (layout generated from
 * `crates/protocol/src/projection.rs`). Works on a view of WASM memory or on a
 * transferred copy; renderers upload `rows` to GPU buffers as-is.
 */
export class PlayerRows {
  readonly rows: Uint32Array;

  constructor(rows: Uint32Array) {
    this.rows = rows;
    if (rows.length % PLAYER_STRIDE !== 0) {
      throw new RangeError(
        `projection length ${rows.length} is not a multiple of ${PLAYER_STRIDE}`,
      );
    }
  }

  get count(): number {
    return this.rows.length / PLAYER_STRIDE;
  }

  field(row: number, f: (typeof PlayerField)[keyof typeof PlayerField]): number {
    return this.rows[row * PLAYER_STRIDE + f] ?? NONE;
  }

  isAlive(row: number): boolean {
    return (this.field(row, PlayerField.flags) & PlayerFlags.ALIVE) !== 0;
  }

  /** 0 (critical) ..= 4 (full). */
  hpBand(row: number): number {
    return (
      (this.field(row, PlayerField.flags) & PlayerFlags.HP_BAND_MASK) >>> PlayerFlags.HP_BAND_SHIFT
    );
  }

  /** Travel progress in 0..1 at `now`, for interpolating sprites along an edge. */
  progress(row: number, now: number): number {
    const start = this.field(row, PlayerField.episodeStart);
    const end = this.field(row, PlayerField.episodeEnd);
    if (start === NONE || end <= start) return 0;
    return Math.min(1, Math.max(0, (now - start) / (end - start)));
  }
}

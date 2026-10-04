import type { Observation, PlayerId, SimTime, Turn, TurnReport } from "@aincrad2/protocol";

/**
 * Main thread ↔ simulation worker. These messages are TypeScript-only (both
 * ends are ours), so they use TS-native `type` discriminants; every payload
 * that originates in Rust is a generated `@aincrad2/protocol` type.
 *
 * The worker owns the one and only `World`. The main thread never mutates it:
 * it sends commands and turns, and receives frames and observations.
 */
export type ToEngine =
  | { type: "init"; seed: string; pack: ArrayBuffer }
  | { type: "run"; speed: number }
  | { type: "pause" }
  | { type: "step" }
  | { type: "submit-turn"; slot: number; turn: Turn }
  | { type: "inspect"; player: PlayerId };

export type FromEngine =
  | { type: "ready"; protocol: number; projection: number }
  /** `players` is a copy of the projection rows, transferred (not shared) each frame. */
  | { type: "frame"; time: SimTime; players: Uint32Array }
  /** Lockstep: the world is paused until a `submit-turn` for this slot arrives. */
  | { type: "decision-needed"; slot: number; observation: Observation }
  | { type: "turn-report"; slot: number; report: TurnReport }
  | { type: "error"; message: string };

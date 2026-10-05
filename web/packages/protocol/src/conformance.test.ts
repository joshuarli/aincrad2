import battleMove from "../../../../tests/conformance/battle-move.json";
import fixture from "../../../../tests/conformance/turn.json";
import { describe, expect, it } from "vitest";
import type { FactKindId, MessageId, Turn } from "./generated/index.js";
import { playerId } from "./ids.js";

describe("shared controller conformance", () => {
  it("uses the same numeric IDs and tagged verbs as Rust", () => {
    const turn: Turn = {
      acts: [
        { reply: { message: 912 as MessageId, accept: true } },
        { tell: { to: playerId(23), facts: [{ fact: { kind: 0 as FactKindId, a: 4, b: 0 }, value: null }], via: null } },
        { "set-policy": { policy: { potion_below: 450, retreat_below: 250, tavern_talk: 2, share: "guarded", fights: "habit" } } },
      ],
      action: { hunt: { hours: 3 } },
    };
    expect(JSON.parse(JSON.stringify(turn))).toEqual(fixture);
  });

  it("sends a move in a fight as the turn's one action", () => {
    const turn: Turn = { acts: [], action: { "battle-move": { option: 2, aim: "limb" } } };
    expect(JSON.parse(JSON.stringify(turn))).toEqual(battleMove);
  });
});

import type { Clock, Observation, Turn } from "../raw/generated";

export type BotFailure =
  | { readonly kind: "run-ended" }
  | { readonly kind: "actor-dead" }
  | { readonly kind: "battle-choice-required" }
  | { readonly kind: "battle-not-pending" }
  | { readonly kind: "belief-not-held" }
  | { readonly kind: "incident-not-held" }
  | { readonly kind: "destination-unknown" }
  | { readonly kind: "no-known-route" }
  | { readonly kind: "already-at-destination" }
  | { readonly kind: "invalid-navigation-choice" }
  | { readonly kind: "unoffered-option" }
  | { readonly kind: "unoffered-source" }
  | { readonly kind: "unoffered-target-group" }
  | { readonly kind: "unoffered-target" }
  | { readonly kind: "unoffered-aim" }
  | { readonly kind: "player-not-visible" }
  | { readonly kind: "vendor-not-visible" }
  | { readonly kind: "quote-not-offered" }
  | { readonly kind: "invalid-quantity" }
  | { readonly kind: "unaffordable" }
  | { readonly kind: "insufficient-items" }
  | { readonly kind: "recipe-not-known" }
  | { readonly kind: "station-not-offered" }
  | { readonly kind: "message-not-found" }
  | { readonly kind: "message-not-a-proposal" }
  | { readonly kind: "not-a-raid-invitation" }
  | { readonly kind: "no-survival-action-needed" };

export type BotResult<Value, Evidence> =
  | { readonly status: "ready"; readonly value: Value; readonly evidence: Evidence }
  | { readonly status: "refused"; readonly failure: BotFailure };

export interface ObservationEvidence<Value> {
  readonly observedAt: Clock;
  readonly observation: Value;
}

export function actorCanChoose(observation: Observation): BotFailure | undefined {
  if (observation.run_end !== undefined && observation.run_end !== null) return { kind: "run-ended" };
  if (!observation.self.alive) return { kind: "actor-dead" };
  if (observation.battle !== undefined && observation.battle !== null) return { kind: "battle-choice-required" };
  return undefined;
}

export function ready<Value, Evidence>(value: Value, evidence: Evidence): BotResult<Value, Evidence> {
  return { status: "ready", value, evidence };
}

import type { Observation, Turn } from "../raw/generated";
import { actorCanChoose, ready, type BotResult, type ObservationEvidence } from "./types";

export interface SurvivalEvidence {
  readonly observedAt: Observation["time"];
  readonly health: { readonly current: number; readonly maximum: number };
  readonly fatigue: number;
}

export type SurvivalDecision = BotResult<Turn, ObservationEvidence<SurvivalEvidence>>;

export function chooseSurvivalAction(observation: Observation): SurvivalDecision {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  const self = observation.self;
  const evidence = {
    observedAt: observation.time,
    observation: { observedAt: observation.time, health: { current: self.hp, maximum: self.hp_max }, fatigue: self.fatigue },
  };
  if (self.hp < self.hp_max) return ready({ acts: [], action: { "rest-to-heal": { hours: 1 } } }, evidence);
  if (self.fatigue > 0) return ready({ acts: [], action: { rest: { hours: 1 } } }, evidence);
  return { status: "refused", failure: { kind: "no-survival-action-needed" } };
}

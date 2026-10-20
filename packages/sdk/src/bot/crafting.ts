import type { Observation, RecipeId, Station, Turn } from "../raw/generated";
import { actorCanChoose, ready, type BotResult, type ObservationEvidence } from "./types";

export interface CraftingEvidence {
  readonly recipe: RecipeId;
  readonly station: Station;
  readonly offer: Observation["here"]["life"]["stations"][number];
}

export type CraftingDecision = BotResult<Turn, ObservationEvidence<CraftingEvidence>>;

export function craftKnownRecipe(observation: Observation, recipe: RecipeId, station: Station): CraftingDecision {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  if (!observation.self.making.recipes.includes(recipe)) {
    return { status: "refused", failure: { kind: "recipe-not-known" } };
  }
  const offer = observation.here.life.stations.find((candidate) => candidate.station === station);
  if (offer === undefined) return { status: "refused", failure: { kind: "station-not-offered" } };
  return ready(
    { acts: [], action: { make: { recipe } } } satisfies Turn,
    { observedAt: observation.time, observation: { recipe, station, offer } },
  );
}

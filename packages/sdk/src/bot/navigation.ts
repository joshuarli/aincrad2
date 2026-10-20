import type { Action, BeliefSource, BeliefStatus, EvidenceId, EvidenceStatus, LocationId, MapWay, Observation, Turn } from "../raw/generated";
import { actorCanChoose, ready, type BotResult, type ObservationEvidence } from "./types";

export interface KnownRoute {
  readonly places: ReadonlyArray<LocationId>;
  readonly ways: ReadonlyArray<MapWay>;
  readonly minutes: number;
}

export type NavigationEvidence = ObservationEvidence<{
  readonly origin: LocationId;
  readonly destination: LocationId;
  readonly route: KnownRoute;
}>;

export type KnownNavigation = BotResult<Turn, NavigationEvidence>;

export function navigateKnownMap(observation: Observation, destination: LocationId): KnownNavigation {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  const origin = observation.self.location;
  if (!observation.map.places.includes(destination)) {
    return { status: "refused", failure: { kind: "destination-unknown" } };
  }
  if (origin === destination) return { status: "refused", failure: { kind: "already-at-destination" } };
  const path = shortestKnownRoute(observation.map.places, observation.map.ways, origin, destination);
  if (path === undefined) return { status: "refused", failure: { kind: "no-known-route" } };
  const first = path.ways[0];
  if (first === undefined) return { status: "refused", failure: { kind: "no-known-route" } };
  return ready(
    { acts: [], action: { travel: { to: first.to } } satisfies Action } satisfies Turn,
    { observedAt: observation.time, observation: { origin, destination, route: path } },
  );
}

export interface UncertainRouteLead {
  readonly destination: LocationId;
  readonly belief: BeliefStatus;
}

export type UncertainRouteChoice = "explore" | "decline";

export type UncertainRouteResult =
  | { readonly status: "declined"; readonly evidence: ObservationEvidence<UncertainRouteLead> }
  | BotResult<Turn, ObservationEvidence<{ readonly lead: UncertainRouteLead; readonly choice: "explore" }>>;

export function chooseUncertainRoute(
  observation: Observation,
  lead: UncertainRouteLead,
  choice: UncertainRouteChoice,
): UncertainRouteResult {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  const held = observation.beliefs.some((belief) => sameBelief(belief, lead.belief));
  if (!held) return { status: "refused", failure: { kind: "belief-not-held" } };
  if (choice === "decline") {
    return { status: "declined", evidence: { observedAt: observation.time, observation: lead } };
  }
  if (choice !== "explore") return { status: "refused", failure: { kind: "invalid-navigation-choice" } };
  return ready(
    { acts: [], action: "explore" },
    { observedAt: observation.time, observation: { lead, choice } },
  );
}

function shortestKnownRoute(
  places: ReadonlyArray<LocationId>,
  ways: ReadonlyArray<MapWay>,
  origin: LocationId,
  destination: LocationId,
): KnownRoute | undefined {
  const knownPlaces = new Set<LocationId>([origin, ...places]);
  const best = new Map<LocationId, { minutes: number; places: LocationId[]; ways: MapWay[] }>();
  const pending = new Set<LocationId>([origin]);
  best.set(origin, { minutes: 0, places: [origin], ways: [] });
  while (pending.size > 0) {
    let next: LocationId | undefined;
    for (const location of pending) {
      if (next === undefined || comparePath(best.get(location)!, best.get(next)!) < 0) next = location;
    }
    if (next === undefined) break;
    pending.delete(next);
    const current = best.get(next)!;
    if (next === destination) return current;
    for (const way of ways) {
      if (way.from !== next || !way.open || !knownPlaces.has(way.to) || current.places.includes(way.to)) continue;
      const minutes = current.minutes + way.minutes;
      const candidate = { minutes, places: [...current.places, way.to], ways: [...current.ways, way] };
      const previous = best.get(way.to);
      if (previous === undefined || comparePath(candidate, previous) < 0) {
        best.set(way.to, candidate);
        pending.add(way.to);
      }
    }
  }
  return undefined;
}

function comparePath(
  left: { readonly minutes: number; readonly places: ReadonlyArray<LocationId> },
  right: { readonly minutes: number; readonly places: ReadonlyArray<LocationId> },
): number {
  if (left.minutes !== right.minutes) return left.minutes - right.minutes;
  const length = Math.min(left.places.length, right.places.length);
  for (let index = 0; index < length; index += 1) {
    const difference = Number(left.places[index]) - Number(right.places[index]);
    if (difference !== 0) return difference;
  }
  return left.places.length - right.places.length;
}

function sameBelief(left: BeliefStatus, right: BeliefStatus): boolean {
  return left.fact.kind === right.fact.kind
    && left.fact.a === right.fact.a
    && left.fact.b === right.fact.b
    && left.value === right.value
    && left.confidence === right.confidence
    && left.retained_confidence === right.retained_confidence
    && sameSource(left.source, right.source)
    && sameEvidence(left.evidence, right.evidence)
    && left.learned === right.learned
    && left.last_confirmed === right.last_confirmed
    && left.hops === right.hops;
}

function sameSource(left: BeliefSource, right: BeliefSource): boolean {
  if (typeof left === "string" || typeof right === "string") return left === right;
  if ("registry" in left || "registry" in right) {
    return "registry" in left && "registry" in right && left.registry.location === right.registry.location;
  }
  if ("told" in left || "told" in right) {
    return "told" in left && "told" in right && left.told.source === right.told.source;
  }
  return "guide" in left && "guide" in right
    && left.guide.author === right.guide.author
    && left.guide.item === right.guide.item;
}

function sameEvidence(left: EvidenceStatus, right: EvidenceStatus): boolean {
  return left.prior_receipts.length === right.prior_receipts.length
    && left.support.length === right.support.length
    && sameEvidenceId(left.known_origin, right.known_origin)
    && left.observed_at === right.observed_at
    && sameEvidenceId(left.received, right.received)
    && left.prior_receipts.every((item, index) => sameEvidenceId(item, right.prior_receipts[index]))
    && left.support.every((item, index) => sameEvidenceId(item, right.support[index]))
    && left.repetitions === right.repetitions
    && left.observed_remainder === right.observed_remainder;
}

function sameEvidenceId(left: EvidenceId | null | undefined, right: EvidenceId | null | undefined): boolean {
  if (left == null || right == null) return left == null && right == null;
  return left.actor === right.actor && left.at === right.at;
}

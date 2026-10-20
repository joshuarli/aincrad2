import type { BeliefStatus, FactRef, Incident, IncidentRef, Observation } from "../raw/generated";

export type BeliefLookup =
  | { readonly status: "not-held"; readonly fact: FactRef; readonly observedAt: Observation["time"] }
  | { readonly status: "known"; readonly belief: BeliefStatus };

export type IncidentLookup =
  | { readonly status: "not-held"; readonly incident: IncidentRef; readonly observedAt: Observation["time"] }
  | { readonly status: Incident["status"]; readonly incident: Incident };

export function lookupBelief(observation: Observation, fact: FactRef): BeliefLookup {
  const belief = observation.beliefs.find((candidate) => sameFact(candidate.fact, fact));
  return belief === undefined
    ? { status: "not-held", fact, observedAt: observation.time }
    : { status: "known", belief };
}

export function lookupIncident(observation: Observation, incident: IncidentRef): IncidentLookup {
  const held = observation.self.incidents.find((candidate) => sameIncident(candidate, incident));
  return held === undefined
    ? { status: "not-held", incident, observedAt: observation.time }
    : { status: held.status, incident: held };
}

function sameFact(left: FactRef, right: FactRef): boolean {
  return left.kind === right.kind && left.a === right.a && left.b === right.b;
}

function sameIncident(left: Incident, right: IncidentRef): boolean {
  return left.kind === right.kind
    && left.doer === right.doer
    && (left.target ?? null) === (right.target ?? null)
    && left.day === right.day;
}

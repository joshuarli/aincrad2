import type { BridgePayload, GatewayEnvelope, Observation } from "@aincrad/sdk/protocol";

interface ProfileIdentity {
  actor: number;
  release: string;
  generation: number;
}

interface RealmState {
  identity: ProfileIdentity;
  observation: Observation;
}

function envelope(value: unknown, label: string): BridgePayload {
  if (typeof value !== "object" || value === null) throw new Error(`${label} is not an object`);
  const body = value as GatewayEnvelope;
  if (body.result === undefined) throw new Error(`${label} has no result`);
  if ("err" in body.result) throw new Error(`${label} was refused: ${body.result.err.message}`);
  return body.result.ok;
}

async function read(path: string): Promise<unknown> {
  const response = await fetch(path, { headers: { accept: "application/json" } });
  if (!response.ok) throw new Error(`${path} returned HTTP ${response.status}`);
  return response.json();
}

export async function loadRealm(realm: string, profile: string): Promise<RealmState> {
  const base = `/v1/realms/${encodeURIComponent(realm)}/profiles/${encodeURIComponent(profile)}`;
  const [profileBody, observationBody] = await Promise.all([read(base), read(`${base}/observation`)]);
  const profilePayload = envelope(profileBody, "profile");
  if (!("profile" in profilePayload)) throw new Error("profile response is not a profile");
  if (!profilePayload.profile.active) throw new Error(`profile ${profile} does not hold an active control`);
  const observationPayload = envelope(observationBody, "observation");
  if (!("observation" in observationPayload)) throw new Error("observation response is not an observation");
  const observation = observationPayload.observation.observation;
  if (observation.self === undefined) throw new Error("observation has no actor");
  return { identity: profilePayload.profile.identity, observation };
}

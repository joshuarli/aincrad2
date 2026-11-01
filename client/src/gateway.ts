import { wireLimits, type AuthorityGeneration, type BridgeIdentity, type BridgePayload, type Command, type GatewayEnvelope, type Observation, type PlayerId, type Receipt, type SceneId, type SessionOpportunity, type SimInstant, type TilePoint, type Turn } from "@aincrad/sdk/protocol";

export type { Receipt };

export type Identity = BridgeIdentity;

export interface Snapshot {
  identity: Identity;
  now: SimInstant;
  observation: Observation;
  opportunities: ReadonlyArray<SessionOpportunity>;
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

function base(realm: string, profile: string): string {
  return `/v1/realms/${encodeURIComponent(realm)}/profiles/${encodeURIComponent(profile)}`;
}

export async function loadRealm(realm: string, profile: string): Promise<Snapshot> {
  const [profileBody, observationBody] = await Promise.all([read(base(realm, profile)), read(`${base(realm, profile)}/observation`)]);
  const profilePayload = envelope(profileBody, "profile");
  if (!("profile" in profilePayload)) throw new Error("profile response is not a profile");
  if (!profilePayload.profile.active) throw new Error(`profile ${profile} does not hold an active control`);
  return observation(observationBody, "observation");
}

function observation(body: unknown, label: string): Snapshot {
  const payload = envelope(body, label);
  if (!("observation" in payload)) throw new Error(`${label} response is not an observation`);
  const view = payload.observation;
  if (view.observation.self === undefined) throw new Error("observation has no actor");
  if (view.observation.protocol !== wireLimits.PROTOCOL_VERSION) {
    throw new Error(`the realm speaks protocol ${view.observation.protocol}; this client speaks ${wireLimits.PROTOCOL_VERSION}`);
  }
  return { identity: view.identity, now: view.now, observation: view.observation, opportunities: view.opportunities };
}

export async function readObservation(realm: string, profile: string): Promise<Snapshot> {
  return observation(await read(`${base(realm, profile)}/observation`), "observation");
}

function receipt(body: unknown, label: string): Receipt {
  const payload = envelope(body, label);
  if (!("receipt" in payload)) throw new Error(`${label} response is not a receipt`);
  return payload.receipt.receipt;
}

async function submitCommand(realm: string, profile: string, command: Command, requestId: string, label: string): Promise<Receipt> {
  const response = await fetch(`${base(realm, profile)}/commands`, {
    method: "POST",
    headers: { "Content-Type": "application/json", "Idempotency-Key": requestId },
    body: JSON.stringify({ protocol: wireLimits.PROTOCOL_VERSION, command }),
  });
  if (!response.ok) throw new Error(`${label} was not accepted (HTTP ${response.status})`);
  return receipt(await response.json(), label);
}

export async function submitMove(
  realm: string,
  profile: string,
  actor: PlayerId,
  generation: AuthorityGeneration,
  scene: SceneId,
  to: TilePoint,
  notBefore: SimInstant,
  requestId: string,
): Promise<Receipt> {
  const command: Command = {
    actor,
    generation,
    not_before: notBefore,
    expires: null,
    intent: { move: { scene, to } },
  };
  return submitCommand(realm, profile, command, requestId, "move");
}

export async function submitAct(
  realm: string,
  profile: string,
  actor: PlayerId,
  generation: AuthorityGeneration,
  opportunity: number,
  turn: Turn,
  notBefore: SimInstant,
  requestId: string,
): Promise<Receipt> {
  const command: Command = {
    actor,
    generation,
    not_before: notBefore,
    expires: null,
    intent: { act: { opportunity, turn } },
  };
  return submitCommand(realm, profile, command, requestId, "act");
}

export async function readReceipt(realm: string, profile: string, requestId: string): Promise<Receipt> {
  return receipt(await read(`${base(realm, profile)}/commands/${encodeURIComponent(requestId)}`), "receipt");
}

export function instantMillis(at: SimInstant): number {
  return at.minute * 60_000 + at.subminute_millis;
}

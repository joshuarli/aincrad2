import type { BossId, MessageId, Observation, Turn } from "../raw/generated";
import { actorCanChoose, ready, type BotResult, type ObservationEvidence } from "./types";

export interface RaidEvidence {
  readonly message: Observation["inbox"][number];
  readonly boss: BossId;
  readonly organizer: Observation["inbox"][number]["from"];
}

export type RaidDecision = BotResult<Turn, ObservationEvidence<RaidEvidence>>;

export function acceptRaidInvitation(observation: Observation, messageId: MessageId): RaidDecision {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  const message = observation.inbox.find((candidate) => candidate.id === messageId);
  if (message === undefined) return { status: "refused", failure: { kind: "message-not-found" } };
  if (!("proposal" in message.content)) {
    return { status: "refused", failure: { kind: "message-not-a-proposal" } };
  }
  const proposal = message.content.proposal;
  if (typeof proposal === "string" || !("raid-signup" in proposal)) {
    return { status: "refused", failure: { kind: "not-a-raid-invitation" } };
  }
  return ready(
    { acts: [{ reply: { message: message.id, accept: true } }], action: { wait: { minutes: 1 } } } satisfies Turn,
    { observedAt: observation.time, observation: { message, boss: proposal["raid-signup"].boss, organizer: message.from } },
  );
}

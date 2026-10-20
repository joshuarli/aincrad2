import type { FactRef, MessageId, Observation, PlayerId, Turn } from "../raw/generated";
import { lookupBelief } from "./knowledge";
import { actorCanChoose, ready, type BotResult, type ObservationEvidence } from "./types";

export interface SocialEvidence {
  readonly message: Observation["inbox"][number];
  readonly decision: ProposalReply;
}

export type SocialDecision = BotResult<Turn, ObservationEvidence<SocialEvidence>>;

export type ProposalReply = "accept" | "decline";

export interface TellingEvidence {
  readonly recipient: Observation["here"]["players"][number];
  readonly belief: Extract<ReturnType<typeof lookupBelief>, { readonly status: "known" }>["belief"];
}

export type TellingDecision = BotResult<Turn, ObservationEvidence<TellingEvidence>>;

export function tellHeldFact(observation: Observation, recipient: PlayerId, fact: FactRef): TellingDecision {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  const recipientView = observation.here.players.find((candidate) => candidate.player === recipient);
  if (recipientView === undefined) return { status: "refused", failure: { kind: "player-not-visible" } };
  const knowledge = lookupBelief(observation, fact);
  if (knowledge.status === "not-held") return { status: "refused", failure: { kind: "belief-not-held" } };
  return ready(
    {
      acts: [{ tell: { to: recipient, facts: [{ fact, value: null, cite_source: true }], incidents: [] } }],
      action: { wait: { minutes: 1 } },
    } satisfies Turn,
    { observedAt: observation.time, observation: { recipient: recipientView, belief: knowledge.belief } },
  );
}

export function answerProposal(
  observation: Observation,
  input: { readonly messageId: MessageId; readonly decision: ProposalReply },
): SocialDecision {
  const unavailable = actorCanChoose(observation);
  if (unavailable !== undefined) return { status: "refused", failure: unavailable };
  const message = observation.inbox.find((candidate) => candidate.id === input.messageId);
  if (message === undefined) return { status: "refused", failure: { kind: "message-not-found" } };
  if (!("proposal" in message.content)) {
    return { status: "refused", failure: { kind: "message-not-a-proposal" } };
  }
  return ready(
    { acts: [{ reply: { message: message.id, accept: input.decision === "accept" } }], action: { wait: { minutes: 1 } } } satisfies Turn,
    { observedAt: observation.time, observation: { message, decision: input.decision } },
  );
}

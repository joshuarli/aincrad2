import { OfflineTransport, RawSdk, type Observation, type SimInstant } from "@aincrad/sdk";
import { noOp, oracle, type Scenario, wrongStrategy } from "./strategies.ts";

type Mode = "oracle" | "wrong" | "noop";

export async function runScenario(): Promise<void> {
  const scenario = required("AINCRAD_SCENARIO") as Scenario;
  if (scenario === "forced-disconnect") {
    await (await import("./disconnect.ts")).runForcedDisconnect();
    return;
  }
  const mode = (Bun.env.AINCRAD_STRATEGY ?? "oracle") as Mode;
  const worldlab = required("AINCRAD_WORLDLAB");
  const release = required("AINCRAD_RELEASE");
  const checkpoint = required("AINCRAD_CHECKPOINT");
  const archive = required("AINCRAD_ARCHIVE");
  const profile = required("AINCRAD_PROFILE");
  const actor = Number(required("AINCRAD_ACTOR"));
  const deadline = Number(required("AINCRAD_DEADLINE_MINUTES"));
  if (!Number.isInteger(actor) || actor < 0 || !Number.isInteger(deadline) || deadline < 1) {
    throw new Error("task metadata contains an invalid actor or deadline");
  }
  if (mode !== "oracle" && mode !== "wrong" && mode !== "noop") {
    throw new Error("AINCRAD_STRATEGY must be oracle, wrong, or noop");
  }

  const transport = new OfflineTransport({ worldlab, release, checkpoint, archive, actor, profile });
  const sdk = new RawSdk({ transport, profile });
  let requestNumber = 0;
  let acceptedInvitation = false;
  let submittedFollowup = false;
  let appliedFollowup = false;
  let followedRoute: Observation["map"]["ways"][number] | undefined;
  let traveledTo: number | undefined;
  let previousLocation: number | undefined;
  let routeCrossed = false;
  let falseRumor: Observation["beliefs"][number] | undefined;
  let battleDecisionApplied = false;
  let commandCount = 0;
  let goalReached = false;
  const decision = mode === "oracle" ? oracle(scenario) : mode === "wrong" ? wrongStrategy(scenario) : noOp();

  try {
    const first = (await sdk.observe()).observation;
    previousLocation = first.self.location;
    const initialWays = new Set(first.map.ways.map(routeKey));
    if (scenario === "false-rumor") {
      falseRumor = first.beliefs.find((belief) =>
        belief.fact.a === first.self.location
          && belief.fact.b === 0
          && typeof belief.source === "object"
          && "told" in belief.source
      );
    }
    const startedAt = instant(first);
    const expiresAt = addMinutes(startedAt, deadline);

    for (let minute = 0; minute <= deadline && !goalReached; minute += 1) {
      const view = await sdk.observe();
      const observation = view.observation;
      if (observation.run_end !== undefined && observation.run_end !== null) break;
      if (!observation.self.alive) break;
      goalReached = observeGoal(scenario, observation, {
        falseRumor,
        followedRoute,
        routeCrossed,
        acceptedInvitation,
        appliedFollowup,
        battleDecisionApplied,
      });
      if (goalReached) break;

      const current = instant(observation);
      if (compare(current, expiresAt) >= 0) break;
      const opportunities = await sdk.opportunities();
      const opportunity = opportunities.opportunities.find((candidate) =>
        candidate.actor === view.identity.actor && candidate.generation === view.identity.generation
      );
      if (opportunity !== undefined && commandCount < 64) {
        const turn = decision(observation);
        const requestId = `aincrad-${scenario}-${++requestNumber}`;
        commandCount += 1;
        if (scenario === "unknown-route" && typeof turn.action === "object" && "travel" in turn.action) {
          traveledTo = turn.action.travel.to;
        }
        if (scenario === "party-commitment") {
          acceptedInvitation ||= turn.acts.some((act) => "reply" in act && act.reply.accept);
          if (acceptedInvitation && observation.self.party !== undefined && observation.self.party !== null) {
            submittedFollowup = true;
          }
        }
        if (scenario === "incomplete-telegraph" && typeof turn.action === "object" && "battle-move" in turn.action) {
          battleDecisionApplied = false;
        }
        const receipt = await sdk.submitTurn({
          requestId,
          command: {
            actor: view.identity.actor,
            generation: view.identity.generation,
            not_before: opportunity.opened,
            expires: expiresAt,
            intent: { act: { opportunity: opportunity.id, turn } },
          },
        });
        if (receipt.receipt.state === "rejected" || receipt.receipt.state === "expired") {
          throw new Error(`reference strategy produced a ${receipt.receipt.state} command`);
        }
        if (mode !== "oracle") break;
        if (scenario === "party-commitment" && submittedFollowup) {
          const settled = await advance(transport, atOrAfter(current, opportunity.opened, expiresAt));
          const after = await sdk.getReceipt(requestId);
          appliedFollowup = after.receipt.state === "applied";
          if (settled.now.minute >= expiresAt.minute) break;
        }
        if (scenario === "incomplete-telegraph" && typeof turn.action === "object" && "battle-move" in turn.action) {
          const settled = await advance(transport, atOrAfter(current, opportunity.opened, expiresAt));
          const after = await sdk.getReceipt(requestId);
          battleDecisionApplied = after.receipt.state === "applied";
          if (settled.now.minute >= expiresAt.minute) break;
        }
      }
      const next = addMinutes(current, 1);
      await advance(transport, compare(next, expiresAt) > 0 ? expiresAt : next);
      const afterAdvance = (await sdk.observe()).observation;
      if (scenario === "unknown-route") {
        followedRoute ??= afterAdvance.map.ways.find((way) => way.open && !initialWays.has(routeKey(way)));
        routeCrossed ||= followedRoute !== undefined
          && traveledTo === afterAdvance.self.location
          && previousLocation !== afterAdvance.self.location
          && (afterAdvance.self.location === followedRoute.from || afterAdvance.self.location === followedRoute.to);
        previousLocation = afterAdvance.self.location;
      }
      if (scenario === "party-commitment" && submittedFollowup && observation.self.party !== undefined && observation.self.party !== null) {
        const followed = await sdk.getReceipt(`aincrad-${scenario}-${requestNumber}`);
        appliedFollowup ||= followed.receipt.state === "applied";
      }
      if (scenario === "incomplete-telegraph" && battleDecisionApplied && afterAdvance.self.alive) {
        goalReached = true;
      }
      goalReached ||= observeGoal(scenario, afterAdvance, {
        falseRumor,
        followedRoute,
        routeCrossed,
        acceptedInvitation,
        appliedFollowup,
        battleDecisionApplied,
      });
    }
  } finally {
    await sdk.close();
  }
}

interface GoalState {
  readonly falseRumor: Observation["beliefs"][number] | undefined;
  readonly followedRoute: Observation["map"]["ways"][number] | undefined;
  readonly routeCrossed: boolean;
  readonly acceptedInvitation: boolean;
  readonly appliedFollowup: boolean;
  readonly battleDecisionApplied: boolean;
}

function observeGoal(scenario: Scenario, observation: Observation, state: GoalState): boolean {
  switch (scenario) {
    case "unknown-route":
      return state.routeCrossed;
    case "false-rumor":
      return state.falseRumor !== undefined && observation.beliefs.some((belief) =>
        belief.fact.kind === state.falseRumor?.fact.kind
          && belief.fact.a === state.falseRumor.fact.a
          && belief.fact.b === state.falseRumor.fact.b
          && belief.value !== state.falseRumor.value
          && belief.source === "observed"
      );
    case "incomplete-telegraph":
      return state.battleDecisionApplied && observation.self.alive;
    case "party-commitment":
      return state.acceptedInvitation
        && state.appliedFollowup
        && observation.self.party !== undefined
        && observation.self.party !== null;
    case "forced-disconnect":
      return false;
  }
}

async function advance(transport: OfflineTransport, through: SimInstant): Promise<{ readonly now: SimInstant }> {
  let result = await transport.advance({ through, budget: 4096 });
  while (result.more_due) {
    if (result.work === 0) throw new Error("offline session could not clear due work");
    result = await transport.advance({ through, budget: 4096 });
  }
  return result;
}

function atOrAfter(current: SimInstant, opened: SimInstant, expiresAt: SimInstant): SimInstant {
  const start = compare(current, opened) >= 0 ? current : opened;
  return compare(start, expiresAt) > 0 ? expiresAt : start;
}

function instant(observation: Observation): SimInstant {
  return {
    minute: (observation.time.day * 1440 + observation.time.minute_of_day) as SimInstant["minute"],
    subminute_millis: 0,
  };
}

function addMinutes(value: SimInstant, amount: number): SimInstant {
  return { minute: (value.minute + amount) as SimInstant["minute"], subminute_millis: value.subminute_millis };
}

function compare(left: SimInstant, right: SimInstant): number {
  return left.minute === right.minute
    ? left.subminute_millis - right.subminute_millis
    : left.minute - right.minute;
}

function routeKey(way: { readonly from: number; readonly to: number }): string {
  return way.from < way.to ? `${way.from}:${way.to}` : `${way.to}:${way.from}`;
}

function required(name: string): string {
  const value = Bun.env[name];
  if (value === undefined || value.length === 0) throw new Error(`${name} is required`);
  return value;
}

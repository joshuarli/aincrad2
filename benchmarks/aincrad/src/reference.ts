import { OfflineTransport, RawSdk, type AdvanceResult, type Observation, type SimInstant } from "@aincrad/sdk";
import { isDefensive, noOp, oracle, type Scenario, wrongStrategy } from "./strategies.ts";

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
  let appliedFollowup = false;
  let pendingAcceptanceRequestId: string | undefined;
  let followupRequestId: string | undefined;
  let successfulExplore = false;
  const pendingExplores = new Set<string>();
  const discoveredRoutes = new Set<string>();
  const crossedRoutes = new Set<string>();
  let pendingTravel: { readonly requestId: string; readonly from: number; readonly to: number } | undefined;
  let previousLocation: number | undefined;
  const submittedOpportunities = new Set<number>();
  let falseRumor: Observation["beliefs"][number] | undefined;
  let battleDecisionApplied = false;
  let pendingBattleRequestId: string | undefined;
  let commandCount = 0;
  let goalReached = false;
  const decision = mode === "oracle" ? oracle(scenario) : mode === "wrong" ? wrongStrategy(scenario) : noOp();

  try {
    const first = (await sdk.observe()).observation;
    previousLocation = first.self.location;
    const initialWays = new Set(first.map.ways.map(routeKey));
    let current = await transport.currentInstant();
    if (scenario === "false-rumor") {
      falseRumor = first.beliefs.find((belief) =>
        belief.fact.a === first.self.location
          && belief.fact.b === 0
          && typeof belief.source === "object"
          && "told" in belief.source
      );
    }
    const startedAt = current;
    const expiresAt = addMinutes(startedAt, deadline);
    let pendingAdvanceThrough: SimInstant | undefined;

    while (!goalReached) {
      const view = await sdk.observe();
      const observation = view.observation;
      if (pendingBattleRequestId !== undefined) {
        const applied = await cleanAppliedBattleResponse(sdk, pendingBattleRequestId);
        if (applied !== undefined) {
          battleDecisionApplied = applied;
          pendingBattleRequestId = undefined;
        }
      }
      if (pendingAcceptanceRequestId !== undefined) {
        const receipt = (await sdk.getReceipt(pendingAcceptanceRequestId)).receipt;
        if (receipt.state === "applied") {
          const result = receipt.result;
          acceptedInvitation = result != null && result.act_failures.length === 0 && result.action_failure == null;
          if (!acceptedInvitation) throw new Error("reference strategy did not cleanly apply the party invitation");
          pendingAcceptanceRequestId = undefined;
        } else if (["rejected", "superseded", "expired"].includes(receipt.state)) {
          throw new Error(`reference party invitation became ${receipt.state}`);
        }
      }
      if (followupRequestId !== undefined) {
        const receipt = (await sdk.getReceipt(followupRequestId)).receipt;
        if (receipt.state === "applied") {
          const result = receipt.result;
          appliedFollowup = result != null && result.act_failures.length === 0 && result.action_failure == null;
          followupRequestId = undefined;
        } else if (["rejected", "superseded", "expired"].includes(receipt.state)) {
          followupRequestId = undefined;
        }
      }
      if (scenario === "unknown-route") {
        for (const requestId of pendingExplores) {
          const receipt = await sdk.getReceipt(requestId);
          if (receipt.receipt.state === "applied") {
            const result = receipt.receipt.result;
            successfulExplore ||= result != null && result.act_failures.length === 0 && result.action_failure == null;
            pendingExplores.delete(requestId);
          } else if (["rejected", "superseded", "expired"].includes(receipt.receipt.state)) {
            pendingExplores.delete(requestId);
          }
        }
      }
      if (observation.run_end !== undefined && observation.run_end !== null) break;
      if (!observation.self.alive) break;
      goalReached = observeGoal(scenario, observation, {
        falseRumor,
        discoveredRoutes,
        crossedRoutes,
        acceptedInvitation,
        appliedFollowup,
        battleDecisionApplied,
      });
      if (goalReached) break;

      if (compare(current, expiresAt) >= 0) break;
      const opportunity = view.opportunities.find((candidate) =>
        candidate.actor === view.identity.actor && candidate.generation === view.identity.generation
      );
      if (opportunity !== undefined && !submittedOpportunities.has(opportunity.id) && commandCount < 64
        && pendingAcceptanceRequestId === undefined && followupRequestId === undefined
        && pendingBattleRequestId === undefined
        && !(scenario === "party-commitment" && appliedFollowup)) {
        const turn = decision(observation, successfulExplore);
        if (turn !== undefined) {
          const requestId = `aincrad-${scenario}-${++requestNumber}`;
          commandCount += 1;
          submittedOpportunities.add(opportunity.id);
          if (scenario === "unknown-route" && typeof turn.action === "object" && "travel" in turn.action) {
            pendingTravel = { requestId, from: observation.self.location, to: turn.action.travel.to };
          }
          if (scenario === "unknown-route" && turn.action === "explore") pendingExplores.add(requestId);
          let acceptsInvitation = false;
          if (scenario === "party-commitment") {
            const acceptedBeforeTurn = acceptedInvitation;
            acceptsInvitation = turn.acts.some((act) =>
              typeof act === "object" && act !== null && "reply" in act && act.reply.accept
            );
            if (acceptsInvitation) pendingAcceptanceRequestId = requestId;
            if (acceptedBeforeTurn && turn.acts.length === 0
              && typeof turn.action === "object" && "wait" in turn.action
              && turn.action.wait.minutes === 1) followupRequestId = requestId;
          }
          const isTelegraphDefense = scenario === "incomplete-telegraph"
            && typeof turn.action === "object"
            && "battle-move" in turn.action
            && isDefensive(observation.battle?.options[turn.action["battle-move"].option]?.ability ?? "");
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
          if (isTelegraphDefense) pendingBattleRequestId = requestId;
          if (mode !== "oracle") {
            current = await settleControlAction(transport, sdk, requestId, current, expiresAt);
            break;
          }
          if (scenario === "party-commitment" && acceptsInvitation) {
            current = (await advance(transport, current)).now;
            continue;
          }
        }
      }
      const next = pendingAdvanceThrough ?? clampInstant(addMinutes(current, 1), expiresAt);
      if (scenario === "incomplete-telegraph") {
        const progress = await advanceOneBatch(transport, next, 64);
        current = progress.now;
        pendingAdvanceThrough = progress.more_due ? next : undefined;
      } else if ((scenario === "unknown-route" || scenario === "party-commitment")
        && (pendingAdvanceThrough !== undefined
          || opportunity !== undefined && compare(next, opportunity.cutoff) >= 0)) {
        const progress = await advanceOneBatch(transport, next, 1);
        current = progress.now;
        pendingAdvanceThrough = progress.more_due ? next : undefined;
      } else {
        pendingAdvanceThrough = undefined;
        current = (await advance(transport, next)).now;
      }
      const afterAdvance = (await sdk.observe()).observation;
      if (pendingBattleRequestId !== undefined) {
        const applied = await cleanAppliedBattleResponse(sdk, pendingBattleRequestId);
        if (applied !== undefined) {
          battleDecisionApplied = applied;
          pendingBattleRequestId = undefined;
        }
      }
      if (scenario === "unknown-route") {
        for (const way of afterAdvance.map.ways) {
          const key = routeKey(way);
          if (way.open && !initialWays.has(key)) discoveredRoutes.add(key);
        }
        if (pendingTravel !== undefined && afterAdvance.self.location === pendingTravel.to
          && previousLocation === pendingTravel.from) {
          const receipt = await sdk.getReceipt(pendingTravel.requestId);
          const result = receipt.receipt.result;
          if (receipt.receipt.state === "applied" && result != null
            && result.act_failures.length === 0 && result.action_failure == null) {
            const key = routeKey({ from: pendingTravel.from, to: pendingTravel.to });
            if (!initialWays.has(key) && afterAdvance.map.ways.some((way) => way.open && routeKey(way) === key)) {
              crossedRoutes.add(key);
            }
          }
          pendingTravel = undefined;
        } else if (pendingTravel !== undefined && afterAdvance.self.location !== pendingTravel.from) {
          pendingTravel = undefined;
        }
        previousLocation = afterAdvance.self.location;
        goalReached = discoveredRoutes.size > 0
          && [...discoveredRoutes].every((route) => crossedRoutes.has(route));
      }
      if (scenario === "incomplete-telegraph" && battleDecisionApplied && afterAdvance.self.alive) {
        goalReached = true;
      }
      goalReached ||= observeGoal(scenario, afterAdvance, {
        falseRumor,
        discoveredRoutes,
        crossedRoutes,
        acceptedInvitation,
        appliedFollowup,
        battleDecisionApplied,
      });
    }
    if (goalReached) {
      current = (await advance(transport, current)).now;
      const finalObservation = (await sdk.observe()).observation;
      if (!observeGoal(scenario, finalObservation, {
        falseRumor,
        discoveredRoutes,
        crossedRoutes,
        acceptedInvitation,
        appliedFollowup,
        battleDecisionApplied,
      })) {
        throw new Error("reference goal did not survive final due-work drain");
      }
    }
  } finally {
    await sdk.close();
  }
}

interface GoalState {
  readonly falseRumor: Observation["beliefs"][number] | undefined;
  readonly discoveredRoutes: ReadonlySet<string>;
  readonly crossedRoutes: ReadonlySet<string>;
  readonly acceptedInvitation: boolean;
  readonly appliedFollowup: boolean;
  readonly battleDecisionApplied: boolean;
}

function observeGoal(scenario: Scenario, observation: Observation, state: GoalState): boolean {
  switch (scenario) {
    case "unknown-route":
      return state.discoveredRoutes.size > 0
        && [...state.discoveredRoutes].every((route) => state.crossedRoutes.has(route));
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

async function advance(transport: OfflineTransport, through: SimInstant): Promise<AdvanceResult> {
  let result = await transport.advance({ through, budget: 4096 });
  while (result.more_due) {
    if (result.work === 0) throw new Error("offline session could not clear due work");
    result = await transport.advance({ through, budget: 4096 });
  }
  return result;
}

async function cleanAppliedBattleResponse(sdk: RawSdk, requestId: string): Promise<boolean | undefined> {
  const receipt = (await sdk.getReceipt(requestId)).receipt;
  if (receipt.state === "applied") {
    const result = receipt.result;
    if (result == null || result.act_failures.length > 0 || result.action_failure != null) {
      throw new Error("reference defensive battle response did not apply cleanly");
    }
    return true;
  }
  if (["rejected", "superseded", "expired"].includes(receipt.state)) return false;
  return undefined;
}

async function advanceOneBatch(transport: OfflineTransport, through: SimInstant, budget: number): Promise<AdvanceResult> {
  const result = await transport.advance({ through, budget });
  if (result.more_due && result.work === 0) throw new Error("offline session could not clear due work");
  return result;
}

async function settleControlAction(
  transport: OfflineTransport,
  sdk: RawSdk,
  requestId: string,
  current: SimInstant,
  expiresAt: SimInstant,
): Promise<SimInstant> {
  let now = current;
  while (compare(now, expiresAt) < 0) {
    const receipt = (await sdk.getReceipt(requestId)).receipt;
    if (["applied", "rejected", "superseded", "expired"].includes(receipt.state)) {
      if (receipt.normalized_order == null) throw new Error("control action reached a terminal receipt without normalized input evidence");
      return now;
    }
    const through = clampInstant(addMinutes(now, 1), expiresAt);
    const progress = await advance(transport, through);
    if (compare(progress.now, now) <= 0 && progress.work === 0) {
      throw new Error("control action could not settle while simulation work remained idle");
    }
    now = progress.now;
  }
  const receipt = (await sdk.getReceipt(requestId)).receipt;
  if (["applied", "rejected", "superseded", "expired"].includes(receipt.state)
    && receipt.normalized_order != null) return now;
  throw new Error(`control action remained ${receipt.state} at the task deadline`);
}

function clampInstant(value: SimInstant, maximum: SimInstant): SimInstant {
  return compare(value, maximum) > 0 ? maximum : value;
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

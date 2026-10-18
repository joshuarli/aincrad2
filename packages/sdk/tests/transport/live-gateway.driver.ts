import {
  chooseBattleMove,
  HttpTransport,
  RawSdk,
  runCharacter,
  validateGatewayCommandWire,
  validateSimInstantWire,
  type GatewayCommand,
  type Turn,
} from "../../src/index";

const LIVE_STEP_DEADLINE_MILLIS = 15_000;

async function main(): Promise<void> {
  const [baseUrl, realm, profile, requestId, mode = "world", ...extra] = process.argv.slice(2);
  if (baseUrl === undefined || realm === undefined || profile === undefined || requestId === undefined || extra.length > 0
    || (mode !== "world" && mode !== "battle")) {
    throw new Error("usage: live-gateway.driver.ts <baseUrl> <realm> <profile> <requestId> [world|battle]");
  }

  let submittedGatewayCommandWire: string | undefined;
  let submittedRequestKey: string | null | undefined;
  const transport = new HttpTransport({
    baseUrl,
    realm,
    profile,
    fetch: async (input, init) => {
      if (new URL(input.toString()).pathname.endsWith("/commands")) {
        if (typeof init.body !== "string") throw new Error("SDK command request has no JSON body");
        if (submittedGatewayCommandWire !== undefined && submittedGatewayCommandWire !== init.body) {
          throw new Error("SDK command retry changed the serialized request body");
        }
        const requestKey = new Headers(init.headers).get("Idempotency-Key");
        if (submittedRequestKey !== undefined && submittedRequestKey !== requestKey) {
          throw new Error("SDK command retry changed the idempotency key");
        }
        submittedGatewayCommandWire = init.body;
        submittedRequestKey = requestKey;
      }
      return await globalThis.fetch(input, init);
    },
  });
  const sdk = new RawSdk({ transport, profile });
  const signal = AbortSignal.timeout(LIVE_STEP_DEADLINE_MILLIS);
  let expiresAt: ReturnType<typeof validateSimInstantWire>;
  try {
    const initial = await sdk.observe({ signal });
    const now = initial.observation.time.day * 1_440 + initial.observation.time.minute_of_day;
    expiresAt = validateSimInstantWire({ minute: now + 5, subminute_millis: 0 });
  } catch (cause) {
    try {
      await sdk.close();
    } catch (cleanupError) {
      throw new AggregateError([cause, cleanupError], "live SDK setup and cleanup both failed");
    }
    throw cause;
  }
  const result = await runCharacter({
    sdk,
    maxSteps: 1,
    expiresAt,
    signal,
    createRequestId: () => requestId,
    decide: ({ observation, opportunity }) => {
      if (opportunity.actor !== observation.self.id) throw new Error("opportunity actor differs from the observed profile");
      if (mode === "battle") return chooseOfferedBattleTurn(observation);
      const route = observation.here.routes.find((candidate) => candidate.minutes === 0 && candidate.fee <= observation.self.col);
      if (route === undefined) throw new Error("profile has no affordable visible zero-minute travel route");
      return { acts: [], action: { travel: { to: route.to } } } satisfies Turn;
    },
  });

  const step = result.steps[0];
  if (result.status !== "max-steps" || result.steps.length !== 1 || step === undefined) {
    throw new Error(`live SDK step did not complete: ${JSON.stringify({ status: result.status, pendingRequestId: result.pendingRequestId })}`);
  }
  if (step.receipt.state !== "applied" || step.receipt.normalized_order == null) {
    throw new Error(`live SDK command was not applied: ${JSON.stringify(step.receipt)}`);
  }
  const expectedCompletion = mode === "battle" ? "immediate" : "completed";
  if (step.completion.status !== expectedCompletion) {
    throw new Error(`${mode} action did not produce ${expectedCompletion} lifecycle evidence: ${JSON.stringify(step.completion)}`);
  }
  if (step.completion.event.normalized_order !== step.receipt.normalized_order) {
    throw new Error("lifecycle completion does not correlate to the applied receipt");
  }
  if (submittedGatewayCommandWire === undefined) throw new Error("runner completed without sending a command request");
  if (submittedRequestKey !== requestId) throw new Error("SDK command request did not use the requested idempotency key");

  let gatewayCommand: GatewayCommand;
  try {
    gatewayCommand = validateGatewayCommandWire(JSON.parse(submittedGatewayCommandWire));
  } catch (cause) {
    throw new Error("captured SDK command body does not match the Rust GatewayCommand wire contract", { cause });
  }
  process.stdout.write(`${JSON.stringify({
    request_id: requestId,
    gateway_command: gatewayCommand,
    status: result.status,
    receipt: {
      request_id: step.receipt.request_id,
      state: step.receipt.state,
      normalized_order: step.receipt.normalized_order,
    },
    lifecycle_event: step.completion.event,
  })}\n`);
}

function chooseOfferedBattleTurn(observation: Parameters<typeof chooseBattleMove>[0]): Turn {
  const battle = observation.battle;
  if (battle === undefined || battle === null) throw new Error("battle mode requires an observed pending battle request");
  for (const [optionIndex, option] of battle.options.entries()) {
    const targets = battle.target_groups[option.target_group];
    if (targets === undefined) continue;
    for (const source of option.sources) {
      for (const target of targets) {
        const aims: ReadonlyArray<string | undefined> = target.aims.length === 0 ? [undefined] : target.aims;
        for (const aim of aims) {
          const decision = chooseBattleMove(observation, {
            option: optionIndex,
            source: { instance: source.instance, generation: source.generation },
            targetGroup: option.target_group,
            target: { actor: target.actor ?? null, ...(aim === undefined ? {} : { aim }) },
          });
          if (decision.status === "ready") return decision.value;
        }
      }
    }
  }
  throw new Error("battle observation has no legal offered move");
}

await main().catch((error: unknown) => {
  const message = error instanceof Error ? error.message : String(error);
  process.stderr.write(`${message}\n`);
  process.exitCode = 1;
});

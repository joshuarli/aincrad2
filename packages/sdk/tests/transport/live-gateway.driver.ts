import {
  HttpTransport,
  RawSdk,
  runCharacter,
  validateGatewayCommandWire,
  wireLimits,
  type Command,
  type Turn,
} from "../../src/index";

const LIVE_STEP_DEADLINE_MILLIS = 15_000;

async function main(): Promise<void> {
  const [baseUrl, realm, profile, requestId, ...extra] = process.argv.slice(2);
  if (baseUrl === undefined || realm === undefined || profile === undefined || requestId === undefined || extra.length > 0) {
    throw new Error("usage: live-gateway.driver.ts <baseUrl> <realm> <profile> <requestId>");
  }

  const transport = new HttpTransport({ baseUrl, realm, profile });
  const sdk = new RawSdk({ transport, profile });
  const signal = AbortSignal.timeout(LIVE_STEP_DEADLINE_MILLIS);
  let submittedCommand: Command | undefined;
  const result = await runCharacter({
    sdk,
    maxSteps: 1,
    signal,
    createRequestId: () => requestId,
    decide: ({ observation, opportunity }) => {
      const route = observation.here.routes.find((candidate) => candidate.minutes === 0 && candidate.fee <= observation.self.col);
      if (route === undefined) throw new Error("profile has no affordable visible zero-minute travel route");
      const turn: Turn = { acts: [], action: { travel: { to: route.to } } };
      submittedCommand = {
        actor: opportunity.actor,
        generation: opportunity.generation,
        not_before: opportunity.opened,
        expires: opportunity.cutoff,
        intent: { act: { opportunity: opportunity.id, turn } },
      };
      return turn;
    },
  });

  const step = result.steps[0];
  if (result.status !== "max-steps" || result.steps.length !== 1 || step === undefined) {
    throw new Error(`live SDK step did not complete: ${JSON.stringify({ status: result.status, pendingRequestId: result.pendingRequestId })}`);
  }
  if (step.receipt.state !== "applied" || step.receipt.normalized_order == null) {
    throw new Error(`live SDK command was not applied: ${JSON.stringify(step.receipt)}`);
  }
  if (step.completion.status !== "completed") {
    throw new Error(`zero-duration travel did not produce completed lifecycle evidence: ${JSON.stringify(step.completion)}`);
  }
  if (step.completion.event.normalized_order !== step.receipt.normalized_order) {
    throw new Error("lifecycle completion does not correlate to the applied receipt");
  }
  if (submittedCommand === undefined) throw new Error("runner completed without recording its submitted command");

  const gatewayCommand = validateGatewayCommandWire({ protocol: wireLimits.PROTOCOL_VERSION, command: submittedCommand });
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

await main().catch((error: unknown) => {
  const message = error instanceof Error ? error.message : String(error);
  process.stderr.write(`${message}\n`);
  process.exitCode = 1;
});

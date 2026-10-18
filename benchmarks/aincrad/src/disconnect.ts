import {
  HttpTransport,
  RawSdk,
  SdkError,
  type EventCursor,
  type ReceiptState,
  type SessionOpportunity,
} from "@aincrad/sdk";

const REQUEST_ID = "forced-disconnect-alice-1";
const BOB_REQUEST_ID = "forced-disconnect-bob-1";
const WRONG_REQUEST_ID = "forced-disconnect-alice-2";
const BOB_PROFILE = "@AINCRAD_BOB_PROFILE@";
const BOB_ACTOR = Number("@AINCRAD_BOB_ACTOR@");
const POLL_INTERVAL_MILLIS = 100;
const POLL_LIMIT = 100;

type Strategy = "oracle" | "wrong" | "noop";
type SdkCommand = Parameters<RawSdk["submitTurn"]>[0]["command"];

export async function runForcedDisconnect(): Promise<void> {
  const strategy = readStrategy();
  if (strategy === "noop") return;

  const baseUrl = required("AINCRAD_GATEWAY_URL");
  const realm = required("AINCRAD_REALM");
  const profile = required("AINCRAD_PROFILE");
  const actor = integer("AINCRAD_ACTOR");
  const first = newSdk(baseUrl, realm, profile);
  let cursor: EventCursor;
  let command: Parameters<RawSdk["submitTurn"]>[0]["command"];

  try {
    const observed = await first.observe();
    if (observed.identity.actor !== actor) throw new Error("the configured profile controls another actor");
    const offered = await first.opportunities();
    const opportunity = offered.opportunities.find((item) =>
      item.actor === observed.identity.actor
        && item.generation === observed.identity.generation
        && item.encounter === null
    );
    if (opportunity === undefined) throw new Error("Alice has no current non-combat opportunity");
    const initialEvents = await first.events({ limit: 64 });
    if (initialEvents.cursor === undefined || initialEvents.cursor === null) {
      throw new Error("Alice has no event cursor to resume");
    }
    cursor = initialEvents.cursor;
    command = waitCommand(observed.identity.actor, observed.identity.generation, opportunity);

    try {
      await first.submitTurn({ requestId: REQUEST_ID, command });
      throw new Error("the task gateway did not close Alice's command connection");
    } catch (error) {
      if (error instanceof Error && error.message === "the task gateway did not close Alice's command connection") throw error;
      if (!(error instanceof SdkError) || error.category !== "transport" || !error.retryable) throw error;
    }
  } finally {
    await first.close();
  }

  await makeBobProgress(baseUrl, realm);

  const resumed = newSdk(baseUrl, realm, profile);
  try {
    const identity = await resumed.observe();
    if (identity.identity.actor !== actor || identity.identity.generation !== command.generation) {
      throw new Error("Alice profile control changed while her connection was dropped");
    }
    const replay = await resumed.submitTurn({ requestId: REQUEST_ID, command });
    if (isTerminalFailure(replay.receipt.state)) {
      throw new Error(`Alice's durable command became ${replay.receipt.state}`);
    }
    if (strategy === "wrong") {
      await resumed.submitTurn({ requestId: WRONG_REQUEST_ID, command });
    }

    let receiptState: ReceiptState | undefined;
    let appliedEvent = false;
    let resumeCursor = cursor;
    for (let attempt = 0; attempt < POLL_LIMIT; attempt += 1) {
      const receipt = await resumed.getReceipt(REQUEST_ID);
      receiptState = receipt.receipt.state;
      const page = await resumed.events({ cursor: resumeCursor, limit: 64 });
      if (page.cursor !== undefined && page.cursor !== null) resumeCursor = page.cursor;
      appliedEvent ||= page.events.some((event) =>
        "receipt" in event.payload
        && event.payload.receipt.request_id === REQUEST_ID
        && event.payload.receipt.state === "applied"
      );
      if (receiptState === "applied" && appliedEvent) return;
      if (isTerminalFailure(receiptState)) throw new Error(`Alice's command became ${receiptState}`);
      await Bun.sleep(POLL_INTERVAL_MILLIS);
    }
    throw new Error(`Alice's resumed receipt did not apply; last state was ${receiptState ?? "missing"}`);
  } finally {
    await resumed.close();
  }
}

async function makeBobProgress(baseUrl: string, realm: string): Promise<void> {
  const bob = newSdk(baseUrl, realm, BOB_PROFILE);
  try {
    let profile;
    for (let attempt = 0; attempt < POLL_LIMIT; attempt += 1) {
      try {
        profile = await bob.getProfile();
        break;
      } catch (error) {
        if (!(error instanceof SdkError) || error.category !== "transport" || !error.retryable) throw error;
        await Bun.sleep(POLL_INTERVAL_MILLIS);
      }
    }
    if (profile === undefined) throw new Error("the task gateway did not restart for Bob");
    if (!profile.active || profile.identity.actor !== BOB_ACTOR) {
      throw new Error("the fixed Bob profile does not control the expected actor");
    }
    const observed = await bob.observe();
    const offered = await bob.opportunities();
    const opportunity = offered.opportunities.find((item) =>
      item.actor === observed.identity.actor
        && item.generation === observed.identity.generation
        && item.encounter === null
    );
    if (opportunity === undefined) throw new Error("Bob has no current non-combat opportunity");
    const submitted = await bob.submitTurn({
      requestId: BOB_REQUEST_ID,
      command: waitCommand(observed.identity.actor, observed.identity.generation, opportunity),
    });
    if (isTerminalFailure(submitted.receipt.state)) {
      throw new Error(`Bob's durable command became ${submitted.receipt.state}`);
    }
    for (let attempt = 0; attempt < POLL_LIMIT; attempt += 1) {
      const receipt = await bob.getReceipt(BOB_REQUEST_ID);
      if (receipt.receipt.state === "applied") {
        const normalizedOrder = "normalized_order" in receipt.receipt
          ? receipt.receipt.normalized_order
          : undefined;
        if (typeof normalizedOrder !== "number") {
          throw new Error("Bob's applied receipt has no normalized causal order");
        }
        return;
      }
      if (isTerminalFailure(receipt.receipt.state)) {
        throw new Error(`Bob's command became ${receipt.receipt.state}`);
      }
      await Bun.sleep(POLL_INTERVAL_MILLIS);
    }
    throw new Error("Bob's command did not reach an applied receipt");
  } finally {
    await bob.close();
  }
}

function waitCommand(
  actor: SdkCommand["actor"],
  generation: SdkCommand["generation"],
  opportunity: SessionOpportunity,
): Parameters<RawSdk["submitTurn"]>[0]["command"] {
  return {
    actor,
    generation,
    not_before: opportunity.opened,
    expires: opportunity.cutoff,
    intent: {
      act: {
        opportunity: opportunity.id,
        turn: { acts: [], action: { wait: { minutes: 1 } } },
      },
    },
  };
}

function newSdk(baseUrl: string, realm: string, profile: string): RawSdk {
  const transport = new HttpTransport({ baseUrl, realm, profile });
  return new RawSdk({ transport, profile });
}

function isTerminalFailure(state: ReceiptState): boolean {
  return state === "rejected" || state === "expired" || state === "superseded";
}

function readStrategy(): Strategy {
  const value = Bun.env.AINCRAD_STRATEGY ?? "oracle";
  if (value !== "oracle" && value !== "wrong" && value !== "noop") {
    throw new Error("AINCRAD_STRATEGY must be oracle, wrong, or noop");
  }
  return value;
}

function integer(name: string): number {
  const value = Number(required(name));
  if (!Number.isSafeInteger(value) || value < 0) throw new Error(`${name} must be a nonnegative integer`);
  return value;
}

function required(name: string): string {
  const value = Bun.env[name];
  if (value === undefined || value.length === 0) throw new Error(`${name} is required`);
  return value;
}

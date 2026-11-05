import { RawSdk } from "../src/raw/client";
import { HttpTransport } from "../src/transport/http";
import { runCharacter, type CharacterDecisionContext, type CharacterRunResult } from "../src/runner/character";
import type { BotResult } from "../src/bot/types";
import { validateSimInstantWire, type Turn } from "../src/raw/generated";

export type BotDecision = (context: CharacterDecisionContext) => Turn | Promise<Turn>;

export function requireBotDecision<Evidence>(decision: BotResult<Turn, Evidence>): Turn {
  if (decision.status === "refused") throw new Error(JSON.stringify(decision.failure));
  return decision.value;
}

export async function runBotExample(decide: BotDecision): Promise<CharacterRunResult> {
  const baseUrl = process.env.A2_GATEWAY_URL;
  const [, , realm, profile, expiryArgument, stepsArgument] = process.argv;
  if (baseUrl === undefined || realm === undefined || profile === undefined || expiryArgument === undefined) {
    throw new Error("usage: A2_GATEWAY_URL=http://127.0.0.1:8080 bun run examples/<bot>.ts <realm> <profile> <expiry-minute> [steps]");
  }
  const expiryMinute = Number(expiryArgument);
  const maxSteps = stepsArgument === undefined ? undefined : Number(stepsArgument);
  const expiresAt = validateSimInstantWire({ minute: expiryMinute, subminute_millis: 0 });
  const transport = new HttpTransport({ baseUrl, realm, profile });
  const sdk = new RawSdk({ transport, profile });
  const interruption = new AbortController();
  const cleanupListeners: Array<() => void> = [];
  for (const signal of ["SIGINT", "SIGTERM"] as const) {
    const listener = () => interruption.abort(signal);
    process.once(signal, listener);
    cleanupListeners.push(() => process.off(signal, listener));
  }
  try {
    return await runCharacter({
      sdk,
      decide,
      ...(maxSteps === undefined ? {} : { maxSteps }),
      expiresAt,
      signal: interruption.signal,
    });
  } finally {
    for (const cleanup of cleanupListeners) cleanup();
  }
}

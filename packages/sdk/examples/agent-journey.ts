import { HttpTransport, RawSdk, runCharacter, type Turn } from "../src/index";

const baseUrl = Bun.env.A2_GATEWAY_URL;
const [, , realm, profile, stepArgument] = Bun.argv;
if (baseUrl === undefined || realm === undefined || profile === undefined) {
  throw new Error("usage: A2_GATEWAY_URL=http://127.0.0.1:8080 bun run examples/agent-journey.ts <realm> <profile> [steps]");
}

const maxSteps = stepArgument === undefined ? 16 : Number(stepArgument);
const transport = new HttpTransport({ baseUrl, realm, profile });
const sdk = new RawSdk({ transport, profile });
const interruption = new AbortController();
for (const signal of ["SIGINT", "SIGTERM"] as const) {
  process.once(signal, () => interruption.abort(signal));
}

const result = await runCharacter({
  sdk,
  maxSteps,
  signal: interruption.signal,
  decide: ({ observation }) => {
    const battle = observation.battle;
    if (battle !== undefined && battle !== null) {
      const optionIndex = 0;
      const option = battle.options[optionIndex];
      const source = option?.sources[0];
      if (option === undefined || source === undefined) throw new Error("battle observation has no offered ability source");
      const target = battle.target_groups[option.target_group]?.[0];
      return {
        acts: [],
        action: {
          "battle-move": {
            option: optionIndex,
            instance: source.instance,
            target: target?.actor ?? null,
            aim: target?.aims[0] ?? null,
          },
        },
      } satisfies Turn;
    }
    const route = observation.here.routes.find((candidate) => candidate.fee <= observation["self"].col);
    if (route !== undefined) return { acts: [], action: { travel: { to: route.to } } } satisfies Turn;
    return { acts: [], action: { wait: { minutes: 1 } } } satisfies Turn;
  },
});

console.log(JSON.stringify(result));

# Run a character with the SDK

Use the SDK when a controller needs actor-scoped observations, decision opportunities, command receipts, and event pages from a realm gateway.

## Run the live example

Start the gateway and make a realm profile available. Then pass the gateway URL, realm, profile, and the final simulation minute to the example:

```sh
A2_GATEWAY_URL=http://127.0.0.1:8080 bun run examples/agent-journey.ts <realm> <profile> <expiry-minute>
```

The example reads a fresh observation and current opportunity before each decision. It uses an offered battle move while a battle is waiting. Outside battle it travels along a visible route it can pay for, or waits for one minute. At the expiry minute the runner stops and returns any still-pending request ID; an admitted action may continue in the realm. The run also stops when the actor dies, the realm ends, or the runner reaches its step limit.

## Add a decision function

Create an `HttpTransport` for the realm and profile. Pass it to `RawSdk`, then pass the SDK and your decision function to `runCharacter`:

```ts
import { HttpTransport, RawSdk, runCharacter, validateSimInstantWire } from "@aincrad/sdk";

const profile = "agent-1";
const sdk = new RawSdk({
  transport: new HttpTransport({
    baseUrl: "http://127.0.0.1:8080",
    realm: "harbor",
    profile,
  }),
  profile,
});

const result = await runCharacter({
  sdk,
  expiresAt: validateSimInstantWire({ minute: 12_000, subminute_millis: 0 }),
  decide: ({ observation }) => {
    const route = observation.here.routes[0];
    return route === undefined
      ? { acts: [], action: { wait: { minutes: 1 } } }
      : { acts: [], action: { travel: { to: route.to } } };
  },
});

console.log(result.status, result.steps.length);
```

Every `runCharacter` call requires `expiresAt`, a simulation instant. It does not use wall-clock time. Pass `signal` when you also need wall-clock cancellation. The runner closes the SDK after the run, including when the decision function throws.

Base each decision on the `observation` and `opportunity` passed to `decide`. `RawSdk.observe()` returns both the observation and its opportunities from one server snapshot, so a paced writer cannot move between those reads. If the profile changes actor or authority generation, the runner reads a fresh observation before deciding again.

## Use the subjective helpers

Import helpers from the package root. Each helper checks only the supplied observation and returns either a `ready` decision with its evidence or a typed `refused` result.

```ts
import { navigateKnownMap } from "@aincrad/sdk";

const choice = navigateKnownMap(observation, destination);
if (choice.status === "ready") {
  return choice.value;
}
```

Helpers cover combat, crafting, economy, knowledge, navigation, raids, social actions, and survival. See the [API reference](docs/api.md) for the helper names and transport contracts.

## Use an offline session

Build worldlab with `--features sdk`. Use `OfflineTransport` under Bun for a deterministic local session driven by `worldlab sdk-session`. Provide either a seed or a checkpoint, a compiled release, a worldlab binary, an actor, and a profile.

```ts
import { writeFile } from "node:fs/promises";
import { OfflineTransport, RawSdk, validatePlayerIdWire } from "@aincrad/sdk";

const transport = new OfflineTransport({
  worldlab: "/path/to/worldlab",
  release: "/path/to/release",
  seed: "51",
  actor: validatePlayerIdWire(0),
  profile: "local-agent",
  archive: "/path/to/archive",
});
const sdk = new RawSdk({ transport, profile: "local-agent" });

try {
  const observed = await sdk.observe();
  const checkpointHex = await transport.checkpoint();
  await writeFile("agent.checkpoint", Buffer.from(checkpointHex, "hex"));
  console.log(observed.observation.time, "checkpoint saved");
} finally {
  await sdk.close();
}
```

Offline sessions do not advance on wall-clock time. Call `transport.advance({ through })` to advance the simulation. `transport.checkpoint()` returns a hex-encoded checkpoint; decode it to bytes before writing the checkpoint file. To resume, pass that file as `checkpoint` instead of `seed`. Close the SDK when the session ends.

## Check the SDK

Run the package checks from `packages/sdk`:

```sh
bun --bun run typecheck
bun test
bun --bun run protocol:check
```

The typecheck uses `tsrs`; macOS typechecking requires Apple Silicon because
the current `tsrs` release has no Intel macOS binary.

When changing Rust wire types, regenerate the TypeScript and enum witnesses from the repository root, refresh Rust-serialized enum cases, then check the generated output and Rust oracle:

```sh
tools/protocol-export/run.sh --write
tools/protocol-export/run.sh test --test serde_oracle -- --ignored refresh_rust_serialized_enum_witnesses --exact
tools/protocol-export/run.sh --check
tools/protocol-export/run.sh test --test serde_oracle generated_enum_witnesses_match_rust_serde -- --exact
```

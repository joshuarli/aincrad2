import { PROJECTION_VERSION, PROTOCOL_VERSION } from "./generated/index.js";

export class ContractMismatch extends Error {
  override name = "ContractMismatch";
}

/** Fails fast if a WASM build and the TS client were generated from different contracts. */
export function assertContract(wasm: { protocol: number; projection: number }): void {
  if (wasm.protocol !== PROTOCOL_VERSION || wasm.projection !== PROJECTION_VERSION) {
    throw new ContractMismatch(
      `wasm protocol v${wasm.protocol}/projection v${wasm.projection}, ` +
        `client expects v${PROTOCOL_VERSION}/v${PROJECTION_VERSION} — run \`make codegen wasm\``,
    );
  }
}

/**
 * @aincrad2/protocol — the TypeScript face of `crates/protocol`.
 *
 * Everything under `./generated` is produced by `make codegen` from the Rust
 * definitions and must never be edited by hand. This file adds only what the
 * generator cannot: ID constructors and the version handshake.
 */
export * from "./generated/index.js";
export * from "./ids.js";
export * from "./version.js";

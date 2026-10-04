//! Read-side analysis over simulation runs. Never mutates a world.
//!
//! Shared by `worldlab` (native) and the browser client (WASM): chronicle
//! queries, biographies, provenance, propagation trees, run metrics, and the
//! observational storylet matcher (`docs/STORYLETS.md`). Lands in M2 (chronicle
//! v0) and M9 (evaluation).
#![deny(clippy::float_arithmetic)]

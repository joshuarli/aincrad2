//! The aincrad2 simulation. Authoritative, deterministic, single-threaded.
//!
//! Spec: `docs/mvp/architecture.md` (kernel), `docs/mvp/agents.md`
//! (cognition), `docs/mvp/knowledge-and-social.md`, `docs/mvp/floor1.md`.
//!
//! Module plan (filled in milestone by milestone):
//!
//! ```text
//! world  scheduler  apply                       M0
//! player body item location vendor quest combat M2
//! agent/{view, decide, goals, careers, methods,
//!        considerations, selectors, review}     M3
//! belief perception gossip                      M4
//! relation commitment party raid message        M5
//! storylet                                      M5 (opportunity), M9 (observe)
//! verbs/*  boss                                 M2–M7
//! chronicle trace snapshot                      M2, M9
//! ```
//!
//! Invariants (CLAUDE.md): no floats, no hash-ordered collections, no wall
//! clock, no threads; agent decisions see `AgentView`, never `World`.
#![deny(clippy::float_arithmetic)]

pub mod registry;
pub mod rng;
pub mod world;

pub use world::World;

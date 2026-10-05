//! battlelab: the workbench for the battle engine. Scenarios, sweeps, explanation,
//! narration, checks and benchmarks, all without the world simulation.

pub mod bench;
pub mod bounds;
pub mod check;
pub mod diff;
pub mod fuzz;
pub mod lab;

#[cfg(test)]
mod tests;

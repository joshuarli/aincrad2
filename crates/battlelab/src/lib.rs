//! battlelab: the workbench for the battle engine. Scenarios, sweeps, explanation,
//! narration, checks and benchmarks, all without the world simulation.

pub mod bench;
pub mod boss;
pub mod bounds;
pub mod check;
pub mod coverage;
pub mod diff;
pub mod fuzz;
pub mod invariants;
pub mod knowing;
pub mod lab;
pub mod measure;
pub mod leak;
pub mod prose;
pub mod relations;
pub mod sweep;
pub mod tell;
pub mod tournament;

#[cfg(test)]
mod node_tests;
#[cfg(test)]
mod storylet_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod skill_tests;
#[cfg(test)]
mod speech_tests;
#[cfg(test)]
mod scoped_order_tests;

#[cfg(test)]
mod audit_tests;

pub mod audit;

#[cfg(test)]
mod presentation_tests;

#[cfg(test)]
mod reader_tests;

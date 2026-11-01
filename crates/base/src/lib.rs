//! Foundation of every aincrad2 crate.
//!
//! Everything here is deterministic on every platform:
//! no floats, no hashing-order dependence, no wall clock, no platform-width
//! integers in anything serialized.
#![deny(clippy::float_arithmetic)]

pub mod calibration;
pub mod condition;
pub mod decode;
pub mod fixed;
pub mod equipment;
pub mod fixed_vec;
pub mod ids;
pub mod identity;
pub mod lists;
pub mod native_parallel;
pub mod prose;
pub mod rng;
pub mod scene;
pub mod time;

pub use condition::Condition;
pub use equipment::ArmorLoadout;
pub use identity::Gender;
pub use scene::{Facing, SceneMotion, TilePoint};
pub use fixed::{mul_div_wide, mul_div_wide_u64, try_mul_div_wide, Curve, Permille, Score, Signed};
pub use time::{SimInstant, SimTime};
pub use fixed_vec::FixedVec;
pub use lists::{ArmorSlot, GroupLoot, Lodging, Part, Station, Stock, Weather};

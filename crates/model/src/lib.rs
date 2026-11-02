//! What a decision may read, and what resolvers share with it. Nothing here knows the
//! world: a crate that depends only on this one cannot name it.
#![deny(clippy::float_arithmetic)]
pub mod chronicle;
pub mod state;
pub mod map;
pub mod view;
pub mod reckon;
pub mod stock;
pub mod instrumentation;
pub mod allocation;

/// The bytes a vector's backing takes at its capacity.
pub fn vec_backing<T>(values: &Vec<T>) -> u64 {
    u64::try_from(values.capacity()).expect("allocation count fits u64")
        .checked_mul(u64::try_from(size_of::<T>()).expect("allocation width fits u64")).expect("allocation bytes fit u64")
}
pub mod craft;
pub mod incident;
pub mod minds;
pub mod impression;
pub mod renown;
pub mod theft;
pub mod whimsy;
mod minted_ids;

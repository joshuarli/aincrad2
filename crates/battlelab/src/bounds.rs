//! Acceptance bounds for the battle system's calibration suites, as named constants.
//!
//! A bound changes only in a commit that changes nothing else, together with the sweep
//! evidence that shows it unreasonable. Missing a bound is a reason to tune content.

/// Seeds every scenario cell is run twice with by the determinism suite.
pub const DETERMINISM_SEEDS: u64 = 5;
/// Random tiny battles the recorder-equivalence property runs (default tier, full tier).
pub const EQUIVALENCE_FIGHTS: (u64, u64) = (500, 2000);
/// Permutations of combatant order that must not change a result.
pub const ORDER_PERMUTATIONS: u64 = 200;

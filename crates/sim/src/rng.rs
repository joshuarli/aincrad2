//! Random streams for the simulation: [`a2_base::rng`] keyed by purpose.

use a2_base::rng::Pcg32;

/// What a random draw is for. Part of every stream key, so the discriminants are
/// **append-only**: renumbering one changes every run that uses it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u64)]
pub enum RngTag {
    Spawn = 1,
    Traits = 2,
    Names = 3,
    Encounter = 4,
    Combat = 5,
    Drop = 6,
    Upgrade = 7,
    Gossip = 8,
    Boss = 9,
    LastAttack = 10,
    Storylet = 11,
    /// The seed a fight is resolved under, per episode and encounter.
    BattleSeed = 12,
    /// A person's character sheet, per person.
    Character = 13,
    Fishing = 14,
    Making = 15,
    Chest = 16,
    /// The day's weather, per day.
    Weather = 17,
    /// What eating and drinking leave to chance, per person and minute.
    Fare = 18,
    /// A town's price for a stock, per town and stock and week.
    Market = 19,
    /// Whether a wound goes bad today, and what an infection that has run its time
    /// comes to, per person and minute.
    Infection = 20,
    /// What foraging turns up, per person and episode.
    Forage = 21,
    /// Whether a trap is noticed and whom it takes, per episode and trap.
    Trap = 22,
    /// Whether a hidden room is found, per person and episode and room.
    Room = 23,
    /// What happens to a group coming into a place, per episode and place.
    Chance = 24,
}

/// Opens the stream for `(seed, tag, a, b)`; `a`/`b` are usually entity and episode IDs.
#[inline]
pub fn stream(seed: u64, tag: RngTag, a: u64, b: u64) -> Pcg32 {
    a2_base::rng::stream(seed, tag as u64, a, b)
}

//! Deterministic, keyed random streams.
//!
//! Every draw comes from a stream keyed by `(seed, purpose, a, b)`, so adding a
//! draw in one system never shifts the draws of another (common random numbers
//! for A/B experiments). The generator is PCG32 (O'Neill), implemented here so
//! its output can never change under a dependency upgrade.

use crate::fixed::Permille;

/// What a random draw is for. Part of every stream key, so the discriminants are
/// **append-only**: renumbering one changes every run that uses it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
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
    Fortune = 25,
    /// Whether an unhurried episode reveals a small wonder.
    Moment = 26,
    GroupNames = 27,
    /// Armed nerve crossings, per person, level and prior test count.
    Break = 28,
    /// Which strangers a person attends to, per person and day.
    LocalAttention = 29,
    Crime = 30,
    /// Generated identity, per person, independent of character-sheet draws.
    Gender = 31,
    /// What a stalker comes on and takes, per person, episode and hour.
    Stalking = 32,
    /// Blight and strays in gardens, per plot and day.
    Garden = 33,
    /// Whether an encounter carries a monster variant, per episode and encounter.
    Variant = 34,
    /// What ammunition is recovered after a won fight, per episode and encounter.
    Recovery = 35,
    PlaceClaim = 36,
    /// Whether the part of a point left over from a stretch of practice counts, per person and minute.
    Practice = 37,
}

impl RngTag {
    pub const ALL: &'static [Self] = &[Self::Spawn, Self::Traits, Self::Names, Self::Encounter, Self::Combat, Self::Drop, Self::Upgrade, Self::Gossip, Self::Boss, Self::LastAttack, Self::Storylet, Self::BattleSeed, Self::Character, Self::Fishing, Self::Making, Self::Chest, Self::Weather, Self::Fare, Self::Market, Self::Infection, Self::Forage, Self::Trap, Self::Room, Self::Chance, Self::Fortune, Self::Moment, Self::GroupNames, Self::Break, Self::LocalAttention, Self::Crime, Self::Gender, Self::Stalking, Self::Garden, Self::Variant, Self::Recovery, Self::PlaceClaim, Self::Practice];
    pub fn name(self) -> &'static str { match self {
        Self::Crime => "crime",
        Self::Spawn => "spawn",
        Self::Traits => "traits",
        Self::Names => "names",
        Self::Encounter => "encounter",
        Self::Combat => "combat",
        Self::Drop => "drop",
        Self::Upgrade => "upgrade",
        Self::Gossip => "gossip",
        Self::Boss => "boss",
        Self::LastAttack => "last-attack",
        Self::Storylet => "storylet",
        Self::BattleSeed => "battle-seed",
        Self::Character => "character",
        Self::Fishing => "fishing",
        Self::Making => "making",
        Self::Chest => "chest",
        Self::Weather => "weather",
        Self::Fare => "fare",
        Self::Market => "market",
        Self::Infection => "infection",
        Self::Forage => "forage",
        Self::Trap => "trap",
        Self::Room => "room",
        Self::Chance => "chance",
        Self::Fortune => "fortune",
        Self::Moment => "moment",
        Self::GroupNames => "group-names",
        Self::Break => "break",
        Self::LocalAttention => "local-attention",
        Self::Gender => "gender",
        Self::Stalking => "stalking",
        Self::Garden => "garden",
        Self::Variant => "variant",
        Self::Recovery => "recovery",
        Self::PlaceClaim => "place-claim",
        Self::Practice => "practice",
    } }
    pub fn parse(name: &str) -> Option<Self> { Self::ALL.iter().copied().find(|tag| tag.name() == name) }
}



const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 finalizer applied to `x + GOLDEN`: the first output of a
/// SplitMix64 generator whose state is `x`.
#[inline]
pub const fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(GOLDEN);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Derives the key of a stream. `tag` names the purpose (the simulation's
/// `RngTag` enum, as an integer); `a` and `b` are usually entity and episode IDs.
#[inline]
pub const fn stream_key(seed: u64, tag: u64, a: u64, b: u64) -> u64 {
    seed ^ splitmix64(tag) ^ splitmix64(a).rotate_left(17) ^ splitmix64(b).rotate_left(41)
}

/// Opens a stream.
#[inline]
pub fn stream(seed: u64, tag: u64, a: u64, b: u64) -> Pcg32 {
    let key = stream_key(seed, tag, a, b);
    Pcg32::new(key, splitmix64(key))
}

/// PCG-XSH-RR 64/32.
#[derive(Clone, Debug)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    const MULT: u64 = 6_364_136_223_846_793_005;

    /// Same seeding procedure as the reference `pcg32_srandom_r`.
    pub fn new(init_state: u64, init_seq: u64) -> Pcg32 {
        let mut rng = Pcg32 {
            state: 0,
            inc: (init_seq << 1) | 1,
        };
        rng.next_u32();
        rng.state = rng.state.wrapping_add(init_state);
        rng.next_u32();
        rng
    }

    /// Diagnostic state and stream increment, in that order. Reading them does
    /// not consume a draw or change the stream.
    pub fn state(&self) -> (u64, u64) {
        (self.state, self.inc)
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(Self::MULT).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// True with probability `p / 1000`.
    #[inline]
    pub fn roll(&mut self, p: Permille) -> bool {
        ((u64::from(self.next_u32()) * 1000) >> 32) < u64::from(p.get())
    }

    /// Uniform in `lo..hi` (Lemire's method with rejection). `lo < hi`.
    pub fn range(&mut self, lo: u32, hi: u32) -> u32 {
        self.range_with_fraction(lo,hi).0
    }

    /// The same rejection draw, retaining its fractional position for bounded odds shifts.
    pub fn range_with_fraction(&mut self,lo:u32,hi:u32)->(u32,u32) {
        assert!(lo < hi, "empty range");
        let span = hi - lo;
        let threshold = span.wrapping_neg() % span;
        loop {
            let m = u64::from(self.next_u32()) * u64::from(span);
            if (m as u32) >= threshold {
                return (lo + (m >> 32) as u32, m as u32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_reference_vector() {
        assert_eq!(splitmix64(0), 0xe220_a839_7b1d_cdaf);
    }

    #[test]
    fn pcg32_reference_vector() {
        // pcg32-demo: srandom(42, 54)
        let mut r = Pcg32::new(42, 54);
        let got: Vec<u32> = (0..6).map(|_| r.next_u32()).collect();
        assert_eq!(
            got,
            [
                0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e
            ]
        );
    }

    #[test]
    fn diagnostic_state_preserves_the_stream() {
        let mut rng = Pcg32::new(42, 54);
        let mut untouched = rng.clone();
        let initial = rng.state();
        assert_eq!(initial, (rng.state, rng.inc));
        assert_eq!(initial.1, 109);
        assert_eq!(rng.state(), initial);
        for _ in 0..6 {
            assert_eq!(rng.next_u32(), untouched.next_u32());
            assert_eq!(rng.state(), (untouched.state, untouched.inc));
        }
        assert_ne!(rng.state().0, initial.0);
        assert_eq!(rng.state().1, initial.1);
    }

    #[test]
    fn rng_tags_keep_the_append_only_stream_keys() {
        // Exhaustiveness makes a new purpose require an explicit table update;
        // the expected names and numbers preserve all existing stream keys.
        fn expected(tag: RngTag) -> (&'static str, u64) {
            match tag {
                RngTag::Spawn => ("spawn", 1),
                RngTag::Traits => ("traits", 2),
                RngTag::Names => ("names", 3),
                RngTag::Encounter => ("encounter", 4),
                RngTag::Combat => ("combat", 5),
                RngTag::Drop => ("drop", 6),
                RngTag::Upgrade => ("upgrade", 7),
                RngTag::Gossip => ("gossip", 8),
                RngTag::Boss => ("boss", 9),
                RngTag::LastAttack => ("last-attack", 10),
                RngTag::Storylet => ("storylet", 11),
                RngTag::BattleSeed => ("battle-seed", 12),
                RngTag::Character => ("character", 13),
                RngTag::Fishing => ("fishing", 14),
                RngTag::Making => ("making", 15),
                RngTag::Chest => ("chest", 16),
                RngTag::Weather => ("weather", 17),
                RngTag::Fare => ("fare", 18),
                RngTag::Market => ("market", 19),
                RngTag::Infection => ("infection", 20),
                RngTag::Forage => ("forage", 21),
                RngTag::Trap => ("trap", 22),
                RngTag::Room => ("room", 23),
                RngTag::Chance => ("chance", 24),
                RngTag::Fortune => ("fortune", 25),
                RngTag::Moment => ("moment", 26),
                RngTag::GroupNames => ("group-names", 27),
                RngTag::Break => ("break", 28),
                RngTag::LocalAttention => ("local-attention", 29),
                RngTag::Crime => ("crime", 30),
                RngTag::Gender => ("gender", 31),
                RngTag::Stalking => ("stalking", 32),
                RngTag::Garden => ("garden", 33),
                RngTag::Variant => ("variant", 34),
                RngTag::Recovery => ("recovery", 35),
                RngTag::PlaceClaim => ("place-claim", 36),
                RngTag::Practice => ("practice", 37),
            }
        }
        assert_eq!(RngTag::ALL.len(), 37);
        for (index, &tag) in RngTag::ALL.iter().enumerate() {
            let (name, number) = expected(tag);
            assert_eq!(number, index as u64 + 1, "missing or reordered RNG tag");
            assert_eq!(tag as u64, number, "renumbered RNG tag {name}");
            assert_eq!(tag.name(), name);
            assert_eq!(RngTag::parse(name), Some(tag));
        }
        assert_eq!(RngTag::parse(""), None);
        assert_eq!(RngTag::parse("unknown-purpose"), None);
    }

    #[test]
    fn streams_are_independent_and_stable() {
        let a1 = stream(1, 3, 10, 0).next_u32();
        let a2 = stream(1, 3, 10, 0).next_u32();
        let b = stream(1, 3, 11, 0).next_u32();
        assert_eq!(a1, a2);
        assert_ne!(a1, b);
    }

    #[test]
    fn range_stays_in_bounds() {
        let mut r = stream(7, 1, 2, 3);
        for _ in 0..10_000 {
            let v = r.range(5, 12);
            assert!((5..12).contains(&v));
        }
    }
}

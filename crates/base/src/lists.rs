//! Closed lists that both a content pack and the controller contract name. Each value
//! has one spelling, used in authored content and on the wire alike.

macro_rules! listed {
    ($(#[$meta:meta])* $kind:ident { $($variant:ident => $name:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, serde::Serialize, serde::Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $kind { $($variant),* }
        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            pub const fn name(self) -> &'static str { match self { $(Self::$variant => $name),* } }
            pub fn parse(name: &str) -> Option<Self> { match name { $($name => Some(Self::$variant),)* _ => None } }
            /// Its place in `ALL`, for a table that holds one entry per value.
            pub const fn index(self) -> usize { self as usize }
        }
    };
}

listed!(
    /// Where a world armor item is worn; a shield occupies the off hand in a fight.
    ArmorSlot { Head => "head", Torso => "torso", Arms => "arms", Legs => "legs", Shield => "shield" }
);

listed!(
    /// Who takes a company's loot when its members fight together.
    GroupLoot { ByTurn => "by-turn", ByClaim => "by-claim", ToTheStore => "to-the-store" }
);
impl Default for GroupLoot {fn default()->Self {Self::ByTurn}}

listed!(
    /// What bulk materials are counted as. A drop feeds one stock and a recipe's fuel is
    /// paid from one, whatever the drop was called.
    Stock { Hide => "hide", Metal => "metal", Wood => "wood", Fibre => "fibre", Bone => "bone" }
);
listed!(
    /// What one craft makes for another to build on.
    Part { Haft => "haft", Grip => "grip", Fittings => "fittings", Cask => "cask", Pot => "pot" }
);
listed!(
    /// Where a recipe is worked.
    Station { Forge => "forge", Bench => "bench", Loom => "loom", CuringRack => "curing-rack", Kitchen => "kitchen", Campfire => "campfire", Still => "still", Cellar => "cellar" }
);
listed!(Weather { Clear => "clear", Overcast => "overcast", Rain => "rain", Fog => "fog", Snow => "snow", Wind => "wind", Heat => "heat" });
listed!(
    /// Where someone without a home of their own lies down when they rest in a town: out
    /// of doors, in the common room of the inn, or in a room of it.
    Lodging { Rough => "rough", Bunk => "bunk", Room => "room" }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_is_read_back_from_its_spelling_and_sits_at_its_index() {
        for (index, &stock) in Stock::ALL.iter().enumerate() { assert_eq!((Stock::parse(stock.name()), stock.index()), (Some(stock), index)); }
        for (index, &part) in Part::ALL.iter().enumerate() { assert_eq!((Part::parse(part.name()), part.index()), (Some(part), index)); }
        for (index, &weather) in Weather::ALL.iter().enumerate() { assert_eq!((Weather::parse(weather.name()), weather.index()), (Some(weather), index)); }
        assert_eq!((Stock::ALL.len(), Part::ALL.len(), Weather::ALL.len()), (5, 5, 7));
        assert_eq!((Stock::parse("stone"), Part::parse("rivets"), Weather::parse("hail")), (None, None, None));
    }
}

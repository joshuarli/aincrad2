//! Names of executable content functions, separated by the information they can read.

pub use crate::agent::{CONDITIONS, INPUTS, SELECTORS};

pub const REQUIRES: &[&str] = &[];
pub const RESOLVERS: &[&str] = &[
    "announce-raid", "battle-move", "buy", "copy-guide", "craft-prosthetic", "equip", "explore", "fight-boss", "hang-out",
    "hunt", "leave-party", "npc-service", "propose", "read", "repair", "reply", "rest", "rest-to-heal",
    "sell", "set-policy", "set-skill-slot", "take-quest", "tell", "travel", "treat", "turn-in",
    "upgrade", "use", "wait", "withdraw", "write-guide",
];
pub const TRUTHS: &[&str] = &[
    "boss-pattern", "boss-strength", "location-exists", "market-price", "monster-technique", "player-alive",
    "player-is-beta", "player-location", "player-skill", "quest-available", "raid-meeting",
    "raid-organizer", "route", "vendor-price", "zone-danger", "zone-material",
];
pub const VIEW_SELECTORS: &[&str] = &[
    "friend", "known-buyer", "known-raid-organizer", "known-smith", "nearby-player",
];
pub const VIEW_PREDICATES: &[&str] = &[
    "bold", "can-recruit-raid", "has-materials", "knows-boss", "knows-valuable-fact", "loyal",
    "needs-escort", "needs-material", "needs-party", "needs-upgrade", "occupation-broker",
    "occupation-frontliner", "occupation-smith", "safe-town", "trustworthy",
];
pub const OBSERVE_PREDICATES: &[&str] = &[
    "broken-commitment-refusal", "death-caused-career-change", "hidden-location-three-hops",
    "information-broker", "low-risk-town-stayers", "recurring-party", "specialist-smith",
    "stale-beta-belief-death",
];

pub fn view_predicate(name: &str) -> bool { VIEW_PREDICATES.binary_search(&name).is_ok() }
pub fn view_selector(name: &str) -> bool { VIEW_SELECTORS.binary_search(&name).is_ok() }

pub fn contains(category: &str, name: &str) -> bool {
    let list = match category {
        "input" => INPUTS,
        "selector" => return SELECTORS.binary_search(&name).is_ok() || view_selector(name),
        "condition" => CONDITIONS,
        "require" => REQUIRES,
        "resolver" => RESOLVERS,
        "truth" => TRUTHS,
        "predicate" => return view_predicate(name) || OBSERVE_PREDICATES.binary_search(&name).is_ok(),
        _ => return false,
    };
    list.binary_search(&name).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registries_are_sorted_and_unique() {
        for list in [INPUTS, SELECTORS, CONDITIONS, REQUIRES, RESOLVERS, TRUTHS, VIEW_SELECTORS, VIEW_PREDICATES, OBSERVE_PREDICATES] {
            assert!(list.windows(2).all(|pair| pair[0] < pair[1]), "unsorted registry: {list:?}");
        }
    }

    #[test]
    fn offers_cannot_register_observational_predicates() {
        assert!(contains("predicate", "stale-beta-belief-death"));
        assert!(!view_predicate("stale-beta-belief-death"));
        assert!(view_predicate("knows-boss"));
        assert!(!contains("resolver", "misspelled-resolver"));
    }
}

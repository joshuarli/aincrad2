//! The names content may use for executable functions, and the limits content is
//! checked against before the simulation runs it.
//!
//! The simulation implements every name listed here; the compiler refuses a pack that
//! uses any other. Both read this one list, so the compiler needs no simulation code to
//! validate a pack and the two cannot drift. A name is added here together with its
//! implementation in the simulation.

/// The most steps one intention may hold, after sub-methods are expanded.
pub const MAX_INTENTION_STEPS: usize = 8;

pub const INPUTS: &[&str] = &[
    "affinity", "armor-defense-gain", "armor-upgrade-available", "believed-frontier-danger-minus-risk-tolerance", "believed-training-danger-minus-risk-tolerance", "believed-zone-danger", "believed-zone-danger-minus-risk-tolerance",
    "boss-pattern-confidence", "can-slot", "days-in-career", "days-since-betrayal",
    "days-since-witnessed-death", "fatigue", "formed-raid-member", "friends-in-occupation", "frontier-information-gain", "hp-fraction",
    "known-reliability", "known-smith-count", "known-zone-information-gain", "knows-location", "knows-npc-smith", "level",
    "minutes-until-next-obligation", "needs-new-training-zone", "needs-training-for-frontier", "obligation-value", "party-size", "proficiency", "raid-level-gap", "raid-level-ready",
    "slot-switch-cost", "trait", "trust", "unsold-valuable-facts", "upgrade-material-deficit", "upgrade-material-source-unavailable", "wallet",
    "weapon-durability", "weapon-plus", "weapon-upgrade-possible",
];
pub const SELECTORS: &[&str] = &[
    "best-hunting-zone", "best-known-material-seller", "best-known-smith", "best-known-smith-location", "best-training-zone", "boss-room", "fact-buyers", "friend-to-accompany",
    "frontier-target", "guide-content", "known-armor-vendor-location", "known-npc-smith-location", "known-page-vendor-location", "matching-target-item-seller", "nearest-safe-town", "own-raid-boss-room", "own-weapon", "party-candidates",
    "pending-commission", "quest-for", "quest-material-zone", "raid-meeting", "safest-hunting-zone", "service-customers", "tavern",
    "upgrade-material-zone", "upgrade-price-estimate", "upgraded-weapon-seller",
];
pub const CONDITIONS: &[&str] = &[
    "boss-defeated", "fatigue-high", "friend-unavailable", "knowledge-sales-at-least", "known-locations-at-least", "level-at-least", "location-known", "no-profitable-trade", "no-safe-hunting-zone", "no-upgrade-path", "nothing-sellable", "ongoing", "owns-target-item", "proficiency-at-least", "quest-items-owned", "raid-level-ready", "smithing-unslotted", "source-exhausted",
    "upgrade-materials-owned", "wallet-at-least", "weapon-plus-at-least",
];

pub const METHOD_OPERATORS: &[&str] = &[
    "announce-raid", "attend", "buy", "copy-guide", "explore", "fight-boss", "hang-out",
    "hunt", "leave-party", "npc-service", "propose", "repair", "rest", "sell", "take-quest",
    "tell", "travel", "turn-in", "upgrade", "wait", "write-guide",
];

pub fn valid_method_argument(operator: &str, argument: &str) -> bool {
    match operator {
        "propose" => matches!(argument, "friend" | "party-invite" | "meet" | "raid-sign-up" | "commission" | "exchange" | "buy-upgraded-weapon" | "buy-materials" | "sell-materials" | "sell-guide" | "sell-fact" | "buy-target-item"),
        "tell" => matches!(argument, "own-occupation" | "raid-meeting"),
        "buy" => matches!(argument, "page" | "potion" | "material" | "weapon" | "armor"),
        "npc-service" => matches!(argument, "upgrade" | "repair"),
        _ => false,
    }
}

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
        for list in [INPUTS, SELECTORS, CONDITIONS, METHOD_OPERATORS, REQUIRES, RESOLVERS, TRUTHS, VIEW_SELECTORS, VIEW_PREDICATES, OBSERVE_PREDICATES] {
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

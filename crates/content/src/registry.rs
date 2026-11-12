//! The names content may use for executable functions, and the limits content is
//! checked against before the simulation runs it.
//!
//! The simulation implements every name listed here; the compiler refuses a pack that
//! uses any other. Both read this one list, so the compiler needs no simulation code to
//! validate a pack and the two cannot drift. A name is added here together with its
//! implementation in the simulation.

use crate::runtime::{Input, Selector, Condition, Resolver, Truth, Predicate, StepArgument};

/// The most steps one intention may hold, after sub-methods are expanded.
pub const MAX_INTENTION_STEPS: usize = 8;

pub const INPUTS: &[&str] = Input::NAMES;
pub const SELECTORS: &[&str] = &[
    Selector::BestHuntingZone.name(),
    Selector::BestKnownMaterialSeller.name(),
    Selector::BestKnownSmith.name(),
    Selector::BestKnownSmithLocation.name(),
    Selector::BestTrainingZone.name(),
    Selector::BossFrontier.name(),
    Selector::BossRoom.name(),
    Selector::CatchBuyer.name(),
    Selector::CatchBuyerLocation.name(),
    Selector::CraftMaterialZone.name(),
    Selector::CraftSupplyLocation.name(),
    Selector::DearestStockTown.name(),
    Selector::FactBuyers.name(),
    Selector::FishingWater.name(),
    Selector::FriendToAccompany.name(),
    Selector::FrontierTarget.name(),
    Selector::GuideContent.name(),
    Selector::KnownArmorVendorLocation.name(),
    Selector::KnownNpcSmithLocation.name(),
    Selector::KnownPageVendorLocation.name(),
    Selector::KnownWeaponVendorLocation.name(),
    Selector::MatchingTargetItemSeller.name(),
    Selector::NamedFishWater.name(),
    Selector::NearestSafeTown.name(),
    Selector::OwnRaidBossRoom.name(),
    Selector::OwnWeapon.name(),
    Selector::PartyCandidates.name(),
    Selector::PendingCommission.name(),
    Selector::QuestFor.name(),
    Selector::QuestMaterialZone.name(),
    Selector::RaidMeeting.name(),
    Selector::SafestHuntingZone.name(),
    Selector::ServiceCustomers.name(),
    Selector::StalkingGround.name(),
    Selector::Tavern.name(),
    Selector::TemperingStation.name(),
    Selector::UnsearchedPlace.name(),
    Selector::UpgradeMaterialZone.name(),
    Selector::UpgradePriceEstimate.name(),
    Selector::UpgradedWeaponSeller.name(),
    Selector::WaresBuyer.name(),
    Selector::WorkStation.name(),
];
pub const CONDITIONS: &[&str] = Condition::NAMES;

pub const METHOD_OPERATORS: &[&str] = &[
    "announce-raid", "attend", "buy", "copy-guide", "explore", "fight-boss", "fish", "hang-out",
    "hunt", "leave-party", "make", "npc-service", "propose", "repair", "rest", "sell", "stalk", "take-quest",
    "tell", "travel", "turn-in", "wait", "write-guide",
];

pub fn valid_method_argument(operator: &str, argument: &str) -> bool {
    let Some(argument)=StepArgument::parse(argument) else { return false; };
    match Resolver::parse(operator) {
        Some(Resolver::Propose) => matches!(argument, StepArgument::Friend | StepArgument::FrontierEscort | StepArgument::PartyInvite | StepArgument::Meet | StepArgument::RaidSignUp | StepArgument::Commission | StepArgument::Exchange | StepArgument::BuyUpgradedWeapon | StepArgument::BuyMaterials | StepArgument::SellMaterials | StepArgument::SellGuide | StepArgument::SellFact | StepArgument::BuyTargetItem | StepArgument::SellCatch | StepArgument::SellWares),
        Some(Resolver::Make) => matches!(argument, StepArgument::Practice | StepArgument::Temper),
        Some(Resolver::Tell) => matches!(argument, StepArgument::OwnOccupation | StepArgument::RaidMeeting),
        Some(Resolver::Buy) => matches!(argument, StepArgument::Page | StepArgument::Remedy | StepArgument::Material | StepArgument::Weapon | StepArgument::Armor | StepArgument::CraftSupplies),
        Some(Resolver::NpcService) => matches!(argument, StepArgument::Upgrade | StepArgument::Repair),
        _ => false,
    }
}

pub const REQUIRES: &[&str] = &[];
pub const RESOLVERS: &[&str] = Resolver::NAMES;
pub const TRUTHS: &[&str] = Truth::NAMES;
pub const VIEW_SELECTORS: &[&str] = &[
    Selector::Friend.name(),
    Selector::ImpressionSubject.name(),
    Selector::KnownBuyer.name(),
    Selector::KnownRaidOrganizer.name(),
    Selector::KnownSmith.name(),
    Selector::NearbyPlayer.name(),
];
pub const VIEW_PREDICATES: &[&str] = &[
    Predicate::Bold.name(),
    Predicate::CanRecruitRaid.name(),
    Predicate::HasMaterials.name(),
    Predicate::KnowsBoss.name(),
    Predicate::KnowsValuableFact.name(),
    Predicate::Loyal.name(),
    Predicate::NeedsEscort.name(),
    Predicate::NeedsMaterial.name(),
    Predicate::NeedsParty.name(),
    Predicate::NeedsUpgrade.name(),
    Predicate::OccupationBroker.name(),
    Predicate::OccupationFrontliner.name(),
    Predicate::OccupationSmith.name(),
    Predicate::SafeTown.name(),
    Predicate::Trustworthy.name(),
];
/// How a role's `require` asks that the actor hold an impression of its candidate: this, then the impression's name.
pub const IMPRESSION_PREDICATE: &str = "impression:";
/// The impression a `require` asks the actor to hold of a role's candidate, if that is what it asks.
pub fn impression_predicate(name: &str) -> Option<&str> { name.strip_prefix(IMPRESSION_PREDICATE).filter(|impression| !impression.is_empty()) }
pub fn view_predicate(name: &str) -> bool { VIEW_PREDICATES.binary_search(&name).is_ok() || impression_predicate(name).is_some() }
pub fn view_selector(name: &str) -> bool { VIEW_SELECTORS.binary_search(&name).is_ok() }

pub fn contains(category: &str, name: &str) -> bool {
    let list = match category {
        "input" => INPUTS,
        "selector" => return SELECTORS.binary_search(&name).is_ok() || view_selector(name),
        "condition" => CONDITIONS,
        "require" => REQUIRES,
        "resolver" => RESOLVERS,
        "truth" => TRUTHS,
        "predicate" => return view_predicate(name),
        _ => return false,
    };
    list.binary_search(&name).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registries_are_sorted_and_unique() {
        for list in [INPUTS, SELECTORS, CONDITIONS, METHOD_OPERATORS, REQUIRES, RESOLVERS, TRUTHS, VIEW_SELECTORS, VIEW_PREDICATES] {
            assert!(list.windows(2).all(|pair| pair[0] < pair[1]), "unsorted registry: {list:?}");
        }
    }

    #[test]
    fn a_predicate_is_one_that_reads_the_actors_view() {
        // What is recognised in the chronicle is a pattern of the story pack, and no predicate at all.
        assert!(!contains("predicate", "specialist-smith"));
        assert!(view_predicate("knows-boss"));
        // That the actor holds an impression of a candidate reads the actor's own view too.
        assert!(view_predicate("impression:borne-out") && impression_predicate("impression:borne-out") == Some("borne-out"));
        assert!(!view_predicate("impression:") && !view_predicate("impressions") && view_selector("impression-subject"));
        assert!(!contains("resolver", "misspelled-resolver"));
    }
}

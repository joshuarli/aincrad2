//! Conditions shared by compiled rules and persistent intentions.

use serde::{Deserialize, Serialize};

/// A registered completion or stopping rule. The authored spelling is preserved
/// on the wire while persistent intentions retain a bounded value.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Condition {
    BossDefeated,
    CraftUnslotted,
    CreelFull,
    FatigueHigh,
    FriendUnavailable,
    KnowledgeSalesAtLeast,
    KnownLocationsAtLeast,
    LevelAtLeast,
    LocationKnown,
    NoProfitableTrade,
    NoSafeHuntingZone,
    NoUpgradePath,
    NothingSellable,
    Ongoing,
    OwnsTargetItem,
    ProficiencyAtLeast,
    QuestItemsOwned,
    RaidLevelReady,
    SourceExhausted,
    UpgradeMaterialsOwned,
    WalletAtLeast,
    WeaponPlusAtLeast,
    GameBagFull,
}

impl Condition {
    pub const ALL: &'static [Self] = &[
        Self::BossDefeated,
        Self::CraftUnslotted,
        Self::CreelFull,
        Self::FatigueHigh,
        Self::FriendUnavailable,
        Self::GameBagFull,
        Self::KnowledgeSalesAtLeast,
        Self::KnownLocationsAtLeast,
        Self::LevelAtLeast,
        Self::LocationKnown,
        Self::NoProfitableTrade,
        Self::NoSafeHuntingZone,
        Self::NoUpgradePath,
        Self::NothingSellable,
        Self::Ongoing,
        Self::OwnsTargetItem,
        Self::ProficiencyAtLeast,
        Self::QuestItemsOwned,
        Self::RaidLevelReady,
        Self::SourceExhausted,
        Self::UpgradeMaterialsOwned,
        Self::WalletAtLeast,
        Self::WeaponPlusAtLeast,
    ];
    pub const NAMES: &'static [&'static str] = &[
        "boss-defeated",
        "craft-unslotted",
        "creel-full",
        "fatigue-high",
        "friend-unavailable",
        "game-bag-full",
        "knowledge-sales-at-least",
        "known-locations-at-least",
        "level-at-least",
        "location-known",
        "no-profitable-trade",
        "no-safe-hunting-zone",
        "no-upgrade-path",
        "nothing-sellable",
        "ongoing",
        "owns-target-item",
        "proficiency-at-least",
        "quest-items-owned",
        "raid-level-ready",
        "source-exhausted",
        "upgrade-materials-owned",
        "wallet-at-least",
        "weapon-plus-at-least",
    ];
    pub const fn name(self) -> &'static str {
        match self {
            Self::BossDefeated => "boss-defeated",
            Self::CreelFull => "creel-full",
            Self::FatigueHigh => "fatigue-high",
            Self::FriendUnavailable => "friend-unavailable",
            Self::KnowledgeSalesAtLeast => "knowledge-sales-at-least",
            Self::KnownLocationsAtLeast => "known-locations-at-least",
            Self::LevelAtLeast => "level-at-least",
            Self::LocationKnown => "location-known",
            Self::NoProfitableTrade => "no-profitable-trade",
            Self::NoSafeHuntingZone => "no-safe-hunting-zone",
            Self::NoUpgradePath => "no-upgrade-path",
            Self::NothingSellable => "nothing-sellable",
            Self::Ongoing => "ongoing",
            Self::OwnsTargetItem => "owns-target-item",
            Self::ProficiencyAtLeast => "proficiency-at-least",
            Self::QuestItemsOwned => "quest-items-owned",
            Self::RaidLevelReady => "raid-level-ready",
            Self::CraftUnslotted => "craft-unslotted",
            Self::SourceExhausted => "source-exhausted",
            Self::UpgradeMaterialsOwned => "upgrade-materials-owned",
            Self::WalletAtLeast => "wallet-at-least",
            Self::WeaponPlusAtLeast => "weapon-plus-at-least",
            Self::GameBagFull => "game-bag-full",
        }
    }
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "boss-defeated" => Some(Self::BossDefeated),
            "creel-full" => Some(Self::CreelFull),
            "fatigue-high" => Some(Self::FatigueHigh),
            "friend-unavailable" => Some(Self::FriendUnavailable),
            "knowledge-sales-at-least" => Some(Self::KnowledgeSalesAtLeast),
            "known-locations-at-least" => Some(Self::KnownLocationsAtLeast),
            "level-at-least" => Some(Self::LevelAtLeast),
            "location-known" => Some(Self::LocationKnown),
            "no-profitable-trade" => Some(Self::NoProfitableTrade),
            "no-safe-hunting-zone" => Some(Self::NoSafeHuntingZone),
            "no-upgrade-path" => Some(Self::NoUpgradePath),
            "nothing-sellable" => Some(Self::NothingSellable),
            "ongoing" => Some(Self::Ongoing),
            "owns-target-item" => Some(Self::OwnsTargetItem),
            "proficiency-at-least" => Some(Self::ProficiencyAtLeast),
            "quest-items-owned" => Some(Self::QuestItemsOwned),
            "raid-level-ready" => Some(Self::RaidLevelReady),
            "craft-unslotted" => Some(Self::CraftUnslotted),
            "source-exhausted" => Some(Self::SourceExhausted),
            "upgrade-materials-owned" => Some(Self::UpgradeMaterialsOwned),
            "wallet-at-least" => Some(Self::WalletAtLeast),
            "weapon-plus-at-least" => Some(Self::WeaponPlusAtLeast),
            "game-bag-full" => Some(Self::GameBagFull),
            _ => None,
        }
    }
}

impl core::fmt::Display for Condition {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { formatter.write_str(self.name()) }
}

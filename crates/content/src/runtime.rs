//! Pack-local runtime references, resolved and checked before execution.
use a2_base::ids::*;
pub use a2_base::Condition;
use crate::{ChronicleDomain, ChronicleFieldSlot, ChronicleValueType, Content};

macro_rules! names {
    ($kind:ident { $($variant:ident => $name:literal),* $(,)? }) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
        pub enum $kind { $($variant),* }
        impl core::fmt::Display for $kind {
            fn fmt(&self,f:&mut core::fmt::Formatter<'_>)->core::fmt::Result { f.write_str(self.name()) }
        }
        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            pub const NAMES: &'static [&'static str] = &[$($name),*];
            pub const fn name(self) -> &'static str { match self { $(Self::$variant => $name),* } }
            pub fn parse(name: &str) -> Option<Self> { match name { $($name => Some(Self::$variant)),*, _ => None } }
        }
    };
}

/// How a death not owed to a fight is said, in the order a death's cause counts them after every combatant.
pub const DEATHS_OUTSIDE_A_FIGHT: [&str; 4] = ["a trap", "bleeding out", "an infection", "an unknown cause"];

names!(CommitmentName { RaidSignUp => "raid-sign-up" });

names!(FactName {
    GuildAttacked=>"guild-attacked",
    GuildDeed=>"guild-deed",
    Plot => "plot",
    Bounty => "bounty",
    PlayerAttacked => "player-attacked", PlayerKilled => "player-killed",
    // That a boss has fallen: the news of a clear.
    BossFallen => "boss-fallen",
    BossPattern => "boss-pattern",
    BossStrength => "boss-strength",
    BossTurnedBack => "boss-turned-back",
    FishRises => "fish-rises",
    HiddenWater => "hidden-water",
    ChestUnopened => "chest-unopened",
    HiddenRoom => "hidden-room",
    TrapSet => "trap-set",
    KeySource => "key-source",
    LocationExists => "location-exists",
    MarketPrice => "market-price",
    MomentPlace => "moment-place",
    MonsterTechnique => "monster-technique",
    PlayerSkill => "player-skill",
    QuestAvailable => "quest-available",
    RaidMeeting => "raid-meeting",
    RaidMeetingLocation => "raid-meeting-location",
    Reputation => "reputation",
    Deed => "deed", Luck => "luck",
    Route => "route",
    StockPrice => "stock-price",
    VendorPrice => "vendor-price",
    ZoneDanger => "zone-danger",
    ZoneMaterial => "zone-material",
    // Whether what lives in a place poisons.
    ZoneVenom => "zone-venom",
    // Whether eating a thing, as it is, harms: learned by being harmed, or by being told.
    IngredientHarm => "ingredient-harm",
    // Who lives in a named place.
    DwellingHolder => "dwelling-holder",
    // How a town's tavern stands: what its evenings have made of it.
    TavernStanding => "tavern-standing",
    // The guild a town's tavern belongs to.
    TavernGuild => "tavern-guild",
    Vista => "vista",
    // The dish a cook's name is on.
    SignatureDish => "signature-dish",
    // The dish that would taste of home to someone: what a keeper learns of a regular.
    HomeDish => "home-dish",
});

pub use crate::native_chronicles::ChronicleName;

names!(CurveName {
    ArmorPreparationValue => "armor-preparation-value",
    BooleanGate => "boolean-gate",
    ChronicleColMagnitude => "chronicle-col-magnitude",
    ChronicleUpgradeMagnitude => "chronicle-upgrade-magnitude",
    DungeonCautionByCompanions => "dungeon-caution-by-companions",
    FriendshipEligibility => "friendship-eligibility",
    GossipStakeByRelevance => "gossip-stake-by-relevance",
    GossipWorthByPrice => "gossip-worth-by-price",
    Inverse => "inverse",
    Linear => "linear",
    PolicyPotionByBoldness => "policy-potion-by-boldness",
    PolicyRetreatByBoldness => "policy-retreat-by-boldness",
    PolicyShareByGreed => "policy-share-by-greed",
    PolicyTalkBySociability => "policy-talk-by-sociability",
    ProposalCommercialByGreed => "proposal-commercial-by-greed",
    ProposalExchangeSurplus => "proposal-exchange-surplus",
    RaidRosterGathered => "raid-roster-gathered",
    ReadinessMet => "readiness-met",
    ReadinessNeeded => "readiness-needed",
    RiskAcceptance => "risk-acceptance",
    RiskLevelsByBoldness => "risk-levels-by-boldness",
    SlotCost => "slot-cost",
    SpecialistInterest => "specialist-interest",
    TrustFactor => "trust-factor",
    UncertaintyDangerByTravelMinutes => "uncertainty-danger-by-travel-minutes",
    WalletNeed => "wallet-need",
    CraftPracticeByTier => "craft-practice-by-tier",
    CraftTrainingCeilingByTier => "craft-training-ceiling-by-tier",
    LocalAttentionStrangers => "local-attention-strangers",
});

names!(TraitName {
    Evil => "evil", Selfless => "selfless", Vain => "vain", LightFingered => "light-fingered",
    Ambition => "ambition",
    Boldness => "boldness",
    Curiosity => "curiosity",
    Greed => "greed",
    Longing => "longing",
    Loyalty => "loyalty",
    Sociability => "sociability",
});

names!(MemoryName {
    KilledFriend => "killed-friend",
    EncounterDisagreed => "encounter-disagreed",
    Abandoned => "abandoned",
    BossClear => "boss-clear",
    CommitmentBroken => "commitment-broken",
    CommitmentKept => "commitment-kept",
    LastAttackEnvy => "last-attack-envy",
    LootEnvy => "loot-envy",
    MadeMyLimb => "made-my-limb",
    MisinformedMe => "misinformed-me",
    PartyMemberDied => "party-member-died",
    RefusedMyProposal => "refused-my-proposal",
    Saved => "saved",
    Spared => "spared",
    TaughtMe => "taught-me",
    TreatedMe => "treated-me",
    FedMe => "fed-me",
    Regular => "regular",
    // The two sides of a meal at a table: the host's of the guest, and the guest's of the host.
    HostedMeal => "hosted-meal",
    HostedMe => "hosted-me",
    BadMeal => "bad-meal",
});

names!(DriftName {
    Betrayed => "betrayed",
    ClearParticipation => "clear-participation",
    NarrowSurvival => "narrow-survival",
    PartyMemberDied => "party-member-died",
    Saved => "saved",
    WealthLoss => "wealth-loss",
    Bereaved => "bereaved",
    Household => "household",
    Housed => "housed",
});

names!(RelRuleName {
    AdmittedFabrication => "admitted-fabrication",
    KilledFriend => "killed-friend",
    EncounterDisagreed => "encounter-disagreed",
    MomentShared => "moment-shared",
    KeepsakeGiven => "keepsake-given",
    GiftWelcomed => "gift-welcomed",
    GiftSlighted => "gift-slighted",

    Heartened => "heartened",
    Confided=>"confided",
    Abandoned => "abandoned",
    BossClear => "boss-clear",
    CommitmentBroken => "commitment-broken",
    CommitmentKept => "commitment-kept",
    Conversation => "conversation",
    FairTrade => "fair-trade",
    FriendlyFire => "friendly-fire",
    LastAttackEnvy => "last-attack-envy",
    LootEnvy => "loot-envy",
    MadeMyLimb => "made-my-limb",
    MisinformedMe => "misinformed-me",
    PartyHunt => "party-hunt",
    PartyMemberDied => "party-member-died",
    RefusedMyProposal => "refused-my-proposal",
    Saved => "saved",
    Spared => "spared",
    TaughtMe => "taught-me",
    TreatedMe => "treated-me",
    WithdrewInAdvance => "withdrew-in-advance",
    // Living under one roof: what a week of it does, and what wears on it.
    Housemates => "housemates",
    HousemateNoise => "housemate-noise",
    HousemateClutter => "housemate-clutter",
    HousemateDrink => "housemate-drink",
    Outing => "outing",
    Spar => "spar",
    DuelFought => "duel-fought",
    HostedMeal => "hosted-meal",
    FedMe => "fed-me",
    Regular => "regular",
    HostedMe => "hosted-me",
    BadMeal => "bad-meal",
});

names!(GoalName {
    AcquireItem => "acquire-item",
    ClearBoss => "clear-boss",
    Discover => "discover",
    EarnCol => "earn-col",
    KeepCompany => "keep-company",
    LevelUp => "level-up",
    PracticeCraft => "practice-craft",
    SellKnowledge => "sell-knowledge",
    StaySafe => "stay-safe",
    TradeForProfit => "trade-for-profit",
    UpgradeWeapon => "upgrade-weapon",
    WorkTheWater => "work-the-water",
});

names!(SkillName {
    Carpentry => "carpentry",
    Combat => "combat",
    Cooking => "cooking",
    FirstAid => "first-aid",
    Foraging => "foraging",
    Fishing => "fishing",
    Mixing => "mixing",
    Searching => "searching",
    Smithing => "smithing",
    Stalking => "stalking",
    Tailoring => "tailoring",
    Gardening => "gardening",
});

names!(ScaleName {
    ArmorProtection => "armor-protection",
    BeliefAge => "belief-age",
    BeliefConfidence => "belief-confidence",
    FareGrade => "fare-grade",
    Fatigue => "fatigue",
    GearGrade => "gear-grade",
    Habit => "habit",
    HealthBetweenFights => "health-between-fights",
    HomeComfort => "home-comfort",
    Respect => "respect",
    SkillProficiency => "skill-proficiency",
    Stress => "stress",
    SuccessChance => "success-chance",
    TemperamentLevel => "temperament-level",
    Trust => "trust",
    Warmth => "warmth",
});

names!(CareerName {
    Angler => "angler",
    Broker => "broker",
    Frontliner => "frontliner",
    Hunter => "hunter",
    Medic => "medic",
    Merchant => "merchant",
    Scout => "scout",
    Smith => "smith",
    Stalker => "stalker",
    Townie => "townie",
});

names!(VerbName {
    Accuse => "accuse",
    AccuseAffair => "accuse-affair",
    AdmitFabrication => "admit-fabrication",
    AnnounceRaid => "announce-raid",
    AnswerAccusation => "answer-accusation",
    AnswerPosting => "answer-posting",
    Appoint => "appoint",
    AskTurnBack => "ask-turn-back",
    AttackPlayer => "attack-player",
    BattleMove => "battle-move",
    Belt => "belt",
    BuildWork => "build-work",
    Buy => "buy",
    BuyRumour => "buy-rumour",
    BuyStock => "buy-stock",
    CallMeeting => "call-meeting",
    CareForSpouse => "care-for-spouse",
    CastOut => "cast-out",
    ChooseStandard => "choose-standard",
    CloseCounter => "close-counter",
    Collect => "collect",
    Confide => "confide",
    ConsultPool => "consult-pool",
    Consume => "consume",
    CopyGuide => "copy-guide",
    EndApprenticeship => "end-apprenticeship",
    EnterCookOff => "enter-cook-off",
    Equip => "equip",
    Explore => "explore",
    FightBoss => "fight-boss",
    Fish => "fish",
    Forage => "forage",
    ForgiveIncident => "forgive-incident",
    FormSquad => "form-squad",
    FoundBand => "found-band",
    Furnish => "furnish",
    Garden => "garden",
    GiveGift => "give-gift",
    GiveKeepsake => "give-keepsake",
    GivePurse => "give-purse",
    GroupPolicy => "group-policy",
    GroupStow => "group-stow",
    GroupTake => "group-take",
    GuildAttackOrder => "guild-attack-order",
    GuildBounty => "guild-bounty",
    GuildConstitution => "guild-constitution",
    GuildOrder => "guild-order",
    GuildPolicy => "guild-policy",
    GuildSchism => "guild-schism",
    GuildVote => "guild-vote",
    HangOut => "hang-out",
    Hunt => "hunt",
    KeepCounter => "keep-counter",
    KeepTavern => "keep-tavern",
    KeepWake => "keep-wake",
    LeaseHall => "lease-hall",
    LeaveGroup => "leave-group",
    LeaveParty => "leave-party",
    LeaveTavern => "leave-tavern",
    LetGo => "let-go",
    Lift => "lift",
    Light => "light",
    Make => "make",
    MakeSong => "make-song",
    MoveOut => "move-out",
    NameGuildHeir => "name-guild-heir",
    NameHeir => "name-heir",
    NameMoment => "name-moment",
    NpcService => "npc-service",
    OpenCounter => "open-counter",
    Order => "order",
    PayFromPurse => "pay-from-purse",
    Picnic => "picnic",
    Pool => "pool",
    PostBounty => "post-bounty",
    PostMenu => "post-menu",
    PostRumours => "post-rumours",
    Practise => "practise",
    Propose => "propose",
    RaiseGuildLevel => "raise-guild-level",
    Read => "read",
    RegisterGuild => "register-guild",
    Relationship => "relationship",
    Relax => "relax",
    Rent => "rent",
    Repair => "repair",
    Reply => "reply",
    Rest => "rest",
    RestToHeal => "rest-to-heal",
    Rob => "rob",
    RunTab => "run-tab",
    Sell => "sell",
    SellStock => "sell-stock",
    Separate => "separate",
    SetAim => "set-aim",
    SetGuildCombatOrder => "set-guild-combat-order",
    SetPolicy => "set-policy",
    SetRomanticPreference => "set-romantic-preference",
    SetSkillSlot => "set-skill-slot",
    SetStance => "set-stance",
    SetSupportAvailability => "set-support-availability",
    Stalk => "stalk",
    Steal => "steal",
    Stow => "stow",
    Take => "take",
    TakeQuest => "take-quest",
    TavernCredit => "tavern-credit",
    TavernGuild => "tavern-guild",
    Tell => "tell",
    TellAffair => "tell-affair",
    ThrowTreat => "throw-treat",
    Travel => "travel",
    Treat => "treat",
    TurnIn => "turn-in",
    Use => "use",
    Wait => "wait",
    Withdraw => "withdraw",
    WriteGuide => "write-guide",
    Review => "review",
});

names!(Input {
    Affinity => "affinity",
    ArmorDefenseGain => "armor-defense-gain",
    ArmorUpgradeAvailable => "armor-upgrade-available",
    BelievedFrontierDangerMinusRiskTolerance => "believed-frontier-danger-minus-risk-tolerance",
    BelievedTrainingDangerMinusRiskTolerance => "believed-training-danger-minus-risk-tolerance",
    BelievedZoneDanger => "believed-zone-danger",
    BelievedZoneDangerMinusRiskTolerance => "believed-zone-danger-minus-risk-tolerance",
    BossNavigationNeeded => "boss-navigation-needed",
    BossPatternConfidence => "boss-pattern-confidence",
    CanMake => "can-make",
    CanSlot => "can-slot",
    CatchBuyerKnown => "catch-buyer-known",
    CatchForBuyer => "catch-for-buyer",
    CraftMaterialNeeded => "craft-material-needed",
    CraftSuppliesKnown => "craft-supplies-known",
    DaysInCareer => "days-in-career",
    DaysSinceBetrayal => "days-since-betrayal",
    DaysSinceWitnessedDeath => "days-since-witnessed-death",
    Fatigue => "fatigue",
    FishingWaterKnown => "fishing-water-known",
    FormedRaidMember => "formed-raid-member",
    FriendsInOccupation => "friends-in-occupation",
    FrontierInformationGain => "frontier-information-gain",
    GuildRaidResolve => "guild-raid-resolve",
    HasWares => "has-wares",
    HpFraction => "hp-fraction",
    KnownReliability => "known-reliability",
    KnownSmithCount => "known-smith-count",
    KnownZoneInformationGain => "known-zone-information-gain",
    KnowsLocation => "knows-location",
    KnowsNpcSmith => "knows-npc-smith",
    Level => "level",
    MinutesUntilNextObligation => "minutes-until-next-obligation",
    NamedFishWithinReach => "named-fish-within-reach",
    NeedsNewTrainingZone => "needs-new-training-zone",
    NeedsTrainingForFrontier => "needs-training-for-frontier",
    ObligationValue => "obligation-value",
    PartySize => "party-size",
    Proficiency => "proficiency",
    RaidLevelGap => "raid-level-gap",
    RaidLevelReady => "raid-level-ready",
    RaidRosterSeen => "raid-roster-seen",
    RecruitmentFrontierInformationGain => "recruitment-frontier-information-gain",
    SlotSwitchCost => "slot-switch-cost",
    StalkingGroundKnown => "stalking-ground-known",
    StockDearerElsewhere => "stock-dearer-elsewhere",
    Trait => "trait",
    Trust => "trust",
    UnsearchedPlaceKnown => "unsearched-place-known",
    UnsoldValuableFacts => "unsold-valuable-facts",
    UpgradeMaterialDeficit => "upgrade-material-deficit",
    UpgradeMaterialSourceUnavailable => "upgrade-material-source-unavailable",
    Wallet => "wallet",
    WeaponAttackGain => "weapon-attack-gain",
    WeaponDurability => "weapon-durability",
    WeaponPlus => "weapon-plus",
    WeaponSupplyAvailable => "weapon-supply-available",
    WeaponUpgradePossible => "weapon-upgrade-possible",
});

names!(Selector {
    BestHuntingZone => "best-hunting-zone",
    BestKnownMaterialSeller => "best-known-material-seller",
    BestKnownSmith => "best-known-smith",
    BestKnownSmithLocation => "best-known-smith-location",
    BestTrainingZone => "best-training-zone",
    BossFrontier => "boss-frontier",
    BossRoom => "boss-room",
    CatchBuyer => "catch-buyer",
    CatchBuyerLocation => "catch-buyer-location",
    CraftMaterialZone => "craft-material-zone",
    CraftSupplyLocation => "craft-supply-location",
    DearestStockTown => "dearest-stock-town",
    FactBuyers => "fact-buyers",
    FishingWater => "fishing-water",
    Friend => "friend",
    FriendToAccompany => "friend-to-accompany",
    FrontierTarget => "frontier-target",
    GuideContent => "guide-content",
    // The people the person holds an impression of.
    ImpressionSubject => "impression-subject",
    KnownArmorVendorLocation => "known-armor-vendor-location",
    KnownBuyer => "known-buyer",
    KnownNpcSmithLocation => "known-npc-smith-location",
    KnownPageVendorLocation => "known-page-vendor-location",
    KnownRaidOrganizer => "known-raid-organizer",
    KnownSmith => "known-smith",
    KnownWeaponVendorLocation => "known-weapon-vendor-location",
    MatchingTargetItemSeller => "matching-target-item-seller",
    NamedFishWater => "named-fish-water",
    NearbyPlayer => "nearby-player",
    NearestSafeTown => "nearest-safe-town",
    OwnRaidBossRoom => "own-raid-boss-room",
    OwnWeapon => "own-weapon",
    PartyCandidates => "party-candidates",
    PendingCommission => "pending-commission",
    QuestFor => "quest-for",
    QuestMaterialZone => "quest-material-zone",
    RaidMeeting => "raid-meeting",
    SafestHuntingZone => "safest-hunting-zone",
    ServiceCustomers => "service-customers",
    StalkingGround => "stalking-ground",
    Tavern => "tavern",
    TemperingStation => "tempering-station",
    UnsearchedPlace => "unsearched-place",
    UpgradeMaterialZone => "upgrade-material-zone",
    UpgradePriceEstimate => "upgrade-price-estimate",
    UpgradedWeaponSeller => "upgraded-weapon-seller",
    WaresBuyer => "wares-buyer",
    WorkStation => "work-station",
});


names!(StepArgument {
    Armor => "armor",
    BuyMaterials => "buy-materials",
    BuyTargetItem => "buy-target-item",
    BuyUpgradedWeapon => "buy-upgraded-weapon",
    Commission => "commission",
    CraftSupplies => "craft-supplies",
    Exchange => "exchange",
    Friend => "friend",
    Material => "material",
    Meet => "meet",
    OwnOccupation => "own-occupation",
    Page => "page",
    PartyInvite => "party-invite",
    Remedy => "remedy",
    Practice => "practice",
    RaidMeeting => "raid-meeting",
    RaidSignUp => "raid-sign-up",
    Repair => "repair",
    SellCatch => "sell-catch",
    SellFact => "sell-fact",
    SellGuide => "sell-guide",
    SellMaterials => "sell-materials",
    SellWares => "sell-wares",
    Temper => "temper",
    Upgrade => "upgrade",
    Weapon => "weapon",
});

names!(Truth {
    BossFallen => "boss-fallen",
    BossPattern => "boss-pattern",
    BossStrength => "boss-strength",
    ChestUnopened => "chest-unopened",
    DwellingHolder => "dwelling-holder",
    HiddenRoom => "hidden-room",
    IngredientHarm => "ingredient-harm",
    KeySource => "key-source",
    LocationExists => "location-exists",
    MarketPrice => "market-price",
    MomentPlace => "moment-place",
    MonsterTechnique => "monster-technique",
    PlayerSkill => "player-skill",
    QuestAvailable => "quest-available",
    RaidMeeting => "raid-meeting",
    RaidMeetingLocation => "raid-meeting-location",
    Route => "route",
    StockPrice => "stock-price",
    TavernGuild => "tavern-guild",
    TavernStanding => "tavern-standing",
    TrapSet => "trap-set",
    VendorPrice => "vendor-price",
    ZoneDanger => "zone-danger",
    ZoneMaterial => "zone-material",
    ZoneVenom => "zone-venom",
});

names!(Resolver {
    Accuse => "accuse",
    AccuseAffair => "accuse-affair",
    AdmitFabrication => "admit-fabrication",
    AnnounceRaid => "announce-raid",
    AnswerAccusation => "answer-accusation",
    AnswerPosting => "answer-posting",
    Appoint => "appoint",
    AskTurnBack => "ask-turn-back",
    AttackPlayer => "attack-player",
    BattleMove => "battle-move",
    Belt => "belt",
    BuildWork => "build-work",
    Buy => "buy",
    BuyRumour => "buy-rumour",
    BuyStock => "buy-stock",
    CallMeeting => "call-meeting",
    CareForSpouse => "care-for-spouse",
    CastOut => "cast-out",
    ChooseStandard => "choose-standard",
    CloseCounter => "close-counter",
    Collect => "collect",
    Confide => "confide",
    ConsultPool => "consult-pool",
    Consume => "consume",
    CopyGuide => "copy-guide",
    EndApprenticeship => "end-apprenticeship",
    EnterCookOff => "enter-cook-off",
    Equip => "equip",
    Explore => "explore",
    FightBoss => "fight-boss",
    Fish => "fish",
    Forage => "forage",
    ForgiveIncident => "forgive-incident",
    FormSquad => "form-squad",
    FoundBand => "found-band",
    Furnish => "furnish",
    Garden => "garden",
    GiveGift => "give-gift",
    GiveKeepsake => "give-keepsake",
    GivePurse => "give-purse",
    GroupPolicy => "group-policy",
    GroupStow => "group-stow",
    GroupTake => "group-take",
    GuildAttackOrder => "guild-attack-order",
    GuildBounty => "guild-bounty",
    GuildConstitution => "guild-constitution",
    GuildOrder => "guild-order",
    GuildPolicy => "guild-policy",
    GuildSchism => "guild-schism",
    GuildVote => "guild-vote",
    HangOut => "hang-out",
    Hunt => "hunt",
    KeepCounter => "keep-counter",
    KeepTavern => "keep-tavern",
    KeepWake => "keep-wake",
    LeaseHall => "lease-hall",
    LeaveGroup => "leave-group",
    LeaveParty => "leave-party",
    LeaveTavern => "leave-tavern",
    LetGo => "let-go",
    Lift => "lift",
    Light => "light",
    Make => "make",
    MakeSong => "make-song",
    MoveOut => "move-out",
    NameGuildHeir => "name-guild-heir",
    NameHeir => "name-heir",
    NameMoment => "name-moment",
    NpcService => "npc-service",
    OpenCounter => "open-counter",
    Order => "order",
    PayFromPurse => "pay-from-purse",
    Picnic => "picnic",
    Pool => "pool",
    PostBounty => "post-bounty",
    PostMenu => "post-menu",
    PostRumours => "post-rumours",
    Practise => "practise",
    Propose => "propose",
    RaiseGuildLevel => "raise-guild-level",
    Read => "read",
    RegisterGuild => "register-guild",
    Relationship => "relationship",
    Relax => "relax",
    Rent => "rent",
    Repair => "repair",
    Reply => "reply",
    Rest => "rest",
    RestToHeal => "rest-to-heal",
    Review => "review",
    Rob => "rob",
    RunTab => "run-tab",
    Sell => "sell",
    SellStock => "sell-stock",
    Separate => "separate",
    SetAim => "set-aim",
    SetGuildCombatOrder => "set-guild-combat-order",
    SetPolicy => "set-policy",
    SetRomanticPreference => "set-romantic-preference",
    SetSkillSlot => "set-skill-slot",
    SetStance => "set-stance",
    SetSupportAvailability => "set-support-availability",
    Stalk => "stalk",
    Steal => "steal",
    Stow => "stow",
    Take => "take",
    TakeQuest => "take-quest",
    TavernCredit => "tavern-credit",
    TavernGuild => "tavern-guild",
    Tell => "tell",
    TellAffair => "tell-affair",
    ThrowTreat => "throw-treat",
    Travel => "travel",
    Treat => "treat",
    TurnIn => "turn-in",
    Use => "use",
    Wait => "wait",
    Withdraw => "withdraw",
    WriteGuide => "write-guide",
});

names!(Predicate {
    Bold => "bold",
    CanRecruitRaid => "can-recruit-raid",
    HasMaterials => "has-materials",
    KnowsBoss => "knows-boss",
    KnowsValuableFact => "knows-valuable-fact",
    Loyal => "loyal",
    NeedsEscort => "needs-escort",
    NeedsMaterial => "needs-material",
    NeedsParty => "needs-party",
    NeedsUpgrade => "needs-upgrade",
    OccupationBroker => "occupation-broker",
    OccupationFrontliner => "occupation-frontliner",
    OccupationSmith => "occupation-smith",
    SafeTown => "safe-town",
    Trustworthy => "trustworthy",
});

/// Recognition flags preserve authored memory semantics without comparing names
/// while an agent reviews its retained relationships.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MemoryClass { pub broken: bool, pub betrayal: bool, pub witnessed_death: bool, pub refused_my_proposal: bool }
impl MemoryClass {
    pub fn from_name(name: &str) -> Self { Self { broken: name.contains("broken"), betrayal: name.contains("betray"), witnessed_death: name == "party-member-died", refused_my_proposal: name == "refused-my-proposal" } }
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RuntimeStep { pub selector: Option<Selector>, pub argument: Option<StepArgument>, pub until: Option<Condition> }
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RuntimeRole { pub selector: Selector, pub requires: Vec<Predicate>,
    /// The impressions the actor must hold of whoever fills the role.
    pub impressions: Vec<ImpressionId> }
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RuntimeStorylet { pub requires: Vec<Predicate>, pub roles: Vec<RuntimeRole> }
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RuntimeRefs {
    fact_ids: [Option<FactKindId>; FactName::ALL.len()],
    fact_names: Vec<Option<FactName>>,
    /// Every fact whose name the engine knows, by id, in table order: the only ones a place
    /// can teach. A pack's facts are mostly prose the library and the codex read by name.
    named_facts: Vec<(FactKindId, FactName)>,
    chronicle_ids: [Option<ChronicleKindId>; ChronicleName::ALL.len()],
    chronicle_names: Vec<Option<ChronicleName>>,
    curve_ids: [Option<CurveId>; CurveName::ALL.len()],
    trait_kind_ids: [Option<TraitId>; TraitName::ALL.len()],
    /// Sources with a steadiness row retain their authored reduction order;
    /// other sources only contribute zero to that stat.
    trait_steadiness: Vec<bool>,
    condition_steadiness: Vec<bool>,
    /// Definition positions retain first-match lookup while reading live row values.
    /// Unresolved and resolved empty tables remain distinct.
    remedy_positions: Option<Vec<Option<u16>>>,
    /// Static shelf classification retains recipe source order; eligibility stays subjective.
    remedy_recipe_ids: Option<Vec<RecipeId>>,
    /// The crafts those recipes belong to, ascending.
    remedy_craft_ids: Vec<SkillId>,
    /// Skill groups include every recipe in source order; live eligibility is not cached.
    recipes_by_skill: Option<Vec<Vec<RecipeId>>>,
    /// Of `recipes_by_skill`, what no book teaches, so that whoever has the skill may follow it.
    trade_by_skill: Option<Vec<Vec<RecipeId>>>,
    /// Of `recipes_by_skill`, what a book teaches and is not bespoke, by how hard it is.
    taught_by_difficulty: Option<Vec<Vec<(u16, RecipeId)>>>,
    /// Every book contributes to recipe membership, regardless of availability or retirement.
    book_recipe_ids: Option<Vec<RecipeId>>,
    /// The first dish definition of each item, by item, so that asking whether something is a dish costs one step.
    dish_positions: Option<Vec<Option<u16>>>,
    /// The recipe that mixes each drink to order, by item, in recipe order: the first one the
    /// pack has, which is what a scan for it would find.
    mixed_to_order: Option<Vec<Option<RecipeId>>>,
    /// How many items the mixed-to-order table was resolved against.
    mixed_to_order_table: usize,
    /// The first hazard of each item, by item, so that asking whether something is safe raw costs one step.
    hazard_positions: Option<Vec<Option<u16>>>,
    double_positions: Option<Vec<Option<u16>>>,
    /// Where each item's material definition stands in the material table, by item, so that
    /// asking whether something is bulk costs one step.
    material_positions: Option<Vec<Option<u16>>>,
    /// The steadiness the nerve levels' own effects add, summed over the set of levels a person
    /// has crossed, by the bitmask of those levels.
    nerve_strain: Option<Vec<(i64,i64)>>,
    /// Which preparation steps each recipe performs, by recipe, as a bit of the preparation's index.
    recipe_steps: Option<Vec<u8>>,
    /// The items that have a poisonous look-alike, by item: a find's double a person may mistake for it.
    poisonous_lookalikes: Option<Vec<bool>>,
    /// By item, whether it is got from the country and not made: `Content::gathered`.
    gathered: Option<Vec<bool>>,
    /// The ingredient rows of each food group, by group, in source order: what a recipe asking
    /// for any of a group may draw on.
    ingredients_by_group: Option<Vec<Vec<a2_base::ids::ItemKindId>>>,
    /// How many ingredient rows the food-group index was resolved against.
    ingredient_table: usize,
    /// The waters whose lines take each bait, by bait item: each water once, with the least
    /// proficiency any of its lines on that bait asks, in water order.
    waters_by_bait: Option<Vec<Vec<(a2_base::ids::WaterId,u16)>>>,
    /// How many waters the bait index was resolved against.
    bait_table: usize,
    /// The waters and the game of each place, by place, ascending, as resolved against
    /// `place_tables` places, waters and game.
    waters_by_place: Option<Vec<Vec<a2_base::ids::WaterId>>>,
    game_by_place: Option<Vec<Vec<a2_base::ids::GameId>>>,
    quests_by_place: Option<Vec<Vec<a2_base::ids::QuestId>>>,
    errands_by_place: Option<Vec<Vec<a2_base::ids::ErrandId>>>,
    place_tables: (usize,usize,usize,usize,usize),
    /// The first book teaching each recipe, by recipe, and the first book of each item
    /// kind, by item, as resolved against `book_table_books` books. Retired books count:
    /// the tables answer what a scan of every book would.
    book_teaching: Option<Vec<Option<u16>>>,
    book_items: Option<Vec<Option<u16>>>,
    book_table_books: usize,
    /// The food group each item kind counts as when a recipe asks for any of one, by item,
    /// as resolved against `food_table` ingredient and fish rows.
    food_groups: Option<Vec<Option<crate::FoodGroup>>>,
    food_table: (usize, usize),
    /// The first recipe that tempers a weapon to each plus, by plus, as resolved against
    /// `tempering_recipes` recipes.
    temperings: Option<Vec<Option<u16>>>,
    tempering_recipes: usize,
    /// The cooking recipes that make a plain meal eaten at the sitting it was cooked for, in source
    /// order: what the price of cooking one's own meal is the cheapest of. Static pack facts, so
    /// worked out once instead of at every deliberation.
    plain_cooking_recipes: Option<Vec<RecipeId>>,
    /// The cooking recipes that are plain fare, in source order: what someone with no cooking
    /// craft slotted may still cook, which is a dozen of the pack's hundreds of recipes.
    plain_fare_recipes: Option<Vec<RecipeId>>,
    plain_fare: Option<Vec<bool>>,
    /// The cheapest dish any shop in the pack sells, and the cheapest bunk at a safe place: what a
    /// meal and a bed cost someone standing where neither is sold.
    cheapest_pack_meal: Option<u32>,
    cheapest_safe_bunk: u32,
    memory_ids: [Option<MemoryKindId>; MemoryName::ALL.len()],
    memory_names: Vec<Option<MemoryName>>,
    drift_ids: [Option<DriftRuleId>; DriftName::ALL.len()],
    rel_rule_ids: [Option<RelRuleId>; RelRuleName::ALL.len()],
    goal_ids: [Option<GoalKindId>; GoalName::ALL.len()],
    goal_names: Vec<Option<GoalName>>,
    skill_ids: [Option<SkillId>; SkillName::ALL.len()],
    career_ids: [Option<CareerId>; CareerName::ALL.len()],
    career_names: Vec<Option<CareerName>>,
    verb_ids: [Option<VerbId>; VerbName::ALL.len()],
    verb_names: Vec<Option<VerbName>>,
    commitment_ids: [Option<usize>; CommitmentName::ALL.len()],
    scale_ids: [Option<ScaleId>; ScaleName::ALL.len()],
    rel_memories: Vec<Option<MemoryKindId>>,
    memory_classes: Vec<MemoryClass>,
    inputs: Vec<Input>,
    completes: Vec<Condition>,
    abandons: Vec<Vec<Condition>>,
    steps: Vec<Vec<RuntimeStep>>,
    truths: Vec<Option<Truth>>,
    storylets: Vec<RuntimeStorylet>,
    /// The floor each place was written under, by place; 0 for a place of no floor.
    location_floors: Vec<u8>,
    /// The highest level any field of each floor asks, by floor number, as resolved against
    /// `fields_table` places.
    fields_top: Option<Vec<u16>>,
    fields_table: usize,
    /// Each floor's hub, by floor number: its first safe authored place.
    floor_hubs: Option<Vec<Option<a2_base::ids::LocationId>>>,
    /// The ways touching each place, by place, in the pack's order: both ends of each way.
    edges_at: Option<Vec<Vec<a2_base::ids::EdgeId>>>,
    /// How many ways the adjacency was resolved against.
    edge_table: usize,
    /// The dwellings standing at each place, by place, in the pack's order.
    dwellings_at: Option<Vec<Vec<a2_base::ids::DwellingId>>>,
    /// How many dwellings the index was resolved against.
    dwelling_table: usize,
    /// The shops standing at each place, by place, in the pack's order.
    vendors_at: Option<Vec<Vec<a2_base::ids::VendorId>>>,
    /// How many shops the index was resolved against.
    vendor_table: usize,
    /// The bosses in the order a front meets them: by the floor they stand on, one that
    /// bars a way before the one whose fall completes the floor, then by id.
    boss_order: Vec<BossId>,
}
impl Default for RuntimeRefs {
    fn default() -> Self { Self {
        fact_ids: [None; FactName::ALL.len()], fact_names: Vec::new(), named_facts: Vec::new(),
        chronicle_ids: [None; ChronicleName::ALL.len()], chronicle_names: Vec::new(),
        curve_ids: [None; CurveName::ALL.len()],
        trait_kind_ids: [None; TraitName::ALL.len()],
        trait_steadiness: Vec::new(), condition_steadiness: Vec::new(),
        remedy_positions: None, remedy_recipe_ids: None, remedy_craft_ids: Vec::new(),
        recipes_by_skill: None, trade_by_skill: None, taught_by_difficulty: None, book_recipe_ids: None, dish_positions: None, mixed_to_order: None, mixed_to_order_table: 0, hazard_positions: None, double_positions: None, material_positions: None, nerve_strain: None, recipe_steps: None, poisonous_lookalikes: None, gathered: None, ingredients_by_group: None, ingredient_table: 0, waters_by_bait: None, bait_table: 0, waters_by_place: None, game_by_place: None, quests_by_place: None, errands_by_place: None, place_tables: (0,0,0,0,0), plain_cooking_recipes: None, plain_fare_recipes: None, plain_fare: None, cheapest_pack_meal: None, cheapest_safe_bunk: 0,
        book_teaching: None, book_items: None, book_table_books: 0, food_groups: None, food_table: (0, 0), temperings: None, tempering_recipes: 0,
        memory_ids: [None; MemoryName::ALL.len()], memory_names: Vec::new(),
        drift_ids: [None; DriftName::ALL.len()],
        rel_rule_ids: [None; RelRuleName::ALL.len()],
        goal_ids: [None; GoalName::ALL.len()], goal_names: Vec::new(),
        skill_ids: [None; SkillName::ALL.len()],
        career_ids: [None; CareerName::ALL.len()], career_names: Vec::new(),
        verb_ids: [None; VerbName::ALL.len()], verb_names: Vec::new(),
        commitment_ids: [None; CommitmentName::ALL.len()], scale_ids: [None; ScaleName::ALL.len()], rel_memories: Vec::new(), memory_classes: Vec::new(),
        inputs: Vec::new(), completes: Vec::new(), abandons: Vec::new(), steps: Vec::new(), truths: Vec::new(), storylets: Vec::new(), location_floors: Vec::new(), fields_top: None, fields_table: 0, floor_hubs: None, edges_at: None, edge_table: 0, dwellings_at: None, dwelling_table: 0, vendors_at: None, vendor_table: 0, boss_order: Vec::new(),
    } }
}
/// Why one recorded event is a cause of another. It is not stored: it is read from the kinds of the two events
/// and from how the later one names the earlier.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum CauseRole {
    /// The cause is the adoption of the plan the effect's decider was acting on.
    Plan,
    /// The cause carries a promise the effect names.
    Promise,
    /// The cause is the taking in of something that was then acted on.
    Learned,
    /// Anything else the resolver that recorded the effect named.
    Recorded,
}
impl CauseRole {
    pub const fn name(self) -> &'static str { match self { Self::Plan => "plan", Self::Promise => "promise", Self::Learned => "learned", Self::Recorded => "recorded" } }
}
/// The kinds that record a person taking something in. A new kind of learning is added here and nowhere else.
const LEARNING_KINDS: [ChronicleName; 2] = [ChronicleName::FactLearned, ChronicleName::IncidentLearned];

impl ChronicleName {
    /// For a kind that records a claim and not the act claimed, the roles of whoever holds it and
    /// whoever said so. Its sentence must say them: told without them, a claim reads as the act.
    pub const fn claim_speakers(self) -> &'static [&'static str] { match self { Self::IncidentLearned => &["holder", "teller"], _ => &[] } }
}

impl RuntimeRefs {
    pub fn heap_bytes(&self) -> u64 {
        let backing = |capacity:usize, size:usize| u64::try_from(capacity).expect("capacity fits") * u64::try_from(size).expect("element size fits");
        let mut bytes = 0;
        bytes += backing(self.fact_names.capacity(), core::mem::size_of::<Option<FactName>>());
        bytes += backing(self.named_facts.capacity(), core::mem::size_of::<(FactKindId, FactName)>());
        bytes += backing(self.chronicle_names.capacity(), core::mem::size_of::<Option<ChronicleName>>());
        bytes += backing(self.memory_names.capacity(), core::mem::size_of::<Option<MemoryName>>());
        bytes += backing(self.goal_names.capacity(), core::mem::size_of::<Option<GoalName>>());
        bytes += backing(self.career_names.capacity(), core::mem::size_of::<Option<CareerName>>());
        bytes += backing(self.verb_names.capacity(), core::mem::size_of::<Option<VerbName>>());
        bytes += backing(self.inputs.capacity(), core::mem::size_of::<Input>());
        bytes += backing(self.completes.capacity(), core::mem::size_of::<Condition>());
        bytes += backing(self.abandons.capacity(), core::mem::size_of::<Vec<Condition>>());
        bytes += backing(self.steps.capacity(), core::mem::size_of::<Vec<RuntimeStep>>());
        bytes += backing(self.truths.capacity(), core::mem::size_of::<Option<Truth>>());
        bytes += backing(self.storylets.capacity(), core::mem::size_of::<RuntimeStorylet>());
        if let Some(tops)=&self.fields_top {bytes += backing(tops.capacity(), core::mem::size_of::<u16>());}
        bytes += backing(self.location_floors.capacity(), 1) + backing(self.boss_order.capacity(), core::mem::size_of::<BossId>());
        if let Some(hubs)=&self.floor_hubs {bytes += backing(hubs.capacity(), core::mem::size_of::<Option<LocationId>>());}
        if let Some(ways)=&self.edges_at {
            bytes += backing(ways.capacity(), core::mem::size_of::<Vec<a2_base::ids::EdgeId>>());
            for ids in ways {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::EdgeId>());}
        }
        if let Some(places)=&self.dwellings_at {
            bytes += backing(places.capacity(), core::mem::size_of::<Vec<a2_base::ids::DwellingId>>());
            for ids in places {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::DwellingId>());}
        }
        if let Some(places)=&self.vendors_at {
            bytes += backing(places.capacity(), core::mem::size_of::<Vec<a2_base::ids::VendorId>>());
            for ids in places {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::VendorId>());}
        }
        bytes += backing(self.memory_classes.capacity(), core::mem::size_of::<MemoryClass>());
        bytes += backing(self.rel_memories.capacity(), core::mem::size_of::<Option<MemoryKindId>>());
        bytes += backing(self.trait_steadiness.capacity(), core::mem::size_of::<bool>());
        bytes += backing(self.condition_steadiness.capacity(), core::mem::size_of::<bool>());
        if let Some(values)=&self.remedy_positions { bytes += backing(values.capacity(), core::mem::size_of::<Option<u16>>()); }
        bytes += backing(self.remedy_craft_ids.capacity(), core::mem::size_of::<SkillId>());
        if let Some(values)=&self.remedy_recipe_ids { bytes += backing(values.capacity(), core::mem::size_of::<RecipeId>()); }
        if let Some(groups)=&self.recipes_by_skill {
            bytes += backing(groups.capacity(), core::mem::size_of::<Vec<RecipeId>>());
            for ids in groups {bytes += backing(ids.capacity(), core::mem::size_of::<RecipeId>());}
        }
        if let Some(groups)=&self.trade_by_skill {
            bytes += backing(groups.capacity(), core::mem::size_of::<Vec<RecipeId>>());
            for ids in groups {bytes += backing(ids.capacity(), core::mem::size_of::<RecipeId>());}
        }
        if let Some(groups)=&self.taught_by_difficulty {
            bytes += backing(groups.capacity(), core::mem::size_of::<Vec<(u16, RecipeId)>>());
            for ids in groups {bytes += backing(ids.capacity(), core::mem::size_of::<(u16, RecipeId)>());}
        }
        if let Some(ids)=&self.book_recipe_ids {bytes += backing(ids.capacity(), core::mem::size_of::<RecipeId>());}
        if let Some(positions)=&self.dish_positions {bytes += backing(positions.capacity(), core::mem::size_of::<Option<u16>>());}
        if let Some(mixed)=&self.mixed_to_order {bytes += backing(mixed.capacity(), core::mem::size_of::<Option<RecipeId>>());}
        if let Some(positions)=&self.hazard_positions {bytes += backing(positions.capacity(), core::mem::size_of::<Option<u16>>());}
        if let Some(positions)=&self.double_positions {bytes += backing(positions.capacity(), core::mem::size_of::<Option<u16>>());}
        if let Some(positions)=&self.material_positions {bytes += backing(positions.capacity(), core::mem::size_of::<Option<u16>>());}
        if let Some(strain)=&self.nerve_strain {bytes += backing(strain.capacity(), core::mem::size_of::<(i64,i64)>());}
        if let Some(steps)=&self.recipe_steps {bytes += backing(steps.capacity(), core::mem::size_of::<u8>());}
        for items in [&self.poisonous_lookalikes,&self.gathered].into_iter().flatten() {bytes += backing(items.capacity(), core::mem::size_of::<bool>());}
        if let Some(groups)=&self.ingredients_by_group {
            bytes += backing(groups.capacity(), core::mem::size_of::<Vec<a2_base::ids::ItemKindId>>());
            for ids in groups {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::ItemKindId>());}
        }
        if let Some(places)=&self.waters_by_place {
            bytes += backing(places.capacity(), core::mem::size_of::<Vec<a2_base::ids::WaterId>>());
            for ids in places {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::WaterId>());}
        }
        if let Some(places)=&self.errands_by_place {
            bytes += backing(places.capacity(), core::mem::size_of::<Vec<a2_base::ids::ErrandId>>());
            for ids in places {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::ErrandId>());}
        }
        if let Some(places)=&self.quests_by_place {
            bytes += backing(places.capacity(), core::mem::size_of::<Vec<a2_base::ids::QuestId>>());
            for ids in places {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::QuestId>());}
        }
        if let Some(places)=&self.game_by_place {
            bytes += backing(places.capacity(), core::mem::size_of::<Vec<a2_base::ids::GameId>>());
            for ids in places {bytes += backing(ids.capacity(), core::mem::size_of::<a2_base::ids::GameId>());}
        }
        if let Some(baits)=&self.waters_by_bait {
            bytes += backing(baits.capacity(), core::mem::size_of::<Vec<(a2_base::ids::WaterId,u16)>>());
            for waters in baits {bytes += backing(waters.capacity(), core::mem::size_of::<(a2_base::ids::WaterId,u16)>());}
        }
        for positions in [&self.book_teaching, &self.book_items, &self.temperings].into_iter().flatten() {bytes += backing(positions.capacity(), core::mem::size_of::<Option<u16>>());}
        if let Some(groups)=&self.food_groups {bytes += backing(groups.capacity(), core::mem::size_of::<Option<crate::FoodGroup>>());}
        if let Some(ids)=&self.plain_cooking_recipes {bytes += backing(ids.capacity(), core::mem::size_of::<RecipeId>());}
        if let Some(ids)=&self.plain_fare_recipes {bytes += backing(ids.capacity(), core::mem::size_of::<RecipeId>());}
        if let Some(flags)=&self.plain_fare {bytes += backing(flags.capacity(), core::mem::size_of::<bool>());}
        for values in &self.abandons { bytes += backing(values.capacity(), core::mem::size_of::<Condition>()); }
        for values in &self.steps { bytes += backing(values.capacity(), core::mem::size_of::<RuntimeStep>()); }
        for storylet in &self.storylets {
            bytes += backing(storylet.requires.capacity(), core::mem::size_of::<Predicate>());
            bytes += backing(storylet.roles.capacity(), core::mem::size_of::<RuntimeRole>());
            for role in &storylet.roles { bytes += backing(role.requires.capacity(), core::mem::size_of::<Predicate>()) + backing(role.impressions.capacity(), core::mem::size_of::<ImpressionId>()); }
        }
        bytes
    }
    #[inline]
    pub fn fact(&self, name: FactName) -> Option<FactKindId> { self.fact_ids[name as usize] }
    pub fn fact_name(&self, id: FactKindId) -> Option<FactName> { self.fact_names.get(id.index()).copied().flatten() }
    /// Every fact the engine knows by name, by id, in table order: what a place can teach.
    #[inline]
    pub fn named_facts(&self) -> &[(FactKindId, FactName)] { &self.named_facts }
    pub fn chronicle(&self, name: ChronicleName) -> Option<ChronicleKindId> { self.chronicle_ids[name as usize] }
    pub fn chronicle_name(&self, id: ChronicleKindId) -> Option<ChronicleName> { self.chronicle_names.get(id.index()).copied().flatten() }
    pub fn curve(&self, name: CurveName) -> Option<CurveId> { self.curve_ids[name as usize] }
    pub fn trait_kind(&self, name: TraitName) -> Option<TraitId> { self.trait_kind_ids[name as usize] }
    #[inline]
    pub fn trait_modifies_steadiness(&self,id:TraitId)->bool {self.trait_steadiness[id.index()]}
    #[inline]
    pub fn condition_modifies_steadiness(&self,id:ConditionId)->bool {self.condition_steadiness[id.index()]}
    /// Only resolved shared packs can answer indexed shelf queries.
    #[inline]
    pub fn remedy_index(&self,item:ItemKindId)->Option<usize> {
        self.remedy_positions.as_ref().expect("resolve content runtime before querying remedies").get(item.index()).copied().flatten().map(usize::from)
    }
    /// Every item-output recipe for a remedy, including retired definitions, in source order.
    pub fn remedy_recipes(&self)->&[RecipeId] {
        self.remedy_recipe_ids.as_deref().expect("resolve content runtime before querying shelf recipes")
    }
    /// The crafts of [`Self::remedy_recipes`], ascending.
    pub fn remedy_crafts(&self)->&[SkillId] {&self.remedy_craft_ids}
    /// A resolved skill's recipes retain all bespoke and retired rows for live filtering.
    #[inline]
    pub fn recipes_for_skill(&self,skill:SkillId)->&[RecipeId] {
        self.recipes_by_skill.as_ref().expect("resolve content runtime before querying craft recipes").get(skill.index()).expect("recipe skill must be in the resolved skill table")
    }
    /// Those of `recipes_for_skill` that no book teaches, ascending.
    #[inline]
    pub fn trade_recipes_for_skill(&self,skill:SkillId)->&[RecipeId] {
        self.trade_by_skill.as_ref().expect("resolve content runtime before querying trade recipes").get(skill.index()).expect("recipe skill must be in the resolved skill table")
    }
    /// Those of `recipes_for_skill` that a book teaches and that are not bespoke, with how hard each is, the easiest first.
    #[inline]
    pub fn taught_recipes_by_difficulty(&self,skill:SkillId)->&[(u16,RecipeId)] {
        self.taught_by_difficulty.as_ref().expect("resolve content runtime before querying taught recipes").get(skill.index()).expect("recipe skill must be in the resolved skill table")
    }
    /// Whether a book teaches `recipe`, if the pack has been resolved: `None` when it has not.
    #[inline]
    pub fn taught_by_book(&self,recipe:RecipeId)->Option<bool> {self.book_recipe_ids.as_ref().map(|ids|ids.binary_search(&recipe).is_ok())}
    /// The sorted unique recipes taught by any book in a resolved pack.
    #[inline]
    pub fn book_taught_recipes(&self)->&[RecipeId] {
        self.book_recipe_ids.as_deref().expect("resolve content runtime before querying book-taught recipes")
    }
    /// Where an item's dish definition stands in the dish table, if the pack has been resolved: `None` when it has not.
    #[inline]
    pub fn dish_position(&self, item: ItemKindId) -> Option<Option<usize>> {
        self.dish_positions.as_ref().map(|positions| positions.get(item.index()).copied().flatten().map(usize::from))
    }
    /// The recipe that mixes a drink to order, where the table was resolved against `items`
    /// items: `None` when the table cannot say.
    #[inline]
    pub fn mixed_to_order_recipe(&self, item: ItemKindId, items: usize) -> Option<Option<RecipeId>> {
        let mixed=self.mixed_to_order.as_ref()?;
        (self.mixed_to_order_table==items).then(|| mixed.get(item.index()).copied().flatten())
    }
    /// Whether `recipe` is plain fare, if the pack has been resolved: `None` when it has not.
    #[inline]
    pub fn is_plain_fare(&self,recipe:RecipeId)->Option<bool> {self.plain_fare.as_ref().map(|flags|flags[recipe.index()])}
    /// The cooking recipes of a resolved pack that make a plain meal, in source order.
    #[inline]
    pub fn plain_cooking_recipes(&self) -> &[RecipeId] {
        self.plain_cooking_recipes.as_deref().expect("resolve content runtime before querying plain cooking recipes")
    }
    /// The cooking recipes that are plain fare, in source order: what someone with no cooking
    /// craft slotted may still cook.
    pub fn plain_fare_recipes(&self) -> &[RecipeId] {
        self.plain_fare_recipes.as_deref().expect("resolve content runtime before querying plain fare recipes")
    }
    /// The cheapest dish any shop in the pack sells, if one sells any.
    #[inline]
    pub fn cheapest_pack_meal(&self) -> Option<u32> { self.cheapest_pack_meal }
    /// The cheapest bunk at a safe place of the pack.
    #[inline]
    pub fn cheapest_safe_bunk(&self) -> u32 { self.cheapest_safe_bunk }
    /// How many items the dish table was resolved against.
    #[inline]
    pub fn dish_table_len(&self) -> Option<usize> { self.dish_positions.as_ref().map(Vec::len) }
    /// Where an item's first hazard stands in the hazard table, if the pack was resolved
    /// against `items` items: `None` when the table cannot say.
    #[inline]
    pub fn hazard_position(&self,item:ItemKindId,items:usize)->Option<Option<usize>> {
        let positions=self.hazard_positions.as_ref()?;
        (positions.len()==items).then(|| positions.get(item.index()).copied().flatten().map(usize::from))
    }
    /// Where the first find whose double is this item, or is eaten as this dish, stands in the table of finds,
    /// if the pack was resolved against `items` items: `None` when the table cannot say.
    #[inline]
    pub fn double_position(&self,item:ItemKindId,items:usize)->Option<Option<usize>> {
        let positions=self.double_positions.as_ref()?;
        (positions.len()==items).then(|| positions.get(item.index()).copied().flatten().map(usize::from))
    }
    /// Where an item's first material definition stands in the material table, if the pack
    /// was resolved against `items` items: `None` when the table cannot say.
    #[inline]
    pub fn material_position(&self,item:ItemKindId,items:usize)->Option<Option<usize>> {
        let positions=self.material_positions.as_ref()?;
        (positions.len()==items).then(|| positions.get(item.index()).copied().flatten().map(usize::from))
    }
    /// The steadiness the nerve levels' own effects add over the levels set in `met`, if the
    /// table was resolved against `levels` levels: `None` when the table cannot say.
    #[inline]
    pub fn nerve_strain(&self,met:u32,levels:usize)->Option<(i64,i64)> {
        let strain=self.nerve_strain.as_ref()?;
        (strain.len()==levels).then(|| strain.get(met as usize).copied()).flatten()
    }
    /// Whether `recipe` performs `step`, if the pack was resolved against `recipes` recipes:
    /// `None` when the table cannot say.
    #[inline]
    pub fn recipe_performs(&self,recipe:RecipeId,step:crate::Preparation,recipes:usize)->Option<bool> {
        let steps=self.recipe_steps.as_ref()?;
        (steps.len()==recipes).then(|| steps.get(recipe.index()).is_some_and(|mask|mask&(1<<(step as usize))!=0))
    }
    /// Whether `item` has a poisonous look-alike, if the pack was resolved against `items`
    /// items: `None` when the table cannot say.
    #[inline]
    pub fn poisonous_lookalike(&self,item:ItemKindId,items:usize)->Option<bool> {
        let flags=self.poisonous_lookalikes.as_ref()?;
        (flags.len()==items).then(|| flags.get(item.index()).copied().unwrap_or(false))
    }
    /// Whether `item` is gathered, if the pack was resolved against `items` items: `None` when the table cannot say.
    #[inline]
    pub fn gathered(&self,item:ItemKindId,items:usize)->Option<bool> {
        let flags=self.gathered.as_ref()?;
        (flags.len()==items).then(|| flags.get(item.index()).copied()).flatten()
    }
    /// The ingredient rows of a food group in a resolved pack, in source order: `None` when
    /// the pack has not been resolved.
    #[inline]
    pub fn ingredients_of_group(&self,group:crate::FoodGroup,ingredients:usize)->Option<&[ItemKindId]> {
        let groups=self.ingredients_by_group.as_ref()?;
        (self.ingredient_table==ingredients).then(||groups.get(group as usize).map_or(&[][..],Vec::as_slice))
    }
    /// The waters at `place`, ascending: `None` unless the pack was resolved against these
    /// tables' sizes.
    #[inline]
    pub fn waters_at(&self,place:a2_base::ids::LocationId,tables:(usize,usize,usize,usize,usize))->Option<&[a2_base::ids::WaterId]> {
        let places=self.waters_by_place.as_ref()?;
        (self.place_tables==tables).then(||places.get(place.index()).map_or(&[][..],Vec::as_slice))
    }
    /// The game at `place`, ascending: `None` unless the pack was resolved against these
    /// tables' sizes.
    #[inline]
    pub fn game_at(&self,place:a2_base::ids::LocationId,tables:(usize,usize,usize,usize,usize))->Option<&[a2_base::ids::GameId]> {
        let places=self.game_by_place.as_ref()?;
        (self.place_tables==tables).then(||places.get(place.index()).map_or(&[][..],Vec::as_slice))
    }
    /// The errands given at `place`, ascending: `None` unless the pack was resolved against
    /// these tables' sizes.
    #[inline]
    pub fn errands_at(&self,place:a2_base::ids::LocationId,tables:(usize,usize,usize,usize,usize))->Option<&[a2_base::ids::ErrandId]> {
        let places=self.errands_by_place.as_ref()?;
        (self.place_tables==tables).then(||places.get(place.index()).map_or(&[][..],Vec::as_slice))
    }
    /// The quests given at `place`, ascending: `None` unless the pack was resolved against
    /// these tables' sizes.
    #[inline]
    pub fn quests_at(&self,place:a2_base::ids::LocationId,tables:(usize,usize,usize,usize,usize))->Option<&[a2_base::ids::QuestId]> {
        let places=self.quests_by_place.as_ref()?;
        (self.place_tables==tables).then(||places.get(place.index()).map_or(&[][..],Vec::as_slice))
    }
    /// The waters with a line taking `bait`, each with the least proficiency such a line asks,
    /// in water order: `None` when the pack has not been resolved against `waters` waters.
    #[inline]
    pub fn waters_taking_bait(&self,bait:ItemKindId,waters:usize)->Option<&[(a2_base::ids::WaterId,u16)]> {
        let baits=self.waters_by_bait.as_ref()?;
        (self.bait_table==waters).then(||baits.get(bait.index()).map_or(&[][..],Vec::as_slice))
    }
    /// Where the first book teaching `recipe` stands, if the book tables were resolved
    /// against `books` books and reach the recipe: `None` when they cannot say.
    #[inline]
    pub fn book_teaching(&self, recipe: RecipeId, books: usize) -> Option<Option<usize>> {
        if self.book_table_books != books { return None; }
        self.book_teaching.as_ref()?.get(recipe.index()).map(|at| at.map(usize::from))
    }
    /// Where the first book of an item kind stands, as `book_teaching` answers.
    #[inline]
    pub fn book_of_item(&self, item: ItemKindId, books: usize) -> Option<Option<usize>> {
        if self.book_table_books != books { return None; }
        self.book_items.as_ref()?.get(item.index()).map(|at| at.map(usize::from))
    }
    /// The food group of an item kind, if the table was resolved against `ingredients`
    /// ingredient rows and `fish` fish rows and reaches the item: `None` when it cannot say.
    #[inline]
    pub fn food_group_of(&self, item: ItemKindId, ingredients: usize, fish: usize) -> Option<Option<crate::FoodGroup>> {
        if self.food_table != (ingredients, fish) { return None; }
        self.food_groups.as_ref()?.get(item.index()).copied()
    }
    /// Where the first recipe tempering to `plus` stands, if the table was resolved against
    /// `recipes` recipes: `None` when it cannot say.
    #[inline]
    pub fn tempering_at(&self, plus: u8, recipes: usize) -> Option<Option<usize>> {
        if self.tempering_recipes != recipes { return None; }
        self.temperings.as_ref().map(|at| at[usize::from(plus)].map(usize::from))
    }
    pub fn memory(&self, name: MemoryName) -> Option<MemoryKindId> { self.memory_ids[name as usize] }
    pub fn memory_name(&self, id: MemoryKindId) -> Option<MemoryName> { self.memory_names.get(id.index()).copied().flatten() }
    pub fn drift(&self, name: DriftName) -> Option<DriftRuleId> { self.drift_ids[name as usize] }
    pub fn rel_rule(&self, name: RelRuleName) -> Option<RelRuleId> { self.rel_rule_ids[name as usize] }
    pub fn goal(&self, name: GoalName) -> Option<GoalKindId> { self.goal_ids[name as usize] }
    pub fn goal_name(&self, id: GoalKindId) -> Option<GoalName> { self.goal_names.get(id.index()).copied().flatten() }
    pub fn skill(&self, name: SkillName) -> Option<SkillId> { self.skill_ids[name as usize] }
    pub fn career(&self, name: CareerName) -> Option<CareerId> { self.career_ids[name as usize] }
    pub fn career_name(&self, id: CareerId) -> Option<CareerName> { self.career_names.get(id.index()).copied().flatten() }
    pub fn verb(&self, name: VerbName) -> Option<VerbId> { self.verb_ids[name as usize] }
    pub fn verb_name(&self, id: VerbId) -> Option<VerbName> { self.verb_names.get(id.index()).copied().flatten() }
    pub fn commitment(&self,name:CommitmentName)->Option<usize> { self.commitment_ids[name as usize] }
    pub fn scale(&self, name: ScaleName) -> Option<ScaleId> { self.scale_ids[name as usize] }
    pub fn memory_class(&self,id:MemoryKindId)->MemoryClass { self.memory_classes[id.index()] }
    pub fn rel_memory(&self,id:RelRuleId)->Option<MemoryKindId> { self.rel_memories[id.index()] }
    pub fn input(&self, id: ConsiderationId) -> Input { self.inputs[id.index()] }
    pub fn goal_complete(&self, id: GoalKindId) -> Condition { self.completes[id.index()] }
    pub fn goal_abandon(&self, id: GoalKindId, index: usize) -> Condition { self.abandons[id.index()][index] }
    pub fn step(&self, id: MethodId, index: usize) -> &RuntimeStep { &self.steps[id.index()][index] }
    pub fn truth(&self, id: FactKindId) -> Option<Truth> { self.truths[id.index()] }
    pub fn storylet(&self, id: StoryletId) -> &RuntimeStorylet { &self.storylets[id.index()] }
    /// The number of the floor a place was written under; 0 for a place of no floor.
    pub fn floor_of(&self, location: LocationId) -> u8 { self.location_floors.get(location.index()).copied().unwrap_or(0) }
    /// The highest level any field of `floor` asks, or 0 for a floor without fields: `None`
    /// unless the table was resolved against `places` places.
    pub fn fields_top(&self, floor: u8, places: usize) -> Option<u16> {
        let tops=self.fields_top.as_ref()?;
        (self.fields_table==places).then(||tops.get(usize::from(floor)).copied().unwrap_or(0))
    }
    /// Each floor's hub where the table was resolved: its first safe authored place.
    pub fn floor_hub(&self, number: u8) -> Option<LocationId> { self.floor_hubs.as_ref().and_then(|hubs| hubs.get(usize::from(number)).copied().flatten()) }
    /// The ways touching a place where the table was resolved against `edges` ways:
    /// `None` when the table cannot say.
    pub fn edges_at(&self, location: LocationId, edges: usize) -> Option<&[a2_base::ids::EdgeId]> {
        let ways=self.edges_at.as_ref()?;
        (ways.len() > location.index() && self.edge_table == edges).then(|| ways[location.index()].as_slice())
    }
    /// The dwellings standing at a place where the table was resolved against `dwellings`:
    /// `None` when the table cannot say.
    pub fn dwellings_at(&self, location: LocationId, dwellings: usize) -> Option<&[a2_base::ids::DwellingId]> {
        let places=self.dwellings_at.as_ref()?;
        (places.len() > location.index() && self.dwelling_table == dwellings).then(|| places[location.index()].as_slice())
    }
    /// The shops standing at a place where the table was resolved against `vendors`: `None`
    /// when the table cannot say.
    pub fn vendors_at(&self, location: LocationId, vendors: usize) -> Option<&[a2_base::ids::VendorId]> {
        let places=self.vendors_at.as_ref()?;
        (places.len() > location.index() && self.vendor_table == vendors).then(|| places[location.index()].as_slice())
    }
    /// Progression order includes only bosses on built floors. Floorless fixtures
    /// retain their bosses without requiring campaign floor definitions.
    pub fn boss_order(&self) -> &[BossId] { &self.boss_order }
    /// Where a boss comes in that order. A front cannot reach one while one of a lower rank stands.
    pub fn front_rank(&self, boss: &crate::BossDef) -> (u8, bool, BossId) { (self.floor_of(boss.location), !boss.field, boss.id) }
}
impl Content {
    // Each caller has its own time and location tuple. Their types must agree
    // with the resolver before any authored pack can be used by controllers.
    fn validate_raid_fact_shapes(&self) -> Result<(),String> {
        for (name,value,truth) in [(FactName::RaidMeeting,crate::FactType::Time,Truth::RaidMeeting),(FactName::RaidMeetingLocation,crate::FactType::Location,Truth::RaidMeetingLocation)] {
            let id=self.runtime.fact(name).ok_or_else(||format!("missing runtime fact {}",name.name()))?;
            let fact=&self.facts[id.index()];
            if fact.args!=[crate::FactType::Boss,crate::FactType::Player]||fact.value!=value||self.runtime.truth(id)!=Some(truth) {
                return Err(format!("runtime fact {} requires boss/player arguments, {value:?} value and {} truth",name.name(),truth.name()));
            }
        }
        Ok(())
    }

    /// Rebuild after constructing or deliberately editing a pack. Missing named
    /// definitions remain explicit for small fixtures; executable names must exist.
    pub fn resolve_runtime(&mut self) -> Result<(), String> {
        self.runtime = self.resolved_runtime()?;
        Ok(())
    }

    /// Reject a stale table when a shared pack was edited without rebuilding it.
    pub fn validate_runtime_cache(&self) -> Result<(), String> {
        if self.resolved_runtime()? != self.runtime { return Err("content runtime references are stale; rebuild them before sharing the pack".into()); }
        Ok(())
    }

    pub fn resolved_runtime(&self) -> Result<RuntimeRefs, String> {
        self.validate_numeric_rules()?;
        self.validate_chronicle_schemas()?;
        for (index,moment) in self.moments.iter().enumerate() {if moment.id.index()!=index {return Err(format!("moment id is not its table index: {}",moment.name));}}
        let mut runtime = RuntimeRefs::default();
        let mut remedy_positions=vec![None;self.items.len()];
        for (index,remedy) in self.remedies.iter().enumerate() {
            let slot=remedy_positions.get_mut(remedy.item.index()).ok_or_else(||format!("remedy item {} is outside its item table",remedy.item.0))?;
            if slot.is_none() { *slot=Some(u16::try_from(index).map_err(|_|"remedy definition position exceeds its item ID width".to_owned())?); }
        }
        let mut remedy_recipe_ids=Vec::new();
        let mut recipes_by_skill=vec![Vec::new();self.skills.len()];
        for (index,recipe) in self.recipes.iter().enumerate() {
            if recipe.id.index()!=index {return Err(format!("recipe id is not its table index: {}",recipe.name));}
            recipes_by_skill.get_mut(recipe.craft.index()).ok_or_else(||format!("recipe skill {} is outside its skill table: {}",recipe.craft.0,recipe.name))?.push(recipe.id);
            if let crate::Made::Item(item)=recipe.makes {
                let position=remedy_positions.get(item.index()).ok_or_else(||format!("recipe item {} is outside its item table: {}",item.0,recipe.name))?;
                if position.is_some() {remedy_recipe_ids.push(recipe.id);}
            }
        }
        runtime.remedy_positions=Some(remedy_positions);
        runtime.remedy_craft_ids=remedy_recipe_ids.iter().map(|id:&RecipeId|self.recipes[id.index()].craft).collect();
        runtime.remedy_craft_ids.sort_unstable();runtime.remedy_craft_ids.dedup();
        runtime.remedy_recipe_ids=Some(remedy_recipe_ids);
        let mut book_recipe_ids:Vec<_>=self.books.iter().flat_map(|book|book.teaches.iter().copied()).collect();
        book_recipe_ids.sort();book_recipe_ids.dedup();
        runtime.trade_by_skill=Some(recipes_by_skill.iter().map(|ids|ids.iter().copied().filter(|id|book_recipe_ids.binary_search(id).is_err()).collect()).collect());
        runtime.taught_by_difficulty=Some(recipes_by_skill.iter().map(|ids|{
            let mut taught:Vec<_>=ids.iter().filter(|id|book_recipe_ids.binary_search(id).is_ok()).map(|id|&self.recipes[id.index()]).filter(|recipe|!self.bespoke(recipe)).map(|recipe|(recipe.difficulty,recipe.id)).collect();
            taught.sort_unstable();taught
        }).collect());
        runtime.recipes_by_skill=Some(recipes_by_skill);
        runtime.book_recipe_ids=Some(book_recipe_ids);
        let mut dish_positions=vec![None;self.items.len()];
        for (index,dish) in self.dishes.iter().enumerate() {
            let slot=dish_positions.get_mut(dish.item.index()).ok_or_else(||format!("dish item {} is outside its item table",dish.item.0))?;
            if slot.is_none() {*slot=Some(u16::try_from(index).map_err(|_|"dish position exceeds its item ID width".to_owned())?);}
        }
        runtime.dish_positions=Some(dish_positions);
        let (mut book_teaching,mut book_items)=(vec![None;self.recipes.len()],vec![None;self.items.len()]);
        for (index,book) in self.books.iter().enumerate() {
            let at=u16::try_from(index).map_err(|_|"book position exceeds its table width".to_owned())?;
            for recipe in &book.teaches {if let Some(slot)=book_teaching.get_mut(recipe.index())&&slot.is_none() {*slot=Some(at);}}
            if let Some(slot)=book_items.get_mut(book.item.index())&&slot.is_none() {*slot=Some(at);}
        }
        (runtime.book_teaching,runtime.book_items,runtime.book_table_books)=(Some(book_teaching),Some(book_items),self.books.len());
        let mut food_groups=vec![None;self.items.len()];
        for ingredient in &self.ingredients {if let Some(slot)=food_groups.get_mut(ingredient.item.index())&&slot.is_none() {*slot=ingredient.group;}}
        for fish in &self.fish {if self.items.get(fish.item.index()).is_some_and(|item|item.kind==crate::ItemKind::Ingredient)&&let Some(slot)=food_groups.get_mut(fish.item.index())&&slot.is_none() {*slot=Some(crate::FoodGroup::Fish);}}
        (runtime.food_groups,runtime.food_table)=(Some(food_groups),(self.ingredients.len(),self.fish.len()));
        let mut ingredients_by_group=vec![Vec::new();crate::FoodGroup::ALL.len()];
        for ingredient in &self.ingredients {if let Some(group)=ingredient.group {ingredients_by_group[group as usize].push(ingredient.item);}}
        runtime.ingredients_by_group=Some(ingredients_by_group);
        runtime.ingredient_table=self.ingredients.len();
        let mut waters_by_bait:Vec<Vec<(a2_base::ids::WaterId,u16)>>=vec![Vec::new();self.items.len()];
        for water in &self.waters {
            for line in &water.catches {
                let Some(bait)=line.bait else {continue;};
                let waters=waters_by_bait.get_mut(bait.index()).ok_or_else(||format!("bait item {} is outside its item table",bait.0))?;
                match waters.last_mut() {
                    Some((held,least)) if *held==water.id=>*least=(*least).min(line.min_proficiency),
                    _=>waters.push((water.id,line.min_proficiency)),
                }
            }
        }
        (runtime.waters_by_bait,runtime.bait_table)=(Some(waters_by_bait),self.waters.len());
        let mut waters_by_place=vec![Vec::new();self.locations.len()];
        for water in &self.waters {waters_by_place.get_mut(water.location.index()).ok_or_else(||format!("water {} stands outside the place table",water.name))?.push(water.id);}
        let mut game_by_place=vec![Vec::new();self.locations.len()];
        for game in &self.game {game_by_place.get_mut(game.location.index()).ok_or_else(||format!("game {} ranges outside the place table",game.id.0))?.push(game.id);}
        let mut quests_by_place=vec![Vec::new();self.locations.len()];
        for quest in &self.quests {quests_by_place.get_mut(quest.location.index()).ok_or_else(||format!("quest {} is given outside the place table",quest.id.0))?.push(quest.id);}
        let mut errands_by_place=vec![Vec::new();self.locations.len()];
        for errand in &self.errands {errands_by_place.get_mut(errand.giver.index()).ok_or_else(||format!("errand {} is given outside the place table",errand.name))?.push(errand.id);}
        (runtime.waters_by_place,runtime.game_by_place,runtime.quests_by_place,runtime.errands_by_place,runtime.place_tables)=(Some(waters_by_place),Some(game_by_place),Some(quests_by_place),Some(errands_by_place),(self.locations.len(),self.waters.len(),self.game.len(),self.quests.len(),self.errands.len()));
        let mut hazard_positions=vec![None;self.items.len()];
        for (index,hazard) in self.hazards.iter().enumerate() {
            let slot=hazard_positions.get_mut(hazard.item.index()).ok_or_else(||format!("hazard item {} is outside its item table",hazard.item.0))?;
            if slot.is_none() {*slot=Some(u16::try_from(index).map_err(|_|"hazard position exceeds its item ID width".to_owned())?);}
        }
        runtime.hazard_positions=Some(hazard_positions);
        let mut double_positions=vec![None;self.items.len()];
        for (at,find) in self.countryside.finds.iter().enumerate() {
            let Some(double)=&find.lookalike else {continue;};
            let at=u16::try_from(at).map_err(|_|"there are more finds than a table position holds".to_owned())?;
            for item in [Some(double.item),double.cooked_dish()].into_iter().flatten() {
                if let Some(slot)=double_positions.get_mut(item.index()) {slot.get_or_insert(at);}
            }
        }
        runtime.double_positions=Some(double_positions);
        if self.materials.iter().all(|def|def.item.index()<self.items.len()) {
            let mut material_positions=vec![None;self.items.len()];
            for (index,def) in self.materials.iter().enumerate() {
                let slot=&mut material_positions[def.item.index()];
                if slot.is_none() {*slot=Some(u16::try_from(index).map_err(|_|"material position exceeds its item ID width".to_owned())?);}
            }
            runtime.material_positions=Some(material_positions);
        }
        let mut nerve_strain=Vec::new();
        if self.nerve.levels.len()<=8 {
            for mask in 0u32..1u32<<self.nerve.levels.len() {
                let (mut flat,mut scale)=(0i64,0i64);
                for (index,row) in self.nerve.levels.iter().enumerate() {
                    if mask&(1<<index)==0 {continue;}
                    for modifier in row.modifiers.iter().filter(|modifier|modifier.stat==crate::stats::Stat::Steadiness) {
                        match modifier.kind {crate::stats::ModifierKind::Flat=>flat+=i64::from(modifier.amount),crate::stats::ModifierKind::Scale=>scale+=i64::from(modifier.amount)}
                    }
                }
                nerve_strain.push((flat,scale));
            }
            runtime.nerve_strain=Some(nerve_strain);
        }
        let mut recipe_steps=vec![0u8;self.recipes.len()];
        for row in &self.recipe_steps {
            let mask=recipe_steps.get_mut(row.recipe.index()).ok_or_else(||format!("recipe step names recipe {} outside its table",row.recipe.0))?;
            *mask|=1<<(row.step as usize);
        }
        runtime.recipe_steps=Some(recipe_steps);
        let mut poisonous_lookalikes=vec![false;self.items.len()];
        for find in &self.countryside.finds {
            if let Some(double)=&find.lookalike&&matches!(double.outcome,crate::LookAlikeOutcome::Poisonous) {
                let slot=poisonous_lookalikes.get_mut(double.item.index()).ok_or_else(||format!("look-alike item {} is outside its item table",double.item.0))?;
                *slot=true;
            }
        }
        runtime.poisonous_lookalikes=Some(poisonous_lookalikes);
        runtime.gathered=Some(self.items.iter().map(|item|self.gathered_by_rows(item.id)).collect());
        let mut temperings=vec![None;usize::from(u8::MAX)+1];
        for (index,recipe) in self.recipes.iter().enumerate() {
            if let crate::Made::Tempering {plus,..}=recipe.makes&&temperings[usize::from(plus)].is_none() {temperings[usize::from(plus)]=Some(u16::try_from(index).map_err(|_|"recipe position exceeds its id width".to_owned())?);}
        }
        (runtime.temperings,runtime.tempering_recipes)=(Some(temperings),self.recipes.len());
        macro_rules! resolve {
            ($field:ident, $kind:ident, $ids:ident $(, $names:ident)?) => {{
                $(runtime.$names.resize(self.$field.len(), None);)?
                for (index, def) in self.$field.iter().enumerate() {
                    if def.id.index() != index { return Err(format!("{} id is not its table index: {}", stringify!($field), def.name)); }
                    if let Some(name) = $kind::parse(&def.name) {
                        $(runtime.$names[index] = Some(name);)?
                        if self.is_retired(def.id) { continue; }
                        if runtime.$ids[name as usize].replace(def.id).is_some() { return Err(format!("duplicate runtime name {}", def.name)); }
                    }
                }
            }};
        }
        resolve!(facts, FactName, fact_ids, fact_names);
        runtime.named_facts = runtime.fact_names.iter().enumerate().filter_map(|(index, name)| name.map(|name| (FactKindId(u16::try_from(index).expect("a fact id fits")), name))).collect();
        resolve!(chronicle_kinds, ChronicleName, chronicle_ids, chronicle_names);
        resolve!(curves, CurveName, curve_ids);
        if let Some(id)=runtime.curve(CurveName::LocalAttentionStrangers) {
            // Linear interpolation and endpoint clamping preserve nonnegative point
            // values even when a run increases the authored population.
            if let Some(&(company,_))=self.curves[id.index()].curve.points().iter().find(|&&(_,capacity)|capacity<0) {return Err(format!("{} at {company} must be nonnegative",CurveName::LocalAttentionStrangers.name()));}
        }
        resolve!(traits, TraitName, trait_kind_ids);
        runtime.trait_steadiness=self.traits.iter().map(|definition|definition.modifiers.iter().any(|modifier|modifier.stat==crate::stats::Stat::Steadiness)).collect();
        runtime.condition_steadiness=self.conditions.iter().map(|definition|definition.modifiers.iter().any(|modifier|modifier.stat==crate::stats::Stat::Steadiness)).collect();
        resolve!(memory_kinds, MemoryName, memory_ids, memory_names);
        resolve!(drift, DriftName, drift_ids);
        resolve!(rel_rules, RelRuleName, rel_rule_ids);
        resolve!(goals, GoalName, goal_ids, goal_names);
        resolve!(skills, SkillName, skill_ids);
        let mut mixed_to_order=vec![None;self.items.len()];
        if let Some(mixing)=runtime.skill(SkillName::Mixing) {
            for recipe in &self.recipes {
                if recipe.craft!=mixing||recipe.batch_days!=0||recipe.needs_cask||recipe.station!=a2_base::Station::Kitchen {continue;}
                let crate::Made::Item(kind)=recipe.makes else {continue;};
                if self.items.get(kind.index()).is_some_and(|item|item.kind==crate::ItemKind::Drink) && mixed_to_order[kind.index()].is_none() {mixed_to_order[kind.index()]=Some(recipe.id);}
            }
        }
        (runtime.mixed_to_order,runtime.mixed_to_order_table)=(Some(mixed_to_order),self.items.len());
        resolve!(careers, CareerName, career_ids, career_names);
        resolve!(verbs, VerbName, verb_ids, verb_names);
        resolve!(scales, ScaleName, scale_ids);
        for (index, def) in self.commitment_kinds.iter().enumerate() {
            if let Some(name) = CommitmentName::parse(&def.name) && runtime.commitment_ids[name as usize].replace(index).is_some() { return Err(format!("duplicate runtime commitment name {}", def.name)); }
        }
        runtime.memory_classes = self.memory_kinds.iter().map(|memory|MemoryClass::from_name(&memory.name)).collect();
        for rule in &self.rel_rules {
            runtime.rel_memories.push(self.memory_kinds.iter().find(|memory| memory.name == rule.name && !self.is_retired(memory.id)).map(|memory| memory.id));
            if rule.memory && !self.is_retired(rule.id) && runtime.rel_memories.last() == Some(&None) { return Err(format!("missing memory kind for relationship rule {}", rule.name)); }
        }
        let parse = |category: &str, name: &str| -> Result<(), String> {
            if crate::registry::contains(category, name) { Ok(()) } else { Err(format!("content references unavailable {category} function {name}")) }
        };
        for (category, names) in [("input", &self.registry_refs.inputs), ("selector", &self.registry_refs.selectors), ("condition", &self.registry_refs.conditions), ("predicate", &self.registry_refs.predicates), ("resolver", &self.registry_refs.resolvers), ("truth", &self.registry_refs.truths)] {
            for name in names { parse(category, name)?; }
        }
        macro_rules! function {
            ($kind:ident, $name:expr) => { $kind::parse($name).ok_or_else(|| format!("unavailable {} function {}", stringify!($kind), $name))? };
        }
        runtime.location_floors = vec![0; self.locations.len()];
        // A small fixture may name a floor's places without defining them.
        for floor in &self.floors { for location in &floor.locations { if let Some(slot) = runtime.location_floors.get_mut(location.index()) { *slot = floor.number; } } }
        let mut fields_top = vec![0u16; usize::from(u8::MAX) + 1];
        for place in self.locations.iter().filter(|place| !place.safe) {
            let floor = usize::from(runtime.location_floors.get(place.id.index()).copied().unwrap_or(0));
            fields_top[floor] = fields_top[floor].max(place.level_max);
        }
        (runtime.fields_top, runtime.fields_table) = (Some(fields_top), self.locations.len());
        let mut floor_hubs=vec![None;usize::from(u8::MAX)+1];
        for floor in &self.floors {
            floor_hubs[usize::from(floor.number)]=floor.locations.iter().copied().find(|location|self.locations.get(location.index()).is_some_and(|place|place.safe&&!self.is_retired(*location)));
        }
        runtime.floor_hubs=Some(floor_hubs);
        let mut edges_at=vec![Vec::new();self.locations.len()];
        for edge in &self.edges {
            if let Some(at)=edges_at.get_mut(edge.from.index()) {at.push(edge.id);}
            if edge.to!=edge.from && let Some(at)=edges_at.get_mut(edge.to.index()) {at.push(edge.id);}
        }
        runtime.edges_at=Some(edges_at);
        runtime.edge_table=self.edges.len();
        let mut dwellings_at=vec![Vec::new();self.locations.len()];
        for dwelling in &self.dwellings {
            if let Some(at)=dwellings_at.get_mut(dwelling.location.index()) {at.push(dwelling.id);}
        }
        runtime.dwellings_at=Some(dwellings_at);
        runtime.dwelling_table=self.dwellings.len();
        let mut vendors_at=vec![Vec::new();self.locations.len()];
        for vendor in &self.vendors {if let Some(at)=vendors_at.get_mut(vendor.location.index()) {at.push(vendor.id);}}
        runtime.vendors_at=Some(vendors_at);
        runtime.vendor_table=self.vendors.len();
        let mut order: Vec<_> = self.bosses.iter().filter(|boss| !self.is_retired(boss.id) && (self.floors.is_empty() || runtime.location_floors.get(boss.location.index()).is_some_and(|floor| *floor > 0))).collect();
        order.sort_by_key(|boss| runtime.front_rank(boss));
        runtime.boss_order = order.into_iter().map(|boss| boss.id).collect();
        for fact in &self.facts { runtime.truths.push(fact.truth.as_deref().map(|name| Truth::parse(name).ok_or_else(|| format!("unavailable truth function {name}"))).transpose()?); }
        for consideration in &self.considerations { runtime.inputs.push(function!(Input, &consideration.input)); }
        for goal in &self.goals {
            runtime.completes.push(function!(Condition, &goal.complete));
            runtime.abandons.push(goal.abandon_if.iter().map(|abandon| Condition::parse(&abandon.condition).ok_or_else(|| format!("unavailable condition function {}", abandon.condition))).collect::<Result<_, _>>()?);
        }
        for method in &self.methods {
            runtime.steps.push(method.steps.iter().map(|step| {
                if let Some(argument)=step.argument.as_deref() {
                    let crate::StepOperator::Verb(verb)=step.operator else { return Err("method arguments require a verb".into()); };
                    let definition=self.verbs.get(verb.index()).ok_or_else(||format!("method argument references missing verb {}",verb.0))?;
                    if !crate::registry::valid_method_argument(&definition.resolver,argument) { return Err(format!("unsupported {} argument {argument}",definition.resolver)); }
                }
                Ok(RuntimeStep {
                selector: step.selector.as_deref().map(|name| Selector::parse(name).ok_or_else(|| format!("unavailable selector function {name}"))).transpose()?,
                argument: step.argument.as_deref().map(|name| StepArgument::parse(name).ok_or_else(|| format!("unavailable method argument {name}"))).transpose()?,
                until: step.until.as_deref().map(|name| Condition::parse(name).ok_or_else(|| format!("unavailable condition function {name}"))).transpose()?,
            }) }).collect::<Result<_, String>>()?);
        }
        for verb in &self.verbs { function!(Resolver, &verb.resolver); }
        for storylet in &self.storylets {
            // A requirement that the actor hold an impression of a role's candidate is kept apart from the predicates that take no argument.
            let predicates = |names: &[String]| names.iter().filter(|name| crate::registry::impression_predicate(name).is_none()).map(|name| Predicate::parse(name).ok_or_else(|| format!("unavailable predicate function {name}"))).collect::<Result<Vec<_>, _>>();
            let impressions = |names: &[String]| names.iter().filter_map(|name| crate::registry::impression_predicate(name))
                .map(|wanted| self.impressions.iter().find(|impression| impression.name == wanted).map(|impression| impression.id).ok_or_else(|| format!("storylet {} requires unknown impression {wanted}", storylet.name))).collect::<Result<Vec<_>, _>>();
            if !impressions(&storylet.requires)?.is_empty() { return Err(format!("storylet {} requires an impression of nobody: an impression is required of a role's candidate", storylet.name)); }
            runtime.storylets.push(RuntimeStorylet {
                requires: predicates(&storylet.requires)?,
                roles: storylet.roles.iter().map(|role| Ok(RuntimeRole { selector: function!(Selector, &role.selector), requires: predicates(&role.requires)?, impressions: impressions(&role.requires)? })).collect::<Result<_, String>>()?,
            });
        }
        // A pack with no cooking craft has no plain meal to cook, which is an empty list, not an unresolved one.
        runtime.plain_fare = Some(self.recipes.iter().map(|recipe| self.plain_fare(recipe)).collect());
        runtime.plain_cooking_recipes = Some(match runtime.skill(SkillName::Cooking) {
            Some(cooking) => runtime.recipes_for_skill(cooking).iter().copied().filter(|id| { let recipe = &self.recipes[id.index()]; self.makes_dish(recipe, false) && self.plain_fare(recipe) }).collect(),
            None => Vec::new(),
        });
        runtime.plain_fare_recipes = Some(match runtime.skill(SkillName::Cooking) {
            Some(cooking) => runtime.recipes_for_skill(cooking).iter().copied().filter(|id| self.plain_fare(&self.recipes[id.index()])).collect(),
            None => Vec::new(),
        });
        runtime.cheapest_pack_meal = self.vendors.iter().flat_map(|vendor| &vendor.stock).filter(|stock| self.items[stock.item.index()].kind == crate::ItemKind::Food && stock.price > 0).map(|stock| u32::from(stock.price)).min();
        runtime.cheapest_safe_bunk = self.locations.iter().filter(|place| place.safe && place.inn_price > 0).map(|place| self.bunk_price(place.id)).min().unwrap_or(0);
        Ok(runtime)
    }

    /// Why an event of kind `cause` is a direct cause of one of kind `effect`. `through_promise` is whether the later
    /// event names the earlier only by a promise both carry; an event it names outright is read by its kind.
    pub fn cause_role(&self, effect: ChronicleKindId, cause: ChronicleKindId, through_promise: bool) -> CauseRole {
        let cause = self.runtime.chronicle_name(cause);
        if through_promise { CauseRole::Promise }
        else if cause.is_some_and(|cause| LEARNING_KINDS.contains(&cause)) { CauseRole::Learned }
        else if cause == Some(ChronicleName::IntentionChange) && self.chronicle_kinds[effect.index()].schema.decided_by.is_some() { CauseRole::Plan }
        else { CauseRole::Recorded }
    }

    /// How many ids of a domain the pack defines. Nothing for what a run mints as it
    /// goes: its people, its items, its promises and its outings.
    pub fn domain_len(&self, domain: ChronicleDomain) -> Option<usize> {
        Some(match domain {
            ChronicleDomain::Person | ChronicleDomain::Item | ChronicleDomain::Commitment | ChronicleDomain::Expedition | ChronicleDomain::Group | ChronicleDomain::Marriage => return None,
            ChronicleDomain::Location => self.locations.len(), ChronicleDomain::ItemKind => self.items.len(), ChronicleDomain::Fact => self.facts.len(),
            ChronicleDomain::Monster => self.monsters.len(), ChronicleDomain::Boss => self.bosses.len(),
            // One fight target, bosses after monsters; a death's cause adds the four ways to die outside a fight.
            ChronicleDomain::Combatant => self.monsters.len() + self.bosses.len(), ChronicleDomain::DeathCause => self.monsters.len() + self.bosses.len() + DEATHS_OUTSIDE_A_FIGHT.len() + usize::from(self.population.count),
            ChronicleDomain::Moment => self.moments.len(), ChronicleDomain::Career => self.careers.len(), ChronicleDomain::Goal => self.goals.len(), ChronicleDomain::Condition => self.conditions.len(),
            ChronicleDomain::Pastime => self.pastimes.len(), ChronicleDomain::Trait => self.traits.len(), ChronicleDomain::Role => self.rel_rules.len(),
            // Errands are taken and turned in as quests are, under the ids that follow the quests'.
            ChronicleDomain::Quest => self.quests.len() + self.errands.len(), ChronicleDomain::Skill => self.skills.len(), ChronicleDomain::Water => self.waters.len(),
            ChronicleDomain::Chest => self.chests.len(), ChronicleDomain::Dwelling => self.dwellings.len(), ChronicleDomain::Trap => self.traps.len(),
            ChronicleDomain::HiddenRoom => self.hidden_rooms.len(), ChronicleDomain::Pattern => self.patterns.len(), ChronicleDomain::Method => self.methods.len(),
            ChronicleDomain::Recipe => self.recipes.len(), ChronicleDomain::Habit => self.habits.len(), ChronicleDomain::Feast => self.feast_days.len(),
            ChronicleDomain::Storylet => self.storylets.len(), ChronicleDomain::Deed=>self.deeds.len(), ChronicleDomain::Incident=>self.incidents.len(), ChronicleDomain::Fortune=>self.fortunes.len(),
            ChronicleDomain::StressCause=>self.stress_causes.len(),ChronicleDomain::NerveEntry=>self.nerve_entries.len(),
        })
    }

    /// The pack's word for one id of a domain it defines.
    pub fn domain_word(&self, domain: ChronicleDomain, index: usize) -> Option<String> {
        if index >= self.domain_len(domain)? { return None; }
        let combatant = |index: usize| self.monsters.get(index).map_or_else(|| self.bosses[index - self.monsters.len()].name.clone(), |monster| monster.name.clone());
        Some(match domain {
            ChronicleDomain::Person | ChronicleDomain::Item | ChronicleDomain::Commitment | ChronicleDomain::Expedition | ChronicleDomain::Group | ChronicleDomain::Marriage => return None,
            ChronicleDomain::Location => self.locations[index].name.clone(), ChronicleDomain::ItemKind => self.items[index].name.clone(), ChronicleDomain::Fact => self.facts[index].name.clone(),
            ChronicleDomain::Monster => self.monsters[index].name.clone(), ChronicleDomain::Boss => self.bosses[index].name.clone(),
            ChronicleDomain::Combatant => combatant(index),
            ChronicleDomain::DeathCause => index.checked_sub(self.monsters.len() + self.bosses.len()).map_or_else(|| combatant(index), |outside| DEATHS_OUTSIDE_A_FIGHT.get(outside).map_or_else(||format!("player {}",outside-DEATHS_OUTSIDE_A_FIGHT.len()),|name|(*name).to_owned())),
            ChronicleDomain::Moment => format!("{}: {}",self.moments[index].title,self.moments[index].describe), ChronicleDomain::Career => self.careers[index].name.clone(), ChronicleDomain::Goal => self.goals[index].name.clone(), ChronicleDomain::Condition => self.conditions[index].title.clone(),
            ChronicleDomain::Pastime => self.pastimes[index].name.clone(), ChronicleDomain::Trait => self.traits[index].title.clone(), ChronicleDomain::Role => self.rel_rules[index].name.clone(),
            ChronicleDomain::Quest => self.quests.get(index).map_or_else(|| self.errands[index - self.quests.len()].title.clone(), |quest| quest.name.clone()),
            ChronicleDomain::Skill => self.skills[index].name.clone(), ChronicleDomain::Water => self.waters[index].name.clone(), ChronicleDomain::Chest => self.chests[index].name.clone(),
            ChronicleDomain::Dwelling => self.dwellings[index].name.clone(), ChronicleDomain::Trap => self.traps[index].name.clone(), ChronicleDomain::HiddenRoom => self.hidden_rooms[index].name.clone(),
            ChronicleDomain::Pattern => self.patterns[index].name.clone(), ChronicleDomain::Method => self.methods[index].name.clone(), ChronicleDomain::Recipe => self.recipes[index].name.clone(),
            ChronicleDomain::Habit => self.habits[index].title.clone(), ChronicleDomain::Feast => self.feast_days[index].title.clone(), ChronicleDomain::Storylet => self.storylets[index].name.clone(),ChronicleDomain::StressCause=>self.stress_causes[index].title.clone(),ChronicleDomain::NerveEntry=>self.nerve_entries[index].title.clone(), ChronicleDomain::Deed=>self.deeds[index].describe.clone(), ChronicleDomain::Incident=>self.incidents[index].name.clone(), ChronicleDomain::Fortune=>self.fortunes[index].describe.clone(),
        })
    }

    fn validate_chronicle_schemas(&self) -> Result<(),String> {
        for kind in &self.chronicle_kinds {
            if let Some(native)=ChronicleName::parse(&kind.name) && kind.schema!=native.native_schema() {
                return Err(format!("chronicle `{}` schema disagrees with its native receipt",kind.name));
            }
            let schema=&kind.schema;
            let mut names=std::collections::BTreeSet::new();
            for (index,role) in schema.roles.iter().enumerate() {
                if role.name.is_empty()||!names.insert(role.name.as_str()) {return Err(format!("chronicle `{}` has a duplicate or empty role",kind.name));}
                match &role.value_type {
                    ChronicleValueType::Id(ChronicleDomain::Person)=>{},
                    ChronicleValueType::Group {max} if *max>0=>{},
                    _=>return Err(format!("chronicle `{}` has a role that is not a person or bounded person group",kind.name)),
                }
                if role.optional&&index+1!=schema.roles.len() {return Err(format!("chronicle `{}` has an optional role before its final role",kind.name));}
            }
            if schema.roles.iter().filter(|role|role.optional).count()>1 {return Err(format!("chronicle `{}` has multiple optional roles",kind.name));}
            let groups=schema.roles.iter().enumerate().filter(|(_,role)|matches!(role.value_type,ChronicleValueType::Group {..})).map(|(index,_)|index).collect::<Vec<_>>();
            if groups.len()>1||groups.first().is_some_and(|index|*index+1!=schema.roles.len()) {return Err(format!("chronicle `{}` has a group role that is not unique and last",kind.name));}
            let mut slots=std::collections::BTreeSet::new();
            let mut facts=0;
            for field in &schema.fields {
                if field.name.is_empty()||matches!(field.name.as_str(),"event"|"time"|"place")||!names.insert(field.name.as_str()) {return Err(format!("chronicle `{}` has a duplicate, empty or reserved field",kind.name));}
                if !slots.insert(field.slot) {return Err(format!("chronicle `{}` declares slot {:?} more than once",kind.name,field.slot));}
                let valid=match field.slot {
                    ChronicleFieldSlot::Item=>field.value_type==ChronicleValueType::Id(ChronicleDomain::Item),
                    ChronicleFieldSlot::ItemKind=>field.value_type==ChronicleValueType::Id(ChronicleDomain::ItemKind),
                    ChronicleFieldSlot::Commitment=>field.value_type==ChronicleValueType::Id(ChronicleDomain::Commitment),
                    ChronicleFieldSlot::Fact=>matches!(field.value_type,ChronicleValueType::Fact),
                    ChronicleFieldSlot::Value|ChronicleFieldSlot::Second=>matches!(field.value_type,ChronicleValueType::Number|ChronicleValueType::Id(_)),
                };
                if !valid {return Err(format!("chronicle `{}` field `{}` has a type that does not fit {:?}",kind.name,field.name,field.slot));}
                if matches!(field.slot,ChronicleFieldSlot::Fact) {facts+=1;}
            }
            if facts>1 {return Err(format!("chronicle `{}` declares more than one fact slot",kind.name));}
            if let Some(decided_by)=&schema.decided_by {
                let role=schema.roles.iter().find(|role|role.name==*decided_by);
                let person_role=role.is_some_and(|role|matches!(role.value_type,ChronicleValueType::Id(ChronicleDomain::Person)|ChronicleValueType::Group {..}));
                if !schema.caused||!person_role||role.is_some_and(|role|role.optional) {
                    return Err(format!("chronicle `{}` has an invalid decided-by role",kind.name));
                }
            }
        }
        Ok(())
    }

    /// Compiled playable packs must supply the names implemented by the runtime.
    pub fn validate_runtime(&self) -> Result<(), String> {
        self.validate_numeric_rules()?;
        self.validate_countryside()?;
        self.validate_garden()?;
        // A pack that grows anything has the gardener's verb, skill and what its gardens are told by.
        if !self.garden.crops.is_empty() {
            for name in [ChronicleName::CropHarvested,ChronicleName::CropLost] {if self.runtime.chronicle(name).is_none() {return Err(format!("missing runtime chronicle {}",name.name()));}}
            if self.runtime.verb(VerbName::Garden).is_none()||self.runtime.skill(SkillName::Gardening).is_none() {return Err("gardens require the garden verb and the gardening skill".into());}
        }
        // A pack whose houses ask gatherers for ingredients tells what is brought, and one with
        // counters or guild works tells a meal given away at a counter or a soup kitchen.
        if self.patronage.want_days>0&&self.runtime.chronicle(ChronicleName::IngredientBrought).is_none() {return Err(format!("missing runtime chronicle {}",ChronicleName::IngredientBrought.name()));}
        if (self.counters.diners_per_hour>0||!self.guilds.works.is_empty())&&self.runtime.chronicle(ChronicleName::MealGiven).is_none() {return Err(format!("missing runtime chronicle {}",ChronicleName::MealGiven.name()));}
        if self.counters.diners_per_hour>0&&self.runtime.chronicle(ChronicleName::MenuPosted).is_none() {return Err(format!("missing runtime chronicle {}",ChronicleName::MenuPosted.name()));}
        if self.counters.diners_per_hour>0&&(self.runtime.chronicle(ChronicleName::CounterReviewed).is_none()||self.runtime.verb(VerbName::Review).is_none()||self.patronage.praise_deed.is_none()||self.patronage.pan_deed.is_none()) {return Err("a pack with counters has the review verb, the counter-reviewed chronicle kind and the deeds a review praises and pans by".into());}
        // What stands in a cask is drawn off by the cup, so a pack that lays drinks down says how many.
        if self.brewing.cask_cups==0&&self.recipes.iter().any(|recipe|recipe.needs_cask&&recipe.batch_days>0) {return Err("a pack that lays drinks down in casks says how many cups a cask gives (brewing cask-cups)".into());}
        if !self.countryside.finds.is_empty() {
            for name in [ChronicleName::NamedFind,ChronicleName::LookAlikeTaken,ChronicleName::LookAlikeSpotted] {if self.runtime.chronicle(name).is_none() {return Err(format!("missing runtime chronicle {}",name.name()));}}
        }
        if !self.countryside.tastes.is_empty() {
            for name in [ChronicleName::TreatTaken,ChronicleName::TreatWasted,ChronicleName::CreatureDrivenOff,ChronicleName::CreatureEnraged] {if self.runtime.chronicle(name).is_none() {return Err(format!("missing runtime chronicle {}",name.name()));}}
            if self.runtime.verb(VerbName::ThrowTreat).is_none() {return Err("creature tastes require the shared throw-treat verb".into());}
        }
        if !self.countryside.gifts.is_empty() {
            for name in [ChronicleName::GiftWelcomed,ChronicleName::GiftSlighted] {if self.runtime.chronicle(name).is_none() {return Err(format!("missing runtime chronicle {}",name.name()));}}
            if self.runtime.verb(VerbName::GiveGift).is_none() {return Err("gift rules require the shared give-gift verb".into());}
        }
        self.validate_dwelling_capacities()?;
        if !self.moments.is_empty() {
            if !(1..=5).contains(&self.whimsy.picnic_grade)||self.whimsy.picnic_grade<=self.whimsy.first_grade {return Err("picnics require a stronger valid inspiration grade".into());}
            for name in [ChronicleName::MomentFound,ChronicleName::MomentEcho,ChronicleName::MomentShared,ChronicleName::MomentNamed,ChronicleName::KeepsakeGiven,ChronicleName::WayEarned,ChronicleName::WayLost,ChronicleName::Picnic,ChronicleName::PicnicSpoiled,ChronicleName::GiftWelcomed,ChronicleName::GiftSlighted] {if self.runtime.chronicle(name).is_none() {return Err(format!("missing runtime chronicle {}",name.name()));}}
            if self.runtime.fact(FactName::MomentPlace).is_none()||!self.chance_rules.iter().any(|row|row.kind==crate::DrawKind::Moment) {return Err("moments need a place fact and a moment chance rule".into());}
        }
        if self.runtime.commitment(CommitmentName::RaidSignUp).is_none() { return Err("missing runtime commitment raid-sign-up".into()); }
        for name in &[FactName::BossPattern, FactName::BossStrength, FactName::BossTurnedBack, FactName::LocationExists, FactName::MarketPrice, FactName::MonsterTechnique, FactName::PlayerSkill, FactName::QuestAvailable, FactName::RaidMeeting, FactName::RaidMeetingLocation, FactName::Reputation, FactName::Route, FactName::VendorPrice, FactName::ZoneDanger, FactName::ZoneMaterial] { if self.runtime.fact(*name).is_none() { return Err(format!("missing runtime fact {}", name.name())); } }
        self.validate_raid_fact_shapes()?;
        for name in &[ChronicleName::Abandoned, ChronicleName::BossAttempt, ChronicleName::BossCleared, ChronicleName::BossRetreat, ChronicleName::BossSurprise, ChronicleName::Buy, ChronicleName::CareerChange, ChronicleName::ClearMissed, ChronicleName::CommitmentBroken, ChronicleName::CommitmentKept, ChronicleName::CommitmentProposed, ChronicleName::CommitmentRefused, ChronicleName::CommitmentVoid, ChronicleName::CommitmentWithdrawn, ChronicleName::Convalesced, ChronicleName::Conversation, ChronicleName::Death, ChronicleName::Discovery, ChronicleName::Explore, ChronicleName::FactLearned, ChronicleName::FactSold, ChronicleName::FairTrade, ChronicleName::Flight, ChronicleName::FriendAdded, ChronicleName::FriendlyFire, ChronicleName::GoalAbandoned, ChronicleName::GoalAchieved, ChronicleName::GoalAdopted, ChronicleName::GuideCopied, ChronicleName::GuideRead, ChronicleName::GuideSold, ChronicleName::GuideWritten, ChronicleName::Hunt, ChronicleName::HuntEpisode, ChronicleName::IntentionChange, ChronicleName::ItemTransferred, ChronicleName::LastAttack, ChronicleName::LastingInjury, ChronicleName::Lie, ChronicleName::LootAfterDeath, ChronicleName::LootClaim, ChronicleName::Mercy, ChronicleName::MisinformationAttributionUnknown, ChronicleName::MisinformationHarm, ChronicleName::Misinformed, ChronicleName::NearDeath, ChronicleName::NpcUpgrade, ChronicleName::PartyFormed, ChronicleName::PartyHunt, ChronicleName::PartyLeft, ChronicleName::ProstheticLost, ChronicleName::ProstheticMade, ChronicleName::QuestCompleted, ChronicleName::QuestTaken, ChronicleName::RaidAnnounced, ChronicleName::RaidFormed, ChronicleName::RaidLeft, ChronicleName::Repair, ChronicleName::Rest, ChronicleName::Retreated, ChronicleName::RunEnded, ChronicleName::Saved, ChronicleName::Sell, ChronicleName::StoryletOffer, ChronicleName::Surrender, ChronicleName::TraitDrift, ChronicleName::Travel, ChronicleName::TravelArrived, ChronicleName::Treated, ChronicleName::Upgrade, ChronicleName::WealthLoss, ChronicleName::WrongBeliefUse, ChronicleName::BatchLaid, ChronicleName::BatchOpened, ChronicleName::BreweryOpened, ChronicleName::VintageLaid, ChronicleName::BatchSpoiled, ChronicleName::BatchInherited, ChronicleName::MadeRare, ChronicleName::MadeToOrder, ChronicleName::Masterwork, ChronicleName::RecipeFirst, ChronicleName::RecipeWorkedOut, ChronicleName::TakenApart, ChronicleName::FinestYet,
            ChronicleName::FeastAlone, ChronicleName::FeastKept, ChronicleName::Grief, ChronicleName::LifestyleEarned, ChronicleName::LifestyleLost, ChronicleName::NerveBroken, ChronicleName::NerveMended, ChronicleName::OutingBroken, ChronicleName::OutingKept, ChronicleName::Spar, ChronicleName::VistaFound] { if self.runtime.chronicle(*name).is_none() { return Err(format!("missing runtime chronicle {}", name.name())); } }
        for name in &[CurveName::DungeonCautionByCompanions, CurveName::FriendshipEligibility, CurveName::GossipStakeByRelevance, CurveName::GossipWorthByPrice, CurveName::PolicyPotionByBoldness, CurveName::PolicyRetreatByBoldness, CurveName::PolicyShareByGreed, CurveName::PolicyTalkBySociability, CurveName::ProposalCommercialByGreed, CurveName::ProposalExchangeSurplus, CurveName::RiskLevelsByBoldness, CurveName::TrustFactor, CurveName::UncertaintyDangerByTravelMinutes, CurveName::CraftPracticeByTier, CurveName::CraftTrainingCeilingByTier, CurveName::LocalAttentionStrangers] { if self.runtime.curve(*name).is_none() { return Err(format!("missing runtime curve {}", name.name())); } }
        // With nobody visible on the roster the curve adds nothing, so a person who sees no signers decides as before.
        if let Some(id)=self.runtime.curve(CurveName::RaidRosterGathered) {let at_none=self.curves[id.index()].curve.eval(0);if at_none!=0 {return Err(format!("{} at 0 must be 0, found {at_none}",CurveName::RaidRosterGathered.name()));}}
        // Crafting evaluates its policy at discrete item rarities. Check every usable
        // tier before the pack reaches a resolver, even when no current recipe uses it.
        let practice=&self.curves[self.runtime.curve(CurveName::CraftPracticeByTier).expect("required craft practice curve").index()].curve;
        let ceiling=&self.curves[self.runtime.curve(CurveName::CraftTrainingCeilingByTier).expect("required craft ceiling curve").index()].curve;
        for &tier in crate::ItemRarity::ALL {
            let gain=practice.eval(tier as i32);if gain<0 {return Err(format!("{} at {} must be nonnegative, found {gain}",CurveName::CraftPracticeByTier.name(),tier.name()));}
            let cap=ceiling.eval(tier as i32);if !(0..=1000).contains(&cap) {return Err(format!("{} at {} must be in 0..1000, found {cap}",CurveName::CraftTrainingCeilingByTier.name(),tier.name()));}
        }
        for name in &[TraitName::Ambition, TraitName::Boldness, TraitName::Greed, TraitName::Loyalty, TraitName::Sociability] { if self.runtime.trait_kind(*name).is_none() { return Err(format!("missing runtime trait {}", name.name())); } }
        for name in &[MemoryName::Abandoned, MemoryName::BossClear, MemoryName::CommitmentBroken, MemoryName::CommitmentKept, MemoryName::LastAttackEnvy, MemoryName::LootEnvy, MemoryName::MadeMyLimb, MemoryName::MisinformedMe, MemoryName::PartyMemberDied, MemoryName::RefusedMyProposal, MemoryName::Saved, MemoryName::Spared, MemoryName::TreatedMe] { if self.runtime.memory(*name).is_none() { return Err(format!("missing runtime memory {}", name.name())); } }
        for name in &[DriftName::Betrayed, DriftName::ClearParticipation, DriftName::NarrowSurvival, DriftName::PartyMemberDied, DriftName::Saved, DriftName::WealthLoss] { if self.runtime.drift(*name).is_none() { return Err(format!("missing runtime drift {}", name.name())); } }
        for name in &[RelRuleName::Abandoned, RelRuleName::BossClear, RelRuleName::CommitmentBroken, RelRuleName::CommitmentKept, RelRuleName::Conversation, RelRuleName::FairTrade, RelRuleName::FriendlyFire, RelRuleName::LastAttackEnvy, RelRuleName::LootEnvy, RelRuleName::MadeMyLimb, RelRuleName::MisinformedMe, RelRuleName::PartyHunt, RelRuleName::PartyMemberDied, RelRuleName::RefusedMyProposal, RelRuleName::Saved, RelRuleName::Spared, RelRuleName::TreatedMe, RelRuleName::WithdrewInAdvance] { if self.runtime.rel_rule(*name).is_none() { return Err(format!("missing runtime rel-rule {}", name.name())); } }
        for name in &[GoalName::ClearBoss, GoalName::Discover, GoalName::KeepCompany, GoalName::LevelUp] { if self.runtime.goal(*name).is_none() { return Err(format!("missing runtime goal {}", name.name())); } }
        for name in &[SkillName::Combat, SkillName::Searching, SkillName::Smithing] { if self.runtime.skill(*name).is_none() { return Err(format!("missing runtime skill {}", name.name())); } }
        for name in &[CareerName::Broker, CareerName::Frontliner, CareerName::Hunter, CareerName::Merchant, CareerName::Scout, CareerName::Smith] { if self.runtime.career(*name).is_none() { return Err(format!("missing runtime career {}", name.name())); } }
        for name in &[VerbName::AnnounceRaid, VerbName::Buy, VerbName::CopyGuide, VerbName::Explore, VerbName::FightBoss, VerbName::HangOut, VerbName::Hunt, VerbName::LeaveParty, VerbName::Make, VerbName::NpcService, VerbName::Propose, VerbName::Repair, VerbName::Rest, VerbName::RestToHeal, VerbName::Sell, VerbName::TakeQuest, VerbName::Tell, VerbName::Travel, VerbName::Treat, VerbName::TurnIn, VerbName::Wait, VerbName::WriteGuide] { if self.runtime.verb(*name).is_none() { return Err(format!("missing runtime verb {}", name.name())); } }
        for name in ScaleName::ALL { if self.runtime.scale(*name).is_none() { return Err(format!("missing runtime scale {}", name.name())); } }
        // A pack in which people can be afraid tells of it when it costs them a fight.
        if self.fighting.afraid.is_some() && self.runtime.chronicle(ChronicleName::OvercomeByFear).is_none() { return Err(format!("missing runtime chronicle {}", ChronicleName::OvercomeByFear.name())); }
        // What bulk, keys, books and chests are known by, recorded as and done through.
        for name in &[FactName::ChestUnopened, FactName::KeySource, FactName::StockPrice] { if self.runtime.fact(*name).is_none() { return Err(format!("missing runtime fact {}", name.name())); } }
        for name in &[ChronicleName::BookBought, ChronicleName::BookCopied, ChronicleName::BookFound, ChronicleName::BookLent, ChronicleName::BookLost, ChronicleName::BookRead, ChronicleName::BookReturned, ChronicleName::BookSold, ChronicleName::ChestEmpty, ChronicleName::ChestOpened, ChronicleName::HarvestSpoiled, ChronicleName::KeyTaken, ChronicleName::LastReaderDied, ChronicleName::LessonGiven] { if self.runtime.chronicle(*name).is_none() { return Err(format!("missing runtime chronicle {}", name.name())); } }
        if self.runtime.rel_rule(RelRuleName::TaughtMe).is_none() { return Err("missing runtime relationship rule taught-me".into()); }
        for name in &[VerbName::BuyStock, VerbName::SellStock] { if self.runtime.verb(*name).is_none() { return Err(format!("missing runtime verb {}", name.name())); } }
        // A pack in which a plant can be taken for its harmless twin knows which things harm.
        if self.countryside.finds.iter().any(|find| find.lookalike.is_some()) && self.runtime.fact(FactName::IngredientHarm).is_none() { return Err(format!("missing runtime fact {}", FactName::IngredientHarm.name())); }
        // A pack with a shelf tells of what its remedies did, knows which places poison, and has the belt's verb.
        if !self.remedies.is_empty() {
            for name in &[ChronicleName::MedicSaved, ChronicleName::RemedySaved, ChronicleName::RemedyRanOut, ChronicleName::ToolTurnedFight, ChronicleName::LeftBehind, ChronicleName::PackFull] { if self.runtime.chronicle(*name).is_none() { return Err(format!("missing runtime chronicle {}", name.name())); } }
            if self.runtime.fact(FactName::ZoneVenom).is_none() { return Err(format!("missing runtime fact {}", FactName::ZoneVenom.name())); }
            for name in &[VerbName::Belt, VerbName::Use] { if self.runtime.verb(*name).is_none() { return Err(format!("missing runtime verb {}", name.name())); } }
        }
        // A pack with counters tells what a meal served to another leaves behind: a cook's named
        // dish, a regular and the dish of home their keeper learns, a meal returned and a bad meal.
        if self.counters.diners_per_hour > 0 {
            for name in &[FactName::SignatureDish, FactName::HomeDish] { if self.runtime.fact(*name).is_none() { return Err(format!("missing runtime fact {}", name.name())); } }
            for name in &[ChronicleName::SignatureDish, ChronicleName::SignatureMeal, ChronicleName::BecameRegular, ChronicleName::UsualServed, ChronicleName::MealReturned, ChronicleName::BadMeal] { if self.runtime.chronicle(*name).is_none() { return Err(format!("missing runtime chronicle {}", name.name())); } }
            for name in &[RelRuleName::Regular, RelRuleName::HostedMe, RelRuleName::BadMeal] { if self.runtime.rel_rule(*name).is_none() { return Err(format!("missing runtime relationship rule {}", name.name())); } }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FactKindDef, FactType, LoadError};
    use a2_base::Permille;

    fn fact(name: &str, truth: Option<&str>) -> FactKindDef {
        FactKindDef { id: FactKindId(0), name: name.into(), args: vec![FactType::Player], value: FactType::Bool,
            secrecy: Permille::ZERO, news: Permille::ZERO, decay_per_day: 0, price: 0, lie_allowed: false,
            truth: truth.map(str::to_owned), track: false, floor: 0, cap: 1 }
    }

    fn shelf_lookup_content()->Content {
        use crate::{ItemKind,ItemKindDef,ItemRarity,Made,RecipeDef,RemedyDef,RemedyKind};
        let mut content=Content::empty("shelf-lookups");
        content.skills.push(crate::SkillDef {id:SkillId(0),name:"mixing".into()});
        for raw in 0..5 {
            content.items.push(ItemKindDef {id:ItemKindId(raw),name:format!("item-{raw}"),kind:if raw==1||raw==3 {ItemKind::Consumable}else if raw==4 {ItemKind::Key}else {ItemKind::Weapon},rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:1,sell_price:1,weapon_type:None,armor_slot:None});
        }
        for (item,kind) in [(ItemKindId(3),RemedyKind::SlowDraught),(ItemKindId(1),RemedyKind::QuickDraught)] {
            content.remedies.push(RemedyDef {item,kind,potency:1000,heals:10,eases:0,condition:None});
        }
        let outputs=[Made::Item(ItemKindId(3)),Made::Item(ItemKindId(0)),Made::Part(a2_base::Part::Fittings),Made::Item(ItemKindId(1)),Made::Tempering {plus:1,success:Permille::ONE},Made::Item(ItemKindId(3))];
        for (index,makes) in outputs.into_iter().enumerate() {
            let id=RecipeId(u16::try_from(index).unwrap());
            content.recipes.push(RecipeDef {id,name:format!("recipe-{index}"),craft:SkillId(0),station:a2_base::Station::Forge,tier:ItemRarity::Common,makes,quantity:1,difficulty:0,minutes:60,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});
        }
        content.retired.push(crate::RetiredId::Item(ItemKindId(3)));
        content
    }

    #[test]
    fn book_recipe_membership_edits_require_runtime_rebuild() {
        let mut content=shelf_lookup_content();
        content.items[4].kind=crate::ItemKind::Book;
        content.books.push(crate::BookDef {item:ItemKindId(4),craft:Some(SkillId(0)),teaches:vec![RecipeId(0)],facts:Vec::new(),min_proficiency:0,from:crate::Origin::Shop(None),copies:None,price:None});
        content.resolve_runtime().unwrap();content.validate_runtime_cache().unwrap();
        content.books[0].teaches.push(RecipeId(1));
        assert!(content.validate_runtime_cache().unwrap_err().contains("stale"));
    }

    #[test]
    fn hazard_and_preparation_lookups_answer_as_a_scan_does() {
        let mut content=shelf_lookup_content();
        content.conditions.push(crate::ConditionDef {id:ConditionId(0),name:"food-poisoned".into(),title:String::new(),slot:None,describe:String::new(),lasts_minutes:60,graded:false,modifiers:Vec::new(),in_a_fight:None,then:None});
        content.ingredients.push(crate::IngredientDef {item:ItemKindId(0),group:Some(crate::FoodGroup::Greens),from:crate::Origin::Shop(None)});
        content.ingredients.push(crate::IngredientDef {item:ItemKindId(2),group:Some(crate::FoodGroup::Greens),from:crate::Origin::Shop(None)});
        content.ingredients.push(crate::IngredientDef {item:ItemKindId(1),group:None,from:crate::Origin::Shop(None)});
        content.hazards.push(crate::HazardDef {item:ItemKindId(0),condition:ConditionId(0),chance:None,prepare:Some(crate::Preparation::Boil)});
        content.hazards.push(crate::HazardDef {item:ItemKindId(2),condition:ConditionId(0),chance:Some(300),prepare:None});
        content.recipe_steps.push(crate::RecipeStepDef {recipe:RecipeId(0),step:crate::Preparation::Boil});
        content.recipe_steps.push(crate::RecipeStepDef {recipe:RecipeId(1),step:crate::Preparation::Soak});
        content.countryside.finds.push(crate::FindDef {item:ItemKindId(4),location:LocationId(0),weather:None,after:None,hours:(0,23),lookalike:Some(crate::LookAlikeDef {item:ItemKindId(1),difficulty:500,chance:400,harm:ConditionId(0),outcome:crate::LookAlikeOutcome::Poisonous,trained:"test".into()})});
        let answers=|content:&Content|{
            let hazards:Vec<_>=(0..7).map(|raw|content.hazard(ItemKindId(raw)).map(|hazard|hazard.item.index())).collect();
            let performs:Vec<_>=(0..=u8::MAX).flat_map(|raw|crate::Preparation::ALL.iter().map(move |&step|content.performs(RecipeId(u16::from(raw)),step))).collect();
            let sound:Vec<_>=(0..7).map(|raw|content.sound_in(RecipeId(0),ItemKindId(raw))).collect();
            let doubles:Vec<_>=(0..7).map(|raw|content.double_of(ItemKindId(raw)).map(|double|double.item.index())).collect();
            let groups:Vec<_>=crate::FoodGroup::ALL.iter().map(|&group|content.ingredients.iter().filter(|row|row.group==Some(group)).map(|row|row.item).collect::<Vec<_>>()).collect();
            (hazards,performs,sound,groups,doubles)
        };
        let before=answers(&content);
        content.resolve_runtime().unwrap();
        assert_eq!(answers(&content),before,"the tables answer what a scan finds");
        // A row added since the tables were made is found by reading the pack.
        content.items.push(crate::ItemKindDef {id:ItemKindId(5),name:"item-5".into(),kind:crate::ItemKind::Ingredient,rarity:crate::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:1,sell_price:1,weapon_type:None,armor_slot:None});
        content.hazards.push(crate::HazardDef {item:ItemKindId(5),condition:ConditionId(0),chance:None,prepare:None});
        assert_eq!(answers(&content),{let mut expected=before.clone();expected.0[5]=Some(5);expected.2[5]=true;expected});
        // An edit in place needs the rebuild every runtime table needs.
        content.recipe_steps.push(crate::RecipeStepDef {recipe:RecipeId(0),step:crate::Preparation::Dress});
        let stale=content.validate_runtime_cache().unwrap_err();assert!(stale.contains("stale"),"{stale}");
        content.resolve_runtime().unwrap();
        assert_eq!(answers(&content).1,{let mut expected=before.1.clone();expected[crate::Preparation::Dress as usize]=true;expected});
    }


    fn book_lookup_content()->Content {
        let mut content=shelf_lookup_content();
        for raw in [2,4] {content.items[raw].kind=crate::ItemKind::Book;}
        content.books.push(crate::BookDef {item:ItemKindId(4),craft:None,teaches:vec![RecipeId(3),RecipeId(0),RecipeId(3),RecipeId(65_000)],facts:Vec::new(),min_proficiency:1000,from:crate::Origin::Shop(None),copies:Some(0),price:Some(40)});
        content.books.push(crate::BookDef {item:ItemKindId(2),craft:Some(SkillId(0)),teaches:vec![RecipeId(1),RecipeId(3)],facts:vec!["A remembered fact.".into()],min_proficiency:0,from:crate::Origin::Shop(None),copies:None,price:None});
        content.retired.push(crate::RetiredId::Item(ItemKindId(4)));
        content
    }

    #[test]
    fn resolved_lookups_answer_as_a_scan_does_and_an_edited_pack_is_read_the_long_way() {
        let mut content=book_lookup_content();
        content.recipes[2].makes=crate::Made::Tempering {plus:1,success:a2_base::Permille::ONE};content.recipes[4].makes=crate::Made::Tempering {plus:1,success:a2_base::Permille::ONE};
        content.ingredients.push(crate::IngredientDef {item:ItemKindId(1),group:Some(crate::FoodGroup::Greens),from:crate::Origin::Shop(None)});
        content.ingredients.push(crate::IngredientDef {item:ItemKindId(1),group:Some(crate::FoodGroup::Fowl),from:crate::Origin::Shop(None)});
        content.fish.push(crate::FishDef {item:ItemKindId(1),named:false,strength:None,lore:None});
        content.fish.push(crate::FishDef {item:ItemKindId(3),named:false,strength:None,lore:None});
        content.fish.push(crate::FishDef {item:ItemKindId(4),named:true,strength:Some(950),lore:None});
        let scans=|content:&Content| {
            let books:Vec<_>=(0..8).chain([65_000]).map(|raw|content.books.iter().position(|book|book.teaches.contains(&RecipeId(raw)))).collect();
            let items:Vec<_>=(0..7).map(|raw|(content.books.iter().position(|book|book.item==ItemKindId(raw)),
                content.ingredients.iter().find(|row|row.item==ItemKindId(raw)).and_then(|row|row.group).or_else(||(content.items.get(usize::from(raw)).is_some_and(|item|item.kind==crate::ItemKind::Ingredient)&&content.fish.iter().any(|row|row.item==ItemKindId(raw))).then_some(crate::FoodGroup::Fish)))).collect();
            let temperings:Vec<_>=(0..=u8::MAX).map(|plus|content.recipes.iter().position(|recipe|matches!(recipe.makes,crate::Made::Tempering {plus:to,..} if to==plus))).collect();
            (books,items,temperings)
        };
        let lookups=|content:&Content| {
            let position=|book:Option<&crate::BookDef>|book.map(|book|content.books.iter().position(|held|std::ptr::eq(held,book)).unwrap());
            let books:Vec<_>=(0..8).chain([65_000]).map(|raw|position(content.book_of(RecipeId(raw)))).collect();
            let items:Vec<_>=(0..7).map(|raw|(position(content.book(ItemKindId(raw))),content.food_group(ItemKindId(raw)))).collect();
            let temperings:Vec<_>=(0..=u8::MAX).map(|plus|content.tempering(plus).map(|recipe|recipe.id.index())).collect();
            (books,items,temperings)
        };
        assert_eq!(lookups(&content),scans(&content),"an unresolved pack is scanned");
        content.resolve_runtime().unwrap();
        assert!(content.runtime.tempering_at(1,content.recipes.len()).is_some()&&content.runtime.book_teaching(RecipeId(3),content.books.len()).is_some());
        assert_eq!(lookups(&content),scans(&content),"the tables keep the first match, retired or not");
        // Rows added since the tables were made are found by reading the pack.
        content.books.push(crate::BookDef {item:ItemKindId(6),craft:None,teaches:vec![RecipeId(5)],facts:Vec::new(),min_proficiency:0,from:crate::Origin::Shop(None),copies:None,price:None});
        content.ingredients.push(crate::IngredientDef {item:ItemKindId(6),group:Some(crate::FoodGroup::Grain),from:crate::Origin::Shop(None)});
        // So is a row whose edit undid what the table found in it.
        content.recipes[2].makes=crate::Made::Item(ItemKindId(0));
        assert_eq!(lookups(&content),scans(&content),"an edited pack is read the long way");
        // A row edited in place into a new answer needs the rebuild every runtime table needs.
        content.recipes[5].makes=crate::Made::Tempering {plus:7,success:a2_base::Permille::ONE};
        assert!(content.validate_runtime_cache().unwrap_err().contains("stale"));
        content.resolve_runtime().unwrap();
        assert_eq!(lookups(&content),scans(&content));
    }

    #[test]
    fn book_recipe_membership_matches_raw_books_without_filtering_availability_or_retirement() {
        let mut content=book_lookup_content();
        assert!(!content.trade_recipe(&content.recipes[0]),"the raw query works before resolving content");
        assert!(std::panic::catch_unwind(||content.runtime.book_taught_recipes()).is_err());
        content.resolve_runtime().unwrap();
        assert_eq!(content.runtime.book_taught_recipes(),[RecipeId(0),RecipeId(1),RecipeId(3),RecipeId(65_000)]);
        for raw in [0,1,2,3,4,5,65_000,u16::MAX] {
            let mut recipe=content.recipes[0].clone();recipe.id=RecipeId(raw);
            assert_eq!(content.runtime.book_taught_recipes().binary_search(&recipe.id).is_err(),content.trade_recipe(&recipe));
        }
        content.books[0].teaches.push(RecipeId(2));
        assert!(!content.trade_recipe(&content.recipes[2]),"the raw query reads live book edits");
        assert!(content.runtime.book_taught_recipes().binary_search(&RecipeId(2)).is_err());
        content.resolve_runtime().unwrap();
        assert!(content.runtime.book_taught_recipes().binary_search(&RecipeId(2)).is_ok());
        for book in &mut content.books {book.teaches.clear();}
        content.resolve_runtime().unwrap();
        assert!(content.runtime.book_taught_recipes().is_empty(),"facts do not teach recipes");
        let mut empty=Content::empty("no-books");empty.resolve_runtime().unwrap();
        assert!(empty.runtime.book_taught_recipes().is_empty());
    }

    #[test]
    fn book_recipe_membership_rebuilds_without_changing_pack_bytes_or_omitting_heap_backing() {
        let mut content=book_lookup_content();let bytes=content.to_bytes();
        content.resolve_runtime().unwrap();assert_eq!(content.to_bytes(),bytes);
        assert!(Content::from_bytes(&bytes).unwrap_err().to_string().contains("recipes reference 65000"));
        content.books[0].teaches.retain(|id|*id!=RecipeId(65_000));
        content.resolve_runtime().unwrap();let bytes=content.to_bytes();
        assert_eq!(Content::from_bytes(&bytes).unwrap(),content);
        let mut without=content.runtime.clone();without.book_recipe_ids.as_mut().unwrap().reserve(7);let before=without.heap_bytes();
        let expected=without.book_recipe_ids.as_ref().unwrap().capacity()*core::mem::size_of::<RecipeId>();
        without.book_recipe_ids=None;
        assert_eq!(before-without.heap_bytes(),u64::try_from(expected).unwrap());
        content.books[0].teaches.reverse();content.books[0].teaches.push(RecipeId(0));
        content.books[0].copies=Some(8);content.books[0].price=Some(80);content.books[0].craft=Some(SkillId(0));content.books[0].min_proficiency=0;
        content.retired.retain(|id|*id!=crate::RetiredId::Item(ItemKindId(4)));
        content.validate_runtime_cache().unwrap();
        content.books[1].teaches.clear();
        assert!(content.validate_runtime_cache().unwrap_err().contains("stale"));
        content.resolve_runtime().unwrap();
        assert_eq!(content.runtime.book_taught_recipes(),[RecipeId(0),RecipeId(3)]);
        content.books.clear();assert!(content.validate_runtime_cache().unwrap_err().contains("stale"));
        content.resolve_runtime().unwrap();assert!(content.runtime.book_taught_recipes().is_empty());
        assert_eq!(Content::from_bytes(&content.to_bytes()).unwrap(),content);
    }

    #[test]
    fn skill_recipe_groups_match_source_order_without_filtering_bespoke_or_retired_rows() {
        let mut content=shelf_lookup_content();
        for (raw,name) in [(1,"smithing"),(2,"empty")] {content.skills.push(crate::SkillDef {id:SkillId(raw),name:name.into()});}
        content.recipes[1].craft=SkillId(1);content.recipes[3].craft=SkillId(1);
        content.resolve_runtime().unwrap();
        for raw in 0..3 {
            let skill=SkillId(raw);
            let scanned:Vec<_>=content.recipes.iter().filter(|recipe|recipe.craft==skill).map(|recipe|recipe.id).collect();
            assert_eq!(content.runtime.recipes_for_skill(skill),scanned);
        }
        assert_eq!(content.runtime.recipes_for_skill(SkillId(0)),[RecipeId(0),RecipeId(2),RecipeId(4),RecipeId(5)]);
        assert!(content.runtime.recipes_for_skill(SkillId(2)).is_empty());
        let mut empty=Content::empty("no-skills");empty.resolve_runtime().unwrap();
        assert!(empty.runtime.recipes_by_skill.as_ref().unwrap().is_empty());
    }

    #[test]
    fn skill_recipe_groups_rebuild_without_changing_pack_bytes_or_omitting_heap_backing() {
        let mut content=shelf_lookup_content();content.skills.push(crate::SkillDef {id:SkillId(1),name:"smithing".into()});
        let bytes=content.to_bytes();content.resolve_runtime().unwrap();assert_eq!(content.to_bytes(),bytes);
        let mut loaded=Content::from_bytes(&bytes).unwrap();assert_eq!(loaded,content);
        loaded.recipes[0].craft=SkillId(1);
        assert!(loaded.validate_runtime_cache().unwrap_err().contains("stale"));
        loaded.resolve_runtime().unwrap();loaded.validate_runtime_cache().unwrap();
        assert_eq!(loaded.runtime.recipes_for_skill(SkillId(1)),[RecipeId(0)]);
        let mut added=loaded.recipes[1].clone();added.id=RecipeId(u16::try_from(loaded.recipes.len()).unwrap());added.name="added".into();added.craft=SkillId(1);loaded.recipes.push(added);
        assert!(loaded.validate_runtime_cache().unwrap_err().contains("stale"));
        loaded.resolve_runtime().unwrap();
        assert_eq!(loaded.runtime.recipes_for_skill(SkillId(1)),[RecipeId(0),RecipeId(6)]);
        assert_eq!(Content::from_bytes(&loaded.to_bytes()).unwrap(),loaded);
        let mut without=loaded.runtime.clone();let before=without.heap_bytes();
        let groups=without.recipes_by_skill.as_ref().unwrap();
        let expected=groups.capacity()*core::mem::size_of::<Vec<RecipeId>>()+groups.iter().map(|ids|ids.capacity()*core::mem::size_of::<RecipeId>()).sum::<usize>();
        without.recipes_by_skill=None;
        assert_eq!(before-without.heap_bytes(),u64::try_from(expected).unwrap());
    }

    #[test]
    fn skill_recipe_groups_fail_when_unresolved_or_when_the_skill_reference_is_invalid() {
        let mut content=shelf_lookup_content();
        assert!(std::panic::catch_unwind(||content.runtime.recipes_for_skill(SkillId(0))).is_err());
        content.resolve_runtime().unwrap();
        assert!(std::panic::catch_unwind(||content.runtime.recipes_for_skill(SkillId(1))).is_err());
        content.recipes[0].craft=SkillId(1);
        assert!(content.resolve_runtime().unwrap_err().contains("recipe skill"));
    }

    #[test]
    fn shelf_indexes_match_raw_first_lookup_and_recipe_source_order() {
        let mut content=shelf_lookup_content();
        content.remedies.push(crate::RemedyDef {kind:crate::RemedyKind::NerveDraught,..content.remedies[1].clone()});
        content.resolve_runtime().unwrap();
        for raw in [0,1,2,3,4,u16::MAX] {
            let item=ItemKindId(raw);
            let indexed=content.runtime.remedy_index(item).map(|index|&content.remedies[index]);
            assert_eq!(indexed,content.remedy(item));
        }
        let scanned:Vec<_>=content.recipes.iter().filter(|recipe|matches!(recipe.makes,crate::Made::Item(item) if content.remedy(item).is_some())).map(|recipe|recipe.id).collect();
        assert_eq!(content.runtime.remedy_recipes(),scanned);
        assert_eq!(scanned,[RecipeId(0),RecipeId(3),RecipeId(5)]);
        let mut empty=Content::empty("empty-shelf");empty.resolve_runtime().unwrap();
        assert_eq!(empty.runtime.remedy_index(ItemKindId(0)),None);
        assert!(empty.runtime.remedy_recipes().is_empty());
    }

    #[test]
    fn shelf_indexes_preserve_pack_bytes_and_rebuild_after_key_edits() {
        let mut content=shelf_lookup_content();let bytes=content.to_bytes();
        content.resolve_runtime().unwrap();assert_eq!(content.to_bytes(),bytes);
        let mut loaded=Content::from_bytes(&bytes).unwrap();assert_eq!(loaded,content);
        loaded.remedies[0].item=ItemKindId(4);
        loaded.items[3].kind=crate::ItemKind::Weapon;loaded.items[4].kind=crate::ItemKind::Consumable;
        assert!(loaded.validate_runtime_cache().unwrap_err().contains("stale"));
        loaded.resolve_runtime().unwrap();loaded.validate_runtime_cache().unwrap();
        assert_eq!(loaded.runtime.remedy_index(ItemKindId(3)),None);
        assert_eq!(loaded.runtime.remedy_index(ItemKindId(4)),Some(0));
        assert_eq!(loaded.runtime.remedy_recipes(),[RecipeId(3)]);
        assert_eq!(loaded.runtime.remedy_crafts(),[loaded.recipes[3].craft]);
        loaded.recipes[3].makes=crate::Made::Part(a2_base::Part::Fittings);
        assert!(loaded.validate_runtime_cache().unwrap_err().contains("stale"));
        loaded.resolve_runtime().unwrap();assert!(loaded.runtime.remedy_recipes().is_empty());
        assert_eq!(Content::from_bytes(&loaded.to_bytes()).unwrap(),loaded);
    }

    #[test]
    fn shelf_indexes_require_resolution_and_reject_invalid_table_references() {
        let mut content=shelf_lookup_content();
        assert!(std::panic::catch_unwind(||content.runtime.remedy_index(ItemKindId(1))).is_err());
        assert!(std::panic::catch_unwind(||content.runtime.remedy_recipes()).is_err());
        content.remedies[0].item=ItemKindId(u16::MAX);
        assert!(content.resolve_runtime().unwrap_err().contains("remedy item"));
        content=shelf_lookup_content();content.recipes[0].id=RecipeId(99);
        assert!(content.resolve_runtime().unwrap_err().contains("recipe id"));
        content=shelf_lookup_content();content.recipes[0].makes=crate::Made::Item(ItemKindId(u16::MAX));
        assert!(content.resolve_runtime().unwrap_err().contains("recipe item"));
    }

    #[test]
    fn shelf_index_backing_is_included_in_shared_pack_heap_bytes() {
        let mut content=shelf_lookup_content();content.resolve_runtime().unwrap();
        let before=content.runtime.heap_bytes();
        let positions=content.runtime.remedy_positions.as_ref().unwrap();
        let recipes=content.runtime.remedy_recipe_ids.as_ref().unwrap();
        let expected=positions.capacity()*core::mem::size_of::<Option<u16>>()+recipes.capacity()*core::mem::size_of::<RecipeId>();
        content.runtime.remedy_positions=None;content.runtime.remedy_recipe_ids=None;
        assert_eq!(before-content.runtime.heap_bytes(),u64::try_from(expected).unwrap());
    }

    fn steadiness_content()->Content {
        use crate::stats::{ModifierDef,ModifierKind,Stat};
        let mut content=Content::empty("steadiness-sources");
        for raw in 0..3 {
            content.traits.push(crate::TraitDef::axis(TraitId(raw),&format!("source-{raw}")));
            content.conditions.push(crate::ConditionDef {id:ConditionId(raw),name:format!("condition-{raw}"),title:String::new(),slot:None,describe:String::new(),lasts_minutes:1,graded:true,modifiers:Vec::new(),in_a_fight:None,then:None});
        }
        let modifier=|stat,kind,amount,per_level|ModifierDef {stat,kind,amount,per_level};
        content.traits[1].modifiers=vec![modifier(Stat::Haggle,ModifierKind::Flat,5,true)];
        content.traits[2].modifiers=vec![modifier(Stat::FatigueRate,ModifierKind::Scale,250,false),modifier(Stat::Steadiness,ModifierKind::Flat,0,false)];
        content.conditions[1].modifiers=vec![modifier(Stat::StressGain,ModifierKind::Scale,-250,false)];
        content.conditions[2].modifiers=vec![modifier(Stat::Steadiness,ModifierKind::Scale,-100,true),modifier(Stat::RestRate,ModifierKind::Flat,2,false)];
        content
    }

    #[test]
    fn steadiness_source_masks_include_only_matching_rows_even_at_zero_amount() {
        let mut content=steadiness_content();content.resolve_runtime().unwrap();
        for raw in 0..3 {
            assert_eq!(content.runtime.trait_modifies_steadiness(TraitId(raw)),raw==2);
            assert_eq!(content.runtime.condition_modifies_steadiness(ConditionId(raw)),raw==2);
        }
    }

    #[test]
    fn steadiness_source_masks_rebuild_on_load_and_after_definition_edits() {
        use crate::stats::{ModifierDef,ModifierKind,Stat};
        let mut content=steadiness_content();let bytes=content.to_bytes();
        content.resolve_runtime().unwrap();assert_eq!(content.to_bytes(),bytes);
        let mut loaded=Content::from_bytes(&bytes).unwrap();assert_eq!(loaded,content);
        loaded.traits[2].modifiers.retain(|modifier|modifier.stat!=Stat::Steadiness);
        loaded.conditions[0].modifiers.push(ModifierDef {stat:Stat::Steadiness,kind:ModifierKind::Flat,amount:0,per_level:true});
        assert!(loaded.validate_runtime_cache().unwrap_err().contains("stale"));
        loaded.resolve_runtime().unwrap();loaded.validate_runtime_cache().unwrap();
        assert!(!loaded.runtime.trait_modifies_steadiness(TraitId(2)));
        assert!(loaded.runtime.condition_modifies_steadiness(ConditionId(0)));
        assert_eq!(Content::from_bytes(&loaded.to_bytes()).unwrap(),loaded);
    }

    #[test]
    fn steadiness_source_masks_fail_for_unresolved_or_unknown_sources() {
        let mut content=steadiness_content();
        assert!(std::panic::catch_unwind(||content.runtime.trait_modifies_steadiness(TraitId(0))).is_err());
        assert!(std::panic::catch_unwind(||content.runtime.condition_modifies_steadiness(ConditionId(0))).is_err());
        content.resolve_runtime().unwrap();
        assert!(std::panic::catch_unwind(||content.runtime.trait_modifies_steadiness(TraitId(u16::MAX))).is_err());
        assert!(std::panic::catch_unwind(||content.runtime.condition_modifies_steadiness(ConditionId(u16::MAX))).is_err());
    }

    #[test]
    fn raid_fact_shapes_reject_old_keys_wrong_values_and_wrong_truth() {
        let mut content=Content::empty("raid-facts");
        for (id,name,value) in [(0,"raid-meeting",crate::FactType::Time),(1,"raid-meeting-location",crate::FactType::Location)] {
            let mut definition=fact(name,Some(name));definition.id=FactKindId(id);definition.args=vec![crate::FactType::Boss,crate::FactType::Player];definition.value=value;content.facts.push(definition);
        }
        content.resolve_runtime().unwrap();assert_eq!(content.validate_raid_fact_shapes(),Ok(()));
        let valid=content.clone();
        for index in 0..2 {
            content=valid.clone();content.facts[index].args=vec![crate::FactType::Boss,crate::FactType::Location];content.resolve_runtime().unwrap();assert!(content.validate_raid_fact_shapes().unwrap_err().contains("requires boss/player"));
            content=valid.clone();content.facts[index].value=crate::FactType::Moment;content.resolve_runtime().unwrap();assert!(content.validate_raid_fact_shapes().is_err());
            content=valid.clone();content.facts[index].truth=Some("boss-strength".into());content.resolve_runtime().unwrap();assert!(content.validate_raid_fact_shapes().is_err());
        }
    }

    #[test]
    fn native_receipt_schema_mismatches_are_refused_before_a_run() {
        let mut content=Content::empty("native-schema");
        content.chronicle_kinds.push(crate::ChronicleKindDef {id:ChronicleKindId(0),name:"pack-full".into(),significance:100,magnitude_curve:None,
            schema:crate::ChronicleSchemaDef {roles:vec![crate::ChronicleRoleDef {name:"carrier".into(),value_type:ChronicleValueType::Id(ChronicleDomain::Person),optional:false}],fields:vec![crate::ChronicleFieldDef {name:"count".into(),value_type:ChronicleValueType::Number,optional:false,slot:ChronicleFieldSlot::Value}],caused:false,decided_by:None},consequences:Vec::new()});
        assert!(content.resolve_runtime().unwrap_err().contains("native receipt"));
        assert!(matches!(Content::from_bytes(&content.to_bytes()),Err(crate::LoadError::Runtime(error)) if error.contains("native receipt")));
    }

    #[test]
    fn loading_rebuilds_references_without_changing_pack_bytes() {
        let mut content = Content::empty("runtime");
        content.facts.push(fact("player-skill", Some("player-skill")));
        let bytes = content.to_bytes();
        content.resolve_runtime().unwrap();
        assert_eq!(content.runtime.fact(FactName::PlayerSkill), Some(FactKindId(0)));
        assert_eq!(content.runtime.truth(FactKindId(0)), Some(Truth::PlayerSkill));
        assert_eq!(content.to_bytes(), bytes);
        assert_eq!(Content::from_bytes(&bytes).unwrap(), content);
    }

    #[test]
    fn edits_require_rebuilding_before_a_pack_is_shared() {
        let mut content = Content::empty("runtime");
        content.facts.push(fact("player-skill", Some("player-skill")));
        assert!(content.validate_runtime_cache().unwrap_err().contains("stale"));
        content.resolve_runtime().unwrap();
        content.validate_runtime_cache().unwrap();
        content.facts[0].truth = Some("route".into());
        assert!(content.validate_runtime_cache().unwrap_err().contains("stale"));
        content.resolve_runtime().unwrap();
        content.validate_runtime_cache().unwrap();
        assert_eq!(content.runtime.truth(FactKindId(0)), Some(Truth::Route));
    }

    #[test]
    fn unknown_executable_name_is_a_load_error() {
        let mut content = Content::empty("runtime");
        content.facts.push(fact("player-skill", Some("player-skil")));
        assert!(matches!(Content::from_bytes(&content.to_bytes()), Err(LoadError::Runtime(message)) if message.contains("player-skil")));
    }

    #[test]
    fn method_arguments_resolve_on_load_and_unknown_arguments_fail() {
        use crate::{GoalDef, MethodDef, StepDef, StepOperator, VerbDef, VerbKind};
        let mut content = Content::empty("method-argument");
        content.goals.push(GoalDef { id: GoalKindId(0), name: "ongoing-goal".into(), complete: "ongoing".into(), abandon_after_failures: 0, abandon_if: Vec::new(), methods: vec![MethodId(0)] });
        content.verbs.push(VerbDef { id: VerbId(0), name: "propose".into(), kind: VerbKind::Act, resolver: "propose".into(), describe: "propose".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: Vec::new(), chronicles: Vec::new() });
        content.methods.push(MethodDef {says: String::new(),  id: MethodId(0), name: "purchase".into(), goal: GoalKindId(0), min_minutes: 0, considerations: Vec::new(), steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: None, argument: Some("buy-materials".into()), until: None }] });
        let bytes = content.to_bytes();
        let loaded = Content::from_bytes(&bytes).unwrap();
        assert_eq!(loaded.runtime.step(MethodId(0), 0).argument, Some(StepArgument::BuyMaterials));
        assert_eq!(loaded.to_bytes(), bytes);
        content.methods[0].steps[0].argument = Some("buy-materals".into());
        assert!(matches!(Content::from_bytes(&content.to_bytes()), Err(LoadError::Runtime(message)) if message.contains("buy-materals")));
        content.methods[0].steps[0].argument = Some("friend".into());
        content.verbs[0].resolver = "buy".into();
        assert!(matches!(Content::from_bytes(&content.to_bytes()), Err(LoadError::Runtime(message)) if message.contains("unsupported buy argument friend")));
    }

    #[test]
    fn required_definition_typo_is_rejected_before_execution() {
        let mut content = Content::empty("runtime");
        content.facts.push(fact("player-skil", Some("player-skill")));
        content.resolve_runtime().unwrap();
        assert!(content.validate_runtime().is_err());
        assert_eq!(content.runtime.fact(FactName::PlayerSkill), None);
    }

    #[test]
    fn local_attention_rejects_negative_authored_capacity_even_beyond_the_population() {
        let mut content=Content::empty("attention");content.population.count=2;
        content.curves.push(crate::CurveDef {id:CurveId(0),name:CurveName::LocalAttentionStrangers.name().into(),curve:a2_base::Curve::new(&[(0,32),(40,-1),(80,32)]).unwrap()});
        assert!(content.resolve_runtime().unwrap_err().contains("local-attention-strangers"));
        content.curves[0].curve=a2_base::Curve::new(&[(0,0),(80,0)]).unwrap();
        content.resolve_runtime().unwrap();
        assert_eq!(content.runtime.curve(CurveName::LocalAttentionStrangers),Some(CurveId(0)));
    }

    #[test]
    fn duplicate_known_names_and_invalid_table_ids_are_rejected() {
        let mut content = Content::empty("runtime");
        content.facts.push(fact("player-skill", None));
        let mut duplicate = fact("player-skill", None);
        duplicate.id = FactKindId(1);
        content.facts.push(duplicate);
        assert!(content.resolve_runtime().unwrap_err().contains("duplicate runtime name"));
        content.facts.pop();
        content.facts[0].id = FactKindId(1);
        assert!(content.resolve_runtime().unwrap_err().contains("table index"));
    }
}

//! The authored purposes and favourable directions of draws involving a person.

use a2_base::rng::RngTag;
use serde::{Deserialize, Serialize};

spelled!(
    /// One existing draw; several purposes may share a stream and its total order.
    DrawKind {
        EncounterCount => "encounter-count",
        EncounterKind => "encounter-kind",
        DropCol => "drop-col",
        DropItem => "drop-item",
        GameGrade => "game-grade",
        Upgrade => "upgrade",
        Making => "making",
        RawRisk => "raw-risk",
        SecretSlip => "secret-slip",
        SlippedSecret => "slipped-secret",
        Infection => "infection",
        RotLimb => "rot-limb",
        ForageYield => "forage-yield",
        ForageKind => "forage-kind",
        ForageGrade => "forage-grade",
        ForageKey => "forage-key",
        ForageRoute => "forage-route",
        Route => "route",
        HiddenWater => "hidden-water",
        Bite => "bite",
        FishKind => "fish-kind",
        FishContest => "fish-contest",
        FishGrade => "fish-grade",
        FishKey => "fish-key",
        FindKey => "find-key",
        BookNotice => "book-notice",
        ChestNotice => "chest-notice", ChestFavourite => "chest-favourite",
        TrapNotice => "trap-notice",
        TrapTarget => "trap-target",
        TrapEncounter => "trap-encounter",
        HiddenRoom => "hidden-room",
        Spring => "spring",
        Cache => "cache",
        Collapse => "collapse",
        Flooded => "flooded",
        Stranger => "stranger",
        Meeting => "meeting",
        Gossip => "gossip",
        Fortune => "fortune", FortuneKind => "fortune-kind", FortuneChoice => "fortune-choice",
        Moment => "moment",
        NerveHold => "nerve-hold", NerveEntry => "nerve-entry",
        CrimeNotice => "crime-notice", BribeSilence => "bribe-silence",
        StalkFind => "stalk-find", StalkKind => "stalk-kind", StalkGrade => "stalk-grade"
    }
);
spelled!(
    /// Which outcome favours the person. A choice has no numeric ordering of merit.
    GoodDraw { Success => "success", Failure => "failure", Higher => "higher", Lower => "lower", Choice => "choice" }
);
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChanceRuleDef { pub kind: DrawKind, pub tag: RngTag, pub good: GoodDraw, pub lean:u16 }
impl crate::Content {
    pub fn chance_rule(&self, kind: DrawKind) -> &ChanceRuleDef {
        self.chance_rules.iter().find(|rule| rule.kind == kind).unwrap_or_else(|| panic!("missing chance rule {}", kind.name()))
    }
}

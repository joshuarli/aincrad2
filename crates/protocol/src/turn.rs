//! What a controller submits at a decision point, and what it gets back.

use a2_base::ids::{
    BossId, CommitmentId, FactKindId, ItemId, ItemKindId, LocationId, MessageId, PlayerId, QuestId,
    SkillId, StoryletId, VendorId,
};
use a2_base::{Permille, SimTime};
use serde::{Deserialize, Serialize};

/// Contract types: serde, plus TypeScript with `typescript` and JSON Schema with `schema`.
/// Fields stay snake_case on the wire; enums add `rename_all = "kebab-case"`
/// so variants are kebab-case.
macro_rules! contract {
    ($($item:item)*) => {$(
        #[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        #[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        $item
    )*};
}

contract! {
    /// One decision: any number of instant acts, then exactly one time-consuming action.
    pub struct Turn {
        #[cfg_attr(feature = "schema", schemars(length(max = 32)))]
        pub acts: Vec<Act>,
        pub action: Action,
    }

    /// Time-consuming verbs. Exactly one per turn. Ignored for party/raid members
    /// (the leader's action drives the group); their acts still apply.
    #[serde(rename_all = "kebab-case")]
    pub enum Action {
        Travel { to: LocationId },
        Rest { hours: u8 },
        Hunt { hours: u8 },
        Explore,
        HangOut { slot: u8 },
        Upgrade { item: ItemId, plus: u8, commission: Option<CommitmentId> },
        Repair { item: ItemId },
        WriteGuide { facts: Vec<FactRef> },
        CopyGuide { item: ItemId },
        FightBoss,
        Wait { minutes: u16 },
        /// Set bones and dress wounds that will not mend rightly untended: the actor's
        /// own, or those of someone who is here.
        Treat { patient: PlayerId },
        /// Bed rest at an inn: everything rest restores, and wounds mend faster for it.
        RestToHeal { hours: u8 },
        /// Make and fit a part for someone here who has lost one (`part` as their
        /// injuries name it). Needs Smithing; the patient pays unless it is the smith.
        CraftProsthetic { patient: PlayerId, part: u8 },
        /// One choice in a fight that is waiting on this player: `option` indexes the
        /// `options` of the observation's `battle`, and `aim` is one of that option's
        /// `aims`. It is the only action accepted while a fight waits, and is refused
        /// at any other time.
        BattleMove { option: u16, aim: Option<String> },
    }

    /// Instant verbs, applied in order. A failing act has no effect and does not
    /// stop the acts after it.
    #[serde(rename_all = "kebab-case")]
    pub enum Act {
        Buy { vendor: VendorId, item: ItemKindId, qty: u16 },
        Sell { vendor: VendorId, item: ItemKindId, qty: u16 },
        TakeQuest { quest: QuestId },
        TurnIn { quest: QuestId },
        Equip { item: ItemId },
        Use { kind: ItemKindId },
        Read { item: ItemId },
        SetSkillSlot { slot: u8, skill: SkillId },
        SetPolicy { policy: Policy },
        /// Without `value`, shares the teller's own belief; with it, asserts that value.
        /// `via` names the offer storylet that produced it, if any (for realization).
        Tell { to: PlayerId, facts: Vec<Assertion>, via: Option<StoryletId> },
        /// `via` names the offer storylet that produced it, if any (for realization).
        Propose { to: PlayerId, proposal: Proposal, via: Option<StoryletId> },
        Reply { message: MessageId, accept: bool },
        Withdraw { commitment: CommitmentId },
        LeaveParty,
        AnnounceRaid { boss: BossId, at: LocationId, window: Window },
        NpcService { vendor: VendorId, service: NpcService, item: ItemId },
    }

    #[serde(rename_all = "kebab-case")]
    pub enum NpcService {
        Upgrade { plus: u8 },
        Repair,
    }

    /// Identifies a fact (mirror of the simulation's `FactKey`).
    pub struct FactRef {
        pub kind: FactKindId,
        pub a: u32,
        pub b: u32,
    }

    pub struct Assertion {
        pub fact: FactRef,
        pub value: Option<i32>,
    }

    /// Reflexes applied inside episodes without consulting a controller.
    pub struct Policy {
        pub potion_below: Permille,
        pub retreat_below: Permille,
        pub tavern_talk: u8,
        pub share: ShareMode,
        pub fights: FightMode,
    }

    /// Who makes this player's choices inside a fight.
    #[serde(rename_all = "kebab-case")]
    pub enum FightMode {
        /// Habit: the fighting doctrine every combatant has. A fight never waits.
        Habit,
        /// Each of the player's decisions in a fight is put to their controller as a
        /// `battle` request and answered with `battle-move`.
        ByHand,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum ShareMode {
        Open,
        Guarded,
        Secretive,
    }

    pub struct Window {
        pub start: SimTime,
        pub end: SimTime,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum Good {
        Col { amount: u32 },
        Items { kind: ItemKindId, qty: u16 },
        Item { item: ItemId },
        Fact { fact: FactRef },
    }

    pub struct Bundle {
        pub goods: Vec<Good>,
    }

    /// Accepted proposals create commitments with explicit obligations.
    #[serde(rename_all = "kebab-case")]
    pub enum Proposal {
        Exchange { give: Bundle, want: Bundle, at: LocationId, window: Window },
        Commission { item: ItemId, plus: u8, materials: Bundle, payment: Bundle, at: LocationId, window: Window },
        Pay { amount: u32, at: LocationId, window: Window },
        Meet { at: LocationId, window: Window },
        /// Travel together (as a party) to `to` within the window; `payment` on arrival.
        Escort { to: LocationId, payment: Bundle, window: Window },
        PartyInvite,
        Friend,
        RaidSignup { boss: BossId },
    }

    /// Why an act or action did not happen. Fed back into the next observation.
    #[serde(rename_all = "kebab-case")]
    pub enum Failure {
        TargetUnavailable,
        NotAtLocation,
        NotAllowedHere,
        UnknownRoute,
        InsufficientCol,
        MissingItems,
        MissingSkill,
        WeaponBroken,
        PartyFull,
        BossEngaged,
        LieNotAllowed,
        InvalidParams,
    }

    /// Result of applying a turn.
    pub struct TurnReport {
        /// `(index into acts, failure)` for each act that failed.
        pub act_failures: Vec<(u8, Failure)>,
        pub action_failure: Option<Failure>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumable_use_names_a_stack_kind() {
        let value = serde_json::json!({"use":{"kind":4}});
        let act: Act = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(act).unwrap(), value);
        assert!(serde_json::from_value::<Act>(serde_json::json!({"use":{"item":4}})).is_err());
    }

    #[test]
    fn raid_announcement_carries_an_explicit_meeting() {
        let value = serde_json::json!({"announce-raid":{"boss":0,"at":2,"window":{"start":60,"end":120}}});
        let act: Act = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(act).unwrap(), value);
        assert!(serde_json::from_value::<Act>(serde_json::json!({"announce-raid":{"boss":0}})).is_err());
    }

    #[test]
    fn a_move_in_a_fight_is_a_turn_like_any_other_on_the_wire() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/battle-move.json")).unwrap();
        let turn: Turn = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(turn, Turn { acts: Vec::new(), action: Action::BattleMove { option: 2, aim: Some("limb".into()) } });
        assert_eq!(serde_json::to_value(turn).unwrap(), value);
        // A blow that is not aimed says so with nothing, written or left out.
        for unaimed in [serde_json::json!({"battle-move":{"option":2}}), serde_json::json!({"battle-move":{"option":2,"aim":null}})] {
            assert_eq!(serde_json::from_value::<Action>(unaimed).unwrap(), Action::BattleMove { option: 2, aim: None });
        }
        assert!(serde_json::from_value::<Action>(serde_json::json!({"battle-move":{"option":2,"target":1}})).is_err(), "the option already names its target");
    }

    #[test]
    fn shared_conformance_fixture_roundtrips() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/turn.json")).unwrap();
        let turn: Turn = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(turn).unwrap(), value);
    }

    #[test]
    fn invalid_policy_and_unknown_turn_fields_are_rejected() {
        let mut value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/turn.json")).unwrap();
        value["acts"][2]["set-policy"]["policy"]["potion_below"] = serde_json::json!(1001);
        assert!(serde_json::from_value::<Turn>(value).is_err());
        let value = serde_json::json!({"acts":[],"action":{"hunt":{"hours":3,"cheat":true}}});
        assert!(serde_json::from_value::<Turn>(value).is_err());
        let value = serde_json::json!({"acts":[],"action":"explore","truth":true});
        assert!(serde_json::from_value::<Turn>(value).is_err());
    }

    #[test]
    fn wire_format_is_externally_tagged_kebab_case() {
        let t = Turn {
            acts: vec![
                Act::Reply {
                    message: MessageId(912),
                    accept: true,
                },
                Act::LeaveParty,
            ],
            action: Action::Hunt { hours: 3 },
        };
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(
            json,
            r#"{"acts":[{"reply":{"message":912,"accept":true}},"leave-party"],"action":{"hunt":{"hours":3}}}"#
        );
        let back: Turn = serde_json::from_str(&json).unwrap();
        assert_eq!(back, t);
    }

    /// Telling a belief and explicitly asserting another value share one wire shape.
    #[test]
    fn protocol_doc_example_matches() {
        let doc = r#"{
          "acts": [
            { "reply": { "message": 912, "accept": true } },
            { "tell": { "to": 23, "facts": [ { "fact": { "kind": 0, "a": 4, "b": 0 }, "value": null } ], "via": null } },
            { "tell": { "to": 40, "facts": [ { "fact": { "kind": 2, "a": 4, "b": 0 }, "value": 9 } ], "via": null } }
          ],
          "action": { "hunt": { "hours": 3 } }
        }"#;
        let fact = |kind, value| Assertion {
            fact: FactRef {
                kind: FactKindId(kind),
                a: 4,
                b: 0,
            },
            value,
        };
        let expected = Turn {
            acts: vec![
                Act::Reply {
                    message: MessageId(912),
                    accept: true,
                },
                Act::Tell {
                    to: PlayerId(23),
                    facts: vec![fact(0, None)],
                    via: None,
                },
                Act::Tell {
                    to: PlayerId(40),
                    facts: vec![fact(2, Some(9))],
                    via: None,
                },
            ],
            action: Action::Hunt { hours: 3 },
        };
        let parsed: Turn = serde_json::from_str(doc).unwrap();
        assert_eq!(parsed, expected);
    }
}

//! What a controller submits at a decision point, and what it gets back.

use a2_base::ids::{
    BossId, DeedKindId, EventId, GroupId, CommitmentId, DwellingId, FactKindId, IncidentKindId, ItemId, ItemKindId, LocationId, MessageId, PastimeId, PlayerId, QuestId,
    MomentId, MonsterId, PlotId, PostingId, RecipeId, SkillId, StoryletId, VendorId, WaterId,
};
use a2_base::{GroupLoot, Lodging, Part, Permille, SimTime, Stock};
use serde::{Deserialize, Serialize};

fn cite_by_default()->bool {true}

/// Contract types: serde. Fields stay snake_case on the wire; enums add `rename_all = "kebab-case"`
/// so variants are kebab-case.
macro_rules! contract {
    ($($item:item)*) => {$(
        #[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        $item
    )*};
}

contract! {
    /// One decision: any number of instant acts, then exactly one time-consuming action.
    pub struct Turn {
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
        Repair { item: ItemId },
        WriteGuide { facts: Vec<FactRef> },
        CopyGuide { item: ItemId },
        FightBoss,
        Wait { minutes: u16 },
        /// Tend someone who is here, the actor included: stop a bleed, dress every open
        /// wound, set what wants setting and end an infection the care is good enough
        /// for. `care` says whose hands do it.
        Treat { patient: PlayerId, #[serde(default)] care: Care },
        /// Go off the path after what grows in the place the actor is in.
        Forage { hours: u8 },
        /// Bed rest at an inn: everything rest restores, and wounds mend faster for it.
        RestToHeal { hours: u8 },
        /// One choice in a fight that is waiting on this player: `option` indexes the
        /// `options` of the observation's `battle`, and `aim` is one of that option's
        /// `aims`. It is the only action accepted while a fight waits, and is refused
        /// at any other time.
        BattleMove { option: u32, instance:u32, target:Option<u16>, aim: Option<String> },
        /// Make what a recipe makes, at a station for it. `item` is the piece worked on
        /// when the recipe tempers one; with any other recipe it is a made thing of the
        /// recipe's own kind, taken apart to learn how it was made. `patient` is who a
        /// made limb is fitted to, and `commission` the order the work fills.
        Make { recipe: RecipeId, item: Option<ItemId>, patient: Option<PlayerId>, commission: Option<CommitmentId> },
        /// Fish a water of the place the actor is in.
        Fish { water: WaterId, hours: u8 },
        /// Spend the hours at a pastime.
        Relax { pastime: PastimeId, hours: u8 },
        /// Share food with a friend at an authored view.
        Picnic { moment: MomentId, food: ItemKindId, grade: u8, with: PlayerId },
        Confide {to:PlayerId},
        KeepWake {dead:PlayerId},
        Relationship {commitment:CommitmentId},
        CareForSpouse,
        /// Go quietly after the game of the field the actor is in, and dress what is taken.
        Stalk { hours: u8 },
        /// Work a garden plot where the actor stands: sow it, tend what stands in it, or
        /// bring in what is ripe.
        Garden { plot: PlotId, work: GardenWork },
        /// Keep the counter the actor keeps, where they stand, serving whoever orders:
        /// each hour of it serves the pack's diners an hour.
        KeepCounter { hours: u8 },
    }

    /// What is done at a garden plot. `sow` names the seed sown, which says the crop.
    #[serde(rename_all = "kebab-case")]
    #[derive(Copy)]
    pub enum GardenWork { Sow { seed: ItemKindId }, Tend, Harvest }

    /// Instant verbs, applied in order. A failing act has no effect and does not
    /// stop the acts after it.
    #[serde(rename_all = "kebab-case")]
    pub enum Act {
        SetSupportAvailability {available:bool},
        SetRomanticPreference {preference:crate::RomanticPreference},
        Lift {from:PlayerId,goods:Bundle},
        Steal {target:crate::StoreTarget,goods:Bundle},
        Rob {from:PlayerId,goods:Bundle},
        Accuse {person:PlayerId,fact:FactRef},
        AnswerPosting {posting:PostingId,facts:Vec<FactRef>},
        AttackPlayer {target:PlayerId,situation:crate::AttackSituation},
        PostBounty {target:PlayerId,amount:u32},
        /// Name a discovery you were the first person in this world to see.
        NameMoment { moment: MomentId, name: String },
        /// Give a keepsake to someone standing beside you.
        GiveKeepsake { item: ItemId, to: PlayerId },
        /// Give one owned serving or a unique keepsake to someone beside you.
        GiveGift { gift: Gift, to: PlayerId },
        ThrowTreat { monster: MonsterId, kind: ItemKindId, grade: u8 },
        /// Present a cooked serving you hold at the cook-off of the town where you stand, on a
        /// feast day before it is judged, once a day. It stays yours, for the feast.
        EnterCookOff { kind: ItemKindId, grade: u8 },
        Buy { vendor: VendorId, item: ItemKindId, qty: u16 },
        Sell { vendor: VendorId, item: ItemKindId, qty: u16 },
        TakeQuest { quest: QuestId },
        TurnIn { quest: QuestId },
        Equip { item: ItemId },
        Light {kind:ItemKindId},
        /// Use one remedy of a kind and grade the actor carries, outside a fight: on
        /// themself, or on someone who is where they are.
        Use { kind: ItemKindId, grade: u8, on: Option<PlayerId> },
        Read { item: ItemId },
        SetSkillSlot { slot: u8, skill: SkillId },
        SetPolicy { policy: Policy },
        /// Without `value`, shares the teller's own belief; with it, asserts that value.
        /// `incidents` are particular acts the teller holds, said beside the facts.
        /// `via` names the offer storylet that produced it, if any (for realization).
        Tell { to: PlayerId, facts: Vec<Assertion>, incidents: Vec<IncidentAssertion>, via: Option<StoryletId> },
        /// `via` names the offer storylet that produced it, if any (for realization).
        Propose { to: PlayerId, proposal: Proposal, via: Option<StoryletId> },
        Reply { message: MessageId, accept: bool },
        Withdraw { commitment: CommitmentId },
        LeaveParty,
        AskTurnBack,
        AnnounceRaid { boss: BossId, at: LocationId, window: Window },
        NpcService { vendor: VendorId, service: NpcService, item: ItemId },
        /// Eat or drink one serving of a graded thing in the pantry.
        Consume { kind: ItemKindId, grade: u8 },
        /// Take a dwelling of the place the actor is in as their home.
        Rent { dwelling: DwellingId },
        /// Give up the home.
        MoveOut,
        /// Put a furnishing the actor holds into their home.
        Furnish { item: ItemId },
        /// Leave goods in the home's store.
        Stow { goods: Bundle },
        /// Take goods out of the home's store.
        Take { goods: Bundle },
        /// Say who the home and what is in it go to; nobody, with `None`.
        NameHeir { heir: Option<PlayerId> },
        /// Take what a finished batch of the actor's made. `batch` is its place among the
        /// world's batches.
        Collect { batch: u32 },
        /// Buy units of a stock from the shops of the town the actor is in, at the town's price.
        BuyStock { vendor: VendorId, stock: Stock, amount: u16 },
        /// Sell units of a stock to the shops of the town the actor is in.
        SellStock { vendor: VendorId, stock: Stock, amount: u16 },
        /// Hang these things the actor carries on the belt, in place of what hung there:
        /// what a fight can reach. One kind of remedy or field tool to a place.
        Belt { places: Vec<BeltPlace> },
        /// Open a practice in the safe place the actor is in, in place of any they kept
        /// elsewhere, or with `open` false close the one they keep.
        Practise { open: bool },
        /// End the actor's apprenticeship with `with`, whichever of the two they are: an
        /// apprentice who ends it has left, a master who ends it has released them.
        EndApprenticeship { with: PlayerId },
        GuildConstitution {rule:crate::GuildRule},
        GuildAttackOrder {to:PlayerId,target:PlayerId},
        SetGuildCombatOrder {order:crate::GuildCombatOrder},
        GuildBounty {target:PlayerId,amount:u32},
        RegisterGuild {rule:crate::GuildRule},
        RaiseGuildLevel,
        LetGo {member:PlayerId},
        Appoint {member:PlayerId,power:crate::GuildPower},
        GuildPolicy {probation_days:u16,open_admission:bool,shelter:bool},
        NameGuildHeir {heir:PlayerId},
        LeaseHall {dwelling:DwellingId},
        Pool {facts:Vec<FactRef>},
        ConsultPool,
        BuildWork {work:crate::GuildWork,hall:DwellingId},
        ChooseStandard {standard:crate::GuildStandard,replace:Option<crate::GuildStandard>},
        FormSquad {captain:PlayerId,members:Vec<PlayerId>},
        SetAim {aim:Option<crate::GuildAim>},
        GuildOrder {to:PlayerId,at:LocationId,window:Window},
        CallMeeting {challenger:PlayerId},
        GuildVote {support:bool},
        GuildSchism {members:Vec<PlayerId>},
        SetStance {group:GroupId,stance:crate::GuildStance,until:a2_base::SimTime},
        CastOut {member:PlayerId},
        FoundBand { to:PlayerId },
        LeaveGroup { reason:GroupLeaveReason },
        GroupPolicy { dues:u8, loot:GroupLoot },
        GivePurse { amount:u32 },
        PayFromPurse { to:PlayerId, amount:u32 },
        GroupStow { goods:Bundle },
        GroupTake { goods:Bundle },
        Separate,
        TellAffair {to:PlayerId,accused:PlayerId,lover:PlayerId,claim:bool},
        AccuseAffair {accused:PlayerId,lover:PlayerId},
        AnswerAccusation {to:PlayerId,lover:PlayerId,confess:bool},
        ForgiveIncident {incident:EventId},
        AdmitFabrication {to:PlayerId,fact:FactRef},
        /// Open a counter of `kind` where the actor stands, with this menu, in place of any
        /// they kept.
        OpenCounter { kind: crate::CounterKind, menu: Vec<crate::MenuLine> },
        /// Post a new menu at the counter the actor keeps.
        PostMenu { menu: Vec<crate::MenuLine> },
        /// Close the counter the actor keeps.
        CloseCounter,
        /// Buy a serving at the counter `keeper` is keeping here, and eat or drink it at once.
        Order { keeper: PlayerId, kind: ItemKindId, grade: u8 },
        /// Take on the keeping of the tavern of the town the actor is in, which nobody
        /// keeps, paying the town its first week's rent.
        KeepTavern,
        /// Give up the tavern the actor keeps.
        LeaveTavern,
        /// The regulars the keeper lets run a tab at the house, in place of whom they let
        /// before.
        TavernCredit { patrons: Vec<PlayerId> },
        /// Run up a tab of `amount` col with the keeper of the tavern here, who stands it now:
        /// it is owed back to them, at the house, from the next morning until the tab's days
        /// run out.
        RunTab { amount: u32 },
        /// The keeper gives the house to the guild they belong to, or with `guild` false
        /// makes it neutral ground again.
        TavernGuild { guild: bool },
        /// Post the rumours the bar the actor keeps sells, in place of those it sold; none
        /// clears them.
        PostRumours { rumours: Vec<crate::RumourLine> },
        /// Buy a rumour posted at the bar `keeper` is keeping here: paid on the spot, and
        /// told what it says.
        BuyRumour { keeper: PlayerId, fact: FactRef },
        /// Make a song, in the town where the actor stands, of a deed of `subject`'s they hold:
        /// it is sung at every session of the town's tavern.
        MakeSong { subject: PlayerId, deed: DeedKindId },
        /// Post on the notice board of the town where the actor stands a rating of `keeper`'s
        /// counter, by the meal the actor last had at it.
        Review { keeper: PlayerId },
    }

    #[derive(Copy)]
    #[serde(rename_all = "kebab-case")]
    /// A graded pantry serving of food, an ingredient or a drink, or a unique keepsake.
    pub enum Gift { Food { kind: ItemKindId, grade: u8 }, Keepsake { item: ItemId } }

    #[derive(Copy)]
    #[serde(rename_all = "kebab-case")]
    pub enum GroupLeaveReason { Cost, Leader, Company, Fear, Death, Dismissed, Dissolved }
    pub struct GroupStatus {
        pub group:GroupId, pub name:String, pub leader:Option<PlayerId>,
        pub members:Vec<PlayerId>, pub purse:u32, pub dues:u8, pub owed:u32, pub loot:GroupLoot,
        pub address:a2_base::ids::LocationId, pub loot_due:Vec<ItemId>, pub store:Vec<crate::Lot>,
        pub guild:crate::GuildStatus,
    }

    /// Whose hands tend a patient.
    #[serde(rename_all = "kebab-case")]
    #[derive(Copy, Default)]
    pub enum Care {
        /// The actor's own company: the most practised of them who is there, with the
        /// best of what they carry between them to dress a wound.
        #[default]
        Own,
        /// A medic who keeps a practice in this place, for their fee.
        Medic { medic: PlayerId },
        /// The town's healer, for the town's fee.
        Town,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum NpcService {
        Upgrade { plus: u8 },
        Repair,
    }

    /// One place of a belt: a remedy or a field tool of this kind and grade.
    pub struct BeltPlace { pub kind: ItemKindId, pub grade: u8 }

    /// Identifies a fact (mirror of the simulation's `FactKey`).
    pub struct FactRef {
        pub kind: FactKindId,
        pub a: u32,
        pub b: u32,
    }

    pub struct Assertion {
        #[serde(default="cite_by_default")]
        pub cite_source:bool,
        pub fact: FactRef,
        pub value: Option<i32>,
    }

    /// Identifies an incident as its teller holds it: the kind, doer, target and day that make
    /// two records one incident.
    #[derive(Copy)]
    pub struct IncidentRef {
        pub kind: IncidentKindId,
        pub doer: PlayerId,
        pub target: Option<PlayerId>,
        pub day: u32,
    }

    /// One incident said to another. Without `doer` it is told as it is held. With a `doer`
    /// other than the one held, the teller says that person did it: a lie.
    pub struct IncidentAssertion {
        pub incident: IncidentRef,
        pub doer: Option<PlayerId>,
    }

    /// Reflexes applied inside episodes without consulting a controller.
    pub struct Policy {
        pub potion_below: Permille,
        pub retreat_below: Permille,
        pub tavern_talk: u8,
        pub share: ShareMode,
        pub fights: FightMode,
        /// Applied only when this side notices its opponent first.
        pub encounters: EncounterPolicy,
        /// Where the player lies down when they rest away from a home of their own.
        pub lodging: Lodging,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum EncounterPolicy {
        AvoidStronger,
        TakeWeaker,
        AlwaysFight,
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
        /// Bulk material, counted by the stock it is.
        Stock { stock: Stock, amount: u16 },
        /// Made or caught things of one kind and grade.
        Graded { kind: ItemKindId, grade: u8, qty: u16 },
        Parts { part: Part, qty: u8 },
    }

    pub struct Bundle {
        pub goods: Vec<Good>,
    }

    /// Accepted proposals create commitments with explicit obligations.
    #[serde(rename_all = "kebab-case")]
    pub enum Proposal {
        Duel {terms:crate::DuelTerms,public:bool,at:LocationId,window:Window},
        Bribe {amount:u32,purpose:crate::BribePurpose,at:LocationId,window:Window},
        Exchange { give: Bundle, want: Bundle, at: LocationId, window: Window },
        /// The recipient makes what the recipe makes for the proposer, from the
        /// `materials` handed over, and is paid when it is delivered. With `item` the
        /// recipe is worked on that piece of the proposer's, which goes and comes back.
        Commission { recipe: RecipeId, item: Option<ItemId>, materials: Bundle, payment: Bundle, at: LocationId, window: Window },
        Pay { amount: u32, at: LocationId, window: Window },
        Meet { at: LocationId, window: Window },
        /// Travel together (as a party) to `to` within the window; `payment` on arrival.
        Escort { to: LocationId, payment: Bundle, window: Window },
        GuildAttackOrder {target:PlayerId},
        GuildBacking {challenger:PlayerId,bribe:u32},
        GuildPact {group:GroupId,until:SimTime},
        GuildMerger {group:GroupId},
        GuildOrder {at:LocationId,window:Window},
        Membership,
        PartyInvite,
        Friend,
        RaidSignup { boss: BossId },
        /// The proposer teaches the recipe for the fee.
        Lesson { recipe: RecipeId, fee: u32, at: LocationId, window: Window },
        /// The proposer takes the recipient as an apprentice in `skill` for `days` days,
        /// from when both are at `at` within the window: the recipient works beside the
        /// proposer and has a lesson, for `fee` each, when the proposer works at the skill.
        Apprenticeship { skill: SkillId, fee: u32, days: u16, at: LocationId, window: Window },
        /// A pastime had together.
        Outing { pastime: PastimeId, at: LocationId, window: Window },
        Spar { at: LocationId, window: Window },
        /// An invitation to share the proposer's home.
        Tenancy { dwelling: DwellingId },
        /// The proposer hands over a book or a guide of theirs, to be given back at the
        /// same place before the window closes.
        Loan { item: ItemId, at: LocationId, window: Window },
        Date {at:LocationId,window:Window},
        Marriage {exclusive:bool,at:LocationId,window:Window},
        Intimacy {at:LocationId,window:Window},
        Reconcile {incident:EventId,at:LocationId,window:Window},
        /// The proposer, at their table at `at`, serves the recipient one serving of `dish`, a
        /// meal they cooked and hold there; the recipient eats it at that table. It can be
        /// agreed to only while both are at the table and the serving is still there.
        Meal {dish:ItemKindId,at:LocationId,window:Window},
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
        /// The turn was refused for a reason none of the other failures names: the actor is dead
        /// or unknown, the turn has too many acts, an episode is still running, content has been
        /// retired, or a budget or window does not allow it. It says nothing about whether trying
        /// again later would work, so callers must not branch on it.
        InvalidParams,
        /// There is no room left where the thing was to be kept.
        NoRoom,
        /// The boss has fallen: it is not fought again and no raid is called against it.
        BossFallen,
        /// The way is there and has not opened yet.
        RouteBarred,
        /// The actor knows that what they would hand on or serve harms whoever eats it.
        HarmfulFood,
        /// The person or stall the act names is farther away in the scene than reach allows.
        TooFar,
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
    fn a_remedy_is_used_by_its_kind_and_grade_and_a_belt_is_named_place_by_place() {
        let value = serde_json::json!({"use":{"kind":4,"grade":2,"on":null}});
        let act: Act = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(act, Act::Use { kind: ItemKindId(4), grade: 2, on: None });
        assert_eq!(serde_json::to_value(act).unwrap(), value);
        assert!(serde_json::from_value::<Act>(serde_json::json!({"use":{"item":4}})).is_err());
        assert!(serde_json::from_value::<Act>(serde_json::json!({"use":{"kind":4}})).is_err(), "a remedy has a grade");
        let hung = serde_json::json!({"belt":{"places":[{"kind":4,"grade":2},{"kind":7,"grade":3}]}});
        let act: Act = serde_json::from_value(hung.clone()).unwrap();
        assert_eq!(act, Act::Belt { places: vec![BeltPlace { kind: ItemKindId(4), grade: 2 }, BeltPlace { kind: ItemKindId(7), grade: 3 }] });
        assert_eq!(serde_json::to_value(act).unwrap(), hung);
    }

    #[test]
    fn the_verbs_goods_and_proposals_of_daily_life_are_kebab_case_on_the_wire() {
        use a2_base::ids::{DwellingId, PastimeId, PlotId, RecipeId, WaterId};
        let window = || Window { start: SimTime(60), end: SimTime(120) };
        for (value, action) in [
            (serde_json::json!({"make":{"recipe":3,"item":null,"patient":2,"commission":7}}), Action::Make { recipe: RecipeId(3), item: None, patient: Some(PlayerId(2)), commission: Some(CommitmentId(7)) }),
            (serde_json::json!({"fish":{"water":1,"hours":2}}), Action::Fish { water: WaterId(1), hours: 2 }),
            (serde_json::json!({"garden":{"plot":3,"work":{"sow":{"seed":40}}}}), Action::Garden { plot: PlotId(3), work: GardenWork::Sow { seed: ItemKindId(40) } }),
            (serde_json::json!({"garden":{"plot":3,"work":"tend"}}), Action::Garden { plot: PlotId(3), work: GardenWork::Tend }),
            (serde_json::json!({"garden":{"plot":3,"work":"harvest"}}), Action::Garden { plot: PlotId(3), work: GardenWork::Harvest }),
            (serde_json::json!({"relax":{"pastime":5,"hours":1}}), Action::Relax { pastime: PastimeId(5), hours: 1 }),
        ] { assert_eq!(serde_json::to_value(&action).unwrap(), value); assert_eq!(serde_json::from_value::<Action>(value).unwrap(), action); }
        let goods = Bundle { goods: vec![Good::Stock { stock: Stock::Metal, amount: 18 }, Good::Graded { kind: ItemKindId(4), grade: 3, qty: 2 }, Good::Parts { part: Part::Fittings, qty: 1 }] };
        let stowed = serde_json::json!({"stow":{"goods":{"goods":[{"stock":{"stock":"metal","amount":18}},{"graded":{"kind":4,"grade":3,"qty":2}},{"parts":{"part":"fittings","qty":1}}]}}});
        for (value, act) in [
            (serde_json::json!({"consume":{"kind":4,"grade":3}}), Act::Consume { kind: ItemKindId(4), grade: 3 }),
            (serde_json::json!({"rent":{"dwelling":2}}), Act::Rent { dwelling: DwellingId(2) }),
            (serde_json::json!("move-out"), Act::MoveOut),
            (serde_json::json!({"furnish":{"item":9}}), Act::Furnish { item: ItemId(9) }),
            (stowed, Act::Stow { goods: goods.clone() }),
            (serde_json::json!({"take":{"goods":{"goods":[]}}}), Act::Take { goods: Bundle { goods: Vec::new() } }),
            (serde_json::json!({"name-heir":{"heir":null}}), Act::NameHeir { heir: None }),
            (serde_json::json!({"collect":{"batch":0}}), Act::Collect { batch: 0 }),
            (serde_json::json!({"buy-stock":{"vendor":1,"stock":"wood","amount":6}}), Act::BuyStock { vendor: VendorId(1), stock: Stock::Wood, amount: 6 }),
            (serde_json::json!({"sell-stock":{"vendor":1,"stock":"hide","amount":9}}), Act::SellStock { vendor: VendorId(1), stock: Stock::Hide, amount: 9 }),
        ] { assert_eq!(serde_json::to_value(&act).unwrap(), value); assert_eq!(serde_json::from_value::<Act>(value).unwrap(), act); }
        for (value, proposal) in [
            (serde_json::json!({"lesson":{"recipe":3,"fee":40,"at":1,"window":{"start":60,"end":120}}}), Proposal::Lesson { recipe: RecipeId(3), fee: 40, at: LocationId(1), window: window() }),
            (serde_json::json!({"outing":{"pastime":5,"at":1,"window":{"start":60,"end":120}}}), Proposal::Outing { pastime: PastimeId(5), at: LocationId(1), window: window() }),
            (serde_json::json!({"spar":{"at":1,"window":{"start":60,"end":120}}}), Proposal::Spar { at: LocationId(1), window: window() }),
            (serde_json::json!({"tenancy":{"dwelling":2}}), Proposal::Tenancy { dwelling: DwellingId(2) }),
            (serde_json::json!({"loan":{"item":9,"at":1,"window":{"start":60,"end":120}}}), Proposal::Loan { item: ItemId(9), at: LocationId(1), window: window() }),
        ] { assert_eq!(serde_json::to_value(&proposal).unwrap(), value); assert_eq!(serde_json::from_value::<Proposal>(value).unwrap(), proposal); }
        // Every value of the lists the contract names is written as it is authored.
        for &stock in Stock::ALL { assert_eq!(serde_json::to_value(stock).unwrap(), serde_json::json!(stock.name())); }
        for &part in Part::ALL { assert_eq!(serde_json::to_value(part).unwrap(), serde_json::json!(part.name())); }
        for &weather in a2_base::Weather::ALL {
            let shown = serde_json::to_value(crate::LocalLife {tavern:None, soup_kitchens: Vec::new(), weather, waters: vec![crate::WaterHere { water: WaterId(2), stock: 40 }], market: None, housing: crate::LocalHousing::default(), stations: Vec::new(), leisure: Default::default(), care: Default::default(), game: vec![crate::GameHere { game: a2_base::ids::GameId(1), head: 7 }], counters: Vec::new(), songs: Vec::new() }).unwrap();
            assert_eq!((&shown["weather"], &shown["waters"], &shown["market"], &shown["housing"], &shown["stations"], &shown["game"]), (&serde_json::json!(weather.name()), &serde_json::json!([{"water": 2, "stock": 40}]), &serde_json::Value::Null, &serde_json::json!({"beds": [], "dwellings": [], "estate": []}), &serde_json::json!([]), &serde_json::json!([{"game": 1, "head": 7}])));
            // A place's life written before game was seen in it reads as a place with none.
            let mut older = shown.clone(); older.as_object_mut().unwrap().remove("game");
            assert!(serde_json::from_value::<crate::LocalLife>(older).unwrap().game.is_empty());
        }
        for &station in a2_base::Station::ALL { assert_eq!(serde_json::to_value(crate::StationQuote { station, fee: 10, shift: -1 }).unwrap(), serde_json::json!({"station": station.name(), "fee": 10, "shift": -1})); }
        assert!(serde_json::from_value::<Good>(serde_json::json!({"stock":{"stock":"stone","amount":1}})).is_err());
    }

    #[test]
    fn tending_names_whose_hands_and_the_old_shape_is_the_companys_own() {
        for (value, action) in [
            (serde_json::json!({"treat":{"patient":3,"care":"own"}}), Action::Treat { patient: PlayerId(3), care: Care::Own }),
            (serde_json::json!({"treat":{"patient":3,"care":"town"}}), Action::Treat { patient: PlayerId(3), care: Care::Town }),
            (serde_json::json!({"treat":{"patient":3,"care":{"medic":{"medic":9}}}}), Action::Treat { patient: PlayerId(3), care: Care::Medic { medic: PlayerId(9) } }),
            (serde_json::json!({"forage":{"hours":2}}), Action::Forage { hours: 2 }),
            (serde_json::json!({"stalk":{"hours":3}}), Action::Stalk { hours: 3 }),
        ] { assert_eq!(serde_json::to_value(&action).unwrap(), value); assert_eq!(serde_json::from_value::<Action>(value).unwrap(), action); }
        assert_eq!(serde_json::from_value::<Action>(serde_json::json!({"treat":{"patient":3}})).unwrap(), Action::Treat { patient: PlayerId(3), care: Care::Own }, "a treatment that names no hands is the company's own");
        assert!(serde_json::from_value::<Action>(serde_json::json!({"treat":{"patient":3,"care":"shrine"}})).is_err());
        let act = Act::Practise { open: true };
        assert_eq!(serde_json::to_value(&act).unwrap(), serde_json::json!({"practise":{"open":true}}));
        assert_eq!(serde_json::from_value::<Act>(serde_json::json!({"practise":{"open":false}})).unwrap(), Act::Practise { open: false });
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
        assert_eq!(turn, Turn { acts: Vec::new(), action: Action::BattleMove { option: 2, instance:5,target:Some(1),aim: Some("limb".into()) } });
        assert_eq!(serde_json::to_value(turn).unwrap(), value);
        // A blow that is not aimed says so with nothing, written or left out.
        for unaimed in [serde_json::json!({"battle-move":{"option":2,"instance":5,"target":1}}), serde_json::json!({"battle-move":{"option":2,"instance":5,"target":1,"aim":null}})] {
            assert_eq!(serde_json::from_value::<Action>(unaimed).unwrap(), Action::BattleMove { option: 2, instance:5,target:Some(1),aim: None });
        }
        assert!(serde_json::from_value::<Action>(serde_json::json!({"battle-move":{"option":2,"target":1}})).is_err(), "an exact offered source is required");
    }

    #[test]
    fn shared_conformance_fixture_roundtrips() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/turn.json")).unwrap();
        let turn: Turn = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(turn).unwrap(), value);
    }

    #[test]
    fn telling_an_incident_as_held_or_of_another_doer_roundtrips_on_the_wire() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/tell-incident.json")).unwrap();
        let turn: Turn = serde_json::from_value(value.clone()).unwrap();
        let held = |target| IncidentRef { kind: IncidentKindId(0), doer: PlayerId(3), target, day: 0 };
        let said = vec![IncidentAssertion { incident: held(Some(PlayerId(4))), doer: None }, IncidentAssertion { incident: held(None), doer: Some(PlayerId(5)) }];
        assert_eq!(turn, Turn { acts: vec![Act::Tell { to: PlayerId(2), facts: Vec::new(), incidents: said, via: None }], action: Action::Wait { minutes: 10 } });
        assert_eq!(serde_json::to_value(&turn).unwrap(), value);
        // A tell says what incidents it carries, even when it carries none, and an incident is named whole.
        let mut bare = value.clone();
        bare["acts"][0]["tell"].as_object_mut().unwrap().remove("incidents");
        assert!(serde_json::from_value::<Turn>(bare).is_err());
        for field in ["kind", "doer", "target", "day"] {
            let mut partial = value.clone();
            partial["acts"][0]["tell"]["incidents"][0]["incident"].as_object_mut().unwrap().remove(field);
            assert_eq!(serde_json::from_value::<Turn>(partial).is_err(), field != "target", "{field}");
        }
    }

    #[test]
    fn a_meal_offered_at_the_table_is_a_proposal_like_any_other_on_the_wire() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/meal.json")).unwrap();
        let turn: Turn = serde_json::from_value(value.clone()).unwrap();
        let meal = Proposal::Meal { dish: ItemKindId(412), at: LocationId(3), window: Window { start: SimTime(8640), end: SimTime(9000) } };
        assert_eq!(turn, Turn { acts: vec![Act::Propose { to: PlayerId(23), proposal: meal, via: None }], action: Action::Wait { minutes: 30 } });
        assert_eq!(serde_json::to_value(turn).unwrap(), value);
    }

    #[test]
    fn a_master_offers_a_term_and_either_ends_one_in_the_shared_wire_shape() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/apprenticeship.json")).unwrap();
        let turn: Turn = serde_json::from_value(value.clone()).unwrap();
        let offer = Proposal::Apprenticeship { skill: SkillId(5), fee: 20, days: 14, at: LocationId(0), window: Window { start: SimTime(600), end: SimTime(660) } };
        assert_eq!(turn, Turn { acts: vec![Act::Propose { to: PlayerId(23), proposal: offer, via: None }, Act::EndApprenticeship { with: PlayerId(41) }], action: Action::Wait { minutes: 60 } });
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
            { "tell": { "to": 23, "facts": [ { "fact": { "kind": 0, "a": 4, "b": 0 }, "value": null } ], "incidents": [], "via": null } },
            { "tell": { "to": 40, "facts": [ { "fact": { "kind": 2, "a": 4, "b": 0 }, "value": 9 } ], "incidents": [ { "incident": { "kind": 0, "doer": 7, "target": 9, "day": 12 }, "doer": null }, { "incident": { "kind": 0, "doer": 7, "target": null, "day": 3 }, "doer": 11 } ], "via": null } }
          ],
          "action": { "hunt": { "hours": 3 } }
        }"#;
        let fact = |kind, value| Assertion {cite_source:true,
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
                    incidents: Vec::new(),
                    via: None,
                },
                Act::Tell {
                    to: PlayerId(40),
                    facts: vec![fact(2, Some(9))],
                    incidents: vec![
                        IncidentAssertion { incident: IncidentRef { kind: IncidentKindId(0), doer: PlayerId(7), target: Some(PlayerId(9)), day: 12 }, doer: None },
                        IncidentAssertion { incident: IncidentRef { kind: IncidentKindId(0), doer: PlayerId(7), target: None, day: 3 }, doer: Some(PlayerId(11)) },
                    ],
                    via: None,
                },
            ],
            action: Action::Hunt { hours: 3 },
        };
        let parsed: Turn = serde_json::from_str(doc).unwrap();
        assert_eq!(parsed, expected);
    }
    #[test]
    fn moments_and_keepsake_acts_use_the_shared_typed_wire_contract() {
        let turn=Turn {acts:vec![Act::NameMoment {moment:MomentId(8),name:"A quiet corner".into()},Act::GiveKeepsake {item:ItemId(17),to:PlayerId(2)}],action:Action::Wait {minutes:1}};
        let json=serde_json::to_value(&turn).unwrap();
        assert_eq!(json["acts"][0],serde_json::json!({"name-moment":{"moment":8,"name":"A quiet corner"}}));
        assert_eq!(json["acts"][1],serde_json::json!({"give-keepsake":{"item":17,"to":2}}));
        assert_eq!(serde_json::from_value::<Turn>(json).unwrap(),turn);
    }

}

impl GroupLeaveReason {
    pub const ALL:&'static [Self]=&[Self::Cost,Self::Leader,Self::Company,Self::Fear,Self::Death,Self::Dismissed,Self::Dissolved];
    pub fn words(self)->&'static str {match self {Self::Cost=>"the cost",Self::Leader=>"their leader",Self::Company=>"the company",Self::Fear=>"fear",Self::Death=>"death",Self::Dismissed=>"being let go",Self::Dissolved=>"the band's end"}}
}
#[cfg(test)] mod band_wire_tests {
    use super::*;
    #[test] fn band_acts_and_membership_have_one_controller_wire_shape() {
        for (act,value) in [
            (Act::FoundBand {to:PlayerId(3)},serde_json::json!({"found-band":{"to":3}})),
            (Act::LeaveGroup {reason:GroupLeaveReason::Cost},serde_json::json!({"leave-group":{"reason":"cost"}})),
            (Act::GroupPolicy {dues:2,loot:GroupLoot::ByClaim},serde_json::json!({"group-policy":{"dues":2,"loot":"by-claim"}})),
        ] {assert_eq!(serde_json::to_value(&act).unwrap(),value);assert_eq!(serde_json::from_value::<Act>(value).unwrap(),act);}
        assert_eq!(serde_json::to_value(Proposal::Membership).unwrap(),serde_json::json!("membership"));
    }
}

#[cfg(test)]
mod ritual_wire_tests {
    use super::*;
    #[test]
    fn food_keepsake_gifts_and_picnics_round_trip_as_typed_shared_verbs() {
        let turn=Turn {acts:vec![Act::GiveGift {gift:Gift::Food {kind:ItemKindId(8),grade:4},to:PlayerId(2)},Act::GiveGift {gift:Gift::Keepsake {item:ItemId(19)},to:PlayerId(3)}],action:Action::Picnic {moment:MomentId(12),food:ItemKindId(8),grade:4,with:PlayerId(2)}};
        let wire=serde_json::to_value(&turn).unwrap();
        assert_eq!(wire["action"]["picnic"]["with"],2);
        assert_eq!(wire["acts"][0]["give-gift"]["gift"]["food"]["grade"],4);
        assert_eq!(wire["acts"][1]["give-gift"]["gift"]["keepsake"]["item"],19);
        assert_eq!(serde_json::from_value::<Turn>(wire).unwrap(),turn);
    }
}

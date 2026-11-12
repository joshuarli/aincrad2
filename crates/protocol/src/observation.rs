//! Subjective information available to a player at a decision point.

use a2_base::ids::*;
use a2_base::{Condition, Facing, FixedVec, Lodging, Permille, SceneMotion, SimInstant, SimTime, Station, TilePoint, Weather};
use serde::{Deserialize, Serialize};

use crate::turn::{Act, Action, Assertion, FactRef, Failure, Good, Policy, Proposal, Window};

/// The Chebyshev distance within which a person can reach a stall, a counter or another
/// person in the same scene. World location legality still applies underneath it.
pub const SCENE_REACH: u16 = 3;

macro_rules! contract {
    ($($item:item)*) => {$(
        #[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
        $item
    )*};
}

contract! {
    pub struct Clock { pub day: u32, pub minute_of_day: u32 }

    pub struct EquipmentStatus {
        pub item: ItemId,
        pub kind: ItemKindId,
        pub plus: u8,
        pub durability: u16,
        /// How good this one is, 1..=5; 0 for a thing that was not made.
        pub grade: u8,
    }

    #[derive(Default)]
    #[serde(deny_unknown_fields)]
    pub struct ArmorStatus {
        pub head: Option<EquipmentStatus>,
        pub torso: Option<EquipmentStatus>,
        pub arms: Option<EquipmentStatus>,
        pub legs: Option<EquipmentStatus>,
        pub shield: Option<EquipmentStatus>,
    }

    /// Something a fight left on the body. `wound` is absent for a part that is gone.
    pub struct InjuryStatus {
        /// The part, as `craft-prosthetic` names it.
        pub part: u8,
        pub part_name: String,
        pub wound: Option<String>,
        /// 1 light, 2 serious, 3 grave.
        pub severity: u8,
        pub permanent: bool,
        /// It will not mend rightly until someone treats it.
        pub needs_treatment: bool,
        pub treated: bool,
        /// The earlier deadline a trained own hand can offer for a closed wound.
        pub support_until: Option<SimTime>,
        /// It broke the skin and has not closed over: it can go bad.
        pub open: bool,
        /// How well it is dressed, 1..=5; 0 for one nobody has dressed.
        pub dressing: u8,
        /// It has gone bad.
        pub infected: bool,
        /// The part is one that can come off: a limb.
        pub severable: bool,
        /// The made part worn in place of one that is gone.
        pub prosthetic: Option<ItemId>,
        /// The kind of made part that could be worn where this one is gone.
        pub limb: Option<ItemKindId>,
        pub mends: Option<SimTime>,
    }

    pub struct InventoryEntry {
        pub item: Option<ItemId>,
        pub kind: ItemKindId,
        pub qty: u16,
        pub plus: u8,
        pub durability: u16,
        /// How good this one is, 1..=5; 0 for a stack and for a thing that was not made.
        pub grade: u8,
    }

    pub struct SkillStatus { pub slot: u8, pub skill: SkillId, pub proficiency: Permille }

    /// What the person has to make things with: bulk by stock and made parts by part, each
    /// in the order of its list, and the recipes they know, ascending.
    #[derive(Default)]
    pub struct MakingStatus { pub stocks: [u16; 5], pub parts: [u8; 5], pub recipes: Vec<RecipeId>,
        /// What the person has standing somewhere until it is ready.
        pub batches: Vec<BatchStatus>,
        /// The garden plots the person may work: their home's, their guild hall's, every
        /// one their crop stands in, and the town allotments where they stand.
        pub plots: Vec<PlotStatus>,
        /// The apprenticeships the person is in, as master or as apprentice: at most one
        /// of each.
        pub apprenticeships: Vec<ApprenticeshipStatus>,
        /// The recipes family handed down to the person, in the order they were taught.
        pub handed_down: Vec<HandedDown> }

    /// A garden plot: where, how many beds, its soil, what a day of an allotment costs
    /// (0 for a garden of one's own), and the crop standing in it, if any.
    pub struct PlotStatus { pub plot: PlotId, pub at: LocationId, pub area: u8, pub soil: SoilId, pub rent: u16, pub crop: Option<CropStatus> }

    /// A crop standing in a plot: what it is and whose; when it was sown, when it is
    /// ripe and when it was last tended; and how well it has been kept (permille).
    pub struct CropStatus { pub crop: CropId, pub owner: PlayerId, pub sown: SimTime, pub ready: SimTime, pub tended: SimTime, pub care: Permille }

    /// An apprenticeship as either of its two sees it: `term` is the agreement that
    /// opened it, `fee` what each lesson costs the apprentice, `ends` when its days are
    /// out, `lessons` how many have been given and `last_lesson_day` the day of the last.
    pub struct ApprenticeshipStatus { pub term: CommitmentId, pub master: PlayerId, pub apprentice: PlayerId, pub skill: SkillId, pub fee: u32, pub began: SimTime, pub ends: SimTime, pub lessons: u16, pub last_lesson_day: Option<u32> }

    /// A recipe handed down by family: who taught it, the event that told it, how many people it has
    /// passed through to come to this one, and whether they have cooked it since.
    pub struct HandedDown { pub recipe: RecipeId, pub from: PlayerId, pub event: EventId, pub hands: u8, pub cooked: bool }

    /// Something of the person's that stands until `ready`. `batch` is what `collect`
    /// names it by; `grade` is what it would be taken at now.
    pub struct BatchStatus { pub batch: u32, pub recipe: RecipeId, pub at: LocationId, pub grade: u8, pub ready: SimTime }

    /// A station the person may work at where they are: what an hour at it costs them
    /// and how it shifts the grade of what is made there.
    pub struct StationQuote { pub station: Station, pub fee: u32, pub shift: i8 }

    /// Made or caught things of one kind and one grade (1..=5).
    pub struct Graded { pub kind: ItemKindId, pub grade: u8, pub qty: u16 }

    /// What the person has to eat and drink, ascending by kind and then grade; the dishes
    /// of their last meals, the latest first; and the strength of what they have drunk
    /// since midnight.
    #[derive(Default)]
    pub struct LarderStatus { pub pantry: Vec<Graded>, pub last_meals: Vec<ItemKindId>, pub drunk_today: u16,
        /// The few meals the person remembers, the newest first.
        #[serde(default)]
        pub remembered: Vec<RememberedMeal>,
        /// The dish the person's own cooking is called by, once diners have praised one enough.
        #[serde(default)]
        pub signature: Option<ItemKindId>,
        /// The counters the person has been served at, ascending by keeper, at most four.
        #[serde(default)]
        pub houses: Vec<crate::HouseVisits>,
        /// The last meal the person had at a counter, while it may still be reviewed.
        #[serde(default)] pub last_counter: Option<CounterVisit> }

    /// What made a meal one to remember, fixed when it was cooked: someone loved was at the
    /// table, it was the first the cook made after a boss they fought fell, or it won a feast's
    /// cook-off.
    #[derive(Copy)]
    #[serde(rename_all = "kebab-case")]
    pub enum MealMemory { WithLoved { loved: PlayerId }, AfterBoss { boss: BossId }, CookOffWon { feast: FeastDayId } }

    /// A meal the person remembers: the dish, why, the event that told it, and whether it has
    /// been eaten again for what it remembers.
    pub struct RememberedMeal { pub dish: ItemKindId, pub memory: MealMemory, pub event: EventId, pub recalled: bool }

    /// A meal had at a counter: whose, the dish, its grade and the day.
    #[derive(Copy)]
    pub struct CounterVisit { pub keeper: PlayerId, pub kind: ItemKindId, pub grade: u8, pub day: u32 }

    /// What the person carries and is not wearing: how many places the pack has and how
    /// many are taken (it may be over-full, and then takes nothing more up); the places of
    /// the belt, and what hangs there with how many of each a fight can reach; and the
    /// fighting style they would fight in now, as its place among the pack's styles.
    /// `packed` says the belt was hung in a safe place since they last came back to one.
    #[derive(Default)]
    pub struct PackStatus { pub places: u16, pub used: u16, pub belt_places: u8, pub belt: Vec<Graded>, pub packed: bool, pub style: Option<u16> }

    /// One thing kept in a home's store, and who put it there.
    pub struct Lot { pub by: PlayerId, pub good: Good }

    /// Where the person lives, who with, and the last day the rent is paid for; what their
    /// share of the next week's rent is, how many weeks they are behind and what they owe
    /// for them; how many nights in a row they have slept somewhere else; how comfortable
    /// the place is with what stands in it; what is kept in its store, in the order it was
    /// put there; and how many places the store has and how many of them are taken.
    pub struct HomeStatus {
        pub dwelling: DwellingId, pub housemates: Vec<PlayerId>, pub paid_through_day: u32,
        pub share: u32, pub missed: u8, pub owed: u32, pub nights_away: u8,
        pub comfort: u8, pub furnishings: Vec<ItemId>, pub store: Vec<Lot>,
        pub places: u16, pub places_used: u16,
    }

    /// A bed for a night at the inn of a place, or the ground outside it: what a stay costs
    /// this person now and how comfortable it is.
    pub struct BedQuote { pub bed: Lodging, pub fee: u32, pub comfort: u8 }

    /// A named place to live, as anyone in its town sees it: who lives there and how many
    /// beds are free. `open` says this person may take one now, for `due`; after that their
    /// share of a week's rent would be `weekly`. `left` is what is this person's in the
    /// store of a place they do not live in: what someone who died there left them.
    pub struct DwellingQuote { pub dwelling: DwellingId, pub tenants: Vec<PlayerId>, pub vacant: u8, pub open: bool, pub due: u32, pub weekly: u32, pub left: Vec<Good> }

    /// Something from a cleared home that a vendor has on sale, marked down. `item` is the
    /// thing itself where it is one of a kind.
    pub struct EstateQuote { pub vendor: VendorId, pub kind: ItemKindId, pub item: Option<ItemId>, pub qty: u16, pub price: u32 }

    /// Where a person could sleep or live at a place, and what is left of the homes that
    /// were cleared there.
    #[derive(Default)]
    pub struct LocalHousing { pub beds: Vec<BedQuote>, pub dwellings: Vec<DwellingQuote>, pub estate: Vec<EstateQuote> }

    /// A pastime had on a day.
    pub struct PastimeDone { pub pastime: PastimeId, pub day: u32 }

    /// An outing both came to and have yet to have: the pastime, who with, and until when.
    pub struct OutingStatus { pub pastime: PastimeId, pub with: PlayerId, pub until: SimTime }

    /// What the person's leisure has been: the lifestyle traits it has earned them,
    /// ascending by kind; the pastimes of the last few days, oldest first; the minutes of
    /// leisure taken today; the day a broken nerve keeps them in town until, and the day
    /// they mourn until, while either lasts; an outing kept and not yet had; and the day
    /// they last asked someone out or to a bout.
    #[derive(Default)]
    pub struct LeisureStatus {
        pub lifestyle: Vec<SheetTrait>,
        pub recent: Vec<PastimeDone>,
        pub minutes_today: u16,
        pub withdrawn_until: Option<u32>,
        pub mourning_until: Option<u32>,
        pub outing: Option<OutingStatus>,
        pub asked_day: Option<u32>,
    }

    /// A pastime that can be had here by this person now: what it would cost them and how
    /// comfortable the place it is had in is.
    pub struct PastimeOffer { pub pastime: PastimeId, pub fee: u32, pub comfort: u8 }

    /// Someone here the person knows who is at a pastime.
    pub struct AtLeisure { pub player: PlayerId, pub pastime: PastimeId }

    /// What leisure finds at a place: whether its market is on, the feast day being kept,
    /// the pastimes to be had, ascending, who of the people they know is at one and who of them
    /// is plainly keeping to themselves because their nerve has broken, and the cook-off of the
    /// feast while it is open.
    #[derive(Default)]
    pub struct LocalLeisure { pub market_day: bool, pub feast: Option<FeastDayId>, pub pastimes: Vec<PastimeOffer>, pub at_leisure: Vec<AtLeisure>, pub withdrawn: Vec<PlayerId>,
        pub cook_off: Option<CookOffStatus> }

    /// A town's cook-off on a feast day, open until `judged_at`: how many have entered, and
    /// whether the person has.
    pub struct CookOffStatus { pub judged_at: SimTime, pub entrants: u16, pub entered: bool }

    /// A water of the place that the person could fish, and what is left in it of the day's fish.
    pub struct WaterHere { pub water: WaterId, pub stock: u16 }

    /// A game of the place that is about in this season, and how many head of it the place holds now.
    pub struct GameHere { pub game: GameId, pub head: u16 }

    /// What daily life finds at a place: the day's weather, and the waters there that the
    /// person could fish, ascending. A hidden water is among them only for someone who
    /// has found it or been told of it.
    pub struct LocalLife { pub weather: Weather, pub waters: Vec<WaterHere>,
        /// What the shops here charge this person for a unit of each stock and pay them
        /// for one, where the place trades in bulk.
        pub market: Option<StockQuotes>, pub housing: LocalHousing, pub stations: Vec<StationQuote>, pub leisure: LocalLeisure,
        #[serde(default)] pub care: LocalCare,
        /// The game of the place in season, ascending, with what is left of each.
        #[serde(default)] pub game: Vec<GameHere>,
        /// The counters here whose keepers are serving now, ascending by keeper.
        #[serde(default)] pub counters: Vec<crate::CounterQuote>,
        /// The town's tavern, where the place has one.
        #[serde(default)] pub tavern: Option<TavernHere>,
        /// The songs of the tavern of the town here, oldest first.
        #[serde(default)] pub songs: Vec<crate::SongHere>,
        /// The guilds that keep a lit soup kitchen here, ascending: where those in want are fed
        /// for nothing at the guild meal.
        #[serde(default)] pub soup_kitchens: Vec<a2_base::ids::GroupId> }

    /// The tavern of the town someone stands in, as anyone there sees it.
    pub struct TavernHere {
        /// Who keeps the house, if anyone does.
        pub keeper: Option<PlayerId>,
        /// The guild the house belongs to; a house of no guild is neutral ground.
        pub guild: Option<GroupId>,
        /// What the town asks each week of whoever keeps the house.
        pub rent: u32,
        /// How the house stands, per mille: what its evenings have made of it.
        pub standing: u16,
        /// The beds the house lets by the night, and how many are still to be let tonight.
        pub rooms: u8,
        pub rooms_free: u8,
        /// The house event of each of today's sessions that has one, by the session's
        /// index; held only if the keeper sits in on it.
        pub events: Vec<HouseEventHere>,
        /// What this person may run up on the tab here now: nothing unless the keeper is
        /// here, lets them, and they owe the house nothing yet.
        pub credit: u32,
        /// The house turns this person away: their guild feuds with the house's guild.
        pub barred: bool,
    }

    /// A house event: the session it is held at, and the pastime it is.
    pub struct HouseEventHere { pub slot: u8, pub pastime: PastimeId }

    /// The tavern a person keeps, as its keeper knows it.
    pub struct KeptTavern {
        pub town: LocationId,
        pub since: SimTime,
        /// The town's weekly rent for the house, and the last day it is paid for.
        pub rent: u32,
        pub paid_through_day: u32,
        /// What its rooms and house events brought the keeper this week and the week before.
        pub takings: [u32; 2],
        /// Weeks in a row its takings have fallen short of its rent.
        pub short_weeks: u8,
        /// Whom the keeper lets run a tab.
        pub credit: Vec<PlayerId>,
        /// The guild the house belongs to; none is neutral ground.
        pub guild: Option<GroupId>,
        /// The regular crowd as the keeper knows it, most evenings first.
        pub regulars: Vec<RegularStatus>,
    }

    /// One of a house's regulars, and the evenings they have spent in it.
    pub struct RegularStatus { pub patron: PlayerId, pub evenings: u8 }

    /// A town's prices for bulk by the unit, each in the order of the stocks.
    pub struct StockQuotes { pub buy: [u32; 5], pub sell: [u32; 5] }

    /// A timed state on the person: which, at what grade (1..=5), and when it runs out.
    pub struct ConditionStatus { pub kind: ConditionId, pub grade: u8, pub until: SimTime }

    /// How far a habit has hold of the person, 0..=1000.
    pub struct HabitStatus { pub kind: HabitId, pub level: u16 }

    /// A trait a person holds that is not a temperament axis, and its level, 1..=5.
    pub struct SheetTrait { pub kind: TraitId, pub level: u8 }

    /// Who the person was outside and what they are made of: a background, an age, the
    /// dish that is home, the points the sheet was built from, and the traits it holds,
    /// ascending by kind. It never changes.
    pub struct SheetStatus {
        pub background: BackgroundId,
        pub age: u8,
        pub comfort_food: ComfortFoodId,
        pub budget: u8,
        pub traits: Vec<SheetTrait>,
    }

    pub struct PartyStatus {
        pub id: PartyId,
        pub suspended: bool,
        pub leader: PlayerId,
        pub members: Vec<PlayerId>,
        pub next_action: Option<Action>,
    }

    pub struct RaidStatus {
        pub id: RaidId,
        pub boss: BossId,
        pub leader: PlayerId,
        pub members: Vec<PlayerId>,
        pub next_action: Option<Action>,
    }

    #[serde(rename_all="kebab-case")]
    #[derive(Copy)]
    pub enum FameRung {Unknown,HeardOfHere,KnownOnFloor,KnownEverywhere}
    pub struct RegistryEntry {pub person:PlayerId,pub deed:DeedKindId,pub count:i32}
    pub struct RegistryStatus {pub day:u32,pub names:Vec<RegistryEntry>,pub guilds:Vec<crate::GuildRegistryEntry>,
        /// The reviews standing on the town's notice board, one a keeper, ascending by keeper.
        #[serde(default)] pub reviews:Vec<ReviewPosting>}
    /// A review on a town's notice board: whose counter, who rated it, the stars (1 to 5) and the day.
    #[derive(Copy)]
    pub struct ReviewPosting {pub keeper:PlayerId,pub critic:PlayerId,pub stars:u8,pub day:u32}
    // One night's recovery block ends at a minute; longer poor sleep ends on a day.
    pub struct LossStatus {pub deceased:PlayerId,pub learned:SimTime,pub event:EventId,pub bond:i16,pub acute_until:u32,pub supported:Option<EventId>}
    #[derive(Default)]
    pub struct NerveStatus {
        pub support_available:bool,pub losses:Vec<LossStatus>,pub background_loss_until:u32,pub poor_sleep_until:Option<u32>,pub no_rest_until:Option<SimTime>,pub unfed_until:Option<u32>,pub asked_turnback:bool,pub level:u8,pub highest:u8,pub armed:u8,pub breaks:[u16;5],pub holds:[u16;5],pub marks:Vec<SheetTrait>,pub light_until:Option<SimTime>,pub confided_day:Option<u32>,pub collapse_until:Option<u32>,pub wandering_until:Option<u32>}

    pub struct SelfStatus {
        pub romance:crate::RomanceStatus,
        /// The particular acts this person holds of people, ascending by kind, doer, target and day.
        pub incidents:Vec<crate::Incident>,
        /// What those incidents add up to: the impressions this person holds of people, ascending
        /// by whom each is of and then by impression.
        pub impressions:Vec<crate::Impression>,
        pub mark:crate::Mark,
        pub fame_rung:FameRung,
        pub registry:Option<RegistryStatus>,
        pub group:Option<crate::GroupStatus>,
        #[serde(default)]
        pub nerve:NerveStatus,
        pub id: PlayerId,
        pub gender: a2_base::Gender,
        pub name: String,
        pub alive: bool,
        pub level: u8,
        pub xp: u32,
        pub xp_next: u32,
        pub hp: u32,
        pub hp_max: u32,
        pub fatigue: u16,
        pub col: u32,
        pub knowledge_sales_this_week: u32,
        pub location: LocationId,
        pub explored_locations: Vec<LocationId>,
        pub weapon: Option<EquipmentStatus>,
        pub armor: ArmorStatus,
        pub injuries: Vec<InjuryStatus>,
        /// What fights have left on the nerves; it eases with days and with bed rest.
        pub stress: u16,
        /// At or above this, nerve is shaken and the body retreats sooner.
        pub stress_shaken: u16,
        /// What the person is carrying for now, in the order it was taken on.
        pub conditions: Vec<ConditionStatus>,
        /// What has some hold on them, ascending by kind.
        pub habits: Vec<HabitStatus>,
        pub sheet: SheetStatus,
        pub skills: Vec<SkillStatus>,
        pub inventory: Vec<InventoryEntry>,
        pub quests: Vec<QuestStatus>,
        pub party: Option<PartyStatus>,
        pub raid: Option<RaidStatus>,
        pub policy: Policy,
        pub making: MakingStatus,
        pub larder: LarderStatus,
        pub pack: PackStatus,
        pub home: Option<HomeStatus>,
        /// Who the home and what is in it go to.
        pub heir: Option<PlayerId>,
        pub leisure: LeisureStatus,
        pub medicine: MedicineStatus,
        pub whimsy: WhimsyStatus,
        /// The counter the person keeps.
        #[serde(default)]
        pub counter: Option<crate::CounterStatus>,
        /// The tavern this person keeps.
        #[serde(default)]
        pub keeps: Option<KeptTavern>,
    }

    pub struct TraitStatus { pub kind: TraitId, pub value: Permille }

    #[serde(rename_all = "kebab-case")]
    pub enum GoalOrigin {
        Career(CareerId),
        Event(EventId),
        Commitment(CommitmentId),
        Relationship(PlayerId),
    }

    pub struct GoalAbandonStatus { pub condition: u8, pub since: SimTime }

    pub struct GoalStatus {
        pub kind: GoalKindId,
        pub origin: GoalOrigin,
        pub target: i32,
        pub priority: i32,
        pub progress: Permille,
        pub failures: u8,
        pub abandonment: Vec<GoalAbandonStatus>,
        pub created: SimTime,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum ReasonRef {
        Consideration { id: ConsiderationId, name: String },
        Belief(FactRef),
        Memory { about: PlayerId, slot: u8 },
        Commitment(CommitmentId),
        Event(EventId),
        Trait(TraitId),
        /// How well the proposal being weighed was put by the one who made it.
        Appeal(PlayerId),
        /// Something the person is carrying for now that weighed on the choice.
        Condition(ConditionId),
        /// What the person held `about` to be, from their own incidents of them, that weighed on
        /// the choice. It is a term, not a cause: the incidents it rests on are the person's own.
        Impression { impression: ImpressionId, about: PlayerId },
        /// What the person who made a proposal expected `of` to answer in this class of proposal, from
        /// the answers on record, added to the weight of putting it to them: the weight is how far the
        /// expectation moved the choice of whom to turn to.
        ExpectedAnswer { of: PlayerId, class: crate::ProposalClass },
    }

    pub struct Reason {
        #[serde(rename = "ref")]
        pub reference: ReasonRef,
        pub weight: i32,
    }

    pub struct AssumptionStatus {
        pub fact: FactRef,
        pub value: i32,
        pub confidence_min: Permille,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum BoundStep {
        Action(Action),
        Repeat { action: Action, until: Condition, goal: GoalKindId, target: i32 },
        Act(Act),
        Attend { commitment: CommitmentId },
        Pending { method: MethodId, step: u8, goal: GoalKindId, target: i32 },
    }

    pub struct IntentionStatus {
        pub goal: u8,
        pub method: MethodId,
        pub step: u8,
        /// The authored and expanded intention budget is eight executable steps.
        pub steps: FixedVec<BoundStep,8>,
        pub last_step_at: SimTime,
        /// Deliberation retains the four most consequential assumptions in its plan.
        pub assumptions: FixedVec<AssumptionStatus,4>,
        pub utility: i32,
        pub started: SimTime,
        pub protected_until: SimTime,
        pub failures: u8,
        /// The three largest utility contributions explain the chosen method.
        pub reasons: FixedVec<Reason,3>,
    }

    pub struct ShockStatus { pub event: EventId, pub time: SimTime }

    /// A full training attempt that returned nothing, remembered for this calendar day.
    pub struct UnproductiveTrainingStatus { pub location: LocationId, pub day: u32 }

    pub struct MindStatus {
        pub traits: Vec<TraitStatus>,
        pub career: Option<CareerId>,
        pub career_since: SimTime,
        pub candidate_career: Option<CareerId>,
        pub candidate_reviews: u8,
        pub last_review_day: Option<u32>,
        pub recent_shock: Option<ShockStatus>,
        pub unproductive_training: Vec<UnproductiveTrainingStatus>,
        /// A person pursues at most three simultaneous goals, admitted by priority.
        pub goals: FixedVec<GoalStatus,3>,
        pub intention: Option<IntentionStatus>,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum BeliefSource {
        Observed,
        Registry {location:LocationId},
        Told { source: PlayerId },
        Guide { author: PlayerId, item: ItemId },
    }

    /// A source and its stated observation time. Unknown times stay unknown.
    #[derive(Copy, PartialOrd, Ord)]
    pub struct EvidenceId {pub actor:PlayerId,pub at:SimTime}

    #[derive(Default)]
    pub struct EvidenceStatus {
        pub known_origin:Option<EvidenceId>,
        pub observed_at:Option<SimTime>,
        pub received:Option<EvidenceId>,
        pub prior_receipts:[Option<EvidenceId>;4],
        pub support:[Option<EvidenceId>;4],
        pub repetitions:u16,
        pub observed_remainder:u32,
    }

    pub struct BeliefStatus {
        pub retained_confidence:Permille,
        pub evidence:EvidenceStatus,
        pub fact: FactRef,
        pub value: i32,
        pub confidence: Permille,
        pub source: BeliefSource,
        pub learned: SimTime,
        pub last_confirmed: SimTime,
        pub hops: u8,
    }

    pub struct MemoryStatus {
        pub kind: String,
        pub event: EventId,
        pub time: SimTime,
        pub weight: i16,
        pub text: String,
    }

    /// Where someone was, and when: as the one who holds it saw, or as they were told.
    #[derive(Copy)]
    pub struct Sighting { pub at: LocationId, pub time: SimTime }

    /// Someone a person knows. `seen`, `dead` and `occupation` are what they know of
    /// them as a person in the world: where they were last seen or heard of and when,
    /// whether they are known to be dead, and what they are held to do. Nothing of the
    /// kind is kept of anyone a person has no relationship with.
    pub struct RelationshipStatus {
    /// Information, craft, care and promise reliability; integrity remains trust.
    pub reliability:[i16;4],pub routine_kept:u16,pub routine_broken:u16,
        pub fights:u16,
        pub player: PlayerId,
        pub affinity: i16,
        pub trust: i16,
        pub respect: i16,
        pub familiarity: Permille,
        pub friend: bool,
        pub memories: Vec<MemoryStatus>,
        /// What they take this person to know, ascending by what, at most `presumed-limit`.
        pub presumed: Vec<crate::Presumed>,
        /// How this person has answered their proposals, per class.
        pub answers: crate::Answers,
        pub seen: Option<Sighting>,
        pub dead: bool,
        pub occupation: Option<CareerId>,
    }

    pub struct PerceivedPlayer {
        pub spouse:Option<PlayerId>,
        pub mark:crate::Mark,
        pub group:Option<a2_base::ids::GroupId>,
        pub rank:Option<crate::GuildRank>,
        #[serde(default)]
        pub nerve_band:u8,
        #[serde(default)]
        pub asked_turnback:bool,
        pub player: PlayerId,
        pub gender: a2_base::Gender,
        pub age: u8,
        pub level: u8,
        pub weapon: Option<EquipmentStatus>,
        /// The kinds of made part that would stand in for what is plainly gone with nothing worn in its place.
        pub missing_parts: Vec<ItemKindId>,
        pub party: Option<PartyId>,
        #[serde(default)]
        pub joining_party: Option<PartyId>,
        pub raid: Option<RaidId>,
        /// What is plain to see of the state they are in.
        pub hurt: Hurt,
    }

    /// What anyone standing by can see of a person's wounds: whether they are bleeding
    /// out, how many of their wounds are open and how poorly the worst of those is
    /// dressed (0 for undressed), whether one wants setting, and how far an infection
    /// has gone (0 for none, then its stage counted from 1).
    #[derive(Copy, Default)]
    pub struct Hurt { pub bleeding: bool, pub open: u8, pub dressing: u8, pub unset: bool, pub infection: u8 }

    /// Who tends people for pay in a place: the town's healer, and each medic who keeps
    /// a practice here and is in, ascending. A fee is for a visit that only dresses;
    /// `staunch` is what stopping a bleed adds and `cures` what ending each stage of an
    /// infection adds. `quality` is the dressing a town's healer leaves; a practice shows
    /// 0, since what a medic's work is worth is for the patient to believe.
    #[derive(Default)]
    pub struct LocalCare { pub healer: Option<CareQuote>, pub practices: Vec<PracticeQuote> }
    pub struct CareQuote { pub visit: u32, pub staunch: u32, pub cures: Vec<u32>, pub quality: u8 }
    pub struct PracticeQuote {
        pub medic: PlayerId,
        pub quote: CareQuote,
        /// This practitioner can advance this observer's closed-wound recovery.
        pub supports_closed_wound: bool,
    }

    /// What the person has of medicine beyond what they carry: the dressings left in the
    /// kit they have open, where they keep a practice, and how many levels of first
    /// aid their hand has.
    #[derive(Default)]
    pub struct MedicineStatus { pub kit: Option<Graded>, pub practice: Option<LocationId>, pub hand: u8 }

    /// The fee is charged to each traveler. Zero minutes denotes instant travel
    /// between unlocked floor hubs; ordinary routes have no fee.
    pub struct RouteStatus { pub to: LocationId, pub minutes: u16, pub fee: u32 }

    /// A way on a person's map: its ends, how long it takes, and whether it could be
    /// walked when they last saw it. One that was barred may have opened since.
    pub struct MapWay { pub from: LocationId, pub to: LocationId, pub minutes: u16, pub open: bool }

    /// What a person knows of the ground for having walked it: the places they have stood
    /// in, ascending, and the ways they have seen from an end, found or walked, in the
    /// pack's order. None of it is hearsay and none of it is forgotten. What they have
    /// only been told of a place or a way is among their beliefs.
    #[derive(Default)]
    pub struct MapStatus { pub places: Vec<LocationId>, pub ways: Vec<MapWay> }

    /// A way out of here that can be seen and cannot be walked yet: where it leads and,
    /// where a boss bars it, which. A gate that has not opened names no boss.
    pub struct BarredRoute { pub to: LocationId, pub by: Option<BossId> }

    pub struct VendorStock {
        pub kind: ItemKindId,
        pub buy_price: u32,
        pub sell_price: u32,
    }

    /// The next sellable unit of a kind. Unique units are selected in ascending item order.
    pub struct BuybackQuote { pub kind: ItemKindId, pub unit_price: u32 }
    pub struct ItemRequirement { pub kind: ItemKindId, pub qty: u16 }

    #[serde(rename_all = "kebab-case")]
    pub enum NpcServiceQuote {
        Repair { item: ItemId, fee: u32 },
        /// Tempering by the recipe named, which says what it asks for.
        Upgrade { item: ItemId, plus: u8, fee: u32, recipe: RecipeId, success: Permille },
    }

    pub struct VendorStatus {
        pub vendor: VendorId,
        pub stock: Vec<VendorStock>,
        pub buyback: Vec<BuybackQuote>,
        pub services: Vec<NpcServiceQuote>,
    }

    pub struct InnQuote { pub fee: u32, pub minutes: u16 }

    pub struct QuestStatus {
        pub quest: QuestId,
        pub description: String,
        pub location: LocationId,
        pub needs: ItemRequirement,
        pub reward: ItemKindId,
        pub accepted: bool,
        pub completed: bool,
    }

    pub struct LocalPerception {
        pub crime:crate::CrimeBoard,
        pub location: LocationId,
        pub inn: Option<InnQuote>,
        pub players: Vec<PerceivedPlayer>,
        pub vendors: Vec<VendorStatus>,
        pub quest_givers: Vec<QuestStatus>,
        pub landmarks: Vec<String>,
        pub routes: Vec<RouteStatus>,
        /// Never among `routes`: a barred way is not a way yet.
        pub barred: Vec<BarredRoute>,
        pub life: LocalLife,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum MessageContent {
        Proposal(Proposal),
        Information(Vec<BeliefStatus>),
        Reply { message: MessageId, accept: bool },
    }

    pub struct InboxMessage {
        pub id: MessageId,
        pub from: PlayerId,
        pub time: SimTime,
        pub content: MessageContent,
        pub via: Option<StoryletId>,
        /// How well it was put: the sender's persuasion when it was sent, in points.
        pub appeal: i8,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum CommitmentState { Proposed, Accepted, Active, Kept, Broken, Withdrawn, Refused, Expired }

    #[serde(rename_all = "kebab-case")]
    pub enum ObligationDuty {
        GuildBacking {group:a2_base::ids::GroupId,challenger:PlayerId},
        GuildPact {group:a2_base::ids::GroupId},
        Membership {group:a2_base::ids::GroupId},
        Dues {group:a2_base::ids::GroupId,amount:u32},
        Attend,
        Give { goods: crate::Bundle },
        /// Make what the recipe makes, on `item` where it works on one.
        Make { recipe: RecipeId, item: Option<ItemId> },
        /// Hand over what was made to order, once it is made.
        Deliver,
        Return { item: ItemId },
        Escort { to: LocationId },
        RaidSignup,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum ObligationState { Pending, Kept, Broken, Withdrawn, Cancelled }

    pub struct ObligationStatus {
        pub player: PlayerId,
        pub duty: ObligationDuty,
        pub state: ObligationState,
    }

    pub struct OfferedItem {
        pub item: ItemId,
        pub kind: ItemKindId,
        pub plus: u8,
        pub durability: u16,
        pub facts: Vec<FactRef>,
        pub author: Option<PlayerId>,
    }

    pub struct CommitmentStatus {
        pub id: CommitmentId,
        pub proposer: PlayerId,
        pub recipient: PlayerId,
        pub proposal: Proposal,
        pub state: CommitmentState,
        pub obligations: Vec<ObligationStatus>,
        pub offered_items: Vec<OfferedItem>,
        pub window: Option<Window>,
        pub location: Option<LocationId>,
    }

    pub struct Opportunity {
        pub storylet: StoryletId,
        pub description: String,
        pub cast: Vec<PlayerId>,
        pub act: Act,
    }

    pub struct ActionOutcome {
        pub action: Action,
        pub minutes: u32,
        pub encounters_won: u16,
        pub damage_taken: u32,
        pub remedies_used: u16,
        pub col: i32,
        pub xp: u32,
        pub loot: Vec<InventoryEntry>,
        pub learned: Vec<BeliefStatus>,
        pub events: Vec<String>,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum JournalSubject {
        Moment(a2_base::ids::MomentId), Dish(ItemKindId), Fish(ItemKindId), Plant(ItemKindId), Place(LocationId), Song(a2_base::ids::MomentId), Keepsake(a2_base::ids::MomentId),
    }
    /// A first in the journal: what it was of and the day. Its words are the subject's own name in the pack.
    pub struct FirstStatus { pub subject: JournalSubject, pub day: u32 }
    pub struct KnownMoment { pub moment: a2_base::ids::MomentId, pub title: String, pub describe: String, pub first_finder: Option<PlayerId>, pub name: Option<String>, pub can_name: bool }
    pub struct KeepsakeStatus { pub item: ItemId, pub moment: a2_base::ids::MomentId, pub title: String, pub given: bool }
    #[derive(Default)]
    pub struct WhimsyStatus { pub journal: Vec<FirstStatus>, pub ways: Vec<SheetTrait>, pub moments: Vec<KnownMoment>, pub keepsakes: Vec<KeepsakeStatus> }

    pub struct JournalEntry {
        pub event: EventId,
        pub time: SimTime,
        pub kind: ChronicleKindId,
        pub text: String,
        pub participants: Vec<PlayerId>,
        pub reasons: Vec<Reason>,
    }

    /// `FloorCleared` is the fall of the highest floor's boss; a lower floor's clear ends nothing.
    #[serde(rename_all = "kebab-case")]
    pub enum RunEnd { FloorCleared, AllDead, Stalled }

    /// Includes self-state, subjective knowledge and public terminal notifications.
    /// How badly a part is hurt, as anyone looking can tell.
    #[serde(rename_all = "kebab-case")]
    pub enum BattleCondition { Wounded, Crippled, Gone }

    pub struct BattlePart { pub name: String, pub condition: BattleCondition }

    pub struct BattleGauge { pub name: String, pub current: i32, pub maximum: i32 }

    /// The deciding combatant's own state, exactly.
    pub struct BattleSelf {
        pub clock:u8,
        pub order_scope:BattleOrderScope,
        pub orders:Vec<BattleOrder>,
        pub incoming_switch:Option<u16>,
        pub switch_enemy:Option<u16>,
        pub gauges: Vec<BattleGauge>,
        pub statuses: Vec<String>,
        pub part_statuses: Vec<BattlePartStatus>,
        pub hurt_parts: Vec<BattlePart>,
        pub morale: String,
        /// Distance band from the middle of the field.
        pub band: u8,
    }

    pub struct BattlePartStatus {
        pub name: String,
        pub part: u8,
        pub part_name: String,
        pub stacks: u8,
        pub ends_in: Option<u32>,
    }

    pub struct BattleOrder {
        pub by:Option<u16>,
        pub kind:BattleOrderKind,
        pub authority:u16,
    }

    #[serde(rename_all="kebab-case")]
    pub enum BattleOrderKind {
        FocusTarget(u16),
        FocusPart(String),
        RetreatAt(i32),
        HoldRear,
    }

    #[serde(rename_all="kebab-case")]
    pub enum BattleOrderScope {Side,Recipients}

    /// Another combatant, as the decider perceives them: never their exact state.
    pub struct BattleSourcePosture {pub clock:u8,pub part:Option<u8>,pub phase:String}
    pub struct BattleTargetPart {pub id:u8,pub name:String}

    pub struct BattleOther {
        pub visible:bool,
        pub postures:Vec<BattleSourcePosture>,
        /// The id options name as a target.
        pub actor: u16,
        /// A person's name, or empty for a creature.
        pub name: String,
        pub kind: String,
        /// Health in coarse bands, `health_bands` when unhurt and 0 when nearly gone.
        pub health: u8,
        pub health_bands: u8,
        /// Down, dead, fled or otherwise out of the fight.
        pub out: bool,
        pub distance: u8,
        pub engaged_with_me: bool,
        pub guarding: bool,
        /// Left open by something just done, or helpless.
        pub open: bool,
        pub hurt_parts: Vec<BattlePart>,
    }

    /// Another actor's distinguished physical source, without private inventory identity.
    pub struct BattleObservedActionSource {
        pub clock:u8,
        pub part:Option<u8>,
        pub hands:u8,
    }

    /// A blow being readied, as far as the decider could read it.
    pub struct BattleIntent {
        /// Observed physical detail never exposes another actor's ability inventory.
        pub detail: Option<BattleObservedActionSource>,
        /// Known only when the emitting source is visible.
        pub clock:Option<u8>,
        pub source: u16,
        pub cue: String,
        /// 1 something is coming, 2 its timing is known, 3 its name is.
        pub specificity: u8,
        pub ability: Option<String>,
        /// Ticks until it lands, when the reading could time it.
        pub lands_in: Option<u32>,
        pub at_me: bool,
    }

    pub struct BattleAbilitySource {pub instance:u32,pub generation:u32,pub clock:u8,pub part:Option<u8>,pub part_name:Option<String>,pub hands:u8}

    /// One thing the decider may do now.
    pub struct BattleOptionTarget {pub actor:Option<u16>,pub parts:Vec<BattleTargetPart>,pub aims:Vec<String>}

    pub struct BattleOption {
        pub sources:Vec<BattleAbilitySource>,
        pub ability:String,
        pub target_group:u32,
    }

    /// The player's current subjective fight state and choices for an upcoming decision.
    /// A queued `Action::BattleMove` is revalidated at its bound readiness.
    pub struct BattleRequest {
        /// Which encounter of the episode this is.
        pub encounter: u16,
        /// The player's own id in the fight.
        pub actor: u16,
        pub tick: u32,
        #[serde(rename = "self")]
        pub me: BattleSelf,
        pub allies: Vec<BattleOther>,
        pub enemies: Vec<BattleOther>,
        pub intents: Vec<BattleIntent>,
        pub target_groups: Vec<Vec<BattleOptionTarget>>,
        pub options: Vec<BattleOption>,
    }

    /// One actor's place in the observer's scene. `position` is the authoritative tile at
    /// the observation instant; `motion` is the remaining captured walk, if any. `name` is
    /// the handle the observer may plainly read beside them, and `social` names only the
    /// social acts the world would accept with them right now.
    pub struct SceneActor {
        pub actor: PlayerId,
        pub name: String,
        pub position: TilePoint,
        pub facing: Facing,
        pub motion: Option<SceneMotion>,
        pub appearance: SceneAppearance,
        pub social: Vec<SceneSocial>,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum SocialKind { Tell, Confide }

    /// One supported social act with a person in the scene. `refusal` is the world's own
    /// answer when it would not take the act; `tell` carries the fact an observer would
    /// put to them, when they hold one. A refused act is still listed so a client can say
    /// why it is unavailable rather than leave the player without an answer.
    pub struct SceneSocial {
        pub kind: SocialKind,
        pub available: bool,
        pub refusal: Option<Failure>,
        pub tell: Option<Assertion>,
    }

    /// A sprite identity derived only from what the observer may plainly see of the actor.
    /// `variant` selects the body and palette; `weapon` selects the carried silhouette.
    pub struct SceneAppearance {
        pub variant: u8,
        pub weapon: Option<u8>,
    }

    /// The observer's compiled scene and everyone they can plainly see in it. The catalog
    /// supplies the map art; this projection supplies the authoritative geometry identity,
    /// positions and the cursor those positions were read at. `actors` is complete on every
    /// observation, so a client replaces its view rather than applying deltas.
    pub struct SceneStatus {
        pub scene: SceneId,
        pub location: LocationId,
        pub revision: u16,
        pub map_digest: String,
        pub cursor: SimInstant,
        /// How many tiles away an actor may still reach a person or a stall.
        pub reach: u16,
        #[serde(rename = "self")]
        pub self_actor: SceneActor,
        pub actors: Vec<SceneActor>,
    }

    pub struct Observation {
        pub protocol: u32,
        pub run_end: Option<RunEnd>,
        pub time: Clock,
        #[serde(rename = "self")]
        pub me: SelfStatus,
        pub mind: MindStatus,
        pub here: LocalPerception,
        pub last_outcome: Option<ActionOutcome>,
        pub map: MapStatus,
        pub beliefs: Vec<BeliefStatus>,
        pub relationships: Vec<RelationshipStatus>,
        pub inbox: Vec<InboxMessage>,
        pub commitments: Vec<CommitmentStatus>,
        pub opportunities: Vec<Opportunity>,
        pub failures: Vec<Failure>,
        /// Present while a fight waits on this player's choice.
        pub battle: Option<BattleRequest>,
        /// Present when the observer's location has a compiled scene and they are in it.
        pub scene: Option<SceneStatus>,
    }
}

/// A mind with nothing in it: what a player holds for the moment its own mind is out
/// with the view a decision is being made from.
impl Default for MindStatus {
    fn default() -> Self {
        MindStatus { traits: Vec::new(), career: None, career_since: SimTime(0), candidate_career: None, candidate_reviews: 0, last_review_day: None, recent_shock: None, unproductive_training: Vec::new(), goals: FixedVec::new(), intention: None }
    }
}

#[cfg(test)]
mod scene_motion_tests {
    use super::*;

    #[test]
    fn the_scene_motion_fixture_roundtrips_through_the_wire_type() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/scene-motion-v49.json")).unwrap();
        let scene: SceneStatus = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(scene.self_actor.position, TilePoint::new(24, 27));
        assert_eq!(scene.self_actor.motion.as_ref().unwrap().steps(), 2);
        assert_eq!(scene.cursor, SimInstant::new(SimTime::ZERO, 250).unwrap());
        assert_eq!(scene.reach, SCENE_REACH);
        assert_eq!(scene.actors.iter().map(|actor| actor.actor).collect::<Vec<_>>(), vec![PlayerId(7), PlayerId(12)]);
        assert_eq!(scene.self_actor.appearance.variant, 2);
        assert_eq!(scene.actors[0].name, "Klein");
        assert!(scene.actors[0].social[0].available);
        assert_eq!(scene.actors[0].social[0].tell.as_ref().unwrap().fact, FactRef { kind: FactKindId(5), a: 6, b: 0 });
        assert_eq!(scene.actors[0].social[1].refusal, Some(Failure::InvalidParams));
        assert_eq!(serde_json::to_value(scene).unwrap(), value);
    }
}

#[cfg(test)]
mod bounded_sequence_tests {
    use a2_base::FixedVec;
    #[test]
    fn bounded_sequences_keep_json_arrays_and_reject_excess_elements() {
        let values:FixedVec<u8,3>=[1,2,3].into();
        assert_eq!(serde_json::to_string(&values).unwrap(),"[1,2,3]");
        assert_eq!(serde_json::from_str::<FixedVec<u8,3>>("[1,2,3]").unwrap(),values);
        assert!(serde_json::from_str::<FixedVec<u8,3>>("[1,2,3,4]").is_err());
    }
    #[test]
    fn every_domain_capacity_keeps_json_sequences_and_rejects_overflow() {
        fn boundary<const N:usize>() {
            let items:Vec<usize>=(0..N).collect();
            let values=FixedVec::<_,N>::try_from(items.clone()).unwrap();
            let json=serde_json::to_string(&items).unwrap();
            assert_eq!(serde_json::to_string(&values).unwrap(),json);
            assert_eq!(serde_json::from_str::<FixedVec<usize,N>>(&json).unwrap(),values);
            let mut excess=items;excess.push(N);
            assert!(serde_json::from_str::<FixedVec<usize,N>>(&serde_json::to_string(&excess).unwrap()).is_err());
        }
        boundary::<0>();boundary::<3>();boundary::<4>();boundary::<6>();boundary::<7>();
        boundary::<8>();boundary::<16>();boundary::<32>();boundary::<47>();
        boundary::<48>();boundary::<49>();boundary::<63>();boundary::<64>();
    }
}

#[cfg(test)]
mod reference_tests {
    use super::*;

    #[test]
    fn paid_instant_route_quotes_roundtrip_and_require_a_fee() {
        let json:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/routes.json")).unwrap();
        let routes:Vec<RouteStatus>=serde_json::from_value(json.clone()).unwrap();
        assert_eq!(routes[0].minutes,0);assert_eq!(routes[0].fee,5);assert_eq!(routes[1].fee,0);
        assert_eq!(serde_json::to_value(routes).unwrap(),json);
        assert!(serde_json::from_str::<RouteStatus>(r#"{"to":12,"minutes":0}"#).is_err());
    }

    #[test]
    fn nerve_timers_roundtrip_with_distinct_day_and_minute_expiries() {
        let json:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/nerve-status.json")).unwrap();
        let nerve: NerveStatus=serde_json::from_value(json.clone()).unwrap();
        assert_eq!(nerve.poor_sleep_until,Some(8));
        assert_eq!(nerve.no_rest_until,Some(SimTime(720)));
        assert_eq!(serde_json::to_value(&nerve).unwrap(),json);
    }

    #[test]
    fn remembered_meals_roundtrip_with_externally_tagged_kebab_case_memories() {
        let json:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/larder-status.json")).unwrap();
        let larder:LarderStatus=serde_json::from_value(json.clone()).unwrap();
        assert_eq!(larder.remembered[0].memory,MealMemory::WithLoved {loved:PlayerId(7)});
        assert_eq!((larder.remembered[1].memory,larder.remembered[1].recalled),(MealMemory::AfterBoss {boss:BossId(0)},true));
        assert_eq!(serde_json::to_value(&larder).unwrap(),json);
        assert!(serde_json::from_value::<MealMemory>(serde_json::json!({"WithLoved":{"loved":7}})).is_err());
    }

    #[test]
    fn handed_down_recipes_are_bare_ids_with_their_line_on_the_wire() {
        let json=serde_json::json!({"recipe":4,"from":7,"event":120,"hands":2,"cooked":false});
        let handed:HandedDown=serde_json::from_value(json.clone()).unwrap();
        assert_eq!(handed,HandedDown {recipe:RecipeId(4),from:PlayerId(7),event:EventId(120),hands:2,cooked:false});
        assert_eq!(serde_json::to_value(&handed).unwrap(),json);
        assert_eq!(serde_json::to_value(MakingStatus::default()).unwrap()["handed_down"],serde_json::json!([]));
    }

    #[test]
    fn armor_status_roundtrips_five_named_slots_and_rejects_the_legacy_single_piece_shape() {
        let json:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/armor-status.json")).unwrap();
        let armor:ArmorStatus=serde_json::from_value(json.clone()).unwrap();
        assert_eq!(armor.iter().count(),5);
        for (index,&slot) in a2_base::ArmorSlot::ALL.iter().enumerate() {assert_eq!(armor.get(slot).unwrap().item,ItemId(10+u32::try_from(index).unwrap()));}
        assert_eq!(serde_json::to_value(&armor).unwrap(),json);
        assert_eq!(serde_json::to_value(ArmorStatus::default()).unwrap(),serde_json::json!({"head":null,"torso":null,"arms":null,"legs":null,"shield":null}));
        assert!(serde_json::from_value::<ArmorStatus>(serde_json::json!({"item":10,"kind":4,"plus":0,"durability":100,"grade":0})).is_err());
    }

    #[test]
    fn garden_work_and_the_plots_a_person_may_work_roundtrip() {
        let json:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/garden.json")).unwrap();
        let turn:crate::Turn=serde_json::from_value(json["turn"].clone()).unwrap();
        assert_eq!(turn.action,Action::Garden {plot:PlotId(4),work:crate::GardenWork::Sow {seed:ItemKindId(1710)}});
        assert_eq!(serde_json::to_value(&turn).unwrap(),json["turn"]);
        let making:MakingStatus=serde_json::from_value(json["making"].clone()).unwrap();
        assert_eq!((making.plots[0].crop.as_ref(),making.plots[1].crop.as_ref().map(|crop|(crop.owner,crop.care))),(None,Some((PlayerId(17),Permille::new(880)))));
        assert_eq!(serde_json::to_value(&making).unwrap(),json["making"]);
        for work in [serde_json::json!("tend"),serde_json::json!("harvest")] {assert!(serde_json::from_value::<crate::GardenWork>(work).is_ok());}
        assert!(serde_json::from_value::<crate::GardenWork>(serde_json::json!({"sow":{}})).is_err(),"a sowing names its seed");
    }

    #[test]
    fn a_review_its_notice_board_and_the_meal_it_rates_roundtrip_and_older_shapes_read_none() {
        let json:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/patronage.json")).unwrap();
        let turn:crate::Turn=serde_json::from_value(json["turn"].clone()).unwrap();
        assert_eq!(turn.acts,[crate::Act::Review {keeper:PlayerId(5)},crate::Act::BuildWork {work:crate::GuildWork::SoupKitchen,hall:DwellingId(2)}]);
        assert_eq!(serde_json::to_value(&turn).unwrap(),json["turn"]);
        let registry:RegistryStatus=serde_json::from_value(json["registry"].clone()).unwrap();
        assert_eq!(registry.reviews,[ReviewPosting {keeper:PlayerId(5),critic:PlayerId(9),stars:4,day:38},ReviewPosting {keeper:PlayerId(11),critic:PlayerId(9),stars:1,day:39}]);
        assert_eq!(serde_json::to_value(&registry).unwrap(),json["registry"]);
        let visit:CounterVisit=serde_json::from_value(json["last_counter"].clone()).unwrap();
        assert_eq!(visit,CounterVisit {keeper:PlayerId(5),kind:ItemKindId(12),grade:3,day:39});
        assert_eq!(serde_json::to_value(visit).unwrap(),json["last_counter"]);
        assert!(serde_json::from_value::<crate::Act>(serde_json::json!({"review":{}})).is_err(),"a review names the keeper");
        let mut older=json["registry"].clone();older.as_object_mut().unwrap().remove("reviews");
        assert!(serde_json::from_value::<RegistryStatus>(older).unwrap().reviews.is_empty());
        let larder=serde_json::json!({"pantry":[],"last_meals":[],"drunk_today":0});
        assert_eq!(serde_json::from_value::<LarderStatus>(larder).unwrap().last_counter,None);
    }

    #[test]
    fn observation_references_are_bare_ids_on_the_wire() {
        let party = PartyStatus { id: PartyId(7), suspended: false, leader: PlayerId(1), members: vec![PlayerId(1), PlayerId(2)], next_action: None };
        let json = serde_json::json!({"id":7,"suspended":false,"leader":1,"members":[1,2],"next_action":null});
        assert_eq!(serde_json::to_value(&party).unwrap(), json);
        assert_eq!(serde_json::from_value::<PartyStatus>(json).unwrap(), party);
        let equipment = EquipmentStatus { item: ItemId(9), kind: ItemKindId(3), plus: 0, durability: 40, grade: 0 };
        assert_eq!(serde_json::to_value(&equipment).unwrap(), serde_json::json!({"item":9,"kind":3,"plus":0,"durability":40,"grade":0}));
        let memory = ReasonRef::Memory { about: PlayerId(2), slot: 1 };
        assert_eq!(serde_json::to_value(&memory).unwrap(), serde_json::json!({"memory":{"about":2,"slot":1}}));
        assert!(serde_json::from_value::<PartyStatus>(serde_json::json!({"id":7,"suspended":false,"leader":{"id":1},"members":[1,2],"next_action":null})).is_err());
        let condition = ConditionStatus { kind: ConditionId(4), grade: 3, until: SimTime(1560) };
        let json = serde_json::json!({"kind":4,"grade":3,"until":1560});
        assert_eq!(serde_json::to_value(&condition).unwrap(), json);
        assert_eq!(serde_json::from_value::<ConditionStatus>(json).unwrap(), condition);
        let habit = HabitStatus { kind: HabitId(1), level: 720 };
        let json = serde_json::json!({"kind":1,"level":720});
        assert_eq!(serde_json::to_value(&habit).unwrap(), json);
        assert_eq!(serde_json::from_value::<HabitStatus>(json).unwrap(), habit);
    }

    #[test]
    fn repeated_steps_preserve_condition_spellings_and_reject_unknown_rules() {
        let step = BoundStep::Repeat { action: Action::Hunt { hours: 1 }, until: Condition::LevelAtLeast, goal: GoalKindId(3), target: 8 };
        let json = serde_json::json!({"repeat":{"action":{"hunt":{"hours":1}},"until":"level-at-least","goal":3,"target":8}});
        assert_eq!(serde_json::to_value(&step).unwrap(), json);
        assert_eq!(serde_json::from_value::<BoundStep>(json.clone()).unwrap(), step);
        let mut unknown = json;
        unknown["repeat"]["until"] = serde_json::json!("missing-rule");
        assert!(serde_json::from_value::<BoundStep>(unknown).is_err());
    }

}

impl ArmorStatus {
    pub fn get(&self,slot:a2_base::ArmorSlot)->Option<&EquipmentStatus> {
        match slot {a2_base::ArmorSlot::Head=>self.head.as_ref(),a2_base::ArmorSlot::Torso=>self.torso.as_ref(),a2_base::ArmorSlot::Arms=>self.arms.as_ref(),a2_base::ArmorSlot::Legs=>self.legs.as_ref(),a2_base::ArmorSlot::Shield=>self.shield.as_ref()}
    }
    pub fn iter(&self)->impl Iterator<Item=&EquipmentStatus> {
        [&self.head,&self.torso,&self.arms,&self.legs,&self.shield].into_iter().filter_map(Option::as_ref)
    }
    pub fn contains(&self,item:ItemId)->bool {self.iter().any(|held|held.item==item)}
}

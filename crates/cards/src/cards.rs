//! Content cards: the design-level format a large content pack arrives in.
//!
//! A card says what a thing is in the game's own terms (a weapon type, a technique, a
//! creature, a zone) with every number on a documented scale and every reference by
//! id. Cards are written by people and by other tools, as JSON, one part per file;
//! this module is what reads them, says exactly what is wrong with them, and lists
//! what the compiled packs already hold so a pack can be written against it. Cards
//! are an authoring input: nothing at runtime ever sees one.

use std::collections::{BTreeMap, BTreeSet};
use hashbrown::HashMap;

use serde::{Deserialize, Serialize};

/// Floors a pack may describe.
pub const FLOORS: std::ops::RangeInclusive<u8> = 1..=a2_content::ladder::LAST_FLOOR;

/// One file of a pack: the shared arsenal, or everything that belongs to one floor.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackPart {
    /// `shared`, or `floor-01` to `floor-100`.
    pub part: String,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "card", rename_all = "kebab-case")]
pub enum Card {
    Floor(FloorCard),
    Zone(ZoneCard),
    WeaponType(WeaponTypeCard),
    Weapon(WeaponCard),
    Armor(ArmorCard),
    Move(MoveCard),
    Status(StatusCard),
    BodyPlan(BodyPlanCard),
    Monster(MonsterCard),
    Boss(BossCard),
    Item(ItemCard),
    Quest(QuestCard),
    Vendor(VendorCard),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind { Floor, Zone, WeaponType, Weapon, Armor, Move, Status, BodyPlan, Monster, Boss, Item, Quest, Vendor, Cue, Doctrine }

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Floor => "floor", Kind::Zone => "zone", Kind::WeaponType => "weapon-type", Kind::Weapon => "weapon", Kind::Armor => "armor", Kind::Move => "move", Kind::Status => "status",
            Kind::BodyPlan => "body-plan", Kind::Monster => "monster", Kind::Boss => "boss", Kind::Item => "item", Kind::Quest => "quest", Kind::Vendor => "vendor", Kind::Cue => "cue", Kind::Doctrine => "doctrine",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Channel { Slash, Pierce, Blunt, Fire }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rarity { Common, Uncommon, Rare, Epic, Unique }

/// Where a thing comes from. `from` names the vendor, monster, boss, quest or zone.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub how: SourceKind,
    pub from: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind { Shop, Drop, Quest, BossReward, Craft, Chest, Starting, Forage, Game, Garden }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorCard {
    /// `floor-01` to `floor-100`.
    pub id: String,
    pub floor: u8,
    pub name: String,
    pub theme: Theme,
    /// Two or three sentences: what the floor is like to live and fight on.
    pub summary: String,
    /// Levels of what lives here, lowest and highest.
    pub level_min: u8,
    pub level_max: u8,
    pub towns: Vec<String>,
    pub labyrinth: String,
    pub boss: String,
    pub field_bosses: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// The one environment the whole floor is: grassland, forest, canals, desert and so on.
    pub environment: String,
    pub climate: String,
    pub mood: String,
    /// What the ground and weather do to a fight here, in plain words.
    pub hazards: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ZoneKind { Town, Village, Field, Forest, Cave, Ruin, Swamp, Mountain, Water, Dungeon, Labyrinth, BossRoom, Hidden }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneCard {
    pub id: String,
    pub floor: u8,
    pub name: String,
    pub kind: ZoneKind,
    /// Nothing attacks here and people can rest.
    pub safe: bool,
    /// Has to be found before anyone can go there.
    pub hidden: bool,
    pub level_min: u8,
    pub level_max: u8,
    pub description: String,
    pub connects: Vec<Connection>,
    pub encounters: Vec<Encounter>,
    /// How many encounters an hour of hunting here meets; 0 where nothing is met.
    pub encounters_per_hour: u8,
    /// Col for a night at the inn; absent where there is none.
    pub inn_price: Option<u32>,
    pub tavern_sessions: Option<Vec<TavernSession>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TavernSession {
    pub opens_at: u16,
    pub closes_at: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connection {
    pub to: String,
    pub minutes: u16,
    pub barred_by: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Encounter {
    pub monster: String,
    pub count_min: u8,
    pub count_max: u8,
    /// Relative likelihood among the zone's encounters.
    pub weight: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reach { Short, Medium, Long }

/// A kind of weapon: what it is to fight with one, and the techniques it gives.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponTypeCard {
    pub id: String,
    pub name: String,
    pub plural: String,
    /// 1 or 2.
    pub hands: u8,
    pub reach: Reach,
    pub channels: Vec<Channel>,
    /// One sentence: what choosing this over the others gets and costs.
    pub identity: String,
    /// The plain attack anyone holding one can make.
    pub basic_move: String,
    pub moves: Vec<String>,
    /// Floor on which the first weapon of the type can be had.
    pub first_floor: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponCard {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub weapon_type: String,
    pub floor: u8,
    pub rarity: Rarity,
    /// Tier, 1 to 12: the Recruit's Practice Blade is 1, a first-floor shop sword 2, the
    /// first floor's rare quest blade 3. A floor's shop weapons sit about one above its
    /// number, its rare finds one more, a boss's reward two more.
    pub power: u8,
    pub channel: Channel,
    /// Added to every attack's accuracy, -20 to 20.
    pub accuracy: i8,
    /// Share of armor this weapon ignores, permille.
    pub penetration: u16,
    pub durability: u16,
    /// 0 (a knife) to 20 (a great hammer).
    pub encumbrance: u8,
    /// Highest `+N` a smith can bring it to.
    pub upgrade_cap: u8,
    pub buy_price: Option<u32>,
    pub sell_price: u32,
    pub sources: Vec<Source>,
    pub flavor: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArmorSlot { Head, Torso, OuterTorso, Arms, Legs, Shield, Cloak }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArmorClass { Cloth, Leather, Hide, Mail, Scale, Plate, Wood }

/// How much of a blow of each kind a piece stops, 0 to 12: cloth 1 to 2, leather and
/// hide 3 to 4, mail 5 to 8 against edges and half that against points and weight, plate 8 to 11.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Protection {
    pub slash: u8,
    pub pierce: u8,
    pub blunt: u8,
    pub fire: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmorCard {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub rarity: Rarity,
    pub slot: ArmorSlot,
    pub class: ArmorClass,
    pub protection: Protection,
    /// Share of blows to the covered part that meet the armor, permille.
    pub coverage: u16,
    pub encumbrance: u8,
    pub durability: u16,
    pub buy_price: Option<u32>,
    pub sell_price: u32,
    pub sources: Vec<Source>,
    pub flavor: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MoveKind { Basic, Skill, Heavy, Area, Defensive, Mobility, Utility, Ultimate }

/// One step of what an onlooker sees before a technique lands.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tell {
    /// Ticks after the technique starts.
    pub at: u16,
    pub cue: String,
    /// The cue in words, as a noun phrase: "the axe going up overhead".
    pub looks_like: String,
    /// 1: could be several things. 2: narrows it. 3: unmistakable.
    pub specificity: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "effect", rename_all = "kebab-case", deny_unknown_fields)]
pub enum MoveEffect {
    /// Puts a status on whoever is hit (or on the user), for some ticks.
    ApplyStatus { status: String, ticks: u16, on_self: bool, chance: u16 },
    /// Takes this much of a gauge from whoever is hit: `stamina`, `poise`, `shock`, `focus` or `morale`.
    Drain { gauge: String, amount: u16 },
    /// Moves whoever is hit this many range bands away from the user.
    Push { bands: u8 },
    /// Brings allies of this kind into the fight.
    Summon { monster: String, count: u8 },
    /// Gives the user back this share of vitality, permille.
    Heal { amount: u16 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveCard {
    pub id: String,
    /// What it is when nobody knows its name: "rapid diagonal cut".
    pub name: String,
    /// The name it is known by once learned: "Slant". Absent for plain attacks.
    pub known_as: Option<String>,
    /// The weapon type that grants it, or `natural` for a creature's own.
    pub user: String,
    pub kind: MoveKind,
    pub channel: Option<Channel>,
    /// Damage as permille of the weapon's ordinary blow; 0 for a technique that does none.
    pub damage: u16,
    pub accuracy: i8,
    /// Ticks from starting to landing, while landing, and before the user can act again.
    pub startup: u16,
    pub active: u16,
    pub recovery: u16,
    pub stamina: u16,
    /// Ticks before it can be used again; 0 for none.
    pub cooldown: u16,
    /// Can be placed on a chosen part of the body.
    pub aimable: bool,
    /// Catches everyone in reach rather than one target.
    pub area: bool,
    /// Skill with the weapon needed to use it, permille.
    pub min_proficiency: u16,
    /// A stagger while it is winding up stops it.
    pub interruptible: bool,
    pub effects: Vec<MoveEffect>,
    pub tells: Vec<Tell>,
    /// Another technique that looks the same until late; absent if none.
    pub lookalike_of: Option<String>,
    /// Verbs a narrator can use for it landing, third person past: "raked", "hewed".
    pub verbs: Vec<String>,
    pub description: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModifierKind { Flat, Permille, Stage }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatModifier {
    /// One of the engine's stats: `rate`, `accuracy`, `evasion`, `guard`, `power`, `perception`, `resolve`, `fleet`, `toughness`, `footing`.
    pub stat: String,
    pub kind: ModifierKind,
    pub amount: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusCard {
    pub id: String,
    pub name: String,
    pub tags: Vec<String>,
    /// Ticks it lasts when nothing says otherwise.
    pub duration: u16,
    pub modifiers: Vec<StatModifier>,
    /// Vitality lost every 20 ticks while it lasts; 0 for none.
    pub damage_over_time: u16,
    /// Stops its bearer from acting. Needs `immunity`.
    pub control: bool,
    /// Ticks after it ends during which it cannot be put on again.
    pub immunity: u16,
    /// How it reads on someone, to finish "X was ___ now".
    pub seen_as: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyPart {
    pub id: String,
    pub parent: Option<String>,
    /// Share of blows that land here among all parts, as a relative weight.
    pub weight: u16,
    /// How much it takes before it stops working; a man's torso is 100, his hand 18.
    pub integrity: u16,
    /// From: vital, torso, head, sense, limb, arm, hand, leg, wing, tail, horn, shell.
    pub tags: Vec<String>,
    /// Share of damage here that the creature's life also loses, permille.
    pub vital_share: u16,
    pub severable: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyPlanCard {
    pub id: String,
    pub name: String,
    pub parts: Vec<BodyPart>,
    pub notes: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role { Fodder, Skirmisher, Bruiser, PackHunter, Ambusher, Guardian, Caster, Swarm, Elite, FieldBoss }

/// The six attributes, each 1 to 20. A new adventurer has 6 or 7 in each.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attributes {
    pub might: u8,
    pub agility: u8,
    pub endurance: u8,
    pub perception: u8,
    pub will: u8,
    /// How practised a fighter it is; close to its level.
    pub experience: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NaturalWeapon {
    pub id: String,
    pub name: String,
    /// The weapon type whose techniques it uses; creature types are cards like any other.
    #[serde(rename = "type")]
    pub weapon_type: String,
    /// How hard it hits for a creature of its level, 1 to 10: 5 is ordinary, 8 a brute's
    /// main weapon, 2 a nuisance.
    pub power: u8,
    pub channel: Channel,
    pub accuracy: i8,
    pub penetration: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Focus { Nearest, Weakest, Threat }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BehaviorTrigger { Interaction }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Behavior {
    /// An existing doctrine to fight by, from the inventory.
    pub doctrine: String,
    /// 0 (never commits) to 1000 (never holds back).
    pub boldness: u16,
    /// Share of vitality below which it breaks off, permille; 0 fights to the death.
    pub retreat_below: u16,
    pub focus: Focus,
    #[serde(default)]
    pub trigger: Option<BehaviorTrigger>,
    /// What it does that the doctrine does not say, in plain words.
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelShare {
    pub channel: Channel,
    /// Share of such damage it shrugs off (resist) or takes on top (weak), permille.
    pub share: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breakable {
    /// A part of its body plan.
    pub part: String,
    /// What breaking it yields, if anything.
    pub drop: Option<String>,
    /// Techniques it loses with the part.
    pub disables: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drop {
    pub item: String,
    /// Permille per kill.
    pub chance: u16,
    pub quantity: u8,
}

/// The rough numbers the world once used to judge a creature before anyone has fought
/// it. Only the hit points are still read, and only for a floor lord: they set how
/// much more killing it takes than a creature of its level (about 48 hit points a
/// level) and how its phases divide its life. Attack and defense are accepted and not used.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldStats {
    pub hp: u32,
    pub attack: u16,
    pub defense: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterCard {
    pub id: String,
    pub name: String,
    pub plural: String,
    pub floor: u8,
    pub zones: Vec<String>,
    pub level: u8,
    pub role: Role,
    pub body: String,
    /// Mass against a grown person's, permille: a boar 900, an ogre 4000.
    pub bulk: u32,
    pub attributes: Attributes,
    pub natural_weapons: Vec<NaturalWeapon>,
    /// Armor it wears, by id.
    pub wears: Vec<String>,
    /// Its own hide, if it wears nothing.
    pub hide: Option<Protection>,
    pub moves: Vec<String>,
    pub behavior: Behavior,
    pub group_min: u8,
    pub group_max: u8,
    pub resists: Vec<ChannelShare>,
    pub weak_to: Vec<ChannelShare>,
    pub breakable: Vec<Breakable>,
    pub drops: Vec<Drop>,
    pub col_min: u32,
    pub col_max: u32,
    pub world: WorldStats,
    /// Two sentences: what it is and what meeting one is like.
    pub lore: String,
    /// What a fighter who knows it knows: the thing worth being told beforehand.
    pub tell: String,
    /// Verbs for its attacks landing, third person past.
    pub verbs: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reinforcement {
    pub monster: String,
    pub count: u8,
    /// That many for every this many raiders; 0 for a fixed number.
    pub per_raiders: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// The phase begins when the boss's vitality falls below this share, permille; 1000 for the first.
    pub below: u16,
    /// What people call what it does in this phase: "Axe and Buckler".
    pub pattern: String,
    pub moves: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_reinforcements")]
    pub adds: Vec<Reinforcement>,
    /// A status the phase puts on the boss, if any (an enrage).
    pub status: Option<String>,
    pub ground: Option<BattleGround>,
    /// How its fighting changes, in plain words.
    pub behavior: String,
}

fn deserialize_reinforcements<'de, D>(deserializer: D) -> Result<Vec<Reinforcement>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Input {
        Many(Vec<Reinforcement>),
        One(Reinforcement),
        Null(()),
    }

    match Input::deserialize(deserializer)? {
        Input::Many(reinforcements) => Ok(reinforcements),
        Input::One(reinforcement) => Ok(vec![reinforcement]),
        Input::Null(()) => Ok(Vec::new()),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BattleGround { Soft, Dim }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rumor {
    /// The phase the old story is about, counted from 1.
    pub phase: u8,
    /// The pattern the old story names: one this boss never uses, with its own look-alike techniques.
    pub believed: String,
    pub moves: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossCard {
    pub id: String,
    pub title: String,
    pub floor: u8,
    pub room: String,
    /// The boss as a creature. Its `id` is the boss's own.
    pub creature: MonsterCard,
    pub phases: Vec<Phase>,
    /// What those who were here before wrongly believe about one phase.
    pub rumor: Rumor,
    /// What whoever strikes the last blow receives.
    pub reward: String,
    pub recommended_party: u8,
    pub recommended_level: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ItemKind { Material, Consumable, Quest, Key, Trophy }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "use", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ItemUse {
    /// Gives back this many hit points.
    Heal { amount: u16 },
    /// Lifts statuses carrying this tag.
    Cure { tag: String },
    /// Puts a status on the user for some ticks.
    Grant { status: String, ticks: u16 },
    /// Thrown: puts a status on whoever it hits.
    Throw { status: String, ticks: u16 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemCard {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub kind: ItemKind,
    pub rarity: Rarity,
    pub buy_price: Option<u32>,
    pub sell_price: u32,
    pub effect: Option<ItemUse>,
    pub sources: Vec<Source>,
    /// What people want it for.
    pub used_for: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub item: String,
    pub quantity: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestCard {
    pub id: String,
    pub name: String,
    pub floor: u8,
    /// The zone it is taken in.
    pub giver: String,
    pub summary: String,
    pub min_level: u8,
    pub needs: Vec<Need>,
    pub reward_col: u32,
    pub reward_xp: u32,
    pub reward_item: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VendorKind { General, Smith, Armorer, Apothecary }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stock {
    /// A weapon, armor or item.
    pub sells: String,
    pub price: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VendorCard {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub zone: String,
    pub kind: VendorKind,
    pub stock: Vec<Stock>,
}

/// What kind of ground a zone is, as the world pack has it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Ground { Town, Village, Field, Labyrinth, BossRoom }

impl ZoneKind {
    pub(crate) fn world_ground(self) -> Ground {
        match self { ZoneKind::Town => Ground::Town, ZoneKind::Village => Ground::Village, ZoneKind::Labyrinth => Ground::Labyrinth, ZoneKind::BossRoom => Ground::BossRoom, _ => Ground::Field }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
    pub ground: Ground,
    pub hidden: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameAnimal {
    pub id: String,
    pub name: String,
}

/// A creature or a floor's lord, and the body plan it fights in where the battle pack gives it one.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Creature {
    pub id: String,
    pub name: String,
    pub plan: Option<String>,
    pub boss: bool,
}

/// A body plan's parts, each with whether it can be severed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub parts: Vec<(String, bool)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum GoodKind { Material, Key, Weapon, Armor, Other }

/// An item kind of the world, with its rarity as the cards spell one. `dropped` says
/// some creature's drop table lists it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Good {
    pub id: String,
    pub name: String,
    pub kind: GoodKind,
    pub rarity: String,
    pub dropped: bool,
}

/// Someone who sells: where their counter is, and what is on it, each by id.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shop {
    pub id: String,
    pub name: String,
    pub zone: String,
    pub sells: Vec<String>,
}

/// What a made weapon of one type is measured against in a fight: the numbers of the
/// dearest weapon of the type that the shops of one floor sell, or of the plain weapon
/// of the type, which is of no floor. `rank` is the power a card would give a shop
/// weapon, by its attack in the world; the plain weapon has none. `parries` says a
/// weapon of the type held in the main hand can parry.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Arm {
    pub weapon_type: String,
    pub floor: Option<u8>,
    pub rank: Option<i32>,
    pub power: i32,
    pub hands: u8,
    pub reach: u8,
    pub block: i32,
    pub parries: bool,
}

/// What breaking a part of a floor's lord yields.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PartDrop {
    pub boss: String,
    pub part: String,
    pub item: String,
}

/// What the compiled packs already define, by kind: `(id, display name)`. A pack is
/// written against this, and may refer to anything in it but may not define it again.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub entries: BTreeMap<Kind, Vec<(String, String)>>,
    /// Names with no card kind of their own that cards refer to by word.
    pub gauges: Vec<String>,
    pub stats: Vec<String>,
    pub part_tags: Vec<String>,
    pub zones: Vec<Zone>,
    pub games: Vec<GameAnimal>,
    pub creatures: Vec<Creature>,
    pub plans: Vec<Plan>,
    pub goods: Vec<Good>,
    pub part_drops: Vec<PartDrop>,
    pub vendors: Vec<String>,
    pub shops: Vec<Shop>,
    pub arms: Vec<Arm>,
    pub quests: Vec<String>,
    pub skills: Vec<String>,
    /// The world's weapon types, which every world weapon says it is one of.
    pub weapon_types: Vec<String>,
    /// The world's stress causes, which a stress-gain modifier names.
    pub stress_causes: Vec<String>,
    /// What kind of thing the world's creatures are: the tags their species carry that are no role.
    pub creature_kinds: Vec<String>,
    /// The statuses that do harm to whoever bears them: they bind, tire, sap or hurt.
    pub harmful_statuses: Vec<String>,
    /// Each weapon family's techniques, with the tags a doctrine's rules can ask for.
    pub families: Vec<Family>,
    /// Each doctrine with the tags its rules ask for.
    pub doctrines: Vec<Doctrine>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Family {
    pub name: String,
    pub moves: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Doctrine {
    pub name: String,
    pub tags: Vec<String>,
}

const ROLE_TAGS: [&str; 11] = ["fodder", "skirmisher", "bruiser", "packhunter", "ambusher", "guardian", "caster", "swarm", "elite", "fieldboss", "boss"];

/// `Frenzy Boar` and `frenzy-boar` are the same thing.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() { out.push(ch.to_ascii_lowercase()); } else if ch == '\'' { } else if !out.ends_with('-') && !out.is_empty() { out.push('-'); }
    }
    out.trim_end_matches('-').to_owned()
}

/// A name as the request for life cards spelled ids: lower case, with every run of
/// anything else one hyphen. `Illfang's Chamber` is `illfang-s-chamber` here and
/// `illfangs-chamber` to `slug`; the two packs were each written against their own.
pub fn hyphenated(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() { out.push(ch.to_ascii_lowercase()); } else if !out.ends_with('-') && !out.is_empty() { out.push('-'); }
    }
    out.trim_end_matches('-').to_owned()
}

impl Inventory {
    /// What a world pack and a battle pack hold between them.
    pub fn of(world: &a2_content::Content, battle: &a2_battle::BattlePack) -> Inventory {
        let mut entries: BTreeMap<Kind, Vec<(String, String)>> = BTreeMap::new();
        let mut add = |kind: Kind, id: String, name: &str| {
            let list = entries.entry(kind).or_default();
            if !list.iter().any(|(known, _)| *known == id) { list.push((id, name.to_owned())); }
        };
        for family in &battle.families { add(Kind::WeaponType, family.name.clone(), &family.name); }
        for equipment in &battle.equipment {
            let kind = match equipment.kind { a2_battle::pack::EquipKind::Weapon(_) => Kind::Weapon, a2_battle::pack::EquipKind::Armor(_) => Kind::Armor };
            add(kind, equipment.name.clone(), equipment.mirrors.as_deref().unwrap_or(&equipment.name));
        }
        for ability in &battle.abilities { add(Kind::Move, ability.name.clone(), &ability.name); }
        for status in &battle.statuses { add(Kind::Status, status.name.clone(), &status.name); }
        for body in &battle.bodies { add(Kind::BodyPlan, body.name.clone(), &body.name); }
        for species in &battle.species { add(Kind::Monster, species.name.clone(), species.mirrors.as_deref().unwrap_or(&species.name)); }
        for item in &battle.items { add(Kind::Item, item.name.clone(), item.mirrors.as_deref().unwrap_or(&item.name)); }
        for cue in &battle.cues { add(Kind::Cue, cue.name.clone(), &cue.name); }
        for doctrine in &battle.doctrines { add(Kind::Doctrine, doctrine.name.clone(), &doctrine.name); }
        for monster in &world.monsters { add(Kind::Monster, slug(&monster.name), &monster.name); }
        for boss in &world.bosses { add(Kind::Boss, slug(&boss.name), &boss.name); }
        for location in &world.locations { add(Kind::Zone, slug(&location.name), &location.name); }
        for quest in &world.quests { add(Kind::Quest, slug(&quest.name), &quest.name); }
        for vendor in &world.vendors { add(Kind::Vendor, slug(&vendor.name), &vendor.name); }
        for item in &world.items {
            let kind = match item.kind { a2_content::ItemKind::Weapon => Kind::Weapon, a2_content::ItemKind::Armor => Kind::Armor, _ => Kind::Item };
            add(kind, slug(&item.name), &item.name);
        }
        let mut part_tags: BTreeSet<String> = BTreeSet::new();
        for body in &battle.bodies { for part in &body.parts { for tag in &part.tags { part_tags.insert(battle.tags[tag.index()].clone()); } } }
        let zones = world.locations.iter().map(|location| Zone {
            id: hyphenated(&location.name), name: location.name.clone(), hidden: location.hidden,
            ground: match location.kind { a2_content::LocationKind::Town => Ground::Town, a2_content::LocationKind::Village => Ground::Village, a2_content::LocationKind::Field => Ground::Field, a2_content::LocationKind::Labyrinth => Ground::Labyrinth, a2_content::LocationKind::Boss => Ground::BossRoom },
        }).collect();
        let games = world.game.iter().map(|game| GameAnimal {id:hyphenated(&game.name),name:game.name.clone()}).collect();
        let plan = |species: &a2_battle::pack::SpeciesDef| battle.bodies[species.body.index()].name.clone();
        let bosses = battle.bridge.iter().flat_map(|bridge| &bridge.bosses);
        let mut creatures: Vec<Creature> = world.monsters.iter().map(|monster| Creature {
            id: hyphenated(&monster.name), name: monster.name.clone(), boss: false,
            plan: battle.species.iter().find(|species| species.mirrors.as_deref() == Some(monster.name.as_str())).map(plan),
        }).collect();
        creatures.extend(world.bosses.iter().map(|boss| Creature {
            id: hyphenated(&boss.name), name: boss.name.clone(), boss: true,
            plan: bosses.clone().find(|bridge| bridge.mirrors == boss.name).map(|bridge| plan(&battle.species[bridge.species.index()])),
        }));
        let plans = battle.bodies.iter().map(|body| Plan { id: body.name.clone(), parts: body.parts.iter().map(|part| (part.name.clone(), part.severable)).collect() }).collect();
        let goods = world.items.iter().map(|item| Good {
            id: hyphenated(&item.name), name: item.name.clone(),
            kind: match item.kind { a2_content::ItemKind::Material => GoodKind::Material, a2_content::ItemKind::Key => GoodKind::Key, a2_content::ItemKind::Weapon => GoodKind::Weapon, a2_content::ItemKind::Armor => GoodKind::Armor, _ => GoodKind::Other },
            rarity: match item.rarity { a2_content::ItemRarity::Poor => "poor", a2_content::ItemRarity::Common => "common", a2_content::ItemRarity::Uncommon => "uncommon", a2_content::ItemRarity::Rare => "rare", a2_content::ItemRarity::Epic => "epic", a2_content::ItemRarity::Legendary => "legendary" }.to_owned(),
            dropped: world.monsters.iter().any(|monster| monster.drops.iter().any(|drop| drop.item == item.id)),
        }).collect();
        let part_drops = bosses.flat_map(|bridge| bridge.drops.iter().map(|(part, item)| PartDrop { boss: hyphenated(&bridge.mirrors), part: battle.tags[part.index()].clone(), item: hyphenated(item) })).collect();
        let shops = world.vendors.iter().map(|vendor| Shop {
            id: hyphenated(&vendor.name), name: vendor.name.clone(), zone: hyphenated(&world.locations[vendor.location.index()].name),
            sells: vendor.stock.iter().map(|stock| hyphenated(&world.items[stock.item.index()].name)).collect(),
        }).collect();
        // The dearest weapon of a type on the counters of one floor is the one a made weapon
        // of that floor is measured against; ties go to the first written. A world weapon's
        // attack is 14 and 8 more for each point of power a card gives it.
        let sold = |floor: &a2_content::FloorDef, kind| floor.vendors.iter().flat_map(|vendor| &world.vendors[vendor.index()].stock).filter(|stock| world.items[stock.item.index()].weapon_type == Some(kind))
            .min_by_key(|stock| (std::cmp::Reverse(stock.price), stock.item)).map(|stock| &world.items[stock.item.index()]);
        let tagged = |equipment: &a2_battle::pack::EquipmentDef| equipment.tags.iter().any(|tag| battle.tags[tag.index()] == "able-to-parry");
        let mut arms = Vec::new();
        for kind in &world.weapon_types {
            let of_type = |equipment: &&a2_battle::pack::EquipmentDef| matches!(&equipment.kind, a2_battle::pack::EquipKind::Weapon(weapon) if battle.families[weapon.family.index()].name == kind.name);
            let held = |equipment: &&a2_battle::pack::EquipmentDef| !equipment.natural && battle.slots[equipment.slot.index()] == "main-hand";
            let parries = battle.equipment.iter().filter(of_type).filter(held).any(tagged);
            let mut arm = |floor: Option<u8>, rank: Option<i32>, from: &a2_battle::pack::EquipmentDef| {
                let a2_battle::pack::EquipKind::Weapon(weapon) = &from.kind else { return; };
                arms.push(Arm { weapon_type: kind.name.clone(), floor, rank, power: weapon.power, hands: weapon.hands, reach: weapon.reach, block: weapon.block, parries });
            };
            for floor in &world.floors {
                let Some(item) = sold(floor, kind.id) else { continue; };
                if let Some(from) = battle.equipment.iter().filter(of_type).find(|equipment| equipment.mirrors.as_deref() == Some(item.name.as_str())) { arm(Some(floor.number), Some((i32::from(item.attack) - 14) / 8), from); }
            }
            if let Some(from) = battle.equipment.iter().filter(of_type).filter(held).find(|equipment| equipment.mirrors.is_none()) { arm(None, None, from); }
        }
        Inventory {
            entries, gauges: battle.gauges.iter().map(|gauge| gauge.name.clone()).collect(), stats: battle.stats.iter().map(|stat| stat.name.clone()).collect(), part_tags: part_tags.into_iter().collect(),
            zones, games, creatures, plans, goods, part_drops,
            vendors: world.vendors.iter().map(|vendor| hyphenated(&vendor.name)).collect(), shops, arms, quests: world.quests.iter().map(|quest| hyphenated(&quest.name)).collect(),
            skills: world.skills.iter().map(|skill| skill.name.clone()).collect(),
            weapon_types: world.weapon_types.iter().map(|kind| kind.name.clone()).collect(),
            stress_causes: world.stress_causes.iter().map(|cause| cause.name.clone()).collect(),
            creature_kinds: {
                let tags = |species: &a2_battle::pack::SpeciesDef| species.tags.iter().map(|tag| battle.tags[tag.index()].as_str()).collect::<Vec<_>>();
                let kinds: BTreeSet<&str> = battle.species.iter().filter(|species| species.mirrors.is_some() || tags(species).contains(&"boss")).flat_map(tags).filter(|tag| !ROLE_TAGS.contains(tag)).collect();
                kinds.into_iter().map(str::to_owned).collect()
            },
            families: battle.families.iter().map(|family| Family { name: family.name.clone(), moves: family.abilities.iter().map(|id| { let ability = &battle.abilities[id.index()]; (ability.name.clone(), ability.tags.iter().map(|tag| battle.tags[tag.index()].clone()).collect()) }).collect() }).collect(),
            doctrines: battle.doctrines.iter().map(|doctrine| Doctrine { name: doctrine.name.clone(), tags: doctrine.rules.iter().filter_map(|rule| match rule.ability { a2_battle::pack::AbilityRef::Tag(tag) => Some(battle.tags[tag.index()].clone()), a2_battle::pack::AbilityRef::Id(_) => None }).collect() }).collect(),
            harmful_statuses: battle.statuses.iter().filter(|status| status.control || status.no_act || status.no_move || status.helpless || !status.periodic.is_empty() || !status.impairs.is_empty() || status.modifiers.iter().any(|modifier| modifier.amount < 0)).map(|status| status.name.clone()).collect(),
        }
    }

    /// What kind of thing of the world has this id, if any does.
    pub fn exists(&self, id: &str) -> Option<&'static str> {
        if self.zones.iter().any(|zone| zone.id == id) { Some("zone") }
        else if self.creatures.iter().any(|creature| creature.id == id) { Some("creature") }
        else if self.goods.iter().any(|good| good.id == id) { Some("item") }
        else if self.vendors.iter().any(|vendor| vendor == id) { Some("vendor") }
        else if self.quests.iter().any(|quest| quest == id) { Some("quest") }
        else { None }
    }

    /// The inventory as JSON, one line per kind: what exists as an id, or as `{id, name}`
    /// where the two differ, then the bare word lists.
    pub fn to_json(&self) -> String {
        let line = |values: Vec<serde_json::Value>| serde_json::to_string(&values).expect("a list serializes").replace("\",\"", "\", \"").replace("},{", "}, {").replace("\",{", "\", {").replace("},\"", "}, \"");
        let mut rows: Vec<String> = self.entries.iter().map(|(kind, list)| {
            format!("  {:?}: {}", kind.name(), line(list.iter().map(|(id, name)| if id == name { serde_json::json!(id) } else { serde_json::json!({ "id": id, "name": name }) }).collect()))
        }).collect();
        for (name, words) in [("gauges", &self.gauges), ("stats", &self.stats), ("part-tags", &self.part_tags)] {
            rows.push(format!("  {name:?}: {}", line(words.iter().map(|word| serde_json::json!(word)).collect())));
        }
        rows.push(format!("  \"games\": {}", line(self.games.iter().map(|game|serde_json::json!({"id":game.id,"name":game.name})).collect())));
        format!("{{\n{}\n}}", rows.join(",\n"))
    }

    /// The inventory without what the named declarations brought: what a tree held before
    /// the files that declare them were written into it. Each is a pack (`world` or
    /// `battle`), a category and a name, as the content tree spells them.
    pub fn without(mut self, declared: &[(String, String, String)]) -> Inventory {
        for (facet, category, name) in declared {
            let (hyphens, slug) = (hyphenated(name), slug(name));
            let mut drop = |kinds: &[Kind], id: &str| for kind in kinds { if let Some(list) = self.entries.get_mut(kind) { list.retain(|(known, _)| known != id); } };
            match (facet.as_str(), category.as_str()) {
                ("world", "item") => { drop(&[Kind::Item, Kind::Weapon, Kind::Armor], &slug); self.goods.retain(|good| good.id != hyphens); }
                ("world", "vendor") => { drop(&[Kind::Vendor], &slug); self.vendors.retain(|vendor| *vendor != hyphens); self.shops.retain(|shop| shop.id != hyphens); }
                ("world", "shelf") => for shop in self.shops.iter_mut().filter(|shop| shop.id == hyphens) { shop.sells.clear(); },
                ("world", "weapon-type") => self.weapon_types.retain(|kind| kind != name),
                ("world", "location") => { drop(&[Kind::Zone], &slug); self.zones.retain(|zone| zone.id != hyphens); }
                ("world", "game") => self.games.retain(|game| game.id != hyphens),
                ("world", "monster") => { drop(&[Kind::Monster], &slug); self.creatures.retain(|creature| creature.boss || creature.id != hyphens); }
                ("world", "boss") => { drop(&[Kind::Boss], &slug); self.creatures.retain(|creature| !creature.boss || creature.id != hyphens); }
                ("world", "quest") => { drop(&[Kind::Quest], &slug); self.quests.retain(|quest| *quest != hyphens); }
                ("battle", "family") => drop(&[Kind::WeaponType], name),
                ("battle", "ability") => drop(&[Kind::Move], name),
                ("battle", "status") => { drop(&[Kind::Status], name); self.harmful_statuses.retain(|status| status != name); }
                ("battle", "body-plan") => { drop(&[Kind::BodyPlan], name); self.plans.retain(|plan| plan.id != *name); }
                ("battle", "species") => drop(&[Kind::Monster], name),
                ("battle", "equipment") => drop(&[Kind::Weapon, Kind::Armor], name),
                ("battle", "item") => drop(&[Kind::Item], name),
                ("battle", "cue") => drop(&[Kind::Cue], name),
                ("battle", "doctrine") => drop(&[Kind::Doctrine], name),
                _ => {}
            }
        }
        self
    }

    pub fn has(&self, kind: Kind, id: &str) -> bool { self.entries.get(&kind).is_some_and(|list| list.iter().any(|(known, _)| known == id)) }
}

/// The skill a weapon's ultimate asks for, permille: the top of it.
const ULTIMATE_PROFICIENCY: u16 = 900;
/// The damage of an ultimate, permille of an ordinary blow: a single target at the top, a front rank at the bottom.
const ULTIMATE_DAMAGE: std::ops::RangeInclusive<u16> = 2000..=3200;

/// The written format of a pack part, field by field, as the prompt shows it. It is
/// hand-kept beside the Rust card types; a test fails when it lacks a card kind or a field.
const FORMAT: &str = include_str!("../../../docs/content/card-format.md");

/// Everything wrong with a pack, each as `part / kind id: what`. An empty list means the
/// pack is internally whole, refers only to things that exist, and repeats nothing.
pub fn check(parts: &[PackPart], have: &Inventory) -> Vec<String> {
    let mut problems = Vec::new();
    let mut defined: HashMap<(Kind, String), &str> = HashMap::new();
    let mut names: HashMap<(Kind, String), String> = HashMap::new();
    let mut floors: BTreeMap<u8, &FloorCard> = BTreeMap::new();
    let kebab = |id: &str| !id.is_empty() && slug(id) == id;

    // What each part defines, before anything is resolved against it.
    for part in parts {
        let expected: Option<u8> = part.part.strip_prefix("floor-").and_then(|number| number.parse().ok());
        if part.part != "shared" && !expected.is_some_and(|floor| FLOORS.contains(&floor) && part.part == format!("floor-{floor:02}")) { problems.push(format!("{}: a part is `shared` or `floor-01` to `floor-{}`", part.part, FLOORS.end())); }
        for card in &part.cards {
            let mut define = |kind: Kind, id: &str, name: &str, floor: Option<u8>| {
                let at = format!("{} / {} {id}", part.part, kind.name());
                if !kebab(id) { problems.push(format!("{at}: ids are lowercase words joined by hyphens")); }
                if have.has(kind, id) { problems.push(format!("{at}: already exists; refer to it, do not define it again")); }
                if let Some(first) = defined.insert((kind, id.to_owned()), &part.part) { problems.push(format!("{at}: also defined in {first}")); }
                if !name.is_empty() && let Some(other) = names.insert((kind, name.to_lowercase()), id.to_owned()) && other != id { problems.push(format!("{at}: shares the name \"{name}\" with {other}")); }
                if let Some(floor) = floor {
                    if !FLOORS.contains(&floor) { problems.push(format!("{at}: floor {floor} is outside {} to {}", FLOORS.start(), FLOORS.end())); }
                    if expected.is_some_and(|expected| expected != floor) { problems.push(format!("{at}: is of floor {floor} but written in {}", part.part)); }
                }
            };
            match card {
                Card::Floor(card) => { define(Kind::Floor, &card.id, &card.name, Some(card.floor)); floors.insert(card.floor, card); }
                Card::Zone(card) => define(Kind::Zone, &card.id, &card.name, Some(card.floor)),
                Card::WeaponType(card) => define(Kind::WeaponType, &card.id, &card.name, None),
                Card::Weapon(card) => define(Kind::Weapon, &card.id, &card.name, Some(card.floor)),
                Card::Armor(card) => define(Kind::Armor, &card.id, &card.name, Some(card.floor)),
                Card::Move(card) => { define(Kind::Move, &card.id, "", None); for tell in &card.tells { defined.entry((Kind::Cue, tell.cue.clone())).or_insert(&part.part); } }
                Card::Status(card) => define(Kind::Status, &card.id, &card.name, None),
                Card::BodyPlan(card) => define(Kind::BodyPlan, &card.id, &card.name, None),
                Card::Monster(card) => { define(Kind::Monster, &card.id, &card.name, Some(card.floor)); for weapon in &card.natural_weapons { define(Kind::Weapon, &weapon.id, "", None); } }
                Card::Boss(card) => {
                    define(Kind::Boss, &card.id, &card.creature.name, Some(card.floor));
                    define(Kind::Monster, &card.creature.id, "", Some(card.creature.floor));
                    for weapon in &card.creature.natural_weapons { define(Kind::Weapon, &weapon.id, "", None); }
                }
                Card::Item(card) => define(Kind::Item, &card.id, &card.name, Some(card.floor)),
                Card::Quest(card) => define(Kind::Quest, &card.id, &card.name, Some(card.floor)),
                Card::Vendor(card) => define(Kind::Vendor, &card.id, &card.name, Some(card.floor)),
            }
        }
    }

    let known = |kind: Kind, id: &str| defined.contains_key(&(kind, id.to_owned())) || have.has(kind, id);
    let moves: HashMap<&str, &MoveCard> = parts.iter().flat_map(|part| &part.cards).filter_map(|card| match card { Card::Move(card) => Some((card.id.as_str(), card)), _ => None }).collect();
    let parts_of = |plan: &str| -> Option<Vec<&str>> {
        parts.iter().flat_map(|part| &part.cards).find_map(|card| match card { Card::BodyPlan(card) if card.id == plan => Some(card.parts.iter().map(|part| part.id.as_str()).collect()), _ => None })
    };
    for part in parts {
        for card in &part.cards {
            let mut wrong = |kind: Kind, id: &str, what: String| problems.push(format!("{} / {} {id}: {what}", part.part, kind.name()));
            macro_rules! refer {
                ($own:expr, $id:expr, $what:literal, $($kind:expr),+) => {
                    if ![$($kind),+].iter().any(|kind| known(*kind, $id)) { wrong($own.0, $own.1, format!(concat!($what, " `{}` is not defined here or in what exists"), $id)); }
                };
            }
            macro_rules! within {
                ($own:expr, $value:expr, $range:expr, $what:literal) => {
                    if !$range.contains(&$value) { wrong($own.0, $own.1, format!(concat!($what, " {} is outside {:?}"), $value, $range)); }
                };
            }
            let sources = |own: (Kind, &str), sources: &[Source], wrong: &mut dyn FnMut(Kind, &str, String)| {
                if sources.is_empty() { wrong(own.0, own.1, "nothing says where it comes from".to_owned()); }
                for source in sources {
                    let Some(from) = &source.from else {
                        if !matches!(source.how, SourceKind::Shop | SourceKind::Starting | SourceKind::Garden) { wrong(own.0, own.1, format!("its {:?} source names nothing", source.how)); }
                        continue;
                    };
                    match source.how {
                        SourceKind::Shop | SourceKind::Drop | SourceKind::Quest | SourceKind::BossReward | SourceKind::Craft | SourceKind::Chest => {
                            let kinds: &[Kind] = match source.how { SourceKind::Shop => &[Kind::Vendor], SourceKind::Drop => &[Kind::Monster, Kind::Boss], SourceKind::Quest => &[Kind::Quest], SourceKind::BossReward => &[Kind::Boss], SourceKind::Craft => &[Kind::Vendor, Kind::Item], SourceKind::Chest => &[Kind::Zone], _ => unreachable!() };
                            if !kinds.iter().any(|kind| known(*kind, from)) { wrong(own.0, own.1, format!("its source `{from}` is not defined here or in what exists")); }
                        }
                        SourceKind::Starting => wrong(own.0, own.1, format!("its starting source `{from}` names nothing")),
                        SourceKind::Forage if !have.zones.iter().any(|zone| zone.id == *from && zone.ground == Ground::Field)
                            && !parts.iter().flat_map(|part| &part.cards).any(|card| matches!(card, Card::Zone(zone) if zone.id == *from && zone.kind.world_ground() == Ground::Field)) => wrong(own.0, own.1, format!("its forage source `{from}` is not a field that exists")),
                        SourceKind::Game if !have.games.iter().any(|game| game.id == *from) => wrong(own.0, own.1, format!("its game source `{from}` is not a game animal that exists")),
                        SourceKind::Garden => wrong(own.0, own.1, format!("its garden source `{from}` names nothing; a crop names what the garden yields")),
                        SourceKind::Forage | SourceKind::Game => {}
                    }
                }
            };
            let creature = |card: &MonsterCard, kind: Kind, wrong: &mut dyn FnMut(Kind, &str, String)| {
                let own = (kind, card.id.as_str());
                let mut refer = |kinds: &[Kind], id: &str, what: &str| if !kinds.iter().any(|kind| known(*kind, id)) { wrong(own.0, own.1, format!("{what} `{id}` is not defined here or in what exists")); };
                refer(&[Kind::BodyPlan], &card.body, "body plan");
                refer(&[Kind::Doctrine], &card.behavior.doctrine, "doctrine");
                for zone in &card.zones { refer(&[Kind::Zone], zone, "zone"); }
                for id in &card.moves { refer(&[Kind::Move], id, "move"); }
                for id in &card.wears { refer(&[Kind::Armor], id, "armor"); }
                for weapon in &card.natural_weapons { refer(&[Kind::WeaponType], &weapon.weapon_type, "weapon type"); }
                for drop in &card.drops { refer(&[Kind::Item, Kind::Weapon, Kind::Armor], &drop.item, "drop"); }
                for breakable in &card.breakable {
                    if let Some(drop) = &breakable.drop { refer(&[Kind::Item], drop, "part drop"); }
                    for id in &breakable.disables { refer(&[Kind::Move], id, "move"); }
                }
                for breakable in &card.breakable {
                    if let Some(parts) = parts_of(&card.body) && !parts.contains(&breakable.part.as_str()) { wrong(own.0, own.1, format!("its body plan has no part `{}`", breakable.part)); }
                }
                if card.natural_weapons.iter().any(|weapon| !(1..=10).contains(&weapon.power)) { wrong(own.0, own.1, "a natural weapon's power runs from 1 to 10".to_owned()); }
                let attributes = [card.attributes.might, card.attributes.agility, card.attributes.endurance, card.attributes.perception, card.attributes.will, card.attributes.experience];
                if attributes.iter().any(|value| !(1..=20).contains(value)) { wrong(own.0, own.1, "attributes run from 1 to 20".to_owned()); }
                if card.natural_weapons.is_empty() && card.moves.is_empty() { wrong(own.0, own.1, "has nothing to fight with".to_owned()); }
                if card.group_min == 0 || card.group_min > card.group_max { wrong(own.0, own.1, format!("group size {}..{} is not a range", card.group_min, card.group_max)); }
                if card.col_min > card.col_max { wrong(own.0, own.1, "col_min is above col_max".to_owned()); }
                if card.drops.iter().any(|drop| drop.chance > 1000 || drop.quantity == 0) { wrong(own.0, own.1, "a drop's chance is permille and its quantity at least 1".to_owned()); }
                if card.behavior.boldness > 1000 || card.behavior.retreat_below > 1000 { wrong(own.0, own.1, "boldness and retreat_below are permille".to_owned()); }
                if card.resists.iter().chain(&card.weak_to).any(|share| share.share > 1000) { wrong(own.0, own.1, "resistances and weaknesses are permille".to_owned()); }
                if card.verbs.len() < 3 { wrong(own.0, own.1, "needs at least three verbs".to_owned()); }
                if let Some(floor) = floors.get(&card.floor) && kind == Kind::Monster && !(floor.level_min..=floor.level_max.saturating_add(2)).contains(&card.level) { wrong(own.0, own.1, format!("level {} is outside floor {}'s {}..{}", card.level, card.floor, floor.level_min, floor.level_max)); }
            };
            match card {
                Card::Floor(card) => {
                    let own = (Kind::Floor, card.id.as_str());
                    if card.id != format!("floor-{:02}", card.floor) { wrong(own.0, own.1, format!("the card of floor {} is named floor-{:02}", card.floor, card.floor)); }
                    if card.level_min > card.level_max { wrong(own.0, own.1, "level_min is above level_max".to_owned()); }
                    if card.towns.is_empty() { wrong(own.0, own.1, "a floor has at least one town".to_owned()); }
                    for town in &card.towns { refer!(own, town, "town", Kind::Zone); }
                    refer!(own, &card.labyrinth, "labyrinth", Kind::Zone);
                    refer!(own, &card.boss, "boss", Kind::Boss);
                    for boss in &card.field_bosses { refer!(own, boss, "field boss", Kind::Monster); }
                }
                Card::Zone(card) => {
                    let own = (Kind::Zone, card.id.as_str());
                    if card.level_min > card.level_max { wrong(own.0, own.1, "level_min is above level_max".to_owned()); }
                    if card.safe && !card.encounters.is_empty() { wrong(own.0, own.1, "a safe zone has no encounters".to_owned()); }
                    if !card.safe && card.kind != ZoneKind::BossRoom && card.encounters.is_empty() != (card.encounters_per_hour == 0) { wrong(own.0, own.1, "an unsafe zone has encounters exactly when its hourly rate is positive".to_owned()); }
                    if card.connects.is_empty() { wrong(own.0, own.1, "connects to nothing".to_owned()); }
                    for connection in &card.connects { refer!(own, &connection.to, "connection", Kind::Zone); if connection.minutes == 0 { wrong(own.0, own.1, format!("the way to {} takes no time", connection.to)); } }
                    for encounter in &card.encounters {
                        refer!(own, &encounter.monster, "monster", Kind::Monster);
                        if encounter.count_min == 0 || encounter.count_min > encounter.count_max || encounter.weight == 0 { wrong(own.0, own.1, format!("the encounter with {} needs a count range and a weight", encounter.monster)); }
                    }
                }
                Card::WeaponType(card) => {
                    let own = (Kind::WeaponType, card.id.as_str());
                    within!(own, card.hands, 1..=2, "hands");
                    within!(own, card.first_floor, FLOORS, "first_floor");
                    if card.channels.is_empty() { wrong(own.0, own.1, "deals no kind of damage".to_owned()); }
                    if !card.moves.contains(&card.basic_move) { wrong(own.0, own.1, format!("its basic move `{}` is not among its moves", card.basic_move)); }
                    for id in &card.moves { refer!(own, id, "move", Kind::Move); }
                    if !have.has(Kind::WeaponType, &card.id) {
                        let given: Vec<&MoveCard> = card.moves.iter().filter_map(|id| moves.get(id.as_str()).copied()).collect();
                        let ultimates = given.iter().filter(|given| given.kind == MoveKind::Ultimate).count();
                        if crate::import::held(card, &given) && ultimates != 1 { wrong(own.0, own.1, format!("a weapon type that is held has exactly one move of kind `ultimate`, its last word; this has {ultimates}")); }
                    }
                }
                Card::Weapon(card) => {
                    let own = (Kind::Weapon, card.id.as_str());
                    refer!(own, &card.weapon_type, "weapon type", Kind::WeaponType);
                    within!(own, card.power, 1..=12, "power");
                    within!(own, card.accuracy, -20..=20, "accuracy");
                    within!(own, card.penetration, 0..=1000, "penetration");
                    within!(own, card.encumbrance, 0..=20, "encumbrance");
                    if card.durability == 0 { wrong(own.0, own.1, "has no durability".to_owned()); }
                    sources(own, &card.sources, &mut wrong);
                }
                Card::Armor(card) => {
                    let own = (Kind::Armor, card.id.as_str());
                    let protection = [card.protection.slash, card.protection.pierce, card.protection.blunt, card.protection.fire];
                    if protection.iter().any(|value| *value > 12) { wrong(own.0, own.1, "protection runs from 0 to 12".to_owned()); }
                    if protection.iter().all(|value| *value == 0) { wrong(own.0, own.1, "stops nothing".to_owned()); }
                    within!(own, card.coverage, 1..=1000, "coverage");
                    within!(own, card.encumbrance, 0..=20, "encumbrance");
                    sources(own, &card.sources, &mut wrong);
                }
                Card::Move(card) => {
                    let own = (Kind::Move, card.id.as_str());
                    if card.user != "natural" { refer!(own, &card.user, "weapon type", Kind::WeaponType); }
                    within!(own, card.damage, 0..=6000, "damage");
                    within!(own, card.accuracy, -30..=30, "accuracy");
                    within!(own, card.startup, 1..=60, "startup");
                    within!(own, card.recovery, 1..=80, "recovery");
                    within!(own, card.min_proficiency, 0..=1000, "min_proficiency");
                    if card.damage > 0 && card.channel.is_none() && card.user == "natural" { wrong(own.0, own.1, "a creature's damaging move names its channel".to_owned()); }
                    if card.damage >= 1500 && card.tells.is_empty() { wrong(own.0, own.1, "a technique this heavy can be seen coming: give it tells".to_owned()); }
                    if card.damage > 0 && card.verbs.len() < 3 { wrong(own.0, own.1, "needs at least three verbs".to_owned()); }
                    if card.kind == MoveKind::Ultimate {
                        if card.user == "natural" { wrong(own.0, own.1, "an ultimate is a held weapon's last word, not a creature's".to_owned()); }
                        if card.min_proficiency != ULTIMATE_PROFICIENCY { wrong(own.0, own.1, format!("an ultimate asks for the top of the weapon's skill: min_proficiency {ULTIMATE_PROFICIENCY}, not {}", card.min_proficiency)); }
                        if !card.interruptible { wrong(own.0, own.1, "an ultimate is read and punished: a stagger must break its wind-up".to_owned()); }
                        if card.tells.len() < 3 { wrong(own.0, own.1, "an ultimate shows its wind-up from the first tick and its exact moment only late: three tells at least".to_owned()); }
                        if !ULTIMATE_DAMAGE.contains(&card.damage) { wrong(own.0, own.1, format!("damage {} is outside {:?} for an ultimate", card.damage, ULTIMATE_DAMAGE)); }
                    }
                    let mut last = 0;
                    for tell in &card.tells {
                        if !kebab(&tell.cue) { wrong(own.0, own.1, format!("cue `{}` is not lowercase words joined by hyphens", tell.cue)); }
                        if !(1..=3).contains(&tell.specificity) { wrong(own.0, own.1, format!("cue {} has specificity {}; 1 to 3", tell.cue, tell.specificity)); }
                        if tell.at >= card.startup || tell.at < last { wrong(own.0, own.1, format!("cue {} at tick {} is out of order or after the technique lands", tell.cue, tell.at)); }
                        last = tell.at;
                    }
                    if let Some(other) = &card.lookalike_of { refer!(own, other, "look-alike", Kind::Move); }
                    for effect in &card.effects {
                        match effect {
                            MoveEffect::ApplyStatus { status, chance, .. } => { refer!(own, status, "status", Kind::Status); if *chance == 0 || *chance > 1000 { wrong(own.0, own.1, "a status chance is 1 to 1000".to_owned()); } }
                            MoveEffect::Drain { gauge, .. } => if !have.gauges.contains(gauge) { wrong(own.0, own.1, format!("there is no gauge `{gauge}`")); },
                            MoveEffect::Summon { monster, count } => { refer!(own, monster, "monster", Kind::Monster); if *count == 0 { wrong(own.0, own.1, "summons nothing".to_owned()); } }
                            MoveEffect::Push { .. } | MoveEffect::Heal { .. } => {}
                        }
                    }
                }
                Card::Status(card) => {
                    let own = (Kind::Status, card.id.as_str());
                    if card.duration == 0 { wrong(own.0, own.1, "lasts no time".to_owned()); }
                    if card.control && card.immunity == 0 { wrong(own.0, own.1, "a control status needs an immunity window after it".to_owned()); }
                    if card.modifiers.is_empty() && card.damage_over_time == 0 && !card.control { wrong(own.0, own.1, "does nothing".to_owned()); }
                    for modifier in &card.modifiers { if !have.stats.contains(&modifier.stat) { wrong(own.0, own.1, format!("there is no stat `{}`", modifier.stat)); } }
                }
                Card::BodyPlan(card) => {
                    let own = (Kind::BodyPlan, card.id.as_str());
                    let ids: Vec<&str> = card.parts.iter().map(|part| part.id.as_str()).collect();
                    if card.parts.iter().filter(|part| part.parent.is_none()).count() != 1 { wrong(own.0, own.1, "exactly one part has no parent".to_owned()); }
                    if !card.parts.iter().any(|part| part.tags.iter().any(|tag| tag == "vital")) { wrong(own.0, own.1, "nothing on it is vital".to_owned()); }
                    for (index, part) in card.parts.iter().enumerate() {
                        if ids[..index].contains(&part.id.as_str()) { wrong(own.0, own.1, format!("part {} appears twice", part.id)); }
                        if let Some(parent) = &part.parent && !ids[..index].contains(&parent.as_str()) { wrong(own.0, own.1, format!("part {} hangs from `{parent}`, which does not come before it", part.id)); }
                        if part.weight == 0 || part.integrity == 0 || part.vital_share > 2000 { wrong(own.0, own.1, format!("part {} needs a weight, an integrity and a vital share of at most 2000", part.id)); }
                    }
                }
                Card::Monster(card) => creature(card, Kind::Monster, &mut wrong),
                Card::Boss(card) => {
                    let own = (Kind::Boss, card.id.as_str());
                    if card.creature.id != card.id { wrong(own.0, own.1, format!("its creature is named `{}`; a boss and its creature share one id", card.creature.id)); }
                    creature(&card.creature, Kind::Boss, &mut wrong);
                    refer!(own, &card.room, "room", Kind::Zone);
                    refer!(own, &card.reward, "reward", Kind::Weapon, Kind::Armor, Kind::Item);
                    if card.phases.len() < 2 || card.phases[0].below != 1000 || card.phases.windows(2).any(|pair| pair[1].below >= pair[0].below) { wrong(own.0, own.1, "phases start at 1000 and each begins lower than the one before".to_owned()); }
                    for phase in &card.phases {
                        for id in &phase.moves { refer!(own, id, "move", Kind::Move); if !card.creature.moves.contains(id) { wrong(own.0, own.1, format!("phase \"{}\" uses `{id}`, which the creature does not have", phase.pattern)); } }
                        for adds in &phase.adds { refer!(own, &adds.monster, "reinforcement", Kind::Monster); }
                        if let Some(status) = &phase.status { refer!(own, status, "status", Kind::Status); }
                    }
                    if usize::from(card.rumor.phase) == 0 || usize::from(card.rumor.phase) > card.phases.len() { wrong(own.0, own.1, "the rumor is about a phase the boss does not have".to_owned()); }
                    if card.phases.iter().any(|phase| phase.pattern == card.rumor.believed) { wrong(own.0, own.1, "the rumor names a pattern the boss really uses; it should be one it never does".to_owned()); }
                    for id in &card.rumor.moves { refer!(own, id, "move", Kind::Move); }
                    within!(own, card.recommended_party, 1..=48, "recommended_party");
                }
                Card::Item(card) => {
                    let own = (Kind::Item, card.id.as_str());
                    sources(own, &card.sources, &mut wrong);
                    match &card.effect {
                        Some(ItemUse::Grant { status, .. } | ItemUse::Throw { status, .. }) => refer!(own, status, "status", Kind::Status),
                        Some(ItemUse::Heal { .. } | ItemUse::Cure { .. }) | None => {}
                    }
                    if card.kind == ItemKind::Consumable && card.effect.is_none() { wrong(own.0, own.1, "a consumable does something when used".to_owned()); }
                }
                Card::Quest(card) => {
                    let own = (Kind::Quest, card.id.as_str());
                    refer!(own, &card.giver, "giver zone", Kind::Zone);
                    for need in &card.needs { refer!(own, &need.item, "item", Kind::Item); }
                    if let Some(item) = &card.reward_item { refer!(own, item, "reward", Kind::Weapon, Kind::Armor, Kind::Item); }
                }
                Card::Vendor(card) => {
                    let own = (Kind::Vendor, card.id.as_str());
                    refer!(own, &card.zone, "zone", Kind::Zone);
                    if card.stock.is_empty() { wrong(own.0, own.1, "sells nothing".to_owned()); }
                    for stock in &card.stock { refer!(own, &stock.sells, "stock", Kind::Weapon, Kind::Armor, Kind::Item); }
                }
            }
        }
    }
    problems
}

/// The prompt that asks for a pack of the floors `floors`: `template` with its markers
/// replaced by what exists now, the card format, the example parts as they are now and the
/// ladder's levels and money for those floors, so that what is asked for is what would
/// be accepted.
pub fn prompt(template: &str, have: &Inventory, examples: &[(String, String)], floors: crate::frontier_scale::RequestedFloors) -> Result<String, String> {
    let mut shown = String::new();
    for (name, text) in examples {
        let part: PackPart = serde_json::from_str(text).map_err(|error| format!("{name}: {error}"))?;
        shown.push_str(&format!("`{name}`\n\n```json\n{}\n```\n\n", serde_json::to_string_pretty(&part).expect("a part serializes")));
    }
    let first_part = format!("floor-{:02}", floors.first());
    let last_part = format!("floor-{:02}", floors.last());
    let named = [("{{FIRST_FLOOR}}", floors.first().to_string()), ("{{LAST_FLOOR}}", floors.last().to_string()), ("{{FIRST_PART}}", first_part), ("{{LAST_PART}}", last_part)];
    let tabled = [("{{LADDER}}", crate::frontier_scale::ladder_table(floors)), ("{{VOLUME}}", crate::frontier_scale::volume_table(floors)), ("{{INVENTORY}}", have.to_json()), ("{{FORMAT}}", FORMAT.trim_end().to_owned()), ("{{EXAMPLES}}", shown.trim_end().to_owned())];
    let mut out = template.to_owned();
    for (marker, text) in &named {
        if !out.contains(marker) { return Err(format!("the template needs {marker}")); }
        out = out.replace(marker, text);
    }
    for (marker, _) in &tabled {
        if out.matches(marker).count() != 1 { return Err(format!("the template needs {marker} exactly once")); }
    }
    let mut rest = out.as_str();
    while let Some(start) = rest.find("{{") {
        let end = rest[start..].find("}}").map_or(rest.len(), |end| start + end + 2);
        let marker = &rest[start..end];
        if !tabled.iter().any(|(known, _)| *known == marker) { return Err(format!("the template has {marker}, which is no marker of a prompt")); }
        rest = &rest[end..];
    }
    for (marker, text) in &tabled { out = out.replace(marker, text); }
    Ok(out)
}

/// Reads every `.json` file of a directory as one pack part, in name order.
pub fn read(dir: &std::path::Path) -> Result<Vec<PackPart>, String> {
    files(dir)?.iter().map(|path| {
        let text = std::fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display()))?;
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
    }).collect()
}

/// The `.json` files of a directory, in name order.
pub fn files(dir: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir).map_err(|error| format!("reading {}: {error}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|extension| extension == "json")).collect();
    files.sort();
    Ok(files)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn phase_reinforcements_read_legacy_shapes_and_write_lists() {
        let item = r#"{"monster":"plough-team","count":1,"per_raiders":0}"#;
        for (input, expected) in [
            (r#"{"below":1000,"pattern":"Yard","moves":[],"adds":null,"status":null,"ground":null,"behavior":"holds the field"}"#.to_owned(), 0),
            (format!(r#"{{"below":1000,"pattern":"Yard","moves":[],"adds":{item},"status":null,"ground":null,"behavior":"holds the field"}}"#), 1),
            (format!(r#"{{"below":1000,"pattern":"Yard","moves":[],"adds":[{item},{item}],"status":null,"ground":null,"behavior":"holds the field"}}"#), 2),
        ] {
            let phase: Phase = serde_json::from_str(&input).unwrap();
            assert_eq!(phase.adds.len(), expected);
            let encoded = serde_json::to_value(phase).unwrap();
            assert!(encoded["adds"].is_array());
            assert_eq!(encoded["adds"].as_array().unwrap().len(), expected);
        }
    }

    /// What the shipped packs hold, compiled once.
    pub(crate) fn inventory() -> &'static Inventory {
        static HAVE: std::sync::OnceLock<Inventory> = std::sync::OnceLock::new();
        HAVE.get_or_init(|| {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            Inventory::of(&a2_cardinal::compile(&root.join("content")).unwrap(), &a2_cardinal::battle::compile_battle_unlocked(&root.join("content")).unwrap().0)
        })
    }

    /// What the shipped tree holds when its first floor alone is built, compiled once. The
    /// sample pack is written against that: it brings a second floor of its own, and the
    /// second floor the shipped packs may be built from is not there for it to repeat.
    fn first_floor() -> &'static Inventory {
        static HAVE: std::sync::OnceLock<Inventory> = std::sync::OnceLock::new();
        HAVE.get_or_init(|| {
            let dir = crate::import::tests::tree("first-floor");
            crate::import::tests::lists(&dir, "1");
            let have = Inventory::of(&a2_cardinal::compile(&dir).unwrap(), &a2_cardinal::battle::compile_battle_unlocked(&dir).unwrap().0);
            let _ = std::fs::remove_dir_all(dir.parent().unwrap());
            have
        })
    }

    /// The sample pack, with each `(find, replace)` applied to the text of its parts first.
    fn sample(edits: &[(&str, &str)]) -> Vec<PackPart> {
        [include_str!("../../../tests/cards/sample/shared.json"), include_str!("../../../tests/cards/sample/floor-02.json")].iter().map(|text| {
            let mut text = (*text).to_owned();
            for (find, replace) in edits { if text.contains(find) { text = text.replacen(find, replace, 1); } }
            serde_json::from_str(&text).unwrap_or_else(|error| panic!("the sample parses: {error}"))
        }).collect()
    }

    #[test]
    fn the_sample_pack_is_whole_and_repeats_nothing_that_exists() {
        assert_eq!(check(&sample(&[]), first_floor()), Vec::<String>::new());
        // It leans on what is already there: cues, a status, doctrines and a gauge it does not define.
        let have = first_floor();
        let inventory:serde_json::Value=serde_json::from_str(&have.to_json()).unwrap();
        assert!(inventory["games"].as_array().unwrap().iter().any(|game|game["id"]=="field-hare"&&game["name"]=="Field Hare"));
        for (kind, id) in [(Kind::Cue, "pawing-ground"), (Kind::Status, "staggered"), (Kind::Doctrine, "mob"), (Kind::Monster, "frenzy-boar"), (Kind::Zone, "town-of-beginnings"), (Kind::Weapon, "anneal-blade")] {
            assert!(have.has(kind, id), "{} {id} is in the inventory", kind.name());
        }
        assert!(have.gauges.iter().any(|gauge| gauge == "poise") && have.stats.iter().any(|stat| stat == "rate"));
    }

    #[test]
    fn a_boss_phase_names_battle_ground_without_using_zone_ground() {
        let parts = sample(&[("\"status\": null, \"behavior\": \"Rushes across the hall again and again.\"", "\"status\": null, \"behavior\": \"Rushes across the hall again and again.\", \"ground\": \"soft\"")]);
        let Some(Card::Boss(boss)) = parts[1].cards.iter().find(|card| matches!(card, Card::Boss(_))) else { panic!("a boss card") };
        assert_eq!(boss.phases[1].ground, Some(BattleGround::Soft));
    }

    #[test]
    fn unsafe_zones_can_have_no_encounters_at_zero_rate() {
        let parts = sample(&[("\"encounters\": [{ \"monster\": \"trembling-elk\", \"count_min\": 1, \"count_max\": 2, \"weight\": 3 }], \"encounters_per_hour\": 3", "\"encounters\": [], \"encounters_per_hour\": 0")]);
        assert!(check(&parts, first_floor()).is_empty());
    }

    #[test]
    fn every_kind_of_mistake_is_named_where_it_is() {
        for (find, replace, expected) in [
            // Defining again what exists, by id.
            ("\"id\": \"estoc\", \"name\": \"estoc\"", "\"id\": \"sword\", \"name\": \"estoc\"", "shared / weapon-type sword: already exists"),
            ("\"id\": \"example-chilled\"", "\"id\": \"poisoned\"", "shared / status poisoned: already exists"),
            // References that lead nowhere.
            ("\"basic_move\": \"estoc-thrust\"", "\"basic_move\": \"lunge-of-nothing\"", "its basic move `lunge-of-nothing` is not among its moves"),
            ("\"monster\": \"trembling-elk\", \"count_min\": 1", "\"monster\": \"shaking-elk\", \"count_min\": 1", "floor-02 / zone south-pasture: monster `shaking-elk` is not defined"),
            ("\"body\": \"elk\", \"bulk\": 2600", "\"body\": \"centipede\", \"bulk\": 2600", "floor-02 / monster trembling-elk: body plan `centipede` is not defined"),
            ("\"how\": \"shop\", \"from\": \"urbus-smith\" }], \"flavor\": \"Light", "\"how\": \"shop\", \"from\": \"nowhere\" }], \"flavor\": \"Light", "floor-02 / weapon wind-fleuret: its source `nowhere` is not defined"),
            ("\"part\": \"antlers\", \"drop\": \"elk-antler\", \"disables\": [\"antler-toss\"] }],\n      \"drops\": [{", "\"part\": \"hooves\", \"drop\": \"elk-antler\", \"disables\": [\"antler-toss\"] }],\n      \"drops\": [{", "its body plan has no part `hooves`"),
            ("\"gauge\": \"poise\"", "\"gauge\": \"luck\"", "there is no gauge `luck`"),
            ("\"stat\": \"rate\"", "\"stat\": \"charm\"", "there is no stat `charm`"),
            // Numbers off their scales.
            ("\"power\": 4, \"channel\": \"pierce\"", "\"power\": 40, \"channel\": \"pierce\"", "power 40 is outside 1..=12"),
            ("\"level\": 10, \"role\": \"bruiser\"", "\"level\": 31, \"role\": \"bruiser\"", "level 31 is outside floor 2's 9..15"),
            ("{ \"at\": 7, \"cue\": \"estoc-glow\"", "{ \"at\": 40, \"cue\": \"estoc-glow\"", "cue estoc-glow at tick 40 is out of order or after the technique lands"),
            ("\"might\": 14", "\"might\": 0", "attributes run from 1 to 20"),
            // Shapes that cannot be.
            ("\"encounters\": [{ \"monster\": \"trembling-elk\", \"count_min\": 1, \"count_max\": 2, \"weight\": 3 }], \"encounters_per_hour\": 3", "\"encounters\": [], \"encounters_per_hour\": 3", "an unsafe zone has encounters exactly when its hourly rate is positive"),
            ("{ \"below\": 500, \"pattern\": \"The Rush\"", "{ \"below\": 1000, \"pattern\": \"The Rush\"", "phases start at 1000 and each begins lower than the one before"),
            ("\"believed\": \"The Bellow\"", "\"believed\": \"The Rush\"", "the rumor names a pattern the boss really uses"),
            ("\"id\": \"antlers\", \"parent\": \"head\"", "\"id\": \"antlers\", \"parent\": \"tail\"", "part antlers hangs from `tail`, which does not come before it"),
            ("\"card\": \"floor\", \"id\": \"floor-02\", \"floor\": 2", "\"card\": \"floor\", \"id\": \"floor-02\", \"floor\": 3", "is of floor 3 but written in floor-02"),
        ] {
            let pack = sample(&[(find, replace)]);
            let problems = check(&pack, first_floor());
            assert!(problems.iter().any(|problem| problem.contains(expected)), "wanted `{expected}` among {problems:#?}");
        }
    }

    #[test]
    fn harvested_sources_check_their_domain_references() {
        for accepted in [
            "\"how\": \"forage\", \"from\": \"west-field\" }], \"flavor\": \"Light",
            "\"how\": \"game\", \"from\": \"field-hare\" }], \"flavor\": \"Light",
            "\"how\": \"garden\", \"from\": null }], \"flavor\": \"Light",
        ] {
            let parts = sample(&[("\"how\": \"shop\", \"from\": \"urbus-smith\" }], \"flavor\": \"Light", accepted)]);
            assert!(check(&parts, first_floor()).is_empty());
        }
        for (from, expected) in [("nowhere", "forage source `nowhere` is not a field"), ("town-of-beginnings", "forage source `town-of-beginnings` is not a field"), ("no-game", "game source `no-game` is not a game animal"), ("west-field", "garden source `west-field` names nothing")] {
            let source = if expected.starts_with("game") { format!("\"how\": \"game\", \"from\": \"{from}\"") }
                else if expected.starts_with("garden") { format!("\"how\": \"garden\", \"from\": \"{from}\"") }
                else { format!("\"how\": \"forage\", \"from\": \"{from}\"") };
            let parts = sample(&[("\"how\": \"shop\", \"from\": \"urbus-smith\" }], \"flavor\": \"Light", &format!("{source} }}], \"flavor\": \"Light"))]);
            assert!(check(&parts, first_floor()).iter().any(|problem| problem.contains(expected)));
        }
    }

    #[test]
    fn forage_may_name_a_field_zone_from_the_same_pack() {
        let mut parts = sample(&[]);
        let mut field = parts[1].cards.iter().find_map(|card| match card { Card::Zone(zone) if zone.kind == ZoneKind::Field => Some(zone.clone()), _ => None }).expect("the sample has a field zone");
        field.id = "pack-field".to_owned();
        field.name = "Pack Field".to_owned();
        parts[1].cards.push(Card::Zone(field));
        let mut town = parts[1].cards.iter().find_map(|card| match card { Card::Zone(zone) if zone.kind == ZoneKind::Town => Some(zone.clone()), _ => None }).expect("the sample has a town zone");
        town.id = "pack-town".to_owned();
        town.name = "Pack Town".to_owned();
        parts[1].cards.push(Card::Zone(town));
        {
            let Some(Card::Weapon(weapon)) = parts[1].cards.iter_mut().find(|card| matches!(card, Card::Weapon(card) if card.id == "wind-fleuret")) else { panic!("the sample has its wind fleuret") };
            weapon.sources = vec![Source { how: SourceKind::Forage, from: Some("pack-field".to_owned()) }];
        }

        let problems = check(&parts, first_floor());
        assert!(problems.iter().all(|problem| !problem.contains("forage source `pack-field`")), "{problems:#?}");
        let Some(Card::Weapon(weapon)) = parts[1].cards.iter_mut().find(|card| matches!(card, Card::Weapon(card) if card.id == "wind-fleuret")) else { panic!("the sample has its wind fleuret") };
        weapon.sources = vec![Source { how: SourceKind::Forage, from: Some("pack-town".to_owned()) }];
        let problems = check(&parts, first_floor());
        assert!(problems.iter().any(|problem| problem.contains("forage source `pack-town` is not a field")), "{problems:#?}");
    }

    #[test]
    fn a_held_weapon_type_brings_exactly_one_ultimate_and_it_keeps_to_the_scale() {
        for (find, replace, expected) in [
            ("\"moves\": [\"estoc-thrust\", \"linear-lunge\", \"star-lunge\"]", "\"moves\": [\"estoc-thrust\", \"linear-lunge\"]", "shared / weapon-type estoc: a weapon type that is held has exactly one move of kind `ultimate`, its last word; this has 0"),
            ("\"known_as\": \"Linear Lunge\", \"user\": \"estoc\", \"kind\": \"skill\"", "\"known_as\": \"Linear Lunge\", \"user\": \"estoc\", \"kind\": \"ultimate\"", "this has 2"),
            ("\"area\": false, \"min_proficiency\": 900", "\"area\": false, \"min_proficiency\": 500", "shared / move star-lunge: an ultimate asks for the top of the weapon's skill: min_proficiency 900, not 500"),
            ("\"min_proficiency\": 900, \"interruptible\": true", "\"min_proficiency\": 900, \"interruptible\": false", "shared / move star-lunge: an ultimate is read and punished"),
            ("\"damage\": 2800", "\"damage\": 1700", "shared / move star-lunge: damage 1700 is outside 2000..=3200 for an ultimate"),
            ("{ \"at\": 16, \"cue\": \"estoc-run-up\", \"looks_like\": \"the back foot digging in for a running start\", \"specificity\": 2 },", "", "shared / move star-lunge: an ultimate shows its wind-up from the first tick"),
        ] {
            let problems = check(&sample(&[(find, replace)]), first_floor());
            assert!(problems.iter().any(|problem| problem.contains(expected)), "wanted `{expected}` among {problems:#?}");
        }
        let kept = check(&sample(&[("\"moves\": [\"estoc-thrust\", \"linear-lunge\", \"star-lunge\"]", "\"moves\": [\"estoc-thrust\", \"linear-lunge\"]"), ("\"id\": \"estoc\", \"name\": \"estoc\"", "\"id\": \"sword\", \"name\": \"estoc\"")]), first_floor());
        assert!(kept.iter().all(|problem| !problem.contains("ultimate")), "a type the tree holds is the tree's to keep as it is: {kept:#?}");
    }

    #[test]
    fn an_unknown_field_or_card_is_refused_when_read() {
        let stray = include_str!("../../../tests/cards/sample/shared.json").replacen("\"hands\": 1,", "\"hands\": 1, \"damage_type\": \"sharp\",", 1);
        assert!(serde_json::from_str::<PackPart>(&stray).unwrap_err().to_string().contains("damage_type"));
        let unknown = "{ \"part\": \"shared\", \"cards\": [{ \"card\": \"spell\", \"id\": \"fireball\" }] }";
        assert!(serde_json::from_str::<PackPart>(unknown).unwrap_err().to_string().contains("spell"));
    }

    /// Every value of a closed enum, by its serialized word. The exhaustive match makes the
    /// compiler refuse an enum that gains a variant until the list at the call is extended.
    macro_rules! words {
        ($ty:ident: $($variant:ident),+ $(,)?) => {{
            #[allow(dead_code)]
            fn exhaustive(value: $ty) { match value { $($ty::$variant => {}),+ } }
            [$($ty::$variant),+].map(|value| serde_json::to_value(value).unwrap().as_str().unwrap().to_owned()).to_vec()
        }};
    }

    /// One effect and one item use of every variant, each the shape the format must describe.
    fn every_effect_and_use() -> Vec<serde_json::Value> {
        #[allow(dead_code)]
        fn exhaustive(effect: MoveEffect, item_use: ItemUse) {
            match effect { MoveEffect::ApplyStatus { .. } | MoveEffect::Drain { .. } | MoveEffect::Push { .. } | MoveEffect::Summon { .. } | MoveEffect::Heal { .. } => {} }
            match item_use { ItemUse::Heal { .. } | ItemUse::Cure { .. } | ItemUse::Grant { .. } | ItemUse::Throw { .. } => {} }
        }
        let text = |value: &str| value.to_owned();
        [
            serde_json::to_value(MoveEffect::ApplyStatus { status: text("s"), ticks: 1, on_self: false, chance: 1 }),
            serde_json::to_value(MoveEffect::Drain { gauge: text("g"), amount: 1 }),
            serde_json::to_value(MoveEffect::Push { bands: 1 }),
            serde_json::to_value(MoveEffect::Summon { monster: text("m"), count: 1 }),
            serde_json::to_value(MoveEffect::Heal { amount: 1 }),
            serde_json::to_value(ItemUse::Heal { amount: 1 }),
            serde_json::to_value(ItemUse::Cure { tag: text("t") }),
            serde_json::to_value(ItemUse::Grant { status: text("s"), ticks: 1 }),
            serde_json::to_value(ItemUse::Throw { status: text("s"), ticks: 1 }),
        ].into_iter().map(|value| value.unwrap()).collect()
    }

    /// The kind word of a card; the exhaustive match refuses a new card kind the test does not know.
    fn kind_word(card: &Card) -> &'static str {
        match card {
            Card::Floor(_) => "floor", Card::Zone(_) => "zone", Card::WeaponType(_) => "weapon-type", Card::Weapon(_) => "weapon",
            Card::Armor(_) => "armor", Card::Move(_) => "move", Card::Status(_) => "status", Card::BodyPlan(_) => "body-plan",
            Card::Monster(_) => "monster", Card::Boss(_) => "boss", Card::Item(_) => "item", Card::Quest(_) => "quest", Card::Vendor(_) => "vendor",
        }
    }

    /// Every key of a value, at any depth.
    fn keys(value: &serde_json::Value, found: &mut BTreeSet<String>) {
        match value {
            serde_json::Value::Object(fields) => for (key, nested) in fields { found.insert(key.clone()); keys(nested, found); },
            serde_json::Value::Array(items) => for item in items { keys(item, found); },
            _ => {}
        }
    }

    /// The card format has no machine-readable twin to compare with, and Rust cannot list a
    /// struct's fields, so the test reads the fields off values that serialize every field
    /// (an absent optional serializes as null): the sample parts, which hold a card of every
    /// kind, and one value of every tagged variant. Closed enums are listed through the
    /// macro above, which the compiler keeps exhaustive. Each card kind needs its own
    /// section naming its own fields (the `card` tag is stated by the rules); every nested field
    /// needs a line somewhere in the file.
    #[test]
    fn the_card_format_names_every_card_kind_field_and_allowed_word() {
        let lines_of = |section: &str| -> BTreeSet<String> { section.lines().filter_map(|line| line.trim_start().strip_prefix("- `")).filter_map(|rest| rest.split('`').next()).map(str::to_owned).collect() };
        let everywhere = lines_of(FORMAT);
        let mut sections: BTreeMap<&str, &str> = BTreeMap::new();
        for section in FORMAT.split("\n## ").skip(1) {
            if let Some(kind) = section.strip_prefix('`').and_then(|rest| rest.split('`').next()) { sections.insert(kind, section); }
        }
        let parts: Vec<PackPart> = ["shared", "floor-02"].iter().map(|name| serde_json::from_str(&std::fs::read_to_string(format!("{}/../../tests/cards/sample/{name}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()).collect();
        let mut seen = BTreeSet::new();
        let mut nested = BTreeSet::new();
        for card in parts.iter().flat_map(|part| &part.cards) {
            let kind = kind_word(card);
            seen.insert(kind);
            let value = serde_json::to_value(card).unwrap();
            let own = lines_of(sections.get(kind).unwrap_or_else(|| panic!("the format has no section for the {kind} card")));
            for key in value.as_object().unwrap().keys().filter(|key| *key != "card") { assert!(own.contains(key), "the {kind} section lacks the field `{key}`"); }
            keys(&value, &mut nested);
        }
        assert_eq!(seen.len(), 13, "the sample parts hold a card of every kind: {seen:?}");
        for value in every_effect_and_use() { keys(&value, &mut nested); }
        // The tag keys `card`, `effect` and `use` are described by the rules and the variants, which are checked below.
        for key in nested.iter().filter(|key| !["card", "use"].contains(&key.as_str())) { assert!(everywhere.contains(key), "the format lacks a line for the field `{key}`"); }
        for (name, words) in [
            ("channel", words!(Channel: Slash, Pierce, Blunt, Fire)), ("rarity", words!(Rarity: Common, Uncommon, Rare, Epic, Unique)),
            ("how", words!(SourceKind: Shop, Drop, Quest, BossReward, Craft, Chest, Starting, Forage, Game, Garden)),
            ("battle ground", words!(BattleGround: Soft, Dim)),
            ("zone kind", words!(ZoneKind: Town, Village, Field, Forest, Cave, Ruin, Swamp, Mountain, Water, Dungeon, Labyrinth, BossRoom, Hidden)),
            ("reach", words!(Reach: Short, Medium, Long)), ("slot", words!(ArmorSlot: Head, Torso, OuterTorso, Arms, Legs, Shield, Cloak)),
            ("class", words!(ArmorClass: Cloth, Leather, Hide, Mail, Scale, Plate, Wood)),
            ("move kind", words!(MoveKind: Basic, Skill, Heavy, Area, Defensive, Mobility, Utility, Ultimate)),
            ("modifier kind", words!(ModifierKind: Flat, Permille, Stage)),
            ("role", words!(Role: Fodder, Skirmisher, Bruiser, PackHunter, Ambusher, Guardian, Caster, Swarm, Elite, FieldBoss)),
            ("focus", words!(Focus: Nearest, Weakest, Threat)), ("item kind", words!(ItemKind: Material, Consumable, Quest, Key, Trophy)),
            ("vendor kind", words!(VendorKind: General, Smith, Armorer, Apothecary)),
        ] {
            for word in words { assert!(FORMAT.contains(&format!("`{word}`")), "the format lacks the {name} `{word}`"); }
        }
        for tagged in every_effect_and_use() {
            let word = tagged.get("effect").or_else(|| tagged.get("use")).and_then(|word| word.as_str()).unwrap();
            assert!(FORMAT.contains(&format!("\"{word}\"")), "the format lacks the tagged variant `{word}`");
        }
    }

    const TEMPLATE: &str = include_str!("../../../docs/content/pack-prompt.template.md");

    fn sample_examples() -> Vec<(String, String)> { vec![("shared.json".to_owned(), include_str!("../../../tests/cards/sample/shared.json").to_owned())] }

    fn floors(first: u8, last: u8) -> crate::frontier_scale::RequestedFloors { crate::frontier_scale::RequestedFloors::new(first, last).unwrap() }

    #[test]
    fn the_prompt_carries_the_card_format_and_no_marker_is_left() {
        let template = "{{FIRST_FLOOR}} {{LAST_FLOOR}} {{FIRST_PART}} {{LAST_PART}}\n{{LADDER}}\n{{VOLUME}}\n{{INVENTORY}}\n{{FORMAT}}\n{{EXAMPLES}}";
        let text = prompt(template, first_floor(), &sample_examples(), floors(11, 20)).unwrap();
        assert!(text.contains(FORMAT.trim_end()) && !text.contains("{{"));
        assert!(text.starts_with("11 20 floor-11 floor-20\n"));
        assert!(prompt("{{INVENTORY}}\n{{EXAMPLES}}", first_floor(), &[], floors(11, 20)).unwrap_err().contains("{{FIRST_FLOOR}}"));
        let without_format = template.replace("{{FORMAT}}", "");
        assert!(prompt(&without_format, first_floor(), &[], floors(11, 20)).unwrap_err().contains("{{FORMAT}}"));
        assert!(prompt(&format!("{template} {{{{TYPO}}}}"), first_floor(), &[], floors(11, 20)).unwrap_err().contains("{{TYPO}}"));
    }

    #[test]
    fn the_request_for_floors_is_for_those_floors_on_the_ladder() {
        let text = prompt(TEMPLATE, first_floor(), &sample_examples(), floors(11, 13)).unwrap();
        assert!(text.starts_with("# Content pack request: Aincrad, floors 11 to 13\n") && !text.contains("{{"));
        assert!(text.contains("| 11 | 11..12 | 11 | 12 | 18171..20055 |") && text.contains("| 13 | 13..14 | 13 | 14 | 20036..22113 |") && !text.contains("| 14 | 14..15"), "{text}");
        assert!(text.contains("| 11 | 13 | 11 | yes | 2 | 7 | 6 | 3 |"));
        assert!(text.contains("`\"part\": \"floor-11\"` to `\"floor-13\"`"), "the floor parts are named from the request");
        let last = prompt(TEMPLATE, first_floor(), &sample_examples(), floors(100, 100)).unwrap();
        assert!(last.contains("| 100 | 100..101 | 100 | 101 |") && last.contains("| 100 | 3 | 3 | no | 0 | 4 | 3 | 3 |"), "{last}");
        assert_eq!(text, prompt(TEMPLATE, first_floor(), &sample_examples(), floors(11, 13)).unwrap());
    }

    #[test]
    fn the_example_of_the_request_repeats_nothing_the_tree_has_and_passes_the_check() {
        let content = crate::import::tests::root().join("content");
        let have = Inventory::of(&a2_cardinal::compile(&content).unwrap(), &a2_cardinal::battle::compile_battle(&content).unwrap());
        let parts = read(&crate::import::tests::root().join("docs/content/prompt-example")).unwrap();
        assert_eq!(check(&parts, &have), Vec::<String>::new());
    }

    #[test]
    fn a_request_for_any_floor_says_nothing_of_the_first_ten_as_its_own() {
        for (first, last) in [(11, 20), (51, 60), (91, 100)] {
            let text = prompt(TEMPLATE, first_floor(), &sample_examples(), floors(first, last)).unwrap();
            for retired in ["floors 1 to 10", "floor-01\" to \"floor-10", "`floor-01` to `floor-10`", "first ten floors", "environments of the ten", "F10 41", "multiply by about 1.6"] {
                assert!(!text.contains(retired), "the request for floors {first} to {last} says `{retired}`");
            }
            assert!(text.contains(&format!("floors {first} to {last}")) && text.contains(&format!("floor-{first:02}")));
        }
    }

    #[test]
    fn names_and_ids_meet_in_one_slug() {
        for (name, id) in [("Frenzy Boar", "frenzy-boar"), ("Illfang the Kobold Lord", "illfang-the-kobold-lord"), ("Recruit's Practice Blade", "recruits-practice-blade"), ("  Lord's   Tail Spine ", "lords-tail-spine")] {
            assert_eq!(slug(name), id);
        }
    }
}

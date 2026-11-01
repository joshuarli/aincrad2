//! Validated, deterministic content packs with stable direct-indexed tables.
#![deny(clippy::float_arithmetic)]

use serde::{Deserialize, Serialize};

/// Version of the pack format and built-in fact meanings. Bump on a breaking change.
pub const PACK_FORMAT: u32 = 95;

/// The trailer that marks a pack whose scene geometry gates acts. A pack without it
/// keeps the exact bytes and fingerprint it had before the flag existed.
const INTERACTIVE_SCENE_TRAILER: u8 = 1;

#[macro_use]
pub mod stats;
mod native_chronicles;
mod integrity;
mod definitions;
mod scene;
pub use definitions::*;
pub use scene::*;
pub use a2_base::ArmorSlot;
pub mod fighting;
mod apothecary;
pub use apothecary::{ApothecaryDef, RemedyDef, RemedyKind, MAX_BELT, REMEDY_KINDS};
mod medicine;
pub use medicine::{CarePlace, DressingDef, FoulDef, MedicineDef, QUALITIES};
mod fare;
pub use fare::{FareDef, MAX_LAST_MEALS};
mod whimsy;
pub use whimsy::*;
pub mod guilds;
mod bands;
pub use bands::BandRules;
mod relationships;
pub use relationships::RelationshipRules;
mod nerve;
pub use nerve::*;
mod chance;
pub use chance::{ChanceRuleDef, DrawKind, GoodDraw};
mod dungeon;
pub use dungeon::{ChanceAt, ChanceDef, ChanceKind, DungeonRules, HiddenRoomDef, RoomHolds, TrapDef, TrapKind, TrapKindDef};
mod expedition;
pub use expedition::{ExpeditionRules, ExpeditionWeights};
mod labyrinth;
pub use labyrinth::{Ground, GroundDef, LabyrinthDef, LevelDef};
pub mod registry;
pub mod making;
pub mod runtime;
pub mod sheet;
mod materials;
pub use materials::{ApprenticeshipDef, MaterialsDef, Need, StockMarketDef};
pub mod codex;
pub mod ladder;
pub mod telling;
mod garden;
pub use garden::{CropDef, CropLoss, GardenDef, PlotDef, PlotHolder, Season, SoilDef, StrayDef, MAX_PLOT_AREA};
mod patronage;
pub use patronage::{PatronageDef, SeasonalDef};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SourceFile {
    pub path: String,
    pub blake3: [u8; 32],
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PackMeta {
    pub name: String,
    pub format: u32,
    pub sources: Vec<SourceFile>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Content {
    #[serde(skip)]
    pub runtime: runtime::RuntimeRefs,
    pub retired: Vec<RetiredId>,
    pub meta: PackMeta,
    pub tuning: TuningDef,
    /// Whether this pack is played as an interactive world, where canonical scene
    /// position gates acts. A pack that leaves it off behaves as before and keeps its
    /// bytes; the compiler carries the flag as a fingerprint trailer only when set.
    #[serde(skip)]
    pub interactive_scene: bool,
    /// Native decision coefficients are persisted with the content they score.
    pub agent_scoring: a2_base::calibration::AgentScoring,
    /// Shared physical and social policy values are part of the effective pack.
    pub world_physics: a2_base::calibration::WorldPhysics,
    /// Multiplier on authored encounter exposure, in thousandths; applied before rounding counts.
    pub encounter_frequency: u32,
    /// Minimum grade contribution to remedy potency, in thousandths of plain.
    pub remedy_grade_floor: u16,
    pub population: PopulationDef,
    pub locations: Vec<LocationDef>,
    pub scenes: Vec<SceneDef>,
    pub edges: Vec<EdgeDef>,
    pub monsters: Vec<MonsterDef>,
    pub encounter_tables: Vec<EncounterTableDef>,
    pub patterns: Vec<PatternDef>,
    pub bosses: Vec<BossDef>,
    /// The built floors in ascending order of their numbers.
    pub floors: Vec<FloorDef>,
    pub items: Vec<ItemKindDef>,
    pub vendors: Vec<VendorDef>,
    pub quests: Vec<QuestDef>,
    pub public_briefings: Vec<PublicBriefingDef>,
    pub skills: Vec<SkillDef>,
    pub facts: Vec<FactKindDef>,
    pub traits: Vec<TraitDef>,
    pub drift: Vec<DriftRuleDef>,
    pub curves: Vec<CurveDef>,
    pub considerations: Vec<ConsiderationDef>,
    pub careers: Vec<CareerDef>,
    pub goals: Vec<GoalDef>,
    pub methods: Vec<MethodDef>,
    pub verbs: Vec<VerbDef>,
    pub rel_rules: Vec<RelRuleDef>,
    pub memory_kinds: Vec<MemoryKindDef>,
    pub commitment_kinds: Vec<CommitmentKindDef>,
    pub chronicle_kinds: Vec<ChronicleKindDef>,
    pub chance_rules: Vec<ChanceRuleDef>,
    pub deeds: Vec<DeedDef>,
    /// The kinds of particular act people hold of one another, in ID order.
    pub incidents: Vec<IncidentDef>,
    /// The readings of a person a holder's incidents can add up to, in ID order.
    pub impressions: Vec<ImpressionDef>,
    pub fortunes: Vec<FortuneDef>,
    pub renown: RenownDef,
    pub crime: RenownCrimeRules,
    pub violence: ViolenceRules,
    pub storylets: Vec<StoryletDef>,
    pub moments: Vec<MomentDef>,
    pub ways_of_life: Vec<WayDef>,
    pub whimsy: WhimsyDef,
    pub countryside: CountrysideDef,
    pub conditions: Vec<ConditionDef>,
    pub habits: Vec<HabitDef>,
    pub scales: Vec<ScaleDef>,
    pub weapon_types: Vec<WeaponTypeDef>,
    pub backgrounds: Vec<BackgroundDef>,
    /// Every dish some background or authored person calls home or some dish is an attempt at, each once,
    /// in the order first named.
    pub comfort_foods: Vec<String>,
    /// The authored people, in the order they take the first places of a world.
    pub cast: Vec<CastDef>,
    pub materials: Vec<MaterialDef>,
    pub keys: Vec<KeyDef>,
    pub ingredients: Vec<IngredientDef>,
    /// What eating an ingredient or a fish raw may bring on, in source order.
    pub hazards: Vec<HazardDef>,
    /// The preparation steps recipes perform, in source order.
    pub recipe_steps: Vec<RecipeStepDef>,
    /// The nerve responses cooked dishes soothe, in source order.
    pub soothing: Vec<SoothingDef>,
    pub fish: Vec<FishDef>,
    pub waters: Vec<WaterDef>,
    /// The wild animals of the fields that are stalked, in id order.
    pub game: Vec<GameDef>,
    pub recipes: Vec<RecipeDef>,
    pub dishes: Vec<DishDef>,
    pub drinks: Vec<DrinkDef>,
    pub tools: Vec<ToolDef>,
    pub furnishings: Vec<FurnishingDef>,
    pub books: Vec<BookDef>,
    pub chests: Vec<ChestDef>,
    pub dwellings: Vec<DwellingDef>,
    pub vistas: Vec<VistaDef>,
    pub towns: Vec<TownDef>,
    pub floor_lives: Vec<FloorLifeDef>,
    pub feast_days: Vec<FeastDayDef>,
    pub errands: Vec<ErrandDef>,
    pub pastimes: Vec<PastimeDef>,
    /// The apothecary's shelf: every remedy and field tool, by its item.
    pub remedies: Vec<RemedyDef>,
    /// What the shelf, the pack and the belt run on.
    pub apothecary: ApothecaryDef,
    /// The labyrinths, in source order: at most one to a floor.
    pub labyrinths: Vec<LabyrinthDef>,
    /// What the ground of each place is, where anybody has said, in source order.
    pub grounds: Vec<GroundDef>,
    /// What wounds, infection, bleeding out, paid care and foraging run on.
    pub medicine: MedicineDef,
    /// What a run keeps of its outings.
    pub expeditions: ExpeditionRules,
    /// The kinds of trap, the traps set and the hidden rooms, each in source order; the
    /// kinds of chance event; and the numbers traps and rooms run on.
    pub trap_kinds: Vec<TrapKindDef>,
    pub traps: Vec<TrapDef>,
    pub hidden_rooms: Vec<HiddenRoomDef>,
    pub chances: Vec<ChanceDef>,
    /// Where each kind of chance event can happen, in source order.
    pub chance_places: Vec<ChanceAt>,
    pub dungeon: DungeonRules,
    pub fighting: FightingDef,
    /// The fighting styles, in the order they are tried.
    pub styles: Vec<StyleDef>,
    pub angling: AnglingDef,
    pub stalking: StalkingDef,
    /// What eating and drinking do; without it nothing is eaten or drunk.
    pub fare: Option<FareDef>,
    pub stock_markets: Vec<StockMarketDef>,
    pub materials_rules: MaterialsDef,
    /// The rules of lodging and of keeping house together.
    pub bands: BandRules,
    pub guilds:guilds::GuildRules,
    pub household: HouseholdDef,
    pub crafting: CraftingDef,
    /// What restaurants, street stalls and bars run on.
    pub counters: CounterDef,
    /// What a bar runs on beyond what every counter does: the rumours it deals in.
    pub bar: BarDef,
    /// What brewing runs by, and the towns whose cellars give a drink a character of
    /// their own, in source order.
    pub brewing: BrewingDef,
    pub cellars: Vec<CellarDef>,
    /// What nerve and leisure run by; what each pastime is to a person beyond its card,
    /// ascending by pastime; and how each lifestyle trait is earned, ascending by trait.
    pub leisure: LeisureDef,
    pub stress_causes:Vec<StressCauseDef>,
    pub relationships:RelationshipRules,
    pub nerve:NerveRules,
    pub nerve_entries:Vec<NerveEntryDef>,
    pub pastime_tastes: Vec<PastimeTasteDef>,
    pub lifestyles: Vec<LifestyleDef>,
    pub names: Vec<String>,
    pub registry_refs: RegistryRefs,
    /// What gardens grow by, the kinds of ground, the crops and the plots.
    pub garden: GardenDef,
    /// What a house's dealings beyond its menu run by: the ingredients it asks gatherers for.
    pub patronage: PatronageDef,
    /// The ingredients that are in season only some of the year, ascending by item.
    pub in_season: Vec<SeasonalDef>,
}

/// Every pack starts with `MAGIC` followed by `PACK_FORMAT` as little-endian
/// `u32`, checked before any decoding so a layout change is a clear error.
pub const MAGIC: [u8; 4] = *b"A2PK";

#[derive(Debug)]
pub enum LoadError {
    NotAPack,
    Format { found: u32, expected: u32 },
    Decode(postcard::Error),
    Limit(a2_base::decode::LimitExceeded),
    TrailingBytes { remaining: usize },
    Runtime(String),
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LoadError::NotAPack => write!(f, "not an aincrad2 content pack (bad magic)"),
            LoadError::Limit(error) => write!(f, "content pack decode limit: {error}"),
            LoadError::TrailingBytes { remaining } => write!(f, "content pack has {remaining} trailing bytes"),
            LoadError::Decode(e) => write!(f, "content pack decode error: {e}"),
            LoadError::Runtime(e) => write!(f, "content pack runtime reference error: {e}"),
            LoadError::Format { found, expected } => {
                write!(f, "content pack format {found}, expected {expected}")
            }
        }
    }
}

impl Content {
    /// Confiding and keeping a wake have no duration argument. Their authored
    /// maximum defines the complete episode; the minimum is a validation bound.
    pub fn social_minutes(&self,name:runtime::VerbName)->u16 {
        assert!(matches!(name,runtime::VerbName::Confide|runtime::VerbName::KeepWake),"social duration requires confiding or keeping a wake");
        let verb=self.runtime.verb(name).unwrap_or_else(||panic!("{} requires an authored verb",name.name()));
        self.verbs[verb.index()].max_minutes
    }

    /// The first authored safe location is the floor's only teleport hub.
    pub fn floor_hub(&self,number:u8)->Option<a2_base::ids::LocationId> {
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(hub)=self.runtime.floor_hub(number) {return Some(hub);}
        self.floors.iter().find(|floor|floor.number==number)?.locations.iter().copied().find(|location|self.locations[location.index()].safe&&!self.is_retired(*location))
    }
    /// A teleport connects two distinct floor hubs, never two places on one floor.
    pub fn hub_travel_fee(&self,from:a2_base::ids::LocationId,to:a2_base::ids::LocationId)->Option<u32> {
        if from==to||self.tuning.gate_fee==0 {return None;}
        let source=self.runtime.floor_of(from);
        let destination=self.runtime.floor_of(to);
        let (source,destination)=if source!=0&&destination!=0 {(source,destination)} else {
            (self.floors.iter().find(|floor|floor.locations.contains(&from))?.number,self.floors.iter().find(|floor|floor.locations.contains(&to))?.number)
        };
        (source!=destination&&self.floor_hub(source)==Some(from)&&self.floor_hub(destination)==Some(to)).then_some(u32::from(self.tuning.gate_fee))
    }
    /// An empty pack, for kernel tests that need no content.
    pub fn empty(name: &str) -> Content {
        Content {
            runtime: runtime::RuntimeRefs::default(),
            retired: Vec::new(),
            meta: PackMeta {
                name: name.into(),
                format: PACK_FORMAT,
                sources: Vec::new(),
            },
            tuning: TuningDef::default(),
            interactive_scene: false,
            agent_scoring: a2_base::calibration::CALIBRATION.agent_scoring,
            world_physics: a2_base::calibration::CALIBRATION.world_physics,
            encounter_frequency: a2_base::calibration::CALIBRATION.supplies.encounter_frequency,
            remedy_grade_floor: a2_base::calibration::CALIBRATION.remedy_grade_floor,
            population: PopulationDef::default(),
            locations: Vec::new(),
            scenes: Vec::new(),
            edges: Vec::new(),
            monsters: Vec::new(),
            encounter_tables: Vec::new(),
            patterns: Vec::new(),
            bosses: Vec::new(),
            floors: Vec::new(),
            items: Vec::new(),
            vendors: Vec::new(),
            quests: Vec::new(),
            public_briefings: Vec::new(),
            skills: Vec::new(),
            facts: Vec::new(),
            traits: Vec::new(),
            drift: Vec::new(),
            curves: Vec::new(),
            considerations: Vec::new(),
            careers: Vec::new(),
            goals: Vec::new(),
            methods: Vec::new(),
            verbs: Vec::new(),
            rel_rules: Vec::new(),
            memory_kinds: Vec::new(),
            commitment_kinds: Vec::new(),
            chronicle_kinds: Vec::new(),
            chance_rules: Vec::new(),
            deeds: Vec::new(), incidents: Vec::new(), impressions: Vec::new(), fortunes:Vec::new(), renown: RenownDef::default(), crime:RenownCrimeRules::default(), violence:ViolenceRules::default(),
            storylets: Vec::new(),
            conditions: Vec::new(),
            habits: Vec::new(),
            scales: Vec::new(),
            weapon_types: Vec::new(),
            backgrounds: Vec::new(),
            comfort_foods: Vec::new(),
            cast: Vec::new(),
            materials: Vec::new(),
            keys: Vec::new(),
            ingredients: Vec::new(),
            hazards: Vec::new(),
            recipe_steps: Vec::new(),
            soothing: Vec::new(),
            fish: Vec::new(),
            waters: Vec::new(),
            game: Vec::new(),
            recipes: Vec::new(),
            dishes: Vec::new(),
            drinks: Vec::new(),
            tools: Vec::new(),
            furnishings: Vec::new(),
            books: Vec::new(),
            chests: Vec::new(),
            dwellings: Vec::new(),
            vistas: Vec::new(),
            towns: Vec::new(),
            floor_lives: Vec::new(),
            feast_days: Vec::new(),
            errands: Vec::new(),
            pastimes: Vec::new(),
            remedies: Vec::new(),
            apothecary: ApothecaryDef::default(),
            labyrinths: Vec::new(),
            grounds: Vec::new(),
            medicine: MedicineDef::default(),
            expeditions: ExpeditionRules::default(),
            trap_kinds: Vec::new(),
            traps: Vec::new(),
            hidden_rooms: Vec::new(),
            chances: Vec::new(),
            chance_places: Vec::new(),
            dungeon: DungeonRules::default(),
            fighting: FightingDef::default(),
            styles: Vec::new(),
            angling: AnglingDef::default(),
            stalking: StalkingDef::default(),
            fare: None,
            stock_markets: Vec::new(),
            materials_rules: MaterialsDef::default(),
            bands: BandRules::default(),
            guilds:Default::default(),
            household: HouseholdDef::default(),
            crafting: CraftingDef::default(),
            counters: CounterDef::default(),
            bar: BarDef::default(),
            brewing: BrewingDef::default(),
            cellars: Vec::new(),
            moments: Vec::new(), ways_of_life: Vec::new(), whimsy: WhimsyDef::default(), countryside: CountrysideDef::default(),
            leisure: LeisureDef::default(),
            stress_causes:Vec::new(), relationships:RelationshipRules::default(), nerve:NerveRules::default(), nerve_entries:Vec::new(),
            pastime_tastes: Vec::new(),
            lifestyles: Vec::new(),
            names: Vec::new(),
            registry_refs: RegistryRefs::default(),
            garden: GardenDef::default(),
            patronage: PatronageDef::default(),
            in_season: Vec::new(),
        }
    }

    /// Gives a kernel pack the one thing a person cannot be made without: a background,
    /// here one that costs nothing and comes with nothing. With the budget of zero such a
    /// pack has, every sheet dealt from it is blank.
    pub fn give_blank_background(&mut self) {
        let dish = a2_base::ids::ComfortFoodId(u16::try_from(self.comfort_foods.len()).expect("comfort foods fit"));
        self.comfort_foods.push("rice".into());
        let id = a2_base::ids::BackgroundId(u16::try_from(self.backgrounds.len()).expect("backgrounds fit"));
        self.backgrounds.push(BackgroundDef { id, name: "nobody".into(), title: "Nobody".into(), age_min: 20, age_max: 20, cost: 0, grants: Vec::new(), comfort_foods: vec![dish], first_line: "{age}".into() });
        self.population.backgrounds.push((id, 1));
    }

    pub fn is_retired(&self, id:impl Into<RetiredId>) -> bool {
        self.retired.binary_search(&id.into()).is_ok()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::from(MAGIC);
        out.extend_from_slice(&PACK_FORMAT.to_le_bytes());
        let mut out = postcard::to_extend(self, out).expect("content pack serialization cannot fail");
        if self.interactive_scene { out.push(INTERACTIVE_SCENE_TRAILER); }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Content, LoadError> {
        Self::from_bytes_bounded(bytes, &mut a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED))
    }

    /// Decodes one complete pack while charging the caller's shared allocation budget.
    pub fn from_bytes_bounded(bytes: &[u8], budget: &mut a2_base::decode::DecodeBudget) -> Result<Content, LoadError> {
        let (magic, rest) = bytes.split_at_checked(4).ok_or(LoadError::NotAPack)?;
        if magic != MAGIC {
            return Err(LoadError::NotAPack);
        }
        let (format, body) = rest.split_at_checked(4).ok_or(LoadError::NotAPack)?;
        let found = u32::from_le_bytes(format.try_into().expect("4 bytes"));
        if found != PACK_FORMAT {
            return Err(LoadError::Format {
                found,
                expected: PACK_FORMAT,
            });
        }
        let mut decoder = postcard::Deserializer::from_bytes(body);
        let mut c: Content = a2_base::decode::bounded(&mut decoder, budget).map_err(|error| match budget.failure() {
            Some(limit) => LoadError::Limit(limit),
            None => LoadError::Decode(error),
        })?;
        let remaining = decoder.finalize().map_err(LoadError::Decode)?;
        c.interactive_scene = match remaining {
            [] => false,
            [INTERACTIVE_SCENE_TRAILER] => true,
            _ => return Err(LoadError::TrailingBytes { remaining: remaining.len() }),
        };
        if c.meta.format != PACK_FORMAT {
            return Err(LoadError::Format {
                found: c.meta.format,
                expected: PACK_FORMAT,
            });
        }
        c.validate_integrity().map_err(LoadError::Runtime)?;
        c.validate_numeric_rules().map_err(LoadError::Runtime)?;
        c.validate_armor_slots().map_err(LoadError::Runtime)?;
        c.validate_dwelling_capacities().map_err(LoadError::Runtime)?;
        c.validate_public_briefings().map_err(LoadError::Runtime)?;
        c.resolve_runtime().map_err(LoadError::Runtime)?;
        if !c.meta.sources.is_empty() && c.retired.is_empty() { c.validate_runtime().map_err(LoadError::Runtime)?; }
        Ok(c)
    }

    // These authored probability and catch-table contracts also apply to decoded
    // partial packs and directly constructed content used by runtime entry points.
    fn validate_numeric_rules(&self)->Result<(),String> {
        let angling=&self.angling;
        if angling.empty_at_master>angling.empty_at_novice||angling.empty_at_novice>1000||angling.contest_floor>angling.contest_cap||angling.contest_cap>1000||angling.grade_luck>1000 {
            return Err("angling chances must be in 0..1000, with master emptiness no greater than novice emptiness and contest floor no greater than cap".into());
        }
        let stalking=&self.stalking;
        if stalking.find_at_novice>stalking.find_at_master||stalking.find_at_master>1000||stalking.hunted_out>1000||stalking.encounters>1000||stalking.spoiled_below>5 {
            return Err("stalking chances must be in 0..1000, with a novice's chance of finding game no greater than a master's, and spoiled-below a grade".into());
        }
        if self.game.iter().any(|game|game.regrow>game.stock||game.stock==0) {return Err("a game holds some head and regrows no more than it holds in a day".into());}
        for water in &self.waters {
            let total=water.catches.iter().try_fold(0u32,|sum,line|sum.checked_add(u32::from(line.weight)));
            if total!=Some(1000) {return Err(format!("water {}: catch weights must add to 1000",water.name));}
        }
        if self.deeds.iter().any(|deed|deed.regard.unsigned_abs()>1000) {return Err("deed regard must be in -1000..1000".into());}
        if self.chance_rules.iter().any(|row|row.lean>if row.kind==crate::DrawKind::FortuneKind {167}else{50}) {return Err("chance lean exceeds its ceiling".into());}
        Ok(())
    }

    fn validate_armor_slots(&self)->Result<(),String> {
        for item in &self.items {
            if (item.kind==ItemKind::Armor)!=item.armor_slot.is_some() {return Err(format!("item {}: every armor item requires an armor slot; other items cannot have one",item.name));}
        }
        Ok(())
    }

    // Receipt capacities also constrain partial packs that omit full runtime validation.
    fn validate_dwelling_capacities(&self)->Result<(),String> {
        for dwelling in &self.dwellings {dwelling.validate_beds()?;}
        Ok(())
    }

    /// Public notices carry authored geography, never secret places or personal state.
    pub fn validate_public_briefings(&self)->Result<(),String> {
        let mut previous=None;
        for briefing in &self.public_briefings {
            if previous.is_some_and(|location|location>=briefing.location) {return Err("public briefings must have unique locations in ascending order".into());}
            previous=Some(briefing.location);
            let hub=self.locations.get(briefing.location.index()).ok_or("public briefing names a missing hub")?;
            if !hub.safe || !matches!(hub.kind,LocationKind::Town|LocationKind::Village) || self.is_retired(hub.id) {return Err("a briefing belongs at an active safe public hub".into());}
            if briefing.teaches.is_empty() {return Err("a public briefing teaches at least one fact".into());}
            let mut seen=std::collections::BTreeSet::new();
            for fact in &briefing.teaches {
                let def=self.facts.get(fact.kind.index()).ok_or("public briefing names a missing fact kind")?;
                if self.is_retired(def.id) || def.truth.as_deref()!=Some("zone-danger") || def.args!=[FactType::Location] {return Err("public briefings teach active zone-danger geography only".into());}
                if !seen.insert((fact.kind,fact.a,fact.b)) {return Err("duplicate fact in a public briefing".into());}
                for (value,kind) in [(fact.a,def.args.first()),(fact.b,def.args.get(1))] {
                    match kind {
                        Some(FactType::Location)=>{
                            let raw=u16::try_from(value).map_err(|_|"public briefing location argument is out of range")?;
                            let place=self.locations.get(usize::from(raw)).ok_or("public briefing names a missing place")?;
                            if place.hidden || self.is_retired(place.id) {return Err("a public briefing cannot reveal a hidden place or retired place".into());}
                        }
                        Some(FactType::Item)=>{
                            let raw=u16::try_from(value).map_err(|_|"public briefing item argument is out of range")?;
                            let item=self.items.get(usize::from(raw)).ok_or("public briefing names a missing item")?;
                            if self.is_retired(item.id) {return Err("public briefing names a retired item".into());}
                        }
                        None if value==0=>{},
                        _=>return Err("public briefing has a non-geographic fact argument".into()),
                    }
                }
            }
        }
        Ok(())
    }

    /// blake3 of the serialized pack.
    pub fn fingerprint(&self) -> [u8; 32] {
        *blake3::hash(&self.to_bytes()).as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_fingerprint_are_stable() {
        let mut c = Content::empty("test");
        let bytes=c.to_bytes();c.resolve_runtime().unwrap();
        assert_eq!(c.to_bytes(),bytes);
        let back = Content::from_bytes(&bytes).unwrap();
        assert_eq!(back, c);
        assert_eq!(back.fingerprint(), c.fingerprint());
    }

    #[test]
    fn interactive_scene_travels_in_the_pack_trailer_and_changes_the_fingerprint() {
        let mut c = Content::empty("interactive");
        let plain = c.to_bytes();
        assert!(!Content::from_bytes(&plain).unwrap().interactive_scene);
        c.interactive_scene = true;
        let marked = c.to_bytes();
        assert_ne!(plain, marked);
        let back = Content::from_bytes(&marked).unwrap();
        assert!(back.interactive_scene);
        assert_eq!(back.fingerprint(), c.fingerprint());
    }

    #[test]
    fn armor_slots_are_required_only_for_armor_when_loading() {
        let mut content=Content::empty("armor-slots");
        content.items.push(ItemKindDef {id:a2_base::ids::ItemKindId(0),name:"Coat".into(),kind:ItemKind::Armor,rarity:ItemRarity::Common,attack:0,defense:10,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:0,sell_price:0,weapon_type:None,armor_slot:Some(ArmorSlot::Torso)});
        content.resolve_runtime().unwrap();
        assert_eq!(Content::from_bytes(&content.to_bytes()).unwrap(),content);
        content.items[0].armor_slot=None;
        assert!(Content::from_bytes(&content.to_bytes()).unwrap_err().to_string().contains("every armor item requires an armor slot"));
        content.items[0].kind=ItemKind::Material;content.items[0].armor_slot=Some(ArmorSlot::Torso);
        assert!(Content::from_bytes(&content.to_bytes()).unwrap_err().to_string().contains("other items cannot have one"));
    }

    #[test]
    fn public_briefing_loader_rejects_invalid_hubs_facts_and_secret_arguments() {
        use a2_base::ids::*;
        use a2_base::Permille;
        let mut content=Content::empty("public-briefing");
        for (id,kind,safe,hidden) in [(0,LocationKind::Town,true,false),(1,LocationKind::Field,false,false),(2,LocationKind::Field,false,true)] {
            content.locations.push(LocationDef {id:LocationId(id),name:format!("place-{id}"),kind,safe,level_min:0,level_max:0,hidden,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
        }
        content.facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("zone-danger".into()),track:false,floor:0,cap:8});
        content.public_briefings.push(PublicBriefingDef {location:LocationId(0),teaches:vec![QuestFactDef {kind:FactKindId(0),a:1,b:0}]});
        content.resolve_runtime().unwrap();
        assert_eq!(Content::from_bytes(&content.to_bytes()).unwrap(),content);
        let valid=content.clone();
        for malformed in [0,1,2,3,4,5] {
            let mut content=valid.clone();
            match malformed {
                0=>content.public_briefings[0].location=LocationId(1),
                1=>content.public_briefings[0].teaches[0].a=2,
                2=>content.public_briefings[0].teaches[0].a=u32::MAX,
                3=>content.public_briefings[0].teaches[0].kind=FactKindId(1),
                4=>content.public_briefings.push(content.public_briefings[0].clone()),
                5=>content.public_briefings[0].teaches.clear(),
                _=>unreachable!(),
            }
            assert!(matches!(Content::from_bytes(&content.to_bytes()),Err(LoadError::Runtime(_))));
        }
    }

    #[test]
    fn dwelling_household_receipt_capacity_is_checked_when_loading() {
        let mut content=Content::empty("dwelling-capacity");
        content.locations.push(LocationDef {id:a2_base::ids::LocationId(0),name:"Town".into(),kind:LocationKind::Town,safe:true,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false});
        content.dwellings.push(DwellingDef {id:a2_base::ids::DwellingId(0),name:"Test Loft".into(),location:a2_base::ids::LocationId(0),rung:DwellingRung::LetRoom,
            rent_weekly:Some(420),price:None,beds:64,comfort:3,features:Vec::new(),furnish_slots:4,describe:"A loft.".into(),drawback:String::new()});
        assert_eq!(Content::from_bytes(&content.to_bytes()).unwrap().dwellings[0].beds,64);
        content.dwellings[0].beds=65;
        let error=Content::from_bytes(&content.to_bytes()).unwrap_err().to_string();
        assert!(error.contains("Test Loft")&&error.contains("65")&&error.contains("64"),"{error}");
    }

    #[test]
    fn chronicle_groups_load_full_roster_bounds_and_reject_zero_or_wider_storage() {
        for max in [1,64,u16::MAX-1,u16::MAX] {
            let mut content=Content::empty("group-capacity");
            content.chronicle_kinds.push(ChronicleKindDef {id:a2_base::ids::ChronicleKindId(0),name:"custom-group".into(),significance:0,magnitude_curve:None,
                schema:ChronicleSchemaDef {roles:vec![ChronicleRoleDef {name:"people".into(),value_type:ChronicleValueType::Group {max},optional:false}],fields:Vec::new(),caused:false,decided_by:None},consequences:Vec::new()});
            assert_eq!(Content::from_bytes(&content.to_bytes()).unwrap().chronicle_kinds[0].schema.roles[0].value_type,ChronicleValueType::Group {max});
            content.chronicle_kinds[0].schema.roles[0].value_type=ChronicleValueType::Group {max:0};
            assert!(matches!(Content::from_bytes(&content.to_bytes()),Err(LoadError::Runtime(_))));
        }
        let excess=postcard::to_allocvec(&(3u8,u32::from(u16::MAX)+1)).unwrap();
        assert!(postcard::from_bytes::<ChronicleValueType>(&excess).is_err());
    }

    #[test]
    fn existing_deed_witness_discriminants_are_stable() {
        assert_eq!(postcard::to_allocvec(&DeedWitness::AllPresent).unwrap(),[0]);
        assert_eq!(postcard::to_allocvec(&DeedWitness::Actors).unwrap(),[1]);
    }

    #[test]
    fn boss_reward_origin_appends_a_stable_pack_discriminant() {
        use a2_base::ids::BossId;
        assert_eq!(postcard::to_allocvec(&Origin::Garden).unwrap(),[9]);
        assert_eq!(postcard::to_allocvec(&Origin::BossReward(BossId(7))).unwrap(),[10,7]);
        assert_eq!(Origin::BossReward(BossId(7)).how().name(),"boss-reward");
        assert_eq!(OriginHow::parse("boss-reward"),Some(OriginHow::BossReward));
    }

    #[test]
    fn previous_pack_layout_is_rejected_before_decoding() {
        let mut bytes=Vec::from(MAGIC);
        let previous=PACK_FORMAT-1;
        bytes.extend_from_slice(&previous.to_le_bytes());
        assert!(matches!(Content::from_bytes(&bytes),Err(LoadError::Format {found,expected:PACK_FORMAT}) if found==previous));
    }
    #[test]
    fn format_is_checked_before_decoding() {
        let mut bytes = Content::empty("test").to_bytes();
        bytes[4] = 99;
        assert!(matches!(
            Content::from_bytes(&bytes),
            Err(LoadError::Format { found: 99, .. })
        ));
        assert!(matches!(
            Content::from_bytes(b"nope"),
            Err(LoadError::NotAPack)
        ));
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn numeric_ingresses_reject_authored_probability_boundaries() {
        for field in ["empty", "luck", "contest", "master", "floor"] {
            let mut content=Content::empty("numeric-ingress");
            match field {
                "empty"=>content.angling.empty_at_novice=1001,
                "luck"=>content.angling.grade_luck=1001,
                "contest"=>content.angling.contest_cap=1001,
                "master"=>content.angling.empty_at_master=1,
                "floor"=>content.angling.contest_floor=1,
                _=>unreachable!(),
            }
            assert!(Content::from_bytes(&content.to_bytes()).is_err(),"{field}");
            assert!(content.validate_runtime().unwrap_err().contains("angling"),"{field}");
            assert!(content.resolve_runtime().unwrap_err().contains("angling"),"{field}");
            assert!(content.validate_runtime_cache().unwrap_err().contains("angling"),"{field}");
        }
        let mut content=Content::empty("numeric-ingress");
        content.angling.empty_at_novice=1000;content.angling.empty_at_master=1000;
        content.angling.grade_luck=1000;content.angling.contest_cap=1000;content.angling.contest_floor=1000;
        content.resolve_runtime().unwrap();
        assert_eq!(Content::from_bytes(&content.to_bytes()).unwrap(),content);
    }

    #[test]
    fn water_and_deed_numeric_contracts_cover_loaded_partial_packs() {
        let mut content=Content::empty("numeric-ingress");
        content.locations.push(LocationDef {id:a2_base::ids::LocationId(0),name:"Shore".into(),kind:LocationKind::Field,safe:false,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false});
        content.items.push(ItemKindDef {id:a2_base::ids::ItemKindId(0),name:"Fish".into(),kind:ItemKind::Ingredient,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None,armor_slot:None});
        content.fish.push(FishDef {item:a2_base::ids::ItemKindId(0),named:false,strength:None,lore:None});
        content.waters.push(WaterDef {id:a2_base::ids::WaterId(0),name:"Mere".into(),location:a2_base::ids::LocationId(0),hidden:false,describe:String::new(),stock_per_day:0,named_fish:None,catches:Vec::new()});
        assert!(Content::from_bytes(&content.to_bytes()).unwrap_err().to_string().contains("catch weights"));
        content.waters[0].catches.push(CatchDef {fish:a2_base::ids::ItemKindId(0),weight:1000,min_proficiency:0,hours:None,weather:None,bait:None});
        assert!(Content::from_bytes(&content.to_bytes()).is_ok());
        content.waters[0].catches[0].weight=1001;
        assert!(content.validate_runtime().unwrap_err().contains("catch weights"));
        content.waters.clear();
        content.deeds.push(DeedDef {id:a2_base::ids::DeedKindId(0),name:"deed".into(),describe:String::new(),witness:DeedWitness::Actors,unit:DeedUnit::Event,every:1,weight:u16::MAX,regard:1000,news:a2_base::Permille::ONE,decay_per_day:0});
        for regard in [-1000,1000] {content.deeds[0].regard=regard;assert!(Content::from_bytes(&content.to_bytes()).is_ok());}
        for regard in [-1001,1001,i16::MIN] {content.deeds[0].regard=regard;assert!(Content::from_bytes(&content.to_bytes()).is_err());assert!(content.validate_runtime().unwrap_err().contains("regard"));}
    }

    #[test]
    fn chance_lean_ingress_uses_each_authored_draw_ceiling() {
        for (kind,ceiling) in [(DrawKind::Bite,50),(DrawKind::FortuneKind,167)] {
            let mut content=Content::empty("numeric-ingress");
            content.chance_rules.push(ChanceRuleDef {kind,tag:a2_base::rng::RngTag::Fishing,good:GoodDraw::Success,lean:ceiling});
            assert!(Content::from_bytes(&content.to_bytes()).is_ok());
            content.chance_rules[0].lean+=1;
            assert!(Content::from_bytes(&content.to_bytes()).unwrap_err().to_string().contains("lean"));
            assert!(content.validate_runtime().unwrap_err().contains("lean"));
        }
    }

}

#[cfg(test)]
mod strict_decode_tests {
    use super::*;

    #[test]
    fn trailing_pack_bytes_are_rejected() {
        let pack = Content::empty("strict");
        let mut bytes = pack.to_bytes();
        bytes.push(0);
        assert!(matches!(Content::from_bytes(&bytes), Err(LoadError::TrailingBytes { remaining: 1 })));
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(matches!(Content::from_bytes_bounded(&bytes, &mut budget), Err(LoadError::TrailingBytes { remaining: 1 })));
    }
    #[test]
    fn bounded_pack_decoding_enforces_limits() {
        let bytes = Content::empty("bounded").to_bytes();
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(Content::from_bytes_bounded(&bytes, &mut budget).is_ok());
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits { max_depth: 0, ..a2_base::decode::DecodeLimits::UNLIMITED });
        assert!(matches!(Content::from_bytes_bounded(&bytes, &mut budget), Err(LoadError::Limit(limit)) if limit.kind == a2_base::decode::LimitKind::Depth));
    }

}

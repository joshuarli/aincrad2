//! Notable works: what the working lives of a run left that is worth telling beside its
//! kept fights. A catch, a piece of work, a book, a home or a broken nerve is told when
//! the same thing happened to few people of this world, or when it is the largest of
//! something common; what came of it counts for it. Nothing is told for having happened
//! often. Everything here is read from the chronicle; nothing is resolved again.

use std::collections::{BTreeMap, BTreeSet};
use hashbrown::HashMap;
use a2_base::fixed::mul_div;
use a2_base::ids::{CommitmentId, EventId, ItemId, PlayerId};
use a2_content::runtime::ChronicleName;
use a2_content::{Content, ItemRarity, Made};
use a2_sim::state::{ChronicleEvent, Life};
use a2_sim::World;

/// The part of working life a notable work belongs to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Field { Water, Table, Making, Finds, Books, Home, Trade, Nerve }
impl Field {
    pub const ALL: [Field; 8] = [Field::Water, Field::Table, Field::Making, Field::Finds, Field::Books, Field::Home, Field::Trade, Field::Nerve];
    /// The field's name in markup.
    pub const fn name(self) -> &'static str {
        match self { Field::Water => "water", Field::Table => "table", Field::Making => "making", Field::Finds => "finds", Field::Books => "books", Field::Home => "home", Field::Trade => "trade", Field::Nerve => "nerve" }
    }
    pub const fn title(self) -> &'static str {
        match self { Field::Water => "By the water", Field::Table => "At the table", Field::Making => "At the bench", Field::Finds => "Keys and chests", Field::Books => "Books and lessons", Field::Home => "At home", Field::Trade => "Across the counter", Field::Nerve => "Nerve and leisure" }
    }
}

/// What makes two events of one kind the same thing happening again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Same {
    /// Any event of the kind.
    Kind,
    /// The event's value names what it is about: a fish, a water, a key, a trait.
    Value,
    /// The kind of the item the event is about.
    ItemKind,
    /// Where it happened.
    Place,
    /// The rarity of what the recipe named by the event's value makes.
    RecipeTier,
}

/// Which events of a group of the same thing can be told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Told {
    Each,
    /// Only the first: the second person to do it did what was already done. One done
    /// to order is told as well.
    First,
    /// Only the one with the greatest value, whatever the number of them.
    Largest,
}

struct Rule { kind: ChronicleName, field: Field, same: Same, told: Told }
const fn rule(kind: ChronicleName, field: Field, same: Same, told: Told) -> Rule { Rule { kind, field, same, told } }

/// Every kind of event that can be a notable work. A kind told nowhere here is routine
/// (a batch laid down, an outing kept) or is only ever part of another's story (a nerve
/// mended, a book given back).
const RULES: &[Rule] = &[
    rule(ChronicleName::HiddenWaterFound, Field::Water, Same::Value, Told::First),
    rule(ChronicleName::RareCatch, Field::Water, Same::Value, Told::First),
    rule(ChronicleName::TrophyCatch, Field::Water, Same::Value, Told::First),
    rule(ChronicleName::NamedFishLost, Field::Water, Same::Value, Told::First),
    rule(ChronicleName::NamedFishLanded, Field::Water, Same::Value, Told::Each),
    rule(ChronicleName::WaterSecretSold, Field::Water, Same::Kind, Told::Each),
    rule(ChronicleName::FineMeal, Field::Table, Same::Value, Told::First),
    rule(ChronicleName::TasteOfHome, Field::Table, Same::Kind, Told::Each),
    rule(ChronicleName::FirstDrunk, Field::Table, Same::Kind, Told::Each),
    rule(ChronicleName::SecretSlipped, Field::Table, Same::Kind, Told::Each),
    rule(ChronicleName::DrunkPromise, Field::Table, Same::Kind, Told::Each),
    rule(ChronicleName::BecameDependent, Field::Table, Same::Kind, Told::Each),
    rule(ChronicleName::GotOut, Field::Table, Same::Kind, Told::Each),
    rule(ChronicleName::FinestYet, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::Made, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::RecipeFirst, Field::Making, Same::RecipeTier, Told::Each),
    rule(ChronicleName::MadeRare, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::Masterwork, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::MadeToOrder, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::BatchOpened, Field::Making, Same::Value, Told::First),
    rule(ChronicleName::RecipeWorkedOut, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::TakenApart, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::ProstheticMade, Field::Making, Same::Kind, Told::Each),
    rule(ChronicleName::KeyTaken, Field::Finds, Same::Value, Told::First),
    rule(ChronicleName::HarvestSpoiled, Field::Finds, Same::Value, Told::First),
    rule(ChronicleName::ChestOpened, Field::Finds, Same::Kind, Told::Each),
    rule(ChronicleName::ChestEmpty, Field::Finds, Same::Kind, Told::Each),
    rule(ChronicleName::BookRead, Field::Books, Same::ItemKind, Told::First),
    rule(ChronicleName::BookBought, Field::Books, Same::ItemKind, Told::First),
    rule(ChronicleName::BookSold, Field::Books, Same::Kind, Told::Each),
    rule(ChronicleName::BookLent, Field::Books, Same::Kind, Told::Each),
    rule(ChronicleName::BookCopied, Field::Books, Same::Kind, Told::Each),
    rule(ChronicleName::BookFound, Field::Books, Same::Kind, Told::Each),
    rule(ChronicleName::BookLost, Field::Books, Same::Kind, Told::Each),
    rule(ChronicleName::LessonGiven, Field::Books, Same::Kind, Told::Each),
    rule(ChronicleName::LastReaderDied, Field::Books, Same::Kind, Told::Each),
    rule(ChronicleName::HomeTaken, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::HouseholdFormed, Field::Home, Same::Value, Told::First),
    rule(ChronicleName::HouseholdSplit, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::RentMissed, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::Evicted, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::HomeFurnished, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::HeirNamed, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::HomeInherited, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::EstateSale, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::EstateBought, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::StoreEmptied, Field::Home, Same::Kind, Told::Each),
    rule(ChronicleName::FairTrade, Field::Trade, Same::Kind, Told::Largest),
    rule(ChronicleName::Sell, Field::Trade, Same::Kind, Told::Largest),
    rule(ChronicleName::Buy, Field::Trade, Same::Kind, Told::Largest),
    rule(ChronicleName::FactSold, Field::Trade, Same::Kind, Told::Largest),
    rule(ChronicleName::NerveBroken, Field::Nerve, Same::Kind, Told::Each),
    rule(ChronicleName::LifestyleEarned, Field::Nerve, Same::Value, Told::First),
    rule(ChronicleName::LifestyleLost, Field::Nerve, Same::Value, Told::First),
    rule(ChronicleName::OutingBroken, Field::Nerve, Same::Kind, Told::Each),
    rule(ChronicleName::Spar, Field::Nerve, Same::Kind, Told::Each),
    rule(ChronicleName::FeastAlone, Field::Nerve, Same::Kind, Told::Each),
    rule(ChronicleName::Grief, Field::Nerve, Same::Kind, Told::Each),
    rule(ChronicleName::VistaFound, Field::Nerve, Same::Place, Told::First),
];

/// Kinds that are never told by themselves and belong to a work's story when they share
/// its order, its thing or its people. A word kept is not among them: that an agreement
/// was kept is how it stands, and only its breaking is an event of the story.
const FOLLOWS: &[ChronicleName] = &[
    ChronicleName::NerveMended, ChronicleName::BookReturned, ChronicleName::CommitmentBroken,
    ChronicleName::ItemTransferred, ChronicleName::LootAfterDeath, ChronicleName::Upgrade, ChronicleName::NpcUpgrade, ChronicleName::Death,
];

/// Kinds whose event is the making of a thing someone can hold. Every other notable kind
/// is an event in a life: something that happened, with nothing left in the world to show for it.
const TANGIBLE: &[ChronicleName] = &[
    ChronicleName::Made, ChronicleName::FinestYet, ChronicleName::RecipeFirst, ChronicleName::MadeRare,
    ChronicleName::Masterwork, ChronicleName::MadeToOrder, ChronicleName::ProstheticMade,
];

/// A thing is rare while it has happened no more than once for every this many people.
const PEOPLE_PER_RARE: usize = 10;
/// What came of a work counts for it by this share of each following event's weight,
/// permille, and by no more in all than the work's own weight. The history of the thing
/// a work is about counts for it besides, again by no more than the work's weight.
const CONSEQUENCE_SHARE: i64 = 250;
/// A work about a thing counts for this share more of its weight, permille, for each
/// step of the thing's rarity above common.
const RARITY_SHARE: i64 = 250;
/// The kinds whose value names the kind of thing they are about.
const ABOUT_A_KIND: &[ChronicleName] = &[
    ChronicleName::RareCatch, ChronicleName::TrophyCatch, ChronicleName::NamedFishLost, ChronicleName::NamedFishLanded, ChronicleName::FineMeal, ChronicleName::TasteOfHome,
    ChronicleName::KeyTaken, ChronicleName::HarvestSpoiled, ChronicleName::LastReaderDied,
];

/// One thing worth telling.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Work {
    pub event: EventId,
    pub kind: ChronicleName,
    pub field: Field,
    /// How many times the same thing happened in this world, and to how many people.
    pub times: u32,
    pub people: u32,
    /// Whether it is told for being the first of those times.
    pub first: bool,
    /// When the work is the largest of its kind: what it came to, and the middle one of
    /// the kind to hold it against.
    pub largest: Option<(i64, i64)>,
    /// The kind's authored significance.
    pub weight: i32,
    /// What it ranks by: its weight as far as its rarity keeps it, more for a rare thing, and what came of it.
    pub score: i64,
    /// The rest of its story, in the order it happened: what led to it and what came of it.
    pub story: Vec<EventId>,
}

impl Work {
    /// Whether the work is a made thing and not an event in a life.
    pub fn is_tangible(&self) -> bool { TANGIBLE.contains(&self.kind) }
}

/// The most times something can have happened in a world of `people` and still be rare.
pub fn rare_limit(people: usize) -> u32 { u32::try_from((people / PEOPLE_PER_RARE).max(1)).expect("a population fits") }

struct Index<'a> {
    world: &'a World,
    content: &'a Content,
    names: Vec<Option<ChronicleName>>,
    by_commitment: HashMap<CommitmentId, Vec<EventId>>,
    by_item: HashMap<ItemId, Vec<EventId>>,
    /// Events of the kinds a story can hold, by who they are first about.
    by_person: Vec<Vec<EventId>>,
    by_kind: Vec<Vec<EventId>>,
}
impl<'a> Index<'a> {
    fn new(world: &'a World, content: &'a Content) -> Self {
        let mut names = vec![None; content.chronicle_kinds.len()];
        for name in RULES.iter().map(|rule| rule.kind).chain(FOLLOWS.iter().copied()) {
            if let Some(id) = content.runtime.chronicle(name) { names[id.index()] = Some(name); }
        }
        let mut index = Self { world, content, names, by_commitment: HashMap::new(), by_item: HashMap::new(), by_person: vec![Vec::new(); world.players.len()], by_kind: vec![Vec::new(); content.chronicle_kinds.len()] };
        for event in &world.chronicle {
            if index.names.get(event.kind.index()).copied().flatten().is_none() { continue; }
            if let Some(commitment) = event.commitment { index.by_commitment.entry(commitment).or_default().push(event.id); }
            if let Some(item) = event.item { index.by_item.entry(item).or_default().push(event.id); }
            if let Some(first) = event.actors.first() { index.by_person[first.index()].push(event.id); }
            index.by_kind[event.kind.index()].push(event.id);
        }
        index
    }
    fn event(&self, id: EventId) -> &'a ChronicleEvent { &self.world.chronicle[id.index()] }
    fn name(&self, event: &ChronicleEvent) -> Option<ChronicleName> { self.names.get(event.kind.index()).copied().flatten() }
    fn weight(&self, event: &ChronicleEvent) -> i32 { i32::from(self.content.chronicle_kinds[event.kind.index()].significance) }
    fn of(&self, name: ChronicleName) -> &[EventId] {
        self.content.runtime.chronicle(name).and_then(|kind| self.by_kind.get(kind.index())).map_or(&[], Vec::as_slice)
    }
    fn of_person(&self, player: PlayerId) -> impl Iterator<Item = &'a ChronicleEvent> + '_ {
        self.by_person.get(player.index()).into_iter().flatten().map(|id| self.event(*id))
    }
    /// What an event is the same thing as, among events of its kind.
    fn subject(&self, same: Same, event: &ChronicleEvent) -> i64 {
        match same {
            Same::Kind => 0,
            Same::Value => i64::from(event.value),
            Same::ItemKind => event.item.map_or(-1, |item| i64::from(self.world.items[item.index()].kind.0)),
            Same::Place => i64::from(event.location.0),
            Same::RecipeTier => usize::try_from(event.value).ok().and_then(|recipe| self.content.recipes.get(recipe)).map_or(-1, |recipe| recipe.tier as i64),
        }
    }
    /// What an event of a kind told by its largest came to: the col that changed hands in
    /// a trade between two people, and otherwise its value.
    fn magnitude(&self, name: ChronicleName, event: &ChronicleEvent) -> i64 {
        if name == ChronicleName::FairTrade { traded_col(self.world, event) } else { i64::from(event.value) }
    }
    /// How many steps above common the thing an event is about is: the one item it names,
    /// or the kind its value names.
    fn steps_above_common(&self, name: ChronicleName, event: &ChronicleEvent) -> i64 {
        let kind = match event.item {
            Some(item) => Some(self.world.items[item.index()].kind.index()),
            None if ABOUT_A_KIND.contains(&name) => usize::try_from(event.value).ok(),
            None => None,
        };
        kind.and_then(|kind| self.content.items.get(kind)).map_or(0, |item| (item.rarity as i64 - ItemRarity::Common as i64).max(0))
    }
    /// The other events of a work's story: those of its order and of its thing, and
    /// those its kind is known to lead to or come from.
    fn story(&self, event: &ChronicleEvent) -> Vec<EventId> {
        use ChronicleName as N;
        let mut found = BTreeSet::new();
        if let Some(commitment) = event.commitment { found.extend(self.by_commitment.get(&commitment).into_iter().flatten().copied()); }
        if let Some(item) = event.item { found.extend(self.by_item.get(&item).into_iter().flatten().copied()); }
        let (who, other) = (event.actors.first().copied(), event.actors.get(1).copied());
        let named = |other: &ChronicleEvent, kinds: &[N]| self.name(other).is_some_and(|name| kinds.contains(&name));
        let death = |player: PlayerId| match self.world.players[player.index()].life { Life::Dead { event, .. } => Some(event), Life::Alive => None };
        match self.name(event).expect("a work is of a kind that is told") {
            // One person's nerve: every later break and mending is the same story.
            N::NerveBroken => if let Some(who) = who { found.extend(self.of_person(who).filter(|later| later.id > event.id && named(later, &[N::NerveBroken, N::NerveMended])).map(|later| later.id)); },
            // A shared place is one story, whoever came and went.
            N::HouseholdFormed => for kind in [N::HomeTaken, N::HouseholdFormed, N::HouseholdSplit, N::RentMissed, N::Evicted, N::StoreEmptied] { found.extend(self.of(kind).iter().copied().filter(|part| self.event(*part).value == event.value)); },
            // One tenant in one place, from taking it to leaving it.
            N::HomeTaken | N::HouseholdSplit | N::RentMissed | N::Evicted | N::StoreEmptied | N::HomeFurnished => if let Some(who) = who {
                found.extend(self.of_person(who).filter(|part| part.value == event.value && named(part, &[N::HomeTaken, N::HouseholdFormed, N::HouseholdSplit, N::RentMissed, N::Evicted, N::StoreEmptied])).map(|part| part.id));
            },
            // The heir was named by the one who died.
            N::HomeInherited => if let (Some(heir), Some(dead)) = (who, other) {
                found.extend(self.of_person(dead).filter(|named_heir| named(named_heir, &[N::HeirNamed]) && named_heir.actors.get(1) == Some(&heir)).map(|named_heir| named_heir.id).last());
                found.extend(death(dead));
            },
            N::EstateSale => if let Some(of) = who { found.extend(self.of(N::EstateBought).iter().copied().filter(|bought| self.event(*bought).actors.get(1) == Some(&of))); found.extend(death(of)); },
            N::EstateBought => if let Some(of) = other { found.extend(self.of_person(of).filter(|sale| named(sale, &[N::EstateSale])).map(|sale| sale.id)); },
            N::BecameDependent | N::GotOut => if let Some(who) = who { found.extend(self.of_person(who).filter(|part| part.value == event.value && named(part, &[N::BecameDependent, N::GotOut])).map(|part| part.id)); },
            // A name earned and the losing of it; earning it again a level higher is no consequence.
            N::LifestyleEarned | N::LifestyleLost => if let Some(who) = who {
                let other = if self.name(event) == Some(N::LifestyleEarned) { N::LifestyleLost } else { N::LifestyleEarned };
                found.extend(self.of_person(who).filter(|part| part.value == event.value && named(part, &[other])).map(|part| part.id));
            },
            // Whoever found the same water afterwards, and the finder selling the way to it.
            N::HiddenWaterFound => {
                found.extend(self.of(N::HiddenWaterFound).iter().copied().filter(|later| self.event(*later).value == event.value));
                if let Some(who) = who { found.extend(self.of_person(who).filter(|sale| sale.id > event.id && named(sale, &[N::WaterSecretSold])).map(|sale| sale.id)); }
            },
            // Every time the same great fish was hooked.
            N::NamedFishLost | N::NamedFishLanded => for kind in [N::NamedFishLost, N::NamedFishLanded] { found.extend(self.of(kind).iter().copied().filter(|hooked| self.event(*hooked).value == event.value)); },
            // One death, however many mourned it.
            N::Grief => { found.extend(other.and_then(death)); found.extend(self.of(N::Grief).iter().copied().filter(|grief| self.event(*grief).actors.get(1) == other.as_ref())); },
            // One piece of work can be a first, the finest yet, rare and to order at once.
            N::FinestYet | N::RecipeFirst | N::MadeRare | N::Masterwork | N::MadeToOrder | N::RecipeWorkedOut | N::Made => if let Some(who) = who {
                found.extend(self.of_person(who).filter(|part| part.time == event.time && named(part, &[N::FinestYet, N::RecipeFirst, N::MadeRare, N::Masterwork, N::MadeToOrder, N::RecipeWorkedOut, N::Made])).map(|part| part.id));
            },
            N::LastReaderDied | N::BookLost => found.extend(who.and_then(death)),
            _ => {}
        }
        found.remove(&event.id);
        found.into_iter().collect()
    }
}

/// Every notable work of a run, the most notable first and the earlier of two equals
/// before the later. The same run always gives the same list.
pub fn notable(world: &World, content: &Content) -> Vec<Work> {
    let index = Index::new(world, content);
    let things = crate::things::Things::new(world, content);
    let limit = i64::from(rare_limit(world.players.len()));
    let mut works = Vec::new();
    for rule in RULES {
        let mut groups = BTreeMap::<i64, Vec<EventId>>::new();
        for id in index.of(rule.kind) { groups.entry(index.subject(rule.same, index.event(*id))).or_default().push(*id); }
        for group in groups.values() {
            let times = u32::try_from(group.len()).expect("a chronicle fits");
            let people = u32::try_from(group.iter().filter_map(|id| index.event(*id).actors.first()).collect::<BTreeSet<_>>().len()).expect("a population fits");
            let (told, largest): (Vec<EventId>, Option<(i64, i64)>) = match rule.told {
                Told::Each => (group.clone(), None),
                // What was done to someone's order is that order's story, first or not.
                Told::First => (group.iter().copied().enumerate().filter(|(nth, id)| *nth == 0 || index.event(*id).commitment.is_some()).map(|(_, id)| id).collect(), None),
                Told::Largest => {
                    let came = |id: &EventId| index.magnitude(rule.kind, index.event(*id));
                    let mut values: Vec<i64> = group.iter().map(came).collect();
                    values.sort_unstable();
                    let best = group.iter().copied().min_by_key(|id| (std::cmp::Reverse(came(id)), *id)).expect("a group holds an event");
                    // A kind in which nothing came to anything has no largest.
                    if came(&best) <= 0 { continue; }
                    (vec![best], Some((came(&best), values[values.len() / 2])))
                }
            };
            for id in told {
                let event = index.event(id);
                let weight = index.weight(event);
                let story = index.story(event);
                // The largest of anything is one of a kind however many there are of the kind.
                let kept = if largest.is_some() { i64::from(weight) } else { mul_div(i64::from(weight), limit + 1, limit + i64::from(times)) };
                let came: i64 = story.iter().map(|part| mul_div(i64::from(index.weight(index.event(*part))), CONSEQUENCE_SHARE, 1000)).sum();
                let fine = mul_div(i64::from(weight) * index.steps_above_common(rule.kind, event), RARITY_SHARE, 1000);
                // A thing that went on to have a history counts for the work that tells of it: the
                // hands it passed through, the kept fights it was carried into, the people who had some of it.
                let history = match (event.item, things.lot_of(id)) {
                    (Some(item), _) => things.item_sketch(world, content, item).history,
                    (None, Some(lot)) => things.lot(world, content, lot).history,
                    (None, None) => 0,
                };
                works.push(Work { event: id, kind: rule.kind, field: rule.field, times, people, first: rule.told == Told::First && id == group[0], largest, weight, score: kept + fine + came.min(i64::from(weight)) + history.min(i64::from(weight)), story });
            }
        }
    }
    // A work that is part of a weightier one's story, or of an earlier one's of the same
    // weight, is told there and not again.
    let told: BTreeMap<EventId, (i32, EventId)> = works.iter().map(|work| (work.event, (work.weight, work.event))).collect();
    let absorbed: BTreeSet<EventId> = works.iter().flat_map(|work| {
        let told = &told;
        work.story.iter().copied().filter(move |part| told.get(part).is_some_and(|(weight, id)| (work.weight, std::cmp::Reverse(work.event)) > (*weight, std::cmp::Reverse(*id))))
    }).collect();
    // Something common keeps too little of its weight to be told, unless what came of it makes it up.
    works.retain(|work| !absorbed.contains(&work.event) && work.score * 2 >= i64::from(work.weight) && work.weight > 0);
    works.sort_by_key(|work| (std::cmp::Reverse(work.score), work.event));
    works
}

/// The works a page shows of those `tells` admits: the best of each field, no more than
/// `per_kind` of one kind among them, in the order of [`Field::ALL`] and then of rank.
pub fn shown<'a>(works: &'a [Work], tells: impl Fn(&Work) -> bool, per_field: usize, per_kind: usize) -> Vec<&'a Work> {
    let mut picked = Vec::new();
    for field in Field::ALL {
        let mut kinds = BTreeMap::<&'static str, usize>::new();
        let mut taken = 0;
        for work in works.iter().filter(|work| work.field == field && tells(work)) {
            if taken == per_field { break; }
            let of_kind = kinds.entry(work.kind.name()).or_default();
            if *of_kind == per_kind { continue; }
            *of_kind += 1; taken += 1;
            picked.push(work);
        }
    }
    picked
}

/// The col that changed hands in a trade between two people, by the terms they agreed.
/// The event of the trade does not say it; the commitment it closed does.
pub fn traded_col(world: &World, event: &ChronicleEvent) -> i64 {
    let Some(commitment) = event.commitment.and_then(|id| world.standing.commitments.get(id.index())) else { return 0 };
    let a2_protocol::Proposal::Exchange { give, want, .. } = &commitment.proposal else { return 0 };
    give.goods.iter().chain(&want.goods).map(|good| match good { a2_protocol::Good::Col { amount } => i64::from(*amount), _ => 0 }).sum()
}

/// The recipe an event about a made thing was made by: the one its value names when its
/// kind says so, else the one that makes the kind of its item.
pub fn recipe_of<'a>(world: &World, content: &'a Content, work: &Work) -> Option<&'a a2_content::RecipeDef> {
    use ChronicleName as N;
    let event = &world.chronicle[work.event.index()];
    if work.kind == N::FinestYet { return content.recipes.get(a2_sim::life::making::finest_of_value(event.value).0.index()); }
    if work.kind == N::Made { return content.recipes.get(a2_sim::life::lots::made_of_value(event.value).0.index()); }
    if matches!(work.kind, N::RecipeFirst | N::Masterwork | N::MadeToOrder | N::RecipeWorkedOut | N::LessonGiven) {
        return usize::try_from(event.value).ok().and_then(|recipe| content.recipes.get(recipe));
    }
    let kind = world.items[event.item?.index()].kind;
    content.recipes.iter().find(|recipe| recipe.makes == Made::Item(kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::LocationId;
    use a2_base::SimTime;

    fn world(people: u16) -> (World, Content) {
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = people; content.population.cast = false;
        let mut world = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        world.chronicle.clear();
        (world, content)
    }
    fn push(world: &mut World, content: &Content, name: ChronicleName, actors: &[u32], value: i32) -> EventId {
        let id = EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent { id, time: SimTime(id.0 * 60), kind: content.runtime.chronicle(name).unwrap(), actors: actors.iter().map(|actor| PlayerId(*actor)).collect(), location: LocationId(0), reasons: Vec::new(), item: None, commitment: None, value, expedition: None ,fact:None,second:None});
        id
    }

    #[test]
    fn what_happens_to_everyone_is_not_notable_and_what_happens_once_is() {
        let (mut world, content) = world(40);
        // Forty people each fought a practice bout; one of them opened a chest.
        for person in 0..40 { push(&mut world, &content, ChronicleName::Spar, &[person, (person + 1) % 40], 1); }
        let chest = push(&mut world, &content, ChronicleName::ChestOpened, &[3], 0);
        let works = notable(&world, &content);
        assert_eq!(works.iter().map(|work| work.event).collect::<Vec<_>>(), vec![chest], "forty bouts are nobody's news");
        assert_eq!((works[0].times, works[0].people, works[0].field), (1, 1, Field::Finds));
        assert_eq!(works[0].score, i64::from(works[0].weight), "the only one of its kind keeps its whole weight");
        // The same bouts in a world where only four were fought are told.
        world.chronicle.truncate(4);
        assert_eq!(notable(&world, &content).len(), 4);
    }

    #[test]
    fn only_the_first_of_a_thing_is_told_and_only_the_largest_of_a_common_kind() {
        let (mut world, content) = world(40);
        let first = push(&mut world, &content, ChronicleName::RareCatch, &[1], 7);
        push(&mut world, &content, ChronicleName::RareCatch, &[2], 7);
        let other = push(&mut world, &content, ChronicleName::RareCatch, &[2], 9);
        let mut largest = None;
        for sale in 0..60u32 { let id = push(&mut world, &content, ChronicleName::Sell, &[sale % 40], i32::try_from(10 + (sale * 7) % 50).unwrap()); if world.chronicle[id.index()].value == 59 && largest.is_none() { largest = Some(id); } }
        let works = notable(&world, &content);
        let told: BTreeSet<_> = works.iter().map(|work| work.event).collect();
        assert_eq!(told, BTreeSet::from([first, other, largest.unwrap()]));
        let sale = works.iter().find(|work| work.kind == ChronicleName::Sell).unwrap();
        assert_eq!((sale.times, sale.largest), (60, Some((59, 34))), "the sale is held against the middle sale of sixty");
        let caught = works.iter().find(|work| work.event == first).unwrap();
        assert_eq!((caught.times, caught.people, caught.first), (2, 2, true));
        // A second key of a kind is the first's news, unless someone had asked for it.
        let key = push(&mut world, &content, ChronicleName::KeyTaken, &[1], 3);
        let unasked = push(&mut world, &content, ChronicleName::KeyTaken, &[2], 3);
        let ordered = push(&mut world, &content, ChronicleName::KeyTaken, &[3], 3);
        world.chronicle[ordered.index()].commitment = Some(CommitmentId(0));
        let keys: Vec<_> = notable(&world, &content).into_iter().filter(|work| work.kind == ChronicleName::KeyTaken).map(|work| (work.event, work.first)).collect();
        assert!(keys.contains(&(key, true)) && keys.contains(&(ordered, false)) && keys.iter().all(|(event, _)| *event != unasked), "{keys:?}");
    }

    #[test]
    fn one_death_mourned_by_many_is_one_work_and_a_name_earned_again_is_no_consequence() {
        let (mut world, content) = world(40);
        let first = push(&mut world, &content, ChronicleName::Grief, &[1, 9], 20);
        let second = push(&mut world, &content, ChronicleName::Grief, &[2, 9], 25);
        let alone = push(&mut world, &content, ChronicleName::Grief, &[3, 8], 22);
        let earned = push(&mut world, &content, ChronicleName::LifestyleEarned, &[4], 5);
        let again = push(&mut world, &content, ChronicleName::LifestyleEarned, &[4], 5);
        let lost = push(&mut world, &content, ChronicleName::LifestyleLost, &[4], 5);
        let works = notable(&world, &content);
        let story = |event: EventId| works.iter().find(|work| work.event == event).map(|work| work.story.clone());
        assert_eq!((story(first), story(second), story(alone)), (Some(vec![second]), None, Some(vec![])));
        assert_eq!((story(earned), story(again)), (Some(vec![lost]), None), "the second level of a name is neither told nor counted for the first");
        // Losing the name is told with the earning of it.
        assert_eq!(story(lost), None);
    }

    #[test]
    fn a_thing_that_went_on_to_have_a_history_is_told_where_one_that_sat_in_a_pack_is_not() {
        use a2_sim::state::{ItemInstance, ItemOwner};
        let (mut world, content) = world(40);
        let recipe = content.recipes.iter().find(|recipe| matches!(recipe.makes, Made::Item(kind) if content.items[kind.index()].rarity == ItemRarity::Common)).expect("the pack makes a common thing");
        let Made::Item(kind) = recipe.makes else { unreachable!() };
        // Eight plain pieces made by eight people: too many, among forty, for a making to be news.
        let mut made = Vec::new();
        for maker in 0..8u32 {
            let item = ItemId(u32::try_from(world.items.len()).unwrap());
            world.items.push(ItemInstance { id: item, kind, owner: ItemOwner::Player(PlayerId(maker)), plus: 0, durability: 1, created: SimTime(u32::try_from(world.chronicle.len()).unwrap() * 60), maker: Some(PlayerId(maker)), owners: vec![PlayerId(maker)], upgrades: vec![], kills: 0, facts: vec![], author: None, mended: None, won: None, grade: 2 });
            let event = push(&mut world, &content, ChronicleName::Made, &[maker], a2_sim::life::lots::made_value(recipe.id, Some(300), None));
            world.chronicle[event.index()].item = Some(item);
            made.push((event, item));
        }
        assert!(notable(&world, &content).iter().all(|work| work.kind != ChronicleName::Made), "a plain piece that sat in its maker's pack is left to the tallies");
        // The third of them passed through two more hands.
        let (storied, item) = made[2];
        for (to, from) in [(20, 2), (21, 20)] {
            let passed = push(&mut world, &content, ChronicleName::ItemTransferred, &[to, from], a2_sim::world::TRANSFER_TO_SOMEONE);
            world.chronicle[passed.index()].item = Some(item);
        }
        let works = notable(&world, &content);
        let told: Vec<_> = works.iter().filter(|work| work.kind == ChronicleName::Made).map(|work| work.event).collect();
        assert_eq!(told, vec![storied], "the one with a history is told, and only that one");
        let work = works.iter().find(|work| work.event == storied).unwrap();
        assert_eq!(work.story.len(), 2, "its changes of hands are the rest of its story");
        assert!(work.score > i64::from(work.weight), "what happened to it counts for more than its making kept");
    }

    #[test]
    fn a_story_is_told_once_at_its_weightiest_event_and_what_came_of_it_ranks_it() {
        let (mut world, content) = world(40);
        let dwelling = 2;
        let taken = push(&mut world, &content, ChronicleName::HomeTaken, &[5], dwelling);
        let missed = push(&mut world, &content, ChronicleName::RentMissed, &[5], dwelling);
        let evicted = push(&mut world, &content, ChronicleName::Evicted, &[5], dwelling);
        let quiet = push(&mut world, &content, ChronicleName::HomeTaken, &[6], dwelling + 1);
        let broke = push(&mut world, &content, ChronicleName::NerveBroken, &[7], 900);
        let mended = push(&mut world, &content, ChronicleName::NerveMended, &[7], 400);
        let again = push(&mut world, &content, ChronicleName::NerveBroken, &[7], 950);
        let works = notable(&world, &content);
        let told: Vec<_> = works.iter().map(|work| work.event).collect();
        assert!(told.contains(&evicted) && !told.contains(&taken) && !told.contains(&missed), "the eviction tells the taking and the missed rent: {told:?}");
        assert!(told.contains(&quiet), "a home taken and kept is its own story");
        assert!(told.contains(&broke) && !told.contains(&again), "a second break is the same person's story");
        let eviction = works.iter().find(|work| work.event == evicted).unwrap();
        assert_eq!(eviction.story, vec![taken, missed]);
        let nerve = works.iter().find(|work| work.event == broke).unwrap();
        assert_eq!(nerve.story, vec![mended, again]);
        let kept = works.iter().find(|work| work.event == quiet).unwrap();
        assert!(kept.score < eviction.score, "what came of the eviction counts for it");
        // The page takes the best of each field and no more of one kind than it is told to.
        let page = shown(&works, |_| true, 3, 1);
        assert_eq!(page.iter().map(|work| work.event).collect::<Vec<_>>(), vec![evicted, quiet, broke]);
        assert!(shown(&works, |work| work.field != Field::Home, 3, 1).iter().all(|work| work.event == broke));
    }
}

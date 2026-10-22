//! Things: the story of one thing that is one of a kind, and of one followed count of
//! food, drink, remedies or fish, in the order it happened. Everything is read from what
//! the world kept: the thing itself, the chronicle events that name it, the terms of the
//! agreements that name it and the kept fights it was carried into. Nothing is resolved
//! again but a kept fight, which is how every reader gets one.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use hashbrown::HashMap;
use a2_base::ids::{BossId, ChestId, CommitmentId, DwellingId, EventId, FightId, ItemId, LocationId, LotId, MonsterId, PlayerId, QuestId, RecipeId};
use a2_base::SimTime;
use a2_content::runtime::ChronicleName;
use a2_content::{Content, ItemRarity, Made};
use a2_protocol::{Bundle, Good, Proposal};
use a2_sim::bridge::{FightLoot, FightResult};
use a2_sim::life::lots::{lot_of_value, made_of_value};
use a2_sim::state::{ChronicleEvent, Commitment, Duty, ItemOwner, Life};
use a2_sim::world::{MENDED_AT_A_SHOP, TRANSFER_DESTROYED, TRANSFER_INTO_A_HOME, TRANSFER_INTO_A_GROUP, TRANSFER_LEFT_LYING, TRANSFER_TO_SOMEONE};
use a2_sim::World;

/// How a thing, or a count of something, was made. `reach` is how far the maker's craft
/// reached in the work and `main` the grade of its main ingredient, where the making
/// kept them; `also` are the other events that tell of the same making (a first of its
/// recipe, the finest of its craft yet, rare work, a masterwork, work to order).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Making {
    pub maker: PlayerId,
    pub event: Option<EventId>,
    pub recipe: Option<RecipeId>,
    pub reach: Option<u16>,
    pub main: Option<u8>,
    pub customer: Option<PlayerId>,
    pub commission: Option<CommitmentId>,
    pub also: Vec<EventId>,
}

/// How a thing came into the world.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Came {
    Made(Making),
    Bought { by: PlayerId, col: u32 },
    /// Carried in on the first day.
    Kit { of: PlayerId },
    /// Fell in a fight: who it went to, what it fell from and who did most to win it.
    Won { by: PlayerId, from: MonsterId, claimant: PlayerId, fight: Option<FightId> },
    /// The prize for the blow that ended a boss.
    Prize { by: PlayerId, boss: BossId },
    Reward { by: PlayerId, quest: QuestId },
    Chest { by: PlayerId, chest: ChestId },
    Found { by: PlayerId },
    Written { by: PlayerId },
    Unknown { by: Option<PlayerId> },
}

/// How something passed from one person to another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    Sold { col: u32 },
    /// For goods, by the terms of the agreement.
    Traded,
    Given,
    Lent,
    Returned,
    /// Handed over by its maker, or by whoever worked on it, to whoever asked for the work.
    Delivered,
    /// Handed to someone to be worked on.
    ForWork,
    FromTheDead { dead: PlayerId },
    /// Picked up from where it lay, and since when it had lain there.
    PickedUp { since: Option<SimTime> },
    Estate { of: PlayerId, col: u32 },
    FromHome,
    FromGroup {group:a2_base::ids::GroupId},
    Unknown,
}

/// How a thing went out of the world.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gone { TakenApart { learned: bool }, SoldToShop { col: u32 }, KnockedOff, Unknown }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum What {
    Came(Came),
    Passed { from: Option<PlayerId>, to: PlayerId, how: How, commitment: Option<CommitmentId> },
    /// Left lying at a place: `fell` when whoever had it died there.
    Left { by: PlayerId, fell: bool },
    /// Deposited into a company store.
    Stored {by:PlayerId,group:a2_base::ids::GroupId},
    /// Stood in a home, as a furnishing or in its store.
    Stood { by: PlayerId, dwelling: Option<DwellingId>, furnishing: bool },
    Destroyed { by: PlayerId, how: Gone },
    /// One attempt to temper it. `by` did the work, or had a shop do it.
    Tempered { by: PlayerId, customer: Option<PlayerId>, plus: u8, won: bool, shop: bool },
    /// Mended so many times running, with nothing else between: by its owner's own hand, or at a shop.
    Mended { by: PlayerId, shop: bool, times: u32 },
    /// Carried into a kept fight, and how many fell there to whoever carried it.
    Fought { fight: FightId, holder: PlayerId, kills: u16 },
    /// Anything else the chronicle says of it, told in the chronicle's words.
    Told,
}

/// One line of a thing's story. `until` is later than `time` only for a run gathered into one line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Step { pub time: SimTime, pub until: SimTime, pub at: Option<LocationId>, pub event: Option<EventId>, pub what: What }

/// Where a thing is at the moment its story is told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rests { With { holder: PlayerId }, Lying { at: LocationId, fell: Option<PlayerId> }, Standing { dwelling: DwellingId }, Group {group:a2_base::ids::GroupId}, Gone }

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ItemStory {
    pub item: ItemId,
    pub steps: Vec<Step>,
    pub rests: Rests,
    /// Everyone who has had it, in order, each once for each time it came to them.
    pub hands: Vec<PlayerId>,
    /// The bosses whose fall it was at, in a kept fight.
    pub boss_falls: Vec<BossId>,
    /// Whether it is a thing of note: only what is of a rare or better kind is followed, however
    /// much has happened to a plainer one.
    pub of_note: bool,
    /// How much of a story it has to tell, for ranking one thing against another, and
    /// the part of that which is what happened to it rather than what it is.
    pub weight: i64,
    pub history: i64,
}
impl ItemStory {
    pub fn making(&self) -> Option<&Making> { self.steps.iter().find_map(|step| match &step.what { What::Came(Came::Made(making)) => Some(making), _ => None }) }
    pub fn kept_fights(&self) -> usize { self.steps.iter().filter(|step| matches!(step.what, What::Fought { .. })).count() }
}

/// How a followed count came to be.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LotCame { Made(Making), Caught { by: PlayerId, event: EventId } }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LotWhat {
    Came,
    Passed { from: PlayerId, to: PlayerId, how: How, commitment: Option<CommitmentId> },
    /// Eaten, drunk or used, with the events that tell what it did for whoever had it.
    Used { by: PlayerId, effects: Vec<EventId> },
    SoldToShop { by: PlayerId },
    /// Its main ingredient went into another followed count.
    Into { by: PlayerId, lot: LotId },
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LotStep { pub time: SimTime, pub at: Option<LocationId>, pub event: Option<EventId>, pub qty: u16, pub what: LotWhat }

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LotStory {
    pub lot: LotId,
    pub came: LotCame,
    pub steps: Vec<LotStep>,
    /// Who holds how many of it at the moment the story is told, living or dead.
    pub held: Vec<(PlayerId, u16)>,
    /// Who had some of it and how many, the most first.
    pub had: Vec<(PlayerId, u16)>,
    pub sold: u16,
    /// What the record does not account for: put in a home's store, used as bait, handed
    /// in on an errand, or gone into other work.
    pub unaccounted: u16,
    /// As a thing's: how much of a story it has to tell, and the part of that which happened to it.
    pub weight: i64,
    pub history: i64,
}
impl LotStory {
    pub fn maker(&self) -> PlayerId { match &self.came { LotCame::Made(making) => making.maker, LotCame::Caught { by, .. } => *by } }
}

/// Where a thing is as its story is followed through its changes of hands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holder { Player(PlayerId), Lying(SimTime), Home, Group(a2_base::ids::GroupId), Gone, Nobody }

/// What a world keeps about its things, gathered once so that any one story is quick to tell.
pub struct Things {
    by_item: HashMap<ItemId, Vec<EventId>>,
    by_lot: HashMap<LotId, Vec<EventId>>,
    /// The kept fights a thing was carried into, by their place among the world's, and who carried it.
    carried: HashMap<ItemId, Vec<(usize, PlayerId)>>,
    /// The kept fight a thing fell in.
    won_in: HashMap<ItemId, FightId>,
    /// The agreements whose terms name a thing.
    named: HashMap<ItemId, Vec<CommitmentId>>,
    /// The lots whose main ingredient was taken from a lot.
    into: HashMap<LotId, Vec<LotId>>,
    by_origin: HashMap<EventId, LotId>,
    /// How many fell to each of a kept fight's people, by the fight's place among the world's.
    kills: RefCell<HashMap<usize, Vec<u16>>>,
}

const MAKING_ALSO: [ChronicleName; 6] = [ChronicleName::RecipeFirst, ChronicleName::FinestYet, ChronicleName::MadeRare, ChronicleName::Masterwork, ChronicleName::MadeToOrder, ChronicleName::ProstheticMade];
/// What ranks one thing's story above another's. A hand it passed to, a kept fight it
/// was carried into (so many at most), a boss's fall it was at, a tempering that took
/// (so many at most), a grade above plain, a step of rarity above common, a death it was
/// taken up after, and each person who had some of a followed count.
const HAND: i64 = 200;
const KEPT_FIGHT: i64 = 100;
const KEPT_FIGHTS: i64 = 5;
const BOSS_FALL: i64 = 400;
const TEMPERING: i64 = 50;
const TEMPERINGS: i64 = 6;
const GRADE: i64 = 150;
const RARITY: i64 = 150;
const FROM_THE_DEAD: i64 = 200;
const MADE: i64 = 100;
const HAD: i64 = 100;
const EFFECT: i64 = 200;

fn items_in<'a>(bundle: &'a Bundle) -> impl Iterator<Item = ItemId> + 'a { bundle.goods.iter().filter_map(|good| match good { Good::Item { item } => Some(*item), _ => None }) }
fn col_in(bundle: &Bundle) -> Option<u32> {
    bundle.goods.iter().try_fold(0u32, |sum, good| match good { Good::Col { amount } => sum.checked_add(*amount), _ => None })
}

impl Things {
    pub fn new(world: &World, content: &Content) -> Self {
        let mut things = Self { by_item: HashMap::new(), by_lot: HashMap::new(), carried: HashMap::new(), won_in: HashMap::new(), named: HashMap::new(), into: HashMap::new(), by_origin: HashMap::new(), kills: RefCell::default() };
        for event in &world.chronicle {
            if let Some(item) = event.item { things.by_item.entry(item).or_default().push(event.id); }
            if matches!(content.runtime.chronicle_name(event.kind), Some(ChronicleName::LotPassed | ChronicleName::LotUsed | ChronicleName::LotSold)) {
                things.by_lot.entry(lot_of_value(event.value).0).or_default().push(event.id);
            }
        }
        for (index, lot) in world.lots.iter().enumerate() {
            let id = LotId(u32::try_from(index).expect("lots fit"));
            things.by_origin.insert(lot.origin, id);
            if let Some(of) = lot.of { things.into.entry(of).or_default().push(id); }
        }
        for (index, fight) in world.fights.iter().enumerate() {
            for (player, combatant) in fight.players.iter().zip(&fight.setup.combatants) {
                // The bridge keys a carried piece by its world item, offset so zero means none.
                for piece in &combatant.equipment {
                    let Some(item) = piece.provenance.checked_sub(1).filter(|item| (*item as usize) < world.items.len()) else { continue };
                    things.carried.entry(ItemId(item)).or_default().push((index, *player));
                }
            }
            for reward in &fight.rewards { for loot in &reward.loot { if let FightLoot::Unique { item } = loot { things.won_in.insert(*item, fight.id); } } }
        }
        for commitment in &world.standing.commitments {
            let mut named = BTreeSet::new();
            match &commitment.proposal {
                Proposal::Exchange { give, want, .. } => { named.extend(items_in(give)); named.extend(items_in(want)); }
                Proposal::Commission { item, materials, payment, .. } => { named.extend(*item); named.extend(items_in(materials)); named.extend(items_in(payment)); }
                Proposal::Loan { item, .. } => { named.insert(*item); }
                _ => {}
            }
            for duty in &commitment.obligations {
                match &duty.duty { Duty::ReturnItem(item) => { named.insert(*item); }, Duty::Give(bundle) => named.extend(items_in(bundle)), Duty::Make { item, .. } => named.extend(*item), _ => {} }
            }
            for item in named { things.named.entry(item).or_default().push(commitment.id); }
        }
        things
    }

    /// The followed count an event tells the making or the catch of.
    pub fn lot_of(&self, origin: EventId) -> Option<LotId> { self.by_origin.get(&origin).copied() }
    /// The followed counts whose main ingredient was taken from a lot.
    pub fn made_of(&self, lot: LotId) -> &[LotId] { self.into.get(&lot).map_or(&[], Vec::as_slice) }

    /// The events recorded at one minute, in order.
    fn at<'a>(world: &'a World, time: SimTime) -> &'a [ChronicleEvent] {
        let from = world.chronicle.partition_point(|event| event.time < time);
        let to = world.chronicle.partition_point(|event| event.time <= time);
        &world.chronicle[from..to]
    }
    /// The other events that tell of one making.
    fn also(world: &World, content: &Content, made: &ChronicleEvent, recipe: Option<RecipeId>) -> Vec<EventId> {
        Self::at(world, made.time).iter().filter(|other| other.id != made.id && other.actors.first() == made.actors.first()).filter(|other| {
            let Some(name) = content.runtime.chronicle_name(other.kind).filter(|name| MAKING_ALSO.contains(name)) else { return false };
            match (other.item, made.item) {
                (Some(theirs), Some(ours)) => theirs == ours,
                (Some(_), None) => false,
                // A first of a recipe and the finest of a craft name the recipe, not the thing.
                (None, _) => match name {
                    ChronicleName::FinestYet => recipe == Some(a2_sim::life::making::finest_of_value(other.value).0),
                    ChronicleName::RecipeFirst | ChronicleName::MadeToOrder => recipe.is_some_and(|recipe| other.value == i32::from(recipe.0)),
                    _ => false,
                },
            }
        }).map(|other| other.id).collect()
    }
    fn making(world: &World, content: &Content, made: &ChronicleEvent) -> Making {
        let (recipe, reach, main) = made_of_value(made.value);
        Making { maker: made.actors[0], event: Some(made.id), recipe: Some(recipe), reach, main, customer: made.actors.get(1).copied(), commission: made.commitment, also: Self::also(world, content, made, Some(recipe)) }
    }
    fn kills(&self, world: &World, fight: usize, holder: PlayerId) -> u16 {
        let mut known = self.kills.borrow_mut();
        let kills = known.entry(fight).or_insert_with(|| {
            let record = &world.fights[fight];
            let outcome = crate::fights::replay(&world.battle, record);
            record.players.iter().enumerate().map(|(actor, _)| outcome.carryover.iter().find(|carry| usize::from(carry.actor.0) == actor).map_or(0, |carry| carry.kills)).collect()
        });
        world.fights[fight].players.iter().position(|player| *player == holder).map_or(0, |at| kills[at])
    }

    /// How a thing passed from `from` to `to` at an event: by what else was recorded of
    /// that passing, by where it was before, or by the terms of the agreement between
    /// the two that names it.
    #[allow(clippy::too_many_arguments)]
    fn how(&self, world: &World, content: &Content, item: ItemId, from: Option<PlayerId>, to: PlayerId, time: SimTime, before: Holder, beside: &[&ChronicleEvent]) -> (How, Option<CommitmentId>) {
        use ChronicleName as N;
        for other in beside {
            let found = match content.runtime.chronicle_name(other.kind) {
                Some(N::LootAfterDeath) => other.actors.get(1).map(|dead| How::FromTheDead { dead: *dead }),
                Some(N::EstateBought) => other.actors.get(1).map(|of| How::Estate { of: *of, col: u32::try_from(other.value).unwrap_or(0) }),
                Some(N::KeepsakeGiven) => Some(How::Given),
                Some(N::BookLent) => Some(How::Lent),
                Some(N::BookReturned) => Some(How::Returned),
                Some(N::BookSold | N::GuideSold) => Some(How::Sold { col: u32::try_from(other.value).unwrap_or(0) }),
                _ => None,
            };
            if let Some(how) = found { return (how, other.commitment); }
        }
        match before { Holder::Lying(since) => return (How::PickedUp { since: Some(since) }, None), Holder::Home => return (How::FromHome, None), Holder::Group(group)=>return (How::FromGroup {group},None), _ => {} }
        let Some(from) = from else { return (How::Unknown, None) };
        let between = |commitment: &Commitment| (commitment.created_by == from && commitment.recipient == to) || (commitment.created_by == to && commitment.recipient == from);
        // The latest agreement between the two that names the thing and had been made by then.
        let agreed = self.named.get(&item).into_iter().flatten().rev().map(|id| world.standing.commitments.get(id.index()).expect("commitment ID is valid")).filter(between).find(|commitment| commitment.created <= time);
        let Some(commitment) = agreed else { return (How::Unknown, None) };
        let how = match &commitment.proposal {
            Proposal::Exchange { give, want, .. } => {
                let (gave, got) = if commitment.created_by == from { (give, want) } else { (want, give) };
                if !items_in(gave).any(|given| given == item) { How::Unknown }
                else if got.goods.is_empty() { How::Given }
                else { col_in(got).map_or(How::Traded, |col| How::Sold { col }) }
            }
            Proposal::Loan { .. } => if commitment.created_by == from { How::Lent } else { How::Returned },
            // The customer asked for the work and the maker did it.
            Proposal::Commission { .. } => if commitment.created_by == from { How::ForWork } else { How::Delivered },
            _ => How::Unknown,
        };
        (how, Some(commitment.id))
    }

    /// How a thing came into the world, the event that tells of it, and whatever else was
    /// recorded of its coming and is told with it.
    fn came(&self, world: &World, content: &Content, item: ItemId, events: &[&ChronicleEvent]) -> (Came, Option<EventId>, BTreeSet<EventId>) {
        use ChronicleName as N;
        let piece = &world.items[item.index()];
        let name = |event: &ChronicleEvent| content.runtime.chronicle_name(event.kind);
        let first = piece.owners.first().copied();
        let of = |kind: N| events.iter().copied().find(|event| name(event) == Some(kind));
        let at_first = |kind: N| events.iter().copied().filter(move |event| event.time == piece.created && name(event) == Some(kind));
        let found = |came: Came, by: Option<&ChronicleEvent>, beside: Vec<EventId>| (came, by.map(|event| event.id), by.map(|event| event.id).into_iter().chain(beside).collect::<BTreeSet<EventId>>());
        if let Some(made) = of(N::Made) {
            let making = Self::making(world, content, made);
            let also = making.also.clone();
            return found(Came::Made(making), Some(made), also);
        }
        if piece.grade > 0 {
            // A pack that does not tell of makings still says who made a thing and how good it is.
            let recipe = content.recipes.iter().find(|recipe| recipe.makes == Made::Item(piece.kind)).map(|recipe| recipe.id);
            let beside: Vec<&ChronicleEvent> = events.iter().copied().filter(|event| event.time == piece.created && name(event).is_some_and(|name| MAKING_ALSO.contains(&name))).collect();
            let maker = piece.maker.or(first).expect("a made thing has a maker");
            let also: Vec<EventId> = beside.iter().map(|event| event.id).collect();
            let making = Making { maker, event: None, recipe, reach: None, main: None, customer: None, commission: beside.iter().find_map(|event| event.commitment), also: also.clone() };
            return found(Came::Made(making), beside.first().copied(), also);
        }
        if let Some(prize) = of(N::LastAttack) && let (Some(by), Ok(boss)) = (prize.actors.first(), u16::try_from(prize.value)) {
            return found(Came::Prize { by: *by, boss: BossId(boss) }, Some(prize), Vec::new());
        }
        if let Some(reward) = at_first(N::QuestCompleted).next() && let (Some(by), Ok(quest)) = (reward.actors.first(), u16::try_from(reward.value)) {
            return found(Came::Reward { by: *by, quest: QuestId(quest) }, Some(reward), Vec::new());
        }
        if let (Some((claimant, from)), Some(by)) = (piece.won, first) {
            return found(Came::Won { by, from, claimant, fight: self.won_in.get(&item).copied() }, at_first(N::LootClaim).next(), Vec::new());
        }
        if let Some(opened) = at_first(N::ChestOpened).next() && let (Some(by), Ok(chest)) = (opened.actors.first(), u16::try_from(opened.value)) {
            return found(Came::Chest { by: *by, chest: ChestId(chest) }, Some(opened), at_first(N::BookFound).map(|event| event.id).collect());
        }
        if let Some(written) = of(N::GuideWritten) && let Some(by) = written.actors.first() { return found(Came::Written { by: *by }, Some(written), Vec::new()); }
        if let Some(bought) = at_first(N::Buy).next() && let Some(by) = bought.actors.first() {
            return found(Came::Bought { by: *by, col: u32::try_from(bought.value).unwrap_or(0) }, Some(bought), at_first(N::BookBought).map(|event| event.id).collect());
        }
        if let Some(came_on)=at_first(N::MomentFound).next()&&let Some(by)=came_on.actors.first() {return found(Came::Found {by:*by},Some(came_on),Vec::new());}
        if let Some(came_on) = at_first(N::BookFound).next() && let Some(by) = came_on.actors.first() { return found(Came::Found { by: *by }, Some(came_on), Vec::new()); }
        match first {
            Some(of) if piece.created.0 == 0 => found(Came::Kit { of }, None, Vec::new()),
            by => found(Came::Unknown { by }, None, Vec::new()),
        }
    }

    /// The story of one thing, as far as the world has gone.
    pub fn item(&self, world: &World, content: &Content, item: ItemId) -> ItemStory { self.item_story(world, content, item, true) }
    /// The same story with nothing said of how many fell in each kept fight, which is the
    /// one part of it that takes resolving a fight again: enough to rank it by.
    pub fn item_sketch(&self, world: &World, content: &Content, item: ItemId) -> ItemStory { self.item_story(world, content, item, false) }

    fn item_story(&self, world: &World, content: &Content, item: ItemId, resolve: bool) -> ItemStory {
        use ChronicleName as N;
        let piece = &world.items[item.index()];
        let kind = &content.items[piece.kind.index()];
        let events: Vec<&ChronicleEvent> = self.by_item.get(&item).into_iter().flatten().map(|id| &world.chronicle[id.index()]).collect();
        let name = |event: &ChronicleEvent| content.runtime.chronicle_name(event.kind);
        let (came, origin, mut told) = self.came(world, content, item, &events);
        let came_at = origin.map(|id| world.chronicle[id.index()].location);
        // Each step with what orders it: its minute, and within the minute where it stood in the chronicle.
        let mut steps: Vec<((SimTime, i64), Step)> = vec![((piece.created, -1), Step { time: piece.created, until: piece.created, at: came_at, event: origin, what: What::Came(came.clone()) })];
        let mut hands: Vec<PlayerId> = piece.owners.first().copied().into_iter().collect();
        let mut holder = hands.first().map_or(Holder::Nobody, |first| Holder::Player(*first));
        let mut from_the_dead = 0;
        let mut fell = None;
        for (index, event) in events.iter().enumerate() {
            let key = (event.time, i64::from(event.id.0) * 2 + 1);
            let step = |what: What, at: Option<LocationId>| Step { time: event.time, until: event.time, at, event: Some(event.id), what };
            match name(event) {
                Some(N::ItemTransferred) => {
                    // What else was recorded of this passing: what names the thing in the same minute, before it next changes hands.
                    let beside: Vec<&ChronicleEvent> = events[index + 1..].iter().copied().take_while(|other| other.time == event.time && name(other) != Some(N::ItemTransferred)).collect();
                    let of = |kind: N| beside.iter().copied().find(|other| name(other) == Some(kind));
                    let Some(&who) = event.actors.first() else { continue };
                    match event.value {
                        TRANSFER_TO_SOMEONE => {
                            let from = event.actors.get(1).copied().or(match holder { Holder::Player(had) if had != who => Some(had), _ => None });
                            let (how, commitment) = self.how(world, content, item, from, who, event.time, holder, &beside);
                            for other in beside.iter().filter(|other| matches!(name(other), Some(N::LootAfterDeath | N::EstateBought | N::BookLent | N::BookReturned | N::BookSold | N::GuideSold | N::BookFound))) { told.insert(other.id); }
                            if matches!(how, How::FromTheDead { .. }) { from_the_dead += 1; }
                            steps.push((key, step(What::Passed { from, to: who, how, commitment }, Some(event.location))));
                            if hands.last() != Some(&who) { hands.push(who); }
                            holder = Holder::Player(who); fell = None;
                        }
                        TRANSFER_LEFT_LYING => {
                            let died = matches!(world.players[who.index()].life, Life::Dead { at, .. } if at == event.time);
                            for other in beside.iter().filter(|other| name(other) == Some(N::BookLost)) { told.insert(other.id); }
                            steps.push((key, step(What::Left { by: who, fell: died }, Some(event.location))));
                            holder = Holder::Lying(event.time); fell = died.then_some(who);
                        }
                        TRANSFER_DESTROYED => {
                            let (how, at) = if let Some(apart) = of(N::TakenApart) { (Gone::TakenApart { learned: apart.value > 0 }, Some(apart.location)) }
                                else if let Some(sold) = of(N::Sell) { (Gone::SoldToShop { col: u32::try_from(sold.value).unwrap_or(0) }, Some(sold.location)) }
                                else if let Some(lost) = of(N::ProstheticLost) { (Gone::KnockedOff, Some(lost.location)) }
                                else { (Gone::Unknown, None) };
                            for other in beside.iter().filter(|other| matches!(name(other), Some(N::TakenApart | N::Sell | N::ProstheticLost))) { told.insert(other.id); }
                            steps.push((key, step(What::Destroyed { by: who, how }, at)));
                            holder = Holder::Gone;
                        }
                        TRANSFER_INTO_A_GROUP=>{
                            let group=a2_base::ids::GroupId(u32::try_from(event.second.expect("a group transfer names the group")).expect("group is nonnegative"));
                            steps.push((key,step(What::Stored {by:who,group},Some(event.location))));holder=Holder::Group(group);
                        }
                        TRANSFER_INTO_A_HOME => {
                            let furnished = of(N::HomeFurnished);
                            if let Some(furnished) = furnished { told.insert(furnished.id); }
                            let dwelling = furnished.and_then(|event| u16::try_from(event.value).ok()).map(DwellingId).or(match piece.owner { ItemOwner::Dwelling(dwelling) => Some(dwelling), _ => None });
                            steps.push((key, step(What::Stood { by: who, dwelling, furnishing: furnished.is_some() }, Some(event.location))));
                            holder = Holder::Home;
                        }
                        _ => {}
                    }
                }
                _ if told.contains(&event.id) => {}
                Some(kind @ (N::Upgrade | N::NpcUpgrade)) => {
                    let plus = u8::try_from(event.value.unsigned_abs()).unwrap_or(u8::MAX);
                    let Some(&by) = event.actors.first() else { continue };
                    steps.push((key, step(What::Tempered { by, customer: event.actors.get(1).copied(), plus, won: event.value > 0, shop: kind == N::NpcUpgrade }, Some(event.location))));
                }
                Some(N::Repair) => {
                    let Some(&by) = event.actors.first() else { continue };
                    // Mendings with nothing between them are one line.
                    let shop = event.value == MENDED_AT_A_SHOP;
                    if let Some((_, Step { until, at, what: What::Mended { by: before, shop: there, times }, .. })) = steps.last_mut() && *before == by && *there == shop && *at == Some(event.location) { *times += 1; *until = event.time; }
                    else { steps.push((key, step(What::Mended { by, shop, times: 1 }, Some(event.location)))); }
                }
                _ => steps.push((key, step(What::Told, Some(event.location)))),
            }
        }
        let mut boss_falls = Vec::new();
        for &(index, carrier) in self.carried.get(&item).into_iter().flatten() {
            let fight = &world.fights[index];
            // A fight comes before what it led to in the same minute.
            let key = (fight.time, fight.events.first().map_or(0, |event| i64::from(event.0) * 2));
            if let Some(boss) = fight.boss.filter(|_| fight.result == FightResult::Won) { boss_falls.push(boss); }
            let kills = if resolve { self.kills(world, index, carrier) } else { 0 };
            steps.push((key, Step { time: fight.time, until: fight.time, at: Some(fight.location), event: None, what: What::Fought { fight: fight.id, holder: carrier, kills } }));
        }
        // Stable, so mendings gathered into one line stay where their first stood.
        steps.sort_by_key(|(key, _)| *key);
        let steps: Vec<Step> = steps.into_iter().map(|(_, step)| step).collect();
        let rests = match piece.owner {
            ItemOwner::Player(holder) => Rests::With { holder },
            ItemOwner::Location(at) => Rests::Lying { at, fell: fell.filter(|_| matches!(holder, Holder::Lying(_))) },
            ItemOwner::Dwelling(dwelling) => Rests::Standing { dwelling },
            ItemOwner::Group(group)=>Rests::Group {group},
            ItemOwner::Destroyed => Rests::Gone,
        };
        let made = matches!(came, Came::Made(_));
        let of_note = kind.rarity.is_followed();
        let fights = i64::try_from(steps.iter().filter(|step| matches!(step.what, What::Fought { .. })).count()).expect("fights fit");
        let tempered = i64::try_from(steps.iter().filter(|step| matches!(step.what, What::Tempered { won: true, .. })).count()).expect("temperings fit");
        let passes = i64::try_from(steps.iter().filter(|step| matches!(step.what, What::Passed { .. })).count()).expect("passes fit");
        let history = passes * HAND + fights.min(KEPT_FIGHTS) * KEPT_FIGHT + i64::try_from(boss_falls.len()).expect("falls fit") * BOSS_FALL + tempered.min(TEMPERINGS) * TEMPERING + from_the_dead * FROM_THE_DEAD;
        let weight = history + i64::from(piece.grade.saturating_sub(a2_content::making::PLAIN)) * GRADE + (kind.rarity as i64 - ItemRarity::Common as i64).max(0) * RARITY + if made { MADE } else { 0 };
        ItemStory { item, steps, rests, hands, boss_falls, of_note, weight, history }
    }

    /// The story of one followed count, as far as the world has gone.
    pub fn lot(&self, world: &World, content: &Content, id: LotId) -> LotStory {
        use ChronicleName as N;
        let lot = world.lots[id.index()];
        let origin = &world.chronicle[lot.origin.index()];
        let came = match content.runtime.chronicle_name(origin.kind) {
            Some(N::Made) => LotCame::Made(Self::making(world, content, origin)),
            _ => LotCame::Caught { by: origin.actors[0], event: origin.id },
        };
        let mut steps = vec![LotStep { time: origin.time, at: Some(origin.location), event: Some(origin.id), qty: lot.count, what: LotWhat::Came }];
        let (mut had, mut sold, mut effects, mut passes) = (BTreeMap::<PlayerId, u16>::new(), 0u16, 0i64, 0i64);
        let mut keyed: Vec<(EventId, LotStep)> = Vec::new();
        for event in self.by_lot.get(&id).into_iter().flatten().map(|id| &world.chronicle[id.index()]) {
            let (_, qty) = lot_of_value(event.value);
            let Some(&who) = event.actors.first() else { continue };
            let what = match content.runtime.chronicle_name(event.kind) {
                Some(N::LotPassed) => {
                    let Some(&to) = event.actors.get(1) else { continue };
                    let how = match event.commitment.map(|commitment| world.standing.commitments.get(commitment.index()).expect("commitment ID is valid")) {
                        Some(Commitment { proposal: Proposal::Exchange { give, want, .. }, created_by, .. }) => {
                            let got = if created_by == who { &want } else { &give };
                            if got.goods.is_empty() { How::Given } else { col_in(got).map_or(How::Traded, |col| How::Sold { col }) }
                        }
                        Some(Commitment { proposal: Proposal::Commission { .. }, .. }) => How::Delivered,
                        _ => How::Unknown,
                    };
                    passes += 1;
                    LotWhat::Passed { from: who, to, how, commitment: event.commitment }
                }
                Some(N::LotUsed) => {
                    *had.entry(who).or_default() += qty;
                    // What the same person's having of this kind was told to have done, in the same minute.
                    let did: Vec<EventId> = Self::at(world, event.time).iter().filter(|other| other.actors.first() == Some(&who) && other.value == i32::from(lot.kind.0)
                        && matches!(content.runtime.chronicle_name(other.kind), Some(N::FineMeal | N::TasteOfHome | N::RemedySaved | N::ToolTurnedFight | N::RemedyRanOut))).map(|other| other.id).collect();
                    effects += i64::try_from(did.len()).expect("effects fit");
                    LotWhat::Used { by: who, effects: did }
                }
                Some(N::LotSold) => { sold += qty; LotWhat::SoldToShop { by: who } }
                _ => continue,
            };
            keyed.push((event.id, LotStep { time: event.time, at: Some(event.location), event: Some(event.id), qty, what }));
        }
        for &into in self.made_of(id) {
            let made = &world.chronicle[world.lots[into.index()].origin.index()];
            keyed.push((made.id, LotStep { time: made.time, at: Some(made.location), event: Some(made.id), qty: 0, what: LotWhat::Into { by: made.actors[0], lot: into } }));
        }
        keyed.sort_by_key(|(event, _)| *event);
        steps.extend(keyed.into_iter().map(|(_, step)| step));
        let held: Vec<(PlayerId, u16)> = world.players.iter().filter_map(|player| player.larder.lots.iter().find(|known| known.lot == id).map(|known| (player.id, known.qty))).collect();
        let used: u16 = had.values().sum();
        let unaccounted = lot.count.saturating_sub(used).saturating_sub(sold).saturating_sub(held.iter().map(|(_, qty)| *qty).sum());
        let mut had: Vec<(PlayerId, u16)> = had.into_iter().collect();
        had.sort_by_key(|(who, qty)| (std::cmp::Reverse(*qty), *who));
        let kind = &content.items[lot.kind.index()];
        let history = i64::try_from(had.len()).expect("people fit") * HAD + passes * HAND + effects * EFFECT + i64::try_from(self.made_of(id).len()).expect("lots fit") * HAND;
        let weight = history + (kind.rarity as i64 - ItemRarity::Common as i64).max(0) * RARITY + if matches!(came, LotCame::Made(_)) { MADE + i64::from(lot.grade.saturating_sub(a2_content::making::PLAIN)) * GRADE } else { 0 };
        LotStory { lot: id, came, steps, held, had, sold, unaccounted, weight, history }
    }

    /// Every thing of note, with the weight of its story, the weightiest first and then
    /// the lower id.
    pub fn items_of_note(&self, world: &World, content: &Content) -> Vec<(ItemId, i64)> {
        let mut found: Vec<(ItemId, i64)> = world.items.iter().filter(|piece| content.items[piece.kind.index()].rarity.is_followed()).map(|piece| self.item_story(world, content, piece.id, false)).filter(|story| story.of_note).map(|story| (story.item, story.weight)).collect();
        found.sort_by_key(|(item, weight)| (std::cmp::Reverse(*weight), *item));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{ItemKindId, LocationId};
    use a2_content::ItemKind;
    use a2_protocol::Window;
    use a2_sim::life::lots::{lot_value, made_value};
    use a2_sim::life::{Lot, LotHeld};
    use a2_sim::state::{CPhase, ItemInstance, OStatus, Obligation};

    const TOWN: LocationId = LocationId(0);
    fn world(people: u16) -> (World, Content) {
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = people; content.population.cast = false;
        let mut world = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        world.chronicle.clear(); world.items.clear(); world.standing.commitments.clear();
        for player in &mut world.players { player.unique_items.clear(); player.weapon = None; player.armor = Default::default(); }
        (world, content)
    }
    fn push(world: &mut World, content: &Content, minute: u32, name: ChronicleName, actors: &[u32], item: Option<ItemId>, value: i32) -> EventId {
        let id = EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent { id, time: SimTime(minute), kind: content.runtime.chronicle(name).unwrap(), actors: actors.iter().map(|actor| PlayerId(*actor)).collect(), location: TOWN, reasons: Vec::new(), item, commitment: None, value, expedition: None ,fact:None,second:None});
        id
    }
    fn thing(world: &mut World, kind: ItemKindId, owner: u32, created: u32, grade: u8) -> ItemId {
        let id = ItemId(u32::try_from(world.items.len()).unwrap());
        world.items.push(ItemInstance { id, kind, owner: ItemOwner::Player(PlayerId(owner)), plus: 0, durability: 1, created: SimTime(created), maker: (grade > 0).then_some(PlayerId(owner)), owners: vec![PlayerId(owner)], upgrades: vec![], kills: 0, facts: vec![], author: None, mended: None, won: None, grade });
        id
    }
    fn weapon(content: &Content) -> ItemKindId { content.items.iter().find(|item| item.kind == ItemKind::Weapon && item.rarity <= ItemRarity::Common).unwrap().id }
    fn whats(story: &ItemStory) -> Vec<&What> { story.steps.iter().map(|step| &step.what).collect() }

    #[test]
    fn a_made_thing_tells_its_making_and_every_change_of_hands_in_order() {
        let (mut world, mut content) = world(8);
        let recipe = content.recipes.iter().find(|recipe| matches!(recipe.makes, Made::Item(kind) if content.items[kind.index()].kind == ItemKind::Weapon)).expect("the pack makes a weapon");
        let Made::Item(kind) = recipe.makes else { unreachable!() };
        // Only a thing of a rare kind is followed.
        content.items[kind.index()].rarity = ItemRarity::Rare;
        let blade = thing(&mut world, kind, 0, 100, 4);
        let made = push(&mut world, &content, 100, ChronicleName::Made, &[0], Some(blade), made_value(recipe.id, Some(640), None));
        let first = push(&mut world, &content, 100, ChronicleName::RecipeFirst, &[0], Some(blade), i32::from(recipe.id.0));
        // Sold to the second for 300 col, by the terms the two agreed.
        world.standing.commitments.push(Commitment {receipt:None, id: CommitmentId(0), created: SimTime(150), created_by: PlayerId(0), recipient: PlayerId(1),
            proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Item { item: blade }] }, want: Bundle { goods: vec![Good::Col { amount: 300 }] }, at: TOWN, window: Window { start: SimTime(150), end: SimTime(400) } },
            window: Window { start: SimTime(150), end: SimTime(400) }, location: Some(TOWN), obligations: vec![Obligation { who: PlayerId(0), duty: Duty::Give(Bundle { goods: vec![Good::Item { item: blade }] }), status: OStatus::Met }], phase: CPhase::Closed, via: None });
        let sold = push(&mut world, &content, 200, ChronicleName::ItemTransferred, &[1, 0], Some(blade), TRANSFER_TO_SOMEONE);
        let tempered = push(&mut world, &content, 300, ChronicleName::Upgrade, &[2, 1], Some(blade), 1);
        for minute in [400, 500] { push(&mut world, &content, minute, ChronicleName::Repair, &[1], Some(blade), MENDED_AT_A_SHOP); }
        // Its second owner dies, and a third takes it up.
        let death = push(&mut world, &content, 600, ChronicleName::Death, &[1], None, 0);
        world.players[1].life = Life::Dead { at: SimTime(600), event: death };
        let taken = push(&mut world, &content, 600, ChronicleName::ItemTransferred, &[3, 1], Some(blade), TRANSFER_TO_SOMEONE);
        let loot = push(&mut world, &content, 600, ChronicleName::LootAfterDeath, &[3, 1], Some(blade), 0);
        world.items[blade.index()].owner = ItemOwner::Player(PlayerId(3)); world.items[blade.index()].owners = vec![PlayerId(0), PlayerId(1), PlayerId(3)]; world.items[blade.index()].plus = 1;
        let things = Things::new(&world, &content);
        let story = things.item(&world, &content, blade);
        assert!(story.of_note);
        assert_eq!(story.hands, [PlayerId(0), PlayerId(1), PlayerId(3)]);
        assert_eq!(story.rests, Rests::With { holder: PlayerId(3) });
        assert_eq!(whats(&story), [
            &What::Came(Came::Made(Making { maker: PlayerId(0), event: Some(made), recipe: Some(recipe.id), reach: Some(640), main: None, customer: None, commission: None, also: vec![first] })),
            &What::Passed { from: Some(PlayerId(0)), to: PlayerId(1), how: How::Sold { col: 300 }, commitment: Some(CommitmentId(0)) },
            &What::Tempered { by: PlayerId(2), customer: Some(PlayerId(1)), plus: 1, won: true, shop: false },
            &What::Mended { by: PlayerId(1), shop: true, times: 2 },
            &What::Passed { from: Some(PlayerId(1)), to: PlayerId(3), how: How::FromTheDead { dead: PlayerId(1) }, commitment: None },
        ]);
        assert_eq!(story.steps.iter().map(|step| (step.time.0, step.until.0, step.event)).collect::<Vec<_>>(), [(100, 100, Some(made)), (200, 200, Some(sold)), (300, 300, Some(tempered)), (400, 500, Some(EventId(4))), (600, 600, Some(taken))]);
        assert!(!story.steps.iter().any(|step| step.event == Some(loot) || step.event == Some(first)), "what tells of a passing or of the making is told with it and not again");
        // A blade that passed through three hands outweighs the same blade kept by its maker.
        let quiet = thing(&mut world, kind, 4, 100, 4);
        push(&mut world, &content, 100, ChronicleName::Made, &[4], Some(quiet), made_value(recipe.id, Some(640), None));
        let things = Things::new(&world, &content);
        assert!(things.item_sketch(&world, &content, blade).weight > things.item_sketch(&world, &content, quiet).weight);
        assert_eq!(things.items_of_note(&world, &content).iter().map(|(item, _)| *item).collect::<Vec<_>>(), [blade, quiet]);
    }

    #[test]
    fn a_thing_is_followed_only_if_its_kind_is_rare_however_much_happened_to_it() {
        let (mut world, mut content) = world(8);
        let kind = weapon(&content);
        // Made, tempered, handed on and carried into a boss's fall: everything that once made a plain blade of note.
        let blade = thing(&mut world, kind, 0, 100, 4);
        push(&mut world, &content, 100, ChronicleName::Made, &[0], Some(blade), made_value(RecipeId(0), Some(640), None));
        push(&mut world, &content, 200, ChronicleName::ItemTransferred, &[1, 0], Some(blade), TRANSFER_TO_SOMEONE);
        push(&mut world, &content, 300, ChronicleName::Upgrade, &[2, 1], Some(blade), 1);
        world.items[blade.index()].plus = 1;
        let things = Things::new(&world, &content);
        assert!(!things.item(&world, &content, blade).of_note);
        assert!(things.items_of_note(&world, &content).is_empty());
        content.items[kind.index()].rarity = ItemRarity::Rare;
        assert!(things.item(&world, &content, blade).of_note);
        assert_eq!(things.items_of_note(&world, &content).iter().map(|(item, _)| *item).collect::<Vec<_>>(), [blade]);
    }

    #[test]
    fn a_plain_shop_thing_has_no_story_and_a_thing_lost_with_its_owner_says_so() {
        let (mut world, content) = world(8);
        let kind = weapon(&content);
        // Carried in on the first day and mended once: a plain thing nobody did anything with.
        let plain = thing(&mut world, kind, 0, 0, 0);
        push(&mut world, &content, 300, ChronicleName::Repair, &[0], Some(plain), 0);
        // Bought, and lying where its owner fell.
        let lost = thing(&mut world, kind, 1, 50, 0);
        push(&mut world, &content, 50, ChronicleName::Buy, &[1], Some(lost), 120);
        let death = push(&mut world, &content, 700, ChronicleName::Death, &[1], None, 0);
        world.players[1].life = Life::Dead { at: SimTime(700), event: death };
        push(&mut world, &content, 700, ChronicleName::ItemTransferred, &[1], Some(lost), TRANSFER_LEFT_LYING);
        world.items[lost.index()].owner = ItemOwner::Location(TOWN);
        // Taken apart by its maker.
        let apart = thing(&mut world, kind, 2, 60, 2);
        push(&mut world, &content, 800, ChronicleName::ItemTransferred, &[2], Some(apart), TRANSFER_DESTROYED);
        push(&mut world, &content, 800, ChronicleName::TakenApart, &[2], Some(apart), 1);
        world.items[apart.index()].owner = ItemOwner::Destroyed;
        let things = Things::new(&world, &content);
        let story = things.item(&world, &content, plain);
        assert!(!story.of_note, "a plain thing mended is not a thing of note");
        assert_eq!(whats(&story), [&What::Came(Came::Kit { of: PlayerId(0) }), &What::Mended { by: PlayerId(0), shop: false, times: 1 }]);
        let story = things.item(&world, &content, lost);
        assert_eq!(whats(&story), [&What::Came(Came::Bought { by: PlayerId(1), col: 120 }), &What::Left { by: PlayerId(1), fell: true }]);
        assert_eq!(story.rests, Rests::Lying { at: TOWN, fell: Some(PlayerId(1)) });
        let story = things.item(&world, &content, apart);
        assert_eq!((story.steps.last().map(|step| &step.what), story.rests), (Some(&What::Destroyed { by: PlayerId(2), how: Gone::TakenApart { learned: true } }), Rests::Gone));
        assert!(matches!(story.steps[0].what, What::Came(Came::Made(Making { maker: PlayerId(2), event: None, .. }))), "a thing with a grade was made, whether or not its making was told");
    }

    #[test]
    fn a_dish_of_note_names_its_cook_who_it_passed_to_and_who_ate_it() {
        let (mut world, content) = world(8);
        let dish = content.dishes.iter().find(|dish| dish.home_food.is_some()).or(content.dishes.first()).expect("the pack has a dish").item;
        let recipe = content.recipes.iter().find(|recipe| recipe.makes == Made::Item(dish)).map_or(RecipeId(0), |recipe| recipe.id);
        let made = push(&mut world, &content, 100, ChronicleName::Made, &[0], None, made_value(recipe, Some(700), Some(3)));
        world.lots.push(Lot { kind: dish, grade: 4, count: 6, origin: made, of: None });
        world.standing.commitments.push(Commitment {receipt:None, id: CommitmentId(0), created: SimTime(150), created_by: PlayerId(0), recipient: PlayerId(1),
            proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Graded { kind: dish, grade: 4, qty: 3 }] }, want: Bundle { goods: vec![Good::Col { amount: 45 }] }, at: TOWN, window: Window { start: SimTime(150), end: SimTime(400) } },
            window: Window { start: SimTime(150), end: SimTime(400) }, location: Some(TOWN), obligations: Vec::new(), phase: CPhase::Closed, via: None });
        let passed = push(&mut world, &content, 200, ChronicleName::LotPassed, &[0, 1], None, lot_value(LotId(0), 3));
        world.chronicle[passed.index()].commitment = Some(CommitmentId(0));
        let ate = push(&mut world, &content, 300, ChronicleName::LotUsed, &[1], None, lot_value(LotId(0), 1));
        let home = push(&mut world, &content, 300, ChronicleName::TasteOfHome, &[1], None, i32::from(dish.0));
        push(&mut world, &content, 400, ChronicleName::LotUsed, &[1], None, lot_value(LotId(0), 1));
        push(&mut world, &content, 500, ChronicleName::LotUsed, &[0], None, lot_value(LotId(0), 1));
        world.players[0].larder.lots.push(LotHeld { lot: LotId(0), qty: 1 });
        world.players[1].larder.lots.push(LotHeld { lot: LotId(0), qty: 1 });
        let things = Things::new(&world, &content);
        assert_eq!(things.lot_of(made), Some(LotId(0)));
        let story = things.lot(&world, &content, LotId(0));
        assert_eq!(story.maker(), PlayerId(0));
        assert!(matches!(&story.came, LotCame::Made(Making { reach: Some(700), main: Some(3), .. })));
        assert_eq!(story.steps.iter().map(|step| (step.time.0, step.qty, step.what.clone())).collect::<Vec<_>>(), [
            (100, 6, LotWhat::Came),
            (200, 3, LotWhat::Passed { from: PlayerId(0), to: PlayerId(1), how: How::Sold { col: 45 }, commitment: Some(CommitmentId(0)) }),
            (300, 1, LotWhat::Used { by: PlayerId(1), effects: vec![home] }),
            (400, 1, LotWhat::Used { by: PlayerId(1), effects: vec![] }),
            (500, 1, LotWhat::Used { by: PlayerId(0), effects: vec![] }),
        ]);
        assert_eq!(story.steps[2].event, Some(ate));
        // The guest came back for it; one serving is unaccounted for and two are still held.
        assert_eq!((story.had.clone(), story.held.clone(), story.sold, story.unaccounted), (vec![(PlayerId(1), 2), (PlayerId(0), 1)], vec![(PlayerId(0), 1), (PlayerId(1), 1)], 0, 1));
    }
}

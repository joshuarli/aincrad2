//! The `world` domain: the simulation's ownership, money and commitment state, driven
//! through `World::apply`. It calls production for every result and never states an
//! expected answer; the Lean model in `Aincrad/World` is the oracle.
//!
//! Initial states are small worlds built from the shipped pack with a handful of players.
//! A state is built from a projection by assigning the public fields the projection
//! carries; everything else keeps the value `World::new` gave it, which is recorded as
//! omitted in the extraction register.

use std::path::Path;
use std::sync::OnceLock;

use a2_base::SimTime;
use a2_base::ids::{CommitmentId, EpisodeId, EventId, GroupId, ItemId, LocationId, PlayerId};
use a2_battle::BattlePack;
use a2_content::Content;
use a2_protocol::{Act, Action, Failure, GroupLeaveReason, Turn};
use a2_sim::World;
use a2_sim::guilds::{Group, Membership};
use a2_model::state::ItemInstance;
use a2_sim::state::{Activity, CPhase, Commitment, Duty, Life, OStatus, Obligation, Player};

use crate::driver::{Driver, FieldCoverage, FieldStatus, Random, StartError, Stepped};
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact};

const PARAMS_SCHEMA: &str = "world.params/1";
const STATE_SCHEMA: &str = "world/1";
/// The seed every small world is built from; nothing in the domain draws random values.
const SEED: u64 = 1;
/// Most unique items one person carries (a literal in the simulation's acquisition checks).
const MAX_CARRIED: usize = 16;
const ARMOR_SLOTS: usize = 5;

pub struct WorldDomain;

pub static DRIVER: WorldDomain = WorldDomain;

fn bound() -> &'static (Content, BattlePack) {
    static BOUND: OnceLock<(Content, BattlePack)> = OnceLock::new();
    BOUND.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content = a2_cardinal::compile(&dir).expect("the shipped content compiles");
        let battle = a2_cardinal::battle::compile_battle(&dir).expect("the shipped battle pack compiles");
        (content, battle)
    })
}

/// A world of `players` people from the shipped pack, untouched by any act. Building one
/// compiles the population, so each size is built once and cloned.
pub(crate) fn fresh(players: usize) -> World {
    static SIZES: [OnceLock<World>; 9] = [const { OnceLock::new() }; 9];
    SIZES[players]
        .get_or_init(|| {
            let (content, battle) = bound();
            let mut content = content.clone();
            content.population.count = u16::try_from(players).expect("small worlds fit");
            content.population.cast = false;
            content.resolve_runtime().expect("a smaller population still resolves");
            World::new(&content, battle, SEED)
        })
        .clone()
}

// ── JSON helpers ──────────────────────────────────────────────────────────────

pub(crate) fn s(v: impl ToString) -> Json {
    Json::Str(v.to_string())
}

pub(crate) fn n(v: impl ToString) -> Json {
    Json::Num(v.to_string())
}

/// An object with its keys in ascending byte order, as every projection must be.
pub(crate) fn obj(mut members: Vec<(&str, Json)>) -> Json {
    members.sort_by(|a, b| a.0.cmp(b.0));
    Json::Obj(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub(crate) fn opt(v: Option<Json>) -> Json {
    v.unwrap_or(Json::Null)
}

pub(crate) fn members(v: &Json) -> Result<&[(String, Json)], ErrorCode> {
    match v {
        Json::Obj(ms) => Ok(ms),
        _ => Err(ErrorCode::WrongType),
    }
}

pub(crate) fn array(v: &Json) -> Result<&[Json], ErrorCode> {
    match v {
        Json::Arr(xs) => Ok(xs),
        _ => Err(ErrorCode::WrongType),
    }
}

pub(crate) fn schema_of(ms: &[(String, Json)]) -> Result<&str, ErrorCode> {
    match ms.iter().find(|(k, _)| k == "schema") {
        Some((_, Json::Str(t))) => Ok(t),
        _ => Err(ErrorCode::WrongType),
    }
}

/// A small non-negative integer carried as a JSON number.
pub(crate) fn small(v: &Json) -> Result<u32, ErrorCode> {
    match v {
        Json::Num(t) => t.parse().map_err(|_| ErrorCode::OutOfRange),
        _ => Err(ErrorCode::WrongType),
    }
}

/// An unsigned amount carried as an exact decimal string.
pub(crate) fn amount(v: &Json) -> Result<u64, ErrorCode> {
    let Json::Str(t) = v else { return Err(ErrorCode::WrongType) };
    let well_formed = t == "0" || (!t.starts_with('0') && !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()));
    if !well_formed {
        return Err(ErrorCode::MalformedNumber);
    }
    t.parse().map_err(|_| ErrorCode::OutOfRange)
}

pub(crate) fn opt_small(v: &Json) -> Result<Option<u32>, ErrorCode> {
    match v {
        Json::Null => Ok(None),
        other => small(other).map(Some),
    }
}

// ── Names the projection and results use ─────────────────────────────────────

fn kebab(debug: &str) -> String {
    let mut out = String::new();
    for (i, c) in debug.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn failure_class(f: &Failure) -> String {
    let debug = format!("{f:?}");
    kebab(debug.split(|c: char| !c.is_alphanumeric()).next().unwrap_or(""))
}

fn phase_name(p: &CPhase) -> &'static str {
    match p {
        CPhase::Proposed => "proposed",
        CPhase::Refused => "refused",
        CPhase::Expired => "expired",
        CPhase::Open => "open",
        CPhase::Closed => "closed",
    }
}

fn phase_of(t: &str) -> Option<CPhase> {
    Some(match t {
        "proposed" => CPhase::Proposed,
        "refused" => CPhase::Refused,
        "expired" => CPhase::Expired,
        "open" => CPhase::Open,
        "closed" => CPhase::Closed,
        _ => return None,
    })
}

fn status_name(o: &OStatus) -> String {
    match o {
        OStatus::Pending => "pending".to_string(),
        OStatus::Met => "met".to_string(),
        OStatus::Broken(_) => "broken".to_string(),
        OStatus::Withdrawn => "withdrawn".to_string(),
        OStatus::Void => "void".to_string(),
    }
}

fn status_of(t: &str) -> Option<OStatus> {
    Some(match t {
        "pending" => OStatus::Pending,
        "met" => OStatus::Met,
        "withdrawn" => OStatus::Withdrawn,
        "void" => OStatus::Void,
        _ => return None,
    })
}

fn owner_json(o: &a2_sim::ItemOwner) -> Json {
    use a2_sim::ItemOwner::*;
    match o {
        Group(g) => obj(vec![("group", n(g.0))]),
        Player(p) => obj(vec![("player", n(p.0))]),
        Location(l) => obj(vec![("location", n(l.0))]),
        Dwelling(d) => obj(vec![("dwelling", n(d.0))]),
        Destroyed => s("destroyed"),
    }
}

fn owner_of(v: &Json) -> Result<a2_sim::ItemOwner, ErrorCode> {
    use a2_sim::ItemOwner as O;
    match v {
        Json::Str(t) if t == "destroyed" => Ok(O::Destroyed),
        Json::Obj(ms) if ms.len() == 1 => {
            let id = small(&ms[0].1)?;
            match ms[0].0.as_str() {
                "group" => Ok(O::Group(GroupId(id))),
                "player" => Ok(O::Player(PlayerId(id))),
                "location" => Ok(O::Location(LocationId(u16::try_from(id).map_err(|_| ErrorCode::OutOfRange)?))),
                "dwelling" => Ok(O::Dwelling(a2_base::ids::DwellingId(
                    u16::try_from(id).map_err(|_| ErrorCode::OutOfRange)?,
                ))),
                _ => Err(ErrorCode::UnknownKey),
            }
        }
        _ => Err(ErrorCode::WrongType),
    }
}

// ── Content binding ───────────────────────────────────────────────────────────

/// The pack constants the model's rules read, from the world's own pack.
fn rules_json(w: &World) -> Json {
    use a2_content::runtime::VerbName;
    let capacity = w.content.guilds.levels.first().map_or(6, |l| usize::from(l.members));
    let (wait_min, wait_max) = w
        .content
        .runtime
        .verb(VerbName::Wait)
        .map(|k| &w.content.verbs[k.index()])
        .map_or((1, 1), |v| (u32::from(v.min_minutes), u32::from(v.max_minutes)));
    obj(vec![
        ("capacity", n(capacity)),
        ("episode_cap", n(w.content.tuning.max_episode_minutes)),
        ("max_acts", n(a2_protocol::MAX_ACTS_PER_TURN)),
        ("max_carried", n(MAX_CARRIED)),
        ("max_store", n(a2_model::reckon::MAX_STORE)),
        ("n_dwellings", n(w.dwellings.len())),
        ("n_locations", n(w.locations.len())),
        ("slots", n(ARMOR_SLOTS)),
        ("start", n(w.content.population.start.0)),
        ("wait_max", n(wait_max)),
        ("wait_min", n(wait_min)),
    ])
}

/// What an item kind is to equipment: `weapon`, `armor:<slot>` or `other`.
fn class_of(w: &World, kind: a2_base::ids::ItemKindId) -> String {
    use a2_content::ItemKind;
    let def = &w.content.items[kind.index()];
    match def.kind {
        ItemKind::Weapon => "weapon".to_string(),
        ItemKind::Armor => match def.armor_slot {
            Some(slot) => {
                let at = a2_base::ArmorSlot::ALL.iter().position(|s| *s == slot).unwrap_or(0);
                format!("armor:{at}")
            }
            None => "other".to_string(),
        },
        _ => "other".to_string(),
    }
}

// ── Projection ────────────────────────────────────────────────────────────────

fn project(w: &World) -> Json {
    let players: Vec<Json> = w
        .players
        .iter()
        .map(|p| {
            let armor: Vec<Json> = a2_base::ArmorSlot::ALL
                .iter()
                .map(|slot| p.armor.get(*slot).map_or(Json::Null, |i| n(i.0)))
                .collect();
            obj(vec![
                ("alive", Json::Bool(p.is_alive())),
                ("armor", Json::Arr(armor)),
                ("carried", Json::Arr(p.unique_items.iter().map(|i| n(i.0)).collect())),
                (
                    "episode",
                    opt(p.activity.as_ref().map(|a| obj(vec![("ends", n(a.ends.0)), ("id", n(a.id.0))]))),
                ),
                ("id", n(p.id.0)),
                (
                    "member",
                    opt(p.group.as_ref().map(|m| obj(vec![("band", n(m.group.0)), ("promise", n(m.commitment.0))]))),
                ),
                ("place", n(p.body.location.0)),
                ("wake_gen", n(p.wake_gen)),
                ("wallet", s(p.wallet)),
                ("weapon", opt(p.weapon.map(|i| n(i.0)))),
            ])
        })
        .collect();
    let bands: Vec<Json> = w
        .groups
        .iter()
        .map(|g| {
            let mut store = Vec::new();
            let mut other = 0u32;
            for lot in &g.store {
                match &lot.good {
                    a2_protocol::Good::Item { item } => {
                        store.push(obj(vec![("by", n(lot.by.0)), ("item", n(item.0))]));
                    }
                    _ => other += 1,
                }
            }
            obj(vec![
                ("address", n(g.address.0)),
                ("dissolved", Json::Bool(g.dissolved.is_some())),
                ("id", n(g.id.0)),
                ("leader", opt(g.leader.map(|l| n(l.0)))),
                ("members", Json::Arr(g.members.iter().map(|m| n(m.0)).collect())),
                ("purse", s(g.purse)),
                ("store", Json::Arr(store)),
                ("store_other", n(other)),
            ])
        })
        .collect();
    let items: Vec<Json> = w
        .items
        .iter()
        .map(|i| {
            obj(vec![
                ("class", s(class_of(w, i.kind))),
                ("id", n(i.id.0)),
                ("kind", n(i.kind.0)),
                ("owner", owner_json(&i.owner)),
            ])
        })
        .collect();
    let commitments: Vec<Json> = w
        .standing
        .commitments
        .iter()
        .map(|c| {
            let obligations: Vec<Json> = c
                .obligations
                .iter()
                .map(|o| {
                    let duty = match &o.duty {
                        Duty::Membership(g) => format!("membership:{}", g.0),
                        _ => "other".to_string(),
                    };
                    obj(vec![("duty", s(duty)), ("status", s(status_name(&o.status))), ("who", n(o.who.0))])
                })
                .collect();
            obj(vec![
                ("id", n(c.id.0)),
                ("obligations", Json::Arr(obligations)),
                ("phase", s(phase_name(&c.phase))),
            ])
        })
        .collect();
    obj(vec![
        ("bands", Json::Arr(bands)),
        ("commitments", Json::Arr(commitments)),
        ("items", Json::Arr(items)),
        (
            "money",
            obj(vec![
                ("bounties", s(w.crime_col())),
                ("initial", s(w.money_initial)),
                ("sinks", s(w.money_sinks)),
                ("sources", s(w.money_sources)),
            ]),
        ),
        ("next_episode", n(w.next_episode)),
        ("players", Json::Arr(players)),
        ("rules", rules_json(w)),
        ("schema", s(STATE_SCHEMA)),
        ("time", n(w.time.0)),
    ])
}

// ── Building a world from a projection ───────────────────────────────────────

pub(crate) fn find<'a>(ms: &'a [(String, Json)], key: &str) -> Result<&'a Json, ErrorCode> {
    ms.iter().find(|(k, _)| k == key).map(|(_, v)| v).ok_or(ErrorCode::MissingKey)
}

pub(crate) fn unsupported(feature: &str) -> StartError {
    StartError::Unsupported(feature.to_string())
}

pub(crate) fn wire(e: ErrorCode) -> StartError {
    StartError::Malformed(e)
}

fn id_u16(v: u32) -> Result<u16, StartError> {
    u16::try_from(v).map_err(|_| wire(ErrorCode::OutOfRange))
}

/// Builds the production world a projection describes. The shipped pack fixes the
/// population's items and kinds; a projection that differs there is not buildable.
fn load_world(projection: &Json) -> Result<World, StartError> {
    let ms = members(projection).map_err(wire)?;
    if schema_of(ms).map_err(wire)? != STATE_SCHEMA {
        return Err(unsupported("schema-version"));
    }
    keys_exact(
        ms,
        &["bands", "commitments", "items", "money", "next_episode", "players", "rules", "schema", "time"],
    )
    .map_err(wire)?;
    let player_rows = array(find(ms, "players").map_err(wire)?).map_err(wire)?;
    if player_rows.len() < 2 || player_rows.len() > 8 {
        return Err(unsupported("population-size"));
    }
    let mut w = fresh(player_rows.len());
    if *find(ms, "rules").map_err(wire)? != rules_json(&w) {
        return Err(unsupported("content-binding"));
    }
    if small(find(ms, "time").map_err(wire)?).map_err(wire)? != w.time.0 {
        return Err(unsupported("clock"));
    }

    // Money counters.
    let money = members(find(ms, "money").map_err(wire)?).map_err(wire)?;
    keys_exact(money, &["bounties", "initial", "sinks", "sources"]).map_err(wire)?;
    if amount(&money[0].1).map_err(wire)? != 0 {
        return Err(unsupported("bounties"));
    }
    let initial = amount(&money[1].1).map_err(wire)?;
    let sinks = amount(&money[2].1).map_err(wire)?;
    let sources = amount(&money[3].1).map_err(wire)?;
    w.money_initial = initial;
    w.money_sources = sources;
    w.money_sinks = sinks;
    w.ledger.money_sources = [0; a2_sim::ledger::MoneySource::ALL.len()];
    w.ledger.money_sinks = [0; a2_sim::ledger::MoneySink::ALL.len()];
    w.ledger.money_sources[a2_sim::ledger::MoneySource::Birth as usize] = initial;
    w.ledger.money_sources[a2_sim::ledger::MoneySource::Monster as usize] = sources;
    w.ledger.money_sinks[a2_sim::ledger::MoneySink::Lost as usize] = sinks;

    // Items: the population fixes how many exist and of what kind.
    let item_rows = array(find(ms, "items").map_err(wire)?).map_err(wire)?;
    if item_rows.len() != w.items.len() {
        return Err(unsupported("item-population"));
    }
    for (index, row) in item_rows.iter().enumerate() {
        let r = members(row).map_err(wire)?;
        keys_exact(r, &["class", "id", "kind", "owner"]).map_err(wire)?;
        if small(&r[1].1).map_err(wire)? as usize != index || small(&r[2].1).map_err(wire)? != u32::from(w.items[index].kind.0) {
            return Err(unsupported("item-kinds"));
        }
        if r[0].1 != s(class_of(&w, w.items[index].kind)) {
            return Err(unsupported("item-kinds"));
        }
        let owner = owner_of(&r[3].1).map_err(wire)?;
        if matches!(owner, a2_sim::ItemOwner::Dwelling(_)) {
            return Err(unsupported("dwelling-furnishings"));
        }
        w.items[index].owner = owner;
    }

    // Commitments: only membership duties exist in this domain.
    let rows = array(find(ms, "commitments").map_err(wire)?).map_err(wire)?;
    let mut commitments = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let r = members(row).map_err(wire)?;
        keys_exact(r, &["id", "obligations", "phase"]).map_err(wire)?;
        if small(&r[0].1).map_err(wire)? as usize != index {
            return Err(wire(ErrorCode::OutOfRange));
        }
        let Json::Str(phase) = &r[2].1 else { return Err(wire(ErrorCode::WrongType)) };
        let phase = phase_of(phase).ok_or(wire(ErrorCode::OutOfRange))?;
        let mut obligations = Vec::new();
        for o in array(&r[1].1).map_err(wire)? {
            let om = members(o).map_err(wire)?;
            keys_exact(om, &["duty", "status", "who"]).map_err(wire)?;
            let (Json::Str(duty), Json::Str(status)) = (&om[0].1, &om[1].1) else {
                return Err(wire(ErrorCode::WrongType));
            };
            let duty = match duty.strip_prefix("membership:") {
                Some(g) => Duty::Membership(GroupId(g.parse().map_err(|_| wire(ErrorCode::OutOfRange))?)),
                None => return Err(unsupported("other-duties")),
            };
            obligations.push(Obligation {
                who: PlayerId(small(&om[2].1).map_err(wire)?),
                duty,
                status: status_of(status).ok_or(wire(ErrorCode::OutOfRange))?,
            });
        }
        let first = obligations.first().map_or(PlayerId(0), |o| o.who);
        let last = obligations.last().map_or(PlayerId(0), |o| o.who);
        commitments.push(Commitment {
            receipt: None,
            id: CommitmentId(u32::try_from(index).expect("small")),
            created: w.time,
            created_by: first,
            recipient: last,
            proposal: a2_protocol::Proposal::Membership,
            window: a2_protocol::Window { start: w.time, end: SimTime(u32::MAX) },
            location: None,
            obligations,
            phase,
            via: None,
        });
    }
    w.standing.commitments = commitments;

    // Bands.
    let rows = array(find(ms, "bands").map_err(wire)?).map_err(wire)?;
    let mut groups = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let r = members(row).map_err(wire)?;
        keys_exact(r, &["address", "dissolved", "id", "leader", "members", "purse", "store", "store_other"])
            .map_err(wire)?;
        if small(&r[2].1).map_err(wire)? as usize != index {
            return Err(wire(ErrorCode::OutOfRange));
        }
        if small(&r[7].1).map_err(wire)? != 0 {
            return Err(unsupported("store-goods"));
        }
        let Json::Bool(dissolved) = r[1].1 else { return Err(wire(ErrorCode::WrongType)) };
        let mut store = Vec::new();
        for lot in array(&r[6].1).map_err(wire)? {
            let lm = members(lot).map_err(wire)?;
            keys_exact(lm, &["by", "item"]).map_err(wire)?;
            store.push(a2_protocol::Lot {
                by: PlayerId(small(&lm[0].1).map_err(wire)?),
                good: a2_protocol::Good::Item { item: ItemId(small(&lm[1].1).map_err(wire)?) },
            });
        }
        groups.push(Group {
            id: GroupId(u32::try_from(index).expect("small")),
            name: a2_base::ids::GroupNameId(0),
            name_serial: u32::try_from(index).expect("small"),
            founded: w.time,
            dissolved: dissolved.then_some(w.time),
            leader: opt_small(&r[3].1).map_err(wire)?.map(PlayerId),
            members: array(&r[4].1)
                .map_err(wire)?
                .iter()
                .map(|m| small(m).map(PlayerId))
                .collect::<Result<_, _>>()
                .map_err(wire)?,
            purse: u32::try_from(amount(&r[5].1).map_err(wire)?).map_err(|_| wire(ErrorCode::OutOfRange))?,
            address: LocationId(id_u16(small(&r[0].1).map_err(wire)?)?),
            loot_due: Vec::new(),
            store,
            ledger: Vec::new(),
            dues: w.content.bands.dues,
            loot: w.content.bands.loot,
            last_dues_week: 0,
            guild: Default::default(),
        });
    }
    w.groups = groups;

    // People.
    for (index, row) in player_rows.iter().enumerate() {
        let r = members(row).map_err(wire)?;
        keys_exact(
            r,
            &["alive", "armor", "carried", "episode", "id", "member", "place", "wake_gen", "wallet", "weapon"],
        )
        .map_err(wire)?;
        if small(&r[4].1).map_err(wire)? as usize != index {
            return Err(wire(ErrorCode::OutOfRange));
        }
        let p = &mut w.players[index];
        let Json::Bool(alive) = r[0].1 else { return Err(wire(ErrorCode::WrongType)) };
        if !alive {
            p.life = Life::Dead { at: SimTime(0), event: EventId(0) };
            p.body.hp = 0;
        }
        let slots = array(&r[1].1).map_err(wire)?;
        if slots.len() != ARMOR_SLOTS {
            return Err(wire(ErrorCode::OutOfRange));
        }
        for (slot, v) in a2_base::ArmorSlot::ALL.iter().zip(slots) {
            p.armor.set(*slot, opt_small(v).map_err(wire)?.map(ItemId));
        }
        p.unique_items = array(&r[2].1)
            .map_err(wire)?
            .iter()
            .map(|i| small(i).map(ItemId))
            .collect::<Result<_, _>>()
            .map_err(wire)?;
        p.activity = match &r[3].1 {
            Json::Null => None,
            other => {
                let e = members(other).map_err(wire)?;
                keys_exact(e, &["ends", "id"]).map_err(wire)?;
                let ends = small(&e[0].1).map_err(wire)?;
                Some(Activity {
                    id: EpisodeId(small(&e[1].1).map_err(wire)?),
                    action: Action::Wait { minutes: u16::try_from(ends.saturating_sub(w.time.0)).unwrap_or(u16::MAX) },
                    started: w.time,
                    ends: SimTime(ends),
                    attribution: Default::default(),
                    expedition: None,
                })
            }
        };
        p.group = match &r[5].1 {
            Json::Null => None,
            other => {
                let m = members(other).map_err(wire)?;
                keys_exact(m, &["band", "promise"]).map_err(wire)?;
                Some(Membership {
                    group: GroupId(small(&m[0].1).map_err(wire)?),
                    commitment: CommitmentId(small(&m[1].1).map_err(wire)?),
                    earnings: 0,
                    joined: w.time,
                    attack_order: None,
                    knowledge_day: u32::MAX,
                    standing: 0,
                    standing_terms: [0; 5],
                    backing: None,
                    grievance: 0,
                    last_grievance: None,
                })
            }
        };
        p.body.location = LocationId(id_u16(small(&r[6].1).map_err(wire)?)?);
        p.wake_gen = small(&r[7].1).map_err(wire)?;
        p.wallet = u32::try_from(amount(&r[8].1).map_err(wire)?).map_err(|_| wire(ErrorCode::OutOfRange))?;
        p.weapon = opt_small(&r[9].1).map_err(wire)?.map(ItemId);
    }
    w.next_episode = small(find(ms, "next_episode").map_err(wire)?).map_err(wire)?;
    Ok(w)
}

/// The initial state a small-world recipe describes: the fresh population with these
/// wallets, and these bands founded under one shared membership commitment each. The
/// recipe also states the pack constants and the arrival kit it relies on; a recipe
/// that does not match the shipped pack is not buildable.
fn init_world(params: &Json) -> Result<World, StartError> {
    let ms = members(params).map_err(wire)?;
    if schema_of(ms).map_err(wire)? != PARAMS_SCHEMA {
        return Err(unsupported("schema-version"));
    }
    keys_exact(ms, &["bands", "items", "players", "rules", "schema"]).map_err(wire)?;
    let players = array(&ms[2].1).map_err(wire)?;
    if players.len() < 2 || players.len() > 8 {
        return Err(unsupported("population-size"));
    }
    let base = fresh(players.len());
    if ms[3].1 != rules_json(&base) {
        return Err(unsupported("content-binding"));
    }
    // The arrival kit: one item each, of the stated kind and class, wielded by its owner.
    let kit = array(&ms[1].1).map_err(wire)?;
    if kit.len() != base.items.len() {
        return Err(unsupported("content-binding"));
    }
    for (index, row) in kit.iter().enumerate() {
        let r = members(row).map_err(wire)?;
        keys_exact(r, &["class", "kind", "owner"]).map_err(wire)?;
        let item = &base.items[index];
        let same = r[0].1 == s(class_of(&base, item.kind))
            && small(&r[1].1).map_err(wire)? == u32::from(item.kind.0)
            && owner_of(&obj(vec![("player", r[2].1.clone())])).map_err(wire)? == item.owner;
        if !same {
            return Err(unsupported("content-binding"));
        }
    }
    let mut projection = match project(&base) {
        Json::Obj(ms) => ms,
        _ => unreachable!("a projection is an object"),
    };
    let set = |ms: &mut Vec<(String, Json)>, key: &str, value: Json| {
        if let Some(slot) = ms.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value;
        }
    };
    // Wallets, and a check that each person wields what the recipe says.
    let mut wallets = Vec::new();
    let mut living = Vec::new();
    for (index, row) in players.iter().enumerate() {
        let r = members(row).map_err(wire)?;
        keys_exact(r, &["alive", "wallet", "weapon"]).map_err(wire)?;
        let Json::Bool(alive) = r[0].1 else { return Err(wire(ErrorCode::WrongType)) };
        living.push(alive);
        wallets.push(amount(&r[1].1).map_err(wire)?);
        if opt_small(&r[2].1).map_err(wire)? != base.players[index].weapon.map(|i| i.0) {
            return Err(unsupported("content-binding"));
        }
    }
    let mut rows = match find(&projection, "players").map_err(wire)? {
        Json::Arr(rows) => rows.clone(),
        _ => unreachable!(),
    };
    for ((row, wallet), alive) in rows.iter_mut().zip(&wallets).zip(&living) {
        if let Json::Obj(fields) = row {
            set(fields, "wallet", s(wallet));
            set(fields, "alive", Json::Bool(*alive));
        }
    }
    // Bands: members, leader, purse; one commitment per band holds each member's duty.
    let mut bands = Vec::new();
    let mut commitments = Vec::new();
    let mut purses = 0u64;
    for (index, row) in array(&ms[0].1).map_err(wire)?.iter().enumerate() {
        let r = members(row).map_err(wire)?;
        keys_exact(r, &["leader", "members", "purse"]).map_err(wire)?;
        let leader = small(&r[0].1).map_err(wire)?;
        let mut who: Vec<u32> = array(&r[1].1)
            .map_err(wire)?
            .iter()
            .map(small)
            .collect::<Result<_, _>>()
            .map_err(wire)?;
        who.sort_unstable();
        let purse = amount(&r[2].1).map_err(wire)?;
        purses = purses.checked_add(purse).ok_or(wire(ErrorCode::OutOfRange))?;
        bands.push(obj(vec![
            ("address", n(base.content.population.start.0)),
            ("dissolved", Json::Bool(false)),
            ("id", n(index)),
            ("leader", n(leader)),
            ("members", Json::Arr(who.iter().map(|m| n(m)).collect())),
            ("purse", s(purse)),
            ("store", Json::Arr(Vec::new())),
            ("store_other", n(0)),
        ]));
        commitments.push(obj(vec![
            ("id", n(index)),
            (
                "obligations",
                Json::Arr(
                    who.iter()
                        .map(|m| obj(vec![("duty", s(format!("membership:{index}"))), ("status", s("pending")), ("who", n(m))]))
                        .collect(),
                ),
            ),
            ("phase", s("open")),
        ]));
        for m in &who {
            if let Some(Json::Obj(fields)) = rows.get_mut(*m as usize) {
                set(fields, "member", obj(vec![("band", n(index)), ("promise", n(index))]));
            }
        }
    }
    set(&mut projection, "players", Json::Arr(rows));
    set(&mut projection, "bands", Json::Arr(bands));
    set(&mut projection, "commitments", Json::Arr(commitments));
    let initial = wallets.iter().try_fold(purses, |a, b| a.checked_add(*b)).ok_or(wire(ErrorCode::OutOfRange))?;
    set(
        &mut projection,
        "money",
        obj(vec![("bounties", s(0)), ("initial", s(initial)), ("sinks", s(0)), ("sources", s(0))]),
    );
    load_world(&Json::Obj(projection))
}

// ── Validity and the step ────────────────────────────────────────────────────

/// The model's rule names for the messages production's validation uses.
fn rule_of(message: &str) -> &'static str {
    match message {
        m if m.contains("money") || m.contains("col:") => "money-conservation",
        m if m.contains("equipped item") => "equipment",
        m if m.contains("unique items") && m.contains("budget") => "carried-limit",
        m if m.contains("inventory invariant") => "carried-order",
        m if m.contains("ownership") || m.contains("item identity") => "item-ownership",
        m if m.contains("group roster") || m.contains("group lifecycle") => "group-roster",
        m if m.contains("group bounds") => "group-bounds",
        m if m.contains("player body invariant") => "player-body",
        m if m.contains("membership commitment") => "membership-commitment",
        m if m.contains("terminal commitment") => "terminal-commitment",
        _ => "unclassified",
    }
}

fn act_of(v: &Json) -> Result<Act, ErrorCode> {
    let [(name, args)] = members(v)? else { return Err(ErrorCode::WrongType) };
    let a = members(args)?;
    match name.as_str() {
        "give-purse" => {
            keys_exact(a, &["amount"])?;
            let amount = u32::try_from(amount(&a[0].1)?).map_err(|_| ErrorCode::OutOfRange)?;
            Ok(Act::GivePurse { amount })
        }
        "pay-from-purse" => {
            keys_exact(a, &["amount", "to"])?;
            let amount = u32::try_from(amount(&a[0].1)?).map_err(|_| ErrorCode::OutOfRange)?;
            Ok(Act::PayFromPurse { to: PlayerId(small(&a[1].1)?), amount })
        }
        "equip" => {
            keys_exact(a, &["item"])?;
            Ok(Act::Equip { item: ItemId(small(&a[0].1)?) })
        }
        "group-stow" | "group-take" => {
            keys_exact(a, &["items"])?;
            let goods = array(&a[0].1)?
                .iter()
                .map(|i| small(i).map(|item| a2_protocol::Good::Item { item: ItemId(item) }))
                .collect::<Result<Vec<_>, _>>()?;
            let goods = a2_protocol::Bundle { goods };
            Ok(if name == "group-stow" { Act::GroupStow { goods } } else { Act::GroupTake { goods } })
        }
        "leave-group" => {
            keys_exact(a, &[])?;
            Ok(Act::LeaveGroup { reason: GroupLeaveReason::Cost })
        }
        _ => Err(ErrorCode::UnknownOp),
    }
}

impl Driver for WorldDomain {
    type State = World;

    fn name(&self) -> &'static str {
        "world"
    }

    fn fields(&self) -> Vec<FieldCoverage> {
        let mut out = Vec::new();
        cover_world(&mut out);
        cover_player(&mut out);
        cover_group(&mut out);
        cover_iteminstance(&mut out);
        cover_commitment(&mut out);
        cover_obligation(&mut out);
        cover_membership(&mut out);
        cover_activity(&mut out);
        out
    }

    fn init(&self, params: &Json) -> Result<World, StartError> {
        init_world(params)
    }

    fn load(&self, projection: &Json) -> Result<World, StartError> {
        load_world(projection)
    }

    fn project(&self, state: &World) -> Json {
        project(state)
    }

    fn validity(&self, state: &World) -> Result<(), String> {
        state.validate_invariants().map_err(|m| rule_of(&m).to_string())
    }

    fn step(&self, state: &mut World, input: &Json, _random: &mut Random) -> Result<Stepped, ErrorCode> {
        let [(name, body)] = members(input)? else { return Err(ErrorCode::WrongType) };
        if name != "turn" {
            return Err(ErrorCode::UnknownOp);
        }
        let t = members(body)?;
        keys_exact(t, &["actor", "acts", "wait"])?;
        let acts = array(&t[1].1)?.iter().map(act_of).collect::<Result<Vec<_>, _>>()?;
        let actor = PlayerId(small(&t[0].1)?);
        let wait = u16::try_from(small(&t[2].1)?).map_err(|_| ErrorCode::OutOfRange)?;
        let chronicle_before = state.chronicle.len();
        let report = state.apply(actor, Turn { acts, action: Action::Wait { minutes: wait } });
        let mut events = Vec::new();
        let count = array(&t[1].1)?.len();
        let _ = count;
        for (at, failure) in &report.act_failures {
            events.push(obj(vec![
                ("index", n(at)),
                ("outcome", s(failure_class(failure))),
                ("type", s("act-failure")),
            ]));
        }
        for event in &state.chronicle[chronicle_before..] {
            let kind = &state.content.chronicle_kinds[event.kind.index()].name;
            events.push(obj(vec![("name", s(kind)), ("type", s("chronicle"))]));
        }
        let result = match &report.action_failure {
            None => ResultClass::Applied(Json::Obj(Vec::new())),
            Some(f) => ResultClass::Refused(failure_class(f)),
        };
        Ok(Stepped { input: input.clone(), result, events })
    }

    fn panic_class(&self, message: &str) -> Option<&'static str> {
        if message.contains("overflow") {
            Some("arithmetic-overflow")
        } else if message.contains("index out of bounds") {
            Some("index-out-of-bounds")
        } else {
            None
        }
    }
}

// World
fn cover_world(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "World.work", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.active_encounters", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.live_episodes", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.live_encounters", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.battle_tick_millis", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.scheduler_minute", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.scheduler_decided", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.scheduler_watched", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.wallet_debits", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.external_consent", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.encounter_owners", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.encounter_boundaries", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.crimes", status: FieldStatus::Projected("money") });
    out.push(FieldCoverage { field: "World.violence", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.moments", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.seed", status: FieldStatus::Omitted("fixed by the small-world recipe") });
    out.push(FieldCoverage { field: "World.content_fp", status: FieldStatus::Omitted("the pack the world was built from, not state") });
    out.push(FieldCoverage { field: "World.battle_fp", status: FieldStatus::Omitted("the pack the world was built from, not state") });
    out.push(FieldCoverage { field: "World.time", status: FieldStatus::Projected("time") });
    out.push(FieldCoverage { field: "World.seq", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.groups", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "World.players", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "World.items", status: FieldStatus::Projected("items") });
    out.push(FieldCoverage { field: "World.parties", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.raids", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.standing", status: FieldStatus::Projected("commitments") });
    out.push(FieldCoverage { field: "World.marriages", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.locations", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.bosses", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.floors", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.market", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.queue", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.chronicle", status: FieldStatus::Omitted("history: observed only as the names of the events a step appended") });
    out.push(FieldCoverage { field: "World.registries", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.fame_totals", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.fame_days", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.goal_events", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.career_events", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.wedding_events", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.fights", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.fight_count", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.expeditions", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.expedition_count", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.told", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.outings", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.propagation", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.storylet_cooldowns", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.ended", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.input_log", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.pending", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.pending_battle", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.battle_inputs", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.decision_queue", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.next_episode", status: FieldStatus::Projected("next_episode") });
    out.push(FieldCoverage { field: "World.money_initial", status: FieldStatus::Projected("money") });
    out.push(FieldCoverage { field: "World.money_sources", status: FieldStatus::Projected("money") });
    out.push(FieldCoverage { field: "World.money_sinks", status: FieldStatus::Projected("money") });
    out.push(FieldCoverage { field: "World.tallies", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.ledger", status: FieldStatus::Omitted("classified ledger: the same holders as the money counters; its agreement is the verdict of validate_invariants") });
    out.push(FieldCoverage { field: "World.tuning_trace", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.decision_scratch", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.live_commitments", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.replay_checks", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.waiting_parties", status: FieldStatus::Omitted("scheduler, session and decision state: the time-domain tranche") });
    out.push(FieldCoverage { field: "World.combat_metrics", status: FieldStatus::Omitted("encounter and combat state: the battle domain") });
    out.push(FieldCoverage { field: "World.misinformation_metrics", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.waters", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.game", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.chests", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.batches", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.dwellings", status: FieldStatus::Projected("rules") });
    out.push(FieldCoverage { field: "World.taverns", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.weather", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.apprenticeships", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.songs", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.weather_history", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.weather_day", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.traps", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.rooms", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.first_made", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.lots", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.garden", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.cook_offs", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.patronage", status: FieldStatus::Omitted("another world system outside the ownership, money and commitment rules of this domain") });
    out.push(FieldCoverage { field: "World.trace_player", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.traced", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.traces", status: FieldStatus::Omitted("information and observation state: not read by the ownership, money or commitment rules") });
    out.push(FieldCoverage { field: "World.content", status: FieldStatus::Projected("rules") });
    out.push(FieldCoverage { field: "World.battle", status: FieldStatus::Omitted("the pack the world was built from, not state") });
    out.push(FieldCoverage { field: "World.telling", status: FieldStatus::Omitted("the pack the world was built from, not state") });
    out.push(FieldCoverage { field: "World.links", status: FieldStatus::Omitted("the pack the world was built from, not state") });
}
// Private fields cannot be named from here; the cover list above names each of them.
#[allow(dead_code)]
fn exhaustive_world(v: &World) {
    let World { work: _, active_encounters: _, live_episodes: _, live_encounters: _, battle_tick_millis: _, scheduler_minute: _, scheduler_decided: _, scheduler_watched: _, wallet_debits: _, external_consent: _, encounter_owners: _, encounter_boundaries: _, crimes: _, violence: _, moments: _, seed: _, content_fp: _, battle_fp: _, time: _, seq: _, groups: _, players: _, items: _, parties: _, raids: _, standing: _, marriages: _, locations: _, bosses: _, floors: _, market: _, queue: _, chronicle: _, registries: _, fights: _, fight_count: _, expeditions: _, expedition_count: _, told: _, outings: _, propagation: _, storylet_cooldowns: _, ended: _, input_log: _, pending: _, pending_battle: _, battle_inputs: _, decision_queue: _, next_episode: _, money_initial: _, money_sources: _, money_sinks: _, tallies: _, ledger: _, combat_metrics: _, misinformation_metrics: _, waters: _, game: _, chests: _, batches: _, dwellings: _, taverns: _, weather: _, apprenticeships: _, songs: _, weather_history: _, weather_day: _, traps: _, rooms: _, first_made: _, lots: _, garden: _, cook_offs: _, patronage: _, trace_player: _, traced: _, traces: _, content: _, battle: _, telling: _, links: _, .. } = v;
}
// Player
fn cover_player(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "Player.id", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.name", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.gender", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.controller", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.life", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.body", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.activity", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.wake_gen", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.group", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.party", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.raid", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.expedition", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.wallet", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.policy", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.inventory", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.unique_items", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.weapon", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.armor", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Player.slots", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.proficiency", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.traits", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.base_traits", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.trait_drift", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.pending_drift", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.drift_week", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.drift_week_day", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.wealth_loss_active", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.knowledge_sales", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.renown", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.romance", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.beliefs", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.incidents", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.impressions", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.relations", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.standing", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.quests", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.completed_quests", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.map", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.explored_locations", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.rewarded_discoveries", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.failures", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.last_inn", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.episode_damage", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.episode_remedies", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.whimsy", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.fighting", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.nerve", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.mind", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.last_outcome", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.cognition", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.wealth_history", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.last_review_day", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.conditions", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.habits", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.sheet", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.making", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.larder", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.home", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.apothecary", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.medicine", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.counter", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
    out.push(FieldCoverage { field: "Player.days", status: FieldStatus::Omitted("personal, social and presentation state outside this domain rules") });
}
#[allow(dead_code)]
fn exhaustive_player(v: &Player) {
    let Player { id: _, name: _, gender: _, controller: _, life: _, body: _, activity: _, wake_gen: _, group: _, party: _, raid: _, expedition: _, wallet: _, policy: _, inventory: _, unique_items: _, weapon: _, armor: _, slots: _, proficiency: _, traits: _, base_traits: _, trait_drift: _, pending_drift: _, drift_week: _, drift_week_day: _, wealth_loss_active: _, knowledge_sales: _, renown: _, romance: _, beliefs: _, incidents: _, impressions: _, relations: _, standing: _, quests: _, completed_quests: _, map: _, explored_locations: _, rewarded_discoveries: _, failures: _, last_inn: _, episode_damage: _, episode_remedies: _, whimsy: _, fighting: _, nerve: _, mind: _, last_outcome: _, cognition: _, wealth_history: _, last_review_day: _, conditions: _, habits: _, sheet: _, making: _, larder: _, home: _, apothecary: _, medicine: _, counter: _, days: _ } = v;
}
// Group
fn cover_group(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "Group.id", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "Group.name", status: FieldStatus::Omitted("band presentation, dues and guild state outside this domain rules") });
    out.push(FieldCoverage { field: "Group.name_serial", status: FieldStatus::Omitted("band presentation, dues and guild state outside this domain rules") });
    out.push(FieldCoverage { field: "Group.founded", status: FieldStatus::Omitted("band presentation, dues and guild state outside this domain rules") });
    out.push(FieldCoverage { field: "Group.dissolved", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "Group.leader", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "Group.members", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "Group.purse", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "Group.address", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "Group.loot_due", status: FieldStatus::Omitted("carried loot owed to the store; ownership stays with the carrier, which the items already show") });
    out.push(FieldCoverage { field: "Group.store", status: FieldStatus::Projected("bands") });
    out.push(FieldCoverage { field: "Group.ledger", status: FieldStatus::Omitted("the band own bookkeeping of what happened; not a holder of money or goods") });
    out.push(FieldCoverage { field: "Group.dues", status: FieldStatus::Omitted("band presentation, dues and guild state outside this domain rules") });
    out.push(FieldCoverage { field: "Group.loot", status: FieldStatus::Omitted("band presentation, dues and guild state outside this domain rules") });
    out.push(FieldCoverage { field: "Group.last_dues_week", status: FieldStatus::Omitted("band presentation, dues and guild state outside this domain rules") });
    out.push(FieldCoverage { field: "Group.guild", status: FieldStatus::Omitted("band presentation, dues and guild state outside this domain rules") });
}
#[allow(dead_code)]
fn exhaustive_group(v: &Group) {
    let Group { id: _, name: _, name_serial: _, founded: _, dissolved: _, leader: _, members: _, purse: _, address: _, loot_due: _, store: _, ledger: _, dues: _, loot: _, last_dues_week: _, guild: _ } = v;
}
// ItemInstance
fn cover_iteminstance(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "ItemInstance.id", status: FieldStatus::Projected("items") });
    out.push(FieldCoverage { field: "ItemInstance.kind", status: FieldStatus::Projected("items") });
    out.push(FieldCoverage { field: "ItemInstance.owner", status: FieldStatus::Projected("items") });
    out.push(FieldCoverage { field: "ItemInstance.plus", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.durability", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.created", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.maker", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.owners", status: FieldStatus::Omitted("history of keepers, used for receipts only: not a location") });
    out.push(FieldCoverage { field: "ItemInstance.upgrades", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.kills", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.facts", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.author", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.mended", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.won", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
    out.push(FieldCoverage { field: "ItemInstance.grade", status: FieldStatus::Omitted("item history and grades: not a location or owner") });
}
#[allow(dead_code)]
fn exhaustive_iteminstance(v: &ItemInstance) {
    let ItemInstance { id: _, kind: _, owner: _, plus: _, durability: _, created: _, maker: _, owners: _, upgrades: _, kills: _, facts: _, author: _, mended: _, won: _, grade: _ } = v;
}
// Commitment
fn cover_commitment(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "Commitment.id", status: FieldStatus::Projected("commitments") });
    out.push(FieldCoverage { field: "Commitment.created", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
    out.push(FieldCoverage { field: "Commitment.created_by", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
    out.push(FieldCoverage { field: "Commitment.recipient", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
    out.push(FieldCoverage { field: "Commitment.proposal", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
    out.push(FieldCoverage { field: "Commitment.window", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
    out.push(FieldCoverage { field: "Commitment.location", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
    out.push(FieldCoverage { field: "Commitment.obligations", status: FieldStatus::Projected("commitments") });
    out.push(FieldCoverage { field: "Commitment.phase", status: FieldStatus::Projected("commitments") });
    out.push(FieldCoverage { field: "Commitment.via", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
    out.push(FieldCoverage { field: "Commitment.receipt", status: FieldStatus::Omitted("proposal terms, window and receipt: the time and information domains") });
}
#[allow(dead_code)]
fn exhaustive_commitment(v: &Commitment) {
    let Commitment { id: _, created: _, created_by: _, recipient: _, proposal: _, window: _, location: _, obligations: _, phase: _, via: _, receipt: _ } = v;
}
// Obligation
fn cover_obligation(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "Obligation.who", status: FieldStatus::Projected("commitments") });
    out.push(FieldCoverage { field: "Obligation.duty", status: FieldStatus::Projected("commitments") });
    out.push(FieldCoverage { field: "Obligation.status", status: FieldStatus::Projected("commitments") });
}
#[allow(dead_code)]
fn exhaustive_obligation(v: &Obligation) {
    let Obligation { who: _, duty: _, status: _ } = v;
}
// Membership
fn cover_membership(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "Membership.group", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Membership.commitment", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Membership.earnings", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.joined", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.attack_order", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.knowledge_day", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.standing", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.standing_terms", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.backing", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.grievance", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
    out.push(FieldCoverage { field: "Membership.last_grievance", status: FieldStatus::Omitted("dues, standing and grievance bookkeeping outside this domain rules") });
}
#[allow(dead_code)]
fn exhaustive_membership(v: &Membership) {
    let Membership { group: _, commitment: _, earnings: _, joined: _, attack_order: _, knowledge_day: _, standing: _, standing_terms: _, backing: _, grievance: _, last_grievance: _ } = v;
}
// Activity
fn cover_activity(out: &mut Vec<FieldCoverage>) {
    out.push(FieldCoverage { field: "Activity.id", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Activity.action", status: FieldStatus::Omitted("the wait is the only action this domain starts; its length is `ends`") });
    out.push(FieldCoverage { field: "Activity.started", status: FieldStatus::Omitted("derived from the clock at the step that began it") });
    out.push(FieldCoverage { field: "Activity.ends", status: FieldStatus::Projected("players") });
    out.push(FieldCoverage { field: "Activity.attribution", status: FieldStatus::Omitted("episode detail: the time domain") });
    out.push(FieldCoverage { field: "Activity.expedition", status: FieldStatus::Omitted("episode detail: the time domain") });
}
#[allow(dead_code)]
fn exhaustive_activity(v: &Activity) {
    let Activity { id: _, action: _, started: _, ends: _, attribution: _, expedition: _ } = v;
}

#[cfg(test)]
mod tests;

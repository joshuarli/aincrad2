//! The `battle` stateful domain: the anatomy, survival, injury and equipment rules of the
//! real `a2_battle` engine, driven only through its public API.
//!
//! A scenario (the params) names a body plan, wound, channel and equipment definitions and
//! the combatants that enter with carried injuries and gear; the script is the engine's own
//! authored intervention list (`ScriptStep`), so every wound, severing, treatment and draw
//! reaches production through `Battle::try_new`, `advance_through` and `apply_boundary`.
//! Nothing here states an expected answer: the model in `Aincrad/Battle` is the oracle.
//!
//! The state is a projection of `Battle::state()` and `Battle::carryover()`; it is never
//! rebuilt from a projection (`load` is unsupported), so a trace advances one engine value.

use a2_battle::engine::BoundaryEvent;
use a2_battle::pack::{
    ArmorDef, BattlePack, BodyPlanDef, ChannelDef, DamageSpec, Effect, EquipKind, EquipmentDef,
    FamilyDef, GaugeDef, PartDef, Power, ProstheticDef, Rules, SpeciesDef, StatDef, WoundDef, Who,
};
use a2_battle::{
    AbilityId, ActorId, Battle, BodyPlanId, CapacityId, ChannelId, CombatantSetup,
    Condition, Decider, Doctrine, EquipSlot, EquipmentId, Equipped, EventKind, GaugeId, Injury,
    InjuryInstanceId, LifeState, Limits, Objective, PartId, Placement, ProstheticId, Recorder,
    ScriptAction, ScriptStep, ScriptWhen, Setup, SideId, SideSetup, SpeciesId, StatId, TagId,
    WoundId,
};

use crate::driver::{Driver, FieldCoverage, FieldStatus, Random, StartError, Stepped};
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact};

pub struct BattleDomain;

/// The registered driver.
pub static CLEAN: BattleDomain = BattleDomain;

const PARAMS_SCHEMA: &str = "battle.params/1";
const STATE_SCHEMA: &str = "battle/1";

/// A wire-width rule shared with the model: a part set must fit a 32-bit mask.
const MAX_PARTS: usize = 30;

type E = ErrorCode;

// ---------------------------------------------------------------- JSON access

pub(crate) fn members(v: &Json) -> Result<&[(String, Json)], E> {
    match v {
        Json::Obj(ms) => Ok(ms),
        _ => Err(E::WrongType),
    }
}

pub(crate) fn exact<'a>(v: &'a Json, keys: &[&str]) -> Result<Vec<&'a Json>, E> {
    let ms = members(v)?;
    keys_exact(ms, keys)?;
    Ok(ms.iter().map(|(_, v)| v).collect())
}

pub(crate) fn int(v: &Json) -> Result<i32, E> {
    match v {
        Json::Num(t) => t.parse::<i32>().map_err(|_| E::OutOfRange),
        _ => Err(E::WrongType),
    }
}

pub(crate) fn flag(v: &Json) -> Result<bool, E> {
    match v {
        Json::Bool(b) => Ok(*b),
        _ => Err(E::WrongType),
    }
}

pub(crate) fn text(v: &Json) -> Result<&str, E> {
    match v {
        Json::Str(s) => Ok(s),
        _ => Err(E::WrongType),
    }
}

pub(crate) fn items(v: &Json) -> Result<&[Json], E> {
    match v {
        Json::Arr(a) => Ok(a),
        _ => Err(E::WrongType),
    }
}

pub(crate) fn ints(v: &Json) -> Result<Vec<i32>, E> {
    items(v)?.iter().map(int).collect()
}

pub(crate) fn pairs(v: &Json) -> Result<Vec<(i32, i32)>, E> {
    items(v)?
        .iter()
        .map(|p| match items(p)? {
            [a, b] => Ok((int(a)?, int(b)?)),
            _ => Err(E::WrongType),
        })
        .collect()
}

pub(crate) fn n(v: impl Into<i64>) -> Json {
    Json::Num(v.into().to_string())
}

pub(crate) fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}

pub(crate) fn obj(members: Vec<(&str, Json)>) -> Json {
    Json::Obj(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub(crate) fn arr(v: Vec<Json>) -> Json {
    Json::Arr(v)
}

/// `-1` stands for "none" on the wire.
pub(crate) fn opt(v: i32) -> Option<i32> {
    (v >= 0).then_some(v)
}

// ---------------------------------------------------------------- parameters

pub(crate) struct PartP {
    pub(crate) capacities: Vec<(i32, i32)>,
    pub(crate) integrity: i32,
    pub(crate) parent: i32,
    pub(crate) severable: bool,
    pub(crate) slots: Vec<i32>,
    pub(crate) survival: i32,
    pub(crate) tags: Vec<i32>,
    pub(crate) tissues: Vec<i32>,
    pub(crate) vital_share: i32,
    pub(crate) weight: i32,
}

pub(crate) struct WoundP {
    pub(crate) bleed: i32,
    pub(crate) channels: Vec<i32>,
    pub(crate) clots: i32,
    pub(crate) cripples: bool,
    pub(crate) depth_max: i32,
    pub(crate) depth_min: i32,
    pub(crate) destroys: bool,
    pub(crate) impairs: Vec<i32>,
    pub(crate) part_tags: Vec<i32>,
    pub(crate) penalty: i32,
    pub(crate) permanent: bool,
    pub(crate) severity: i32,
    pub(crate) tissues: Vec<i32>,
    pub(crate) treat_tags: Vec<i32>,
    pub(crate) weight: i32,
}

pub(crate) struct InjuryP {
    pub(crate) bled: i32,
    pub(crate) care: i32,
    pub(crate) condition: i32,
    pub(crate) damage: i32,
    pub(crate) detached: bool,
    pub(crate) id: i32,
    pub(crate) part: i32,
    pub(crate) permanent: bool,
    pub(crate) prosthetic: i32,
    pub(crate) severity: i32,
    pub(crate) treated: bool,
    pub(crate) wound: i32,
}

pub(crate) struct GearP {
    pub(crate) def: i32,
    pub(crate) integrity: i32,
    pub(crate) part: i32,
    pub(crate) slot: i32,
}

pub(crate) struct ActorP {
    pub(crate) equipment: Vec<GearP>,
    pub(crate) id: i32,
    pub(crate) injuries: Vec<InjuryP>,
    pub(crate) next_injury: i32,
    pub(crate) side: i32,
    pub(crate) vitality: i32,
}

pub(crate) enum EffectP {
    Wound { tag: i32, wound: i32 },
    Sever { tag: i32 },
    Draw { equipment: i32 },
    Rearm,
    Strike { channel: i32, power: i32 },
    Treat { class: i32 },
}

pub(crate) struct StepP {
    pub(crate) actor: i32,
    pub(crate) effect: EffectP,
    pub(crate) tick: i32,
}

pub(crate) struct EquipP {
    pub(crate) hands: i32,
    pub(crate) integrity: i32,
    pub(crate) kind: String,
    pub(crate) natural: bool,
    pub(crate) slot: i32,
}

pub(crate) struct ProstP {
    pub(crate) capacities: Vec<(i32, i32)>,
    pub(crate) integrity: i32,
    pub(crate) part_tags: Vec<i32>,
}

pub(crate) struct Params {
    pub(crate) actors: Vec<ActorP>,
    pub(crate) blood: i32,
    pub(crate) crippled_at: i32,
    pub(crate) parts: Vec<PartP>,
    pub(crate) stump_bleed: i32,
    pub(crate) stump_treat: i32,
    pub(crate) wounded_at: i32,
    pub(crate) capacities: Vec<String>,
    pub(crate) channels: Vec<(String, i32)>,
    pub(crate) equipment: Vec<EquipP>,
    pub(crate) grip: i32,
    pub(crate) limb_tag: i32,
    pub(crate) prosthetics: Vec<ProstP>,
    pub(crate) capacity_crippled: i32,
    pub(crate) capacity_wounded: i32,
    pub(crate) script: Vec<StepP>,
    pub(crate) slots: Vec<String>,
    pub(crate) bulk: i32,
    pub(crate) downed: bool,
    pub(crate) natural: Vec<i32>,
    pub(crate) tags: Vec<String>,
    pub(crate) vital_tag: i32,
    pub(crate) vitality: i32,
    pub(crate) wounds: Vec<WoundP>,
}

pub(crate) fn parse_params(v: &Json) -> Result<Params, E> {
    let top = exact(
        v,
        &[
            "actors", "blood", "body", "capacities", "channels", "equipment", "grip", "limb_tag",
            "prosthetics", "rules", "schema", "script", "slots", "species", "tags", "vital_tag",
            "vitality", "wounds",
        ],
    )?;
    let body = exact(top[2], &["crippled_at", "parts", "stump_bleed", "stump_treat", "wounded_at"])?;
    let rules = exact(top[9], &["capacity_crippled", "capacity_wounded"])?;
    let species = exact(top[13], &["bulk", "downed", "natural"])?;
    let mut parts = Vec::new();
    for p in items(body[1])? {
        let f = exact(
            p,
            &[
                "capacities", "integrity", "parent", "severable", "slots", "survival", "tags",
                "tissues", "vital_share", "weight",
            ],
        )?;
        parts.push(PartP {
            capacities: pairs(f[0])?,
            integrity: int(f[1])?,
            parent: int(f[2])?,
            severable: flag(f[3])?,
            slots: ints(f[4])?,
            survival: int(f[5])?,
            tags: ints(f[6])?,
            tissues: ints(f[7])?,
            vital_share: int(f[8])?,
            weight: int(f[9])?,
        });
    }
    let mut actors = Vec::new();
    for a in items(top[0])? {
        let f = exact(a, &["equipment", "id", "injuries", "next_injury", "side", "vitality"])?;
        let mut equipment = Vec::new();
        for g in items(f[0])? {
            let g = exact(g, &["def", "integrity", "part", "slot"])?;
            equipment.push(GearP {
                def: int(g[0])?,
                integrity: int(g[1])?,
                part: int(g[2])?,
                slot: int(g[3])?,
            });
        }
        let mut injuries = Vec::new();
        for i in items(f[2])? {
            let i = exact(
                i,
                &[
                    "bled", "care", "condition", "damage", "detached", "id", "part", "permanent",
                    "prosthetic", "severity", "treated", "wound",
                ],
            )?;
            injuries.push(InjuryP {
                bled: int(i[0])?,
                care: int(i[1])?,
                condition: int(i[2])?,
                damage: int(i[3])?,
                detached: flag(i[4])?,
                id: int(i[5])?,
                part: int(i[6])?,
                permanent: flag(i[7])?,
                prosthetic: int(i[8])?,
                severity: int(i[9])?,
                treated: flag(i[10])?,
                wound: int(i[11])?,
            });
        }
        actors.push(ActorP {
            equipment,
            id: int(f[1])?,
            injuries,
            next_injury: int(f[3])?,
            side: int(f[4])?,
            vitality: int(f[5])?,
        });
    }
    let mut channels = Vec::new();
    for c in items(top[4])? {
        let c = exact(c, &["name", "sever_at"])?;
        channels.push((text(c[0])?.to_string(), int(c[1])?));
    }
    let mut equipment = Vec::new();
    for e in items(top[5])? {
        let e = exact(e, &["hands", "integrity", "kind", "natural", "slot"])?;
        equipment.push(EquipP {
            hands: int(e[0])?,
            integrity: int(e[1])?,
            kind: text(e[2])?.to_string(),
            natural: flag(e[3])?,
            slot: int(e[4])?,
        });
    }
    let mut prosthetics = Vec::new();
    for p in items(top[8])? {
        let p = exact(p, &["capacities", "integrity", "part_tags"])?;
        prosthetics.push(ProstP {
            capacities: pairs(p[0])?,
            integrity: int(p[1])?,
            part_tags: ints(p[2])?,
        });
    }
    let mut script = Vec::new();
    for st in items(top[11])? {
        let st = exact(st, &["actor", "effect", "tick"])?;
        let [(name, args)] = members(st[1])? else { return Err(E::WrongType) };
        let effect = match name.as_str() {
            "wound" => {
                let a = exact(args, &["tag", "wound"])?;
                EffectP::Wound { tag: int(a[0])?, wound: int(a[1])? }
            }
            "sever" => EffectP::Sever { tag: int(exact(args, &["tag"])?[0])? },
            "draw" => EffectP::Draw { equipment: int(exact(args, &["equipment"])?[0])? },
            "rearm" => {
                exact(args, &[])?;
                EffectP::Rearm
            }
            "strike" => {
                let a = exact(args, &["channel", "power"])?;
                EffectP::Strike { channel: int(a[0])?, power: int(a[1])? }
            }
            "treat" => EffectP::Treat { class: int(exact(args, &["class"])?[0])? },
            _ => return Err(E::UnknownOp),
        };
        script.push(StepP { actor: int(st[0])?, effect, tick: int(st[2])? });
    }
    let mut wounds = Vec::new();
    for w in items(top[17])? {
        let w = exact(
            w,
            &[
                "bleed", "channels", "clots", "cripples", "depth_max", "depth_min", "destroys",
                "impairs", "part_tags", "penalty", "permanent", "severity", "tissues", "treat_tags",
                "weight",
            ],
        )?;
        wounds.push(WoundP {
            bleed: int(w[0])?,
            channels: ints(w[1])?,
            clots: int(w[2])?,
            cripples: flag(w[3])?,
            depth_max: int(w[4])?,
            depth_min: int(w[5])?,
            destroys: flag(w[6])?,
            impairs: ints(w[7])?,
            part_tags: ints(w[8])?,
            penalty: int(w[9])?,
            permanent: flag(w[10])?,
            severity: int(w[11])?,
            tissues: ints(w[12])?,
            treat_tags: ints(w[13])?,
            weight: int(w[14])?,
        });
    }
    let names = |v: &Json| -> Result<Vec<String>, E> {
        items(v)?.iter().map(|t| text(t).map(str::to_string)).collect()
    };
    Ok(Params {
        actors,
        blood: int(top[1])?,
        crippled_at: int(body[0])?,
        parts,
        stump_bleed: int(body[2])?,
        stump_treat: int(body[3])?,
        wounded_at: int(body[4])?,
        capacities: names(top[3])?,
        channels,
        equipment,
        grip: int(top[6])?,
        limb_tag: int(top[7])?,
        prosthetics,
        capacity_crippled: int(rules[0])?,
        capacity_wounded: int(rules[1])?,
        script,
        slots: names(top[12])?,
        bulk: int(species[0])?,
        downed: flag(species[1])?,
        natural: ints(species[2])?,
        tags: names(top[14])?,
        vital_tag: int(top[15])?,
        vitality: int(top[16])?,
        wounds,
    })
}

// ---------------------------------------------------------------- the engine inputs

/// Builds the pack and setup through the engine's public types. Parent values must fit
/// `PartId` before conversion; the engine validator then checks their body-local meaning.
pub(crate) fn build(p: &Params) -> Result<(BattlePack, Setup), StartError> {
    if p.parts.iter().any(|part| part.parent >= 0 && u8::try_from(part.parent).is_err()) {
        return Err(StartError::Refused("unrepresentable-parent-id".into()));
    }
    let mut tags = p.tags.clone();
    let first_name_tag = tags.len();
    for i in 0..p.parts.len() {
        tags.push(format!("part:{i}"));
    }
    let tag = |t: &i32| TagId(u16::try_from(*t).expect("tag fits"));
    let parts: Vec<PartDef> = p
        .parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            let name_tag = TagId(u16::try_from(first_name_tag + i).expect("tag fits"));
            let mut tags: Vec<TagId> = part.tags.iter().map(tag).collect();
            tags.push(name_tag);
            PartDef {
                name: format!("p{i}"),
                name_tag,
                tags,
                tissues: part.tissues.iter().map(tag).collect(),
                survival: opt(part.survival).map(|t| tag(&t)),
                parent: opt(part.parent).map(|v| PartId(v as u8)),
                weight: u16::try_from(part.weight).expect("weight fits"),
                integrity: part.integrity,
                severable: part.severable,
                vital_share: part.vital_share,
                capacities: part
                    .capacities
                    .iter()
                    .map(|&(c, a)| (CapacityId(c as u8), a))
                    .collect(),
                slots: part.slots.iter().map(|&s| EquipSlot(s as u8)).collect(),
                ..PartDef::default()
            }
        })
        .collect();
    let mut capacity_full = vec![0i32; p.capacities.len()];
    for part in &p.parts {
        for &(c, a) in &part.capacities {
            if let Some(slot) = capacity_full.get_mut(c as usize) {
                *slot += a;
            }
        }
    }
    let body = BodyPlanDef {
        name: "body".into(),
        parts,
        wounded_at: p.wounded_at,
        crippled_at: p.crippled_at,
        capacity_full,
        engage: 1,
        stump_bleed: p.stump_bleed,
        stump_treat: opt(p.stump_treat).map(|t| tag(&t)),
    };
    let wounds: Vec<WoundDef> = p
        .wounds
        .iter()
        .enumerate()
        .map(|(i, w)| WoundDef {
            name: format!("w{i}"),
            tissues: w.tissues.iter().map(tag).collect(),
            impairs: w.impairs.iter().map(|&c| CapacityId(c as u8)).collect(),
            destroys: w.destroys,
            channels: w.channels.iter().map(|&c| ChannelId(c as u8)).collect(),
            depth_min: w.depth_min,
            depth_max: w.depth_max,
            part_tags: w.part_tags.iter().map(tag).collect(),
            severity: w.severity as u8,
            bleed: w.bleed,
            clots: w.clots as u16,
            penalty: w.penalty,
            permanent: w.permanent,
            treat_tags: w.treat_tags.iter().map(tag).collect(),
            weight: w.weight as u16,
            cripples: w.cripples,
            ..WoundDef::default()
        })
        .collect();
    let equipment: Vec<EquipmentDef> = p
        .equipment
        .iter()
        .enumerate()
        .map(|(i, e)| EquipmentDef {
            name: format!("e{i}"),
            slot: EquipSlot(e.slot as u8),
            kind: if e.kind == "weapon" {
                EquipKind::Weapon(a2_battle::pack::WeaponDef {
                    hands: e.hands as u8,
                    ..Default::default()
                })
            } else {
                EquipKind::Armor(ArmorDef::default())
            },
            integrity: e.integrity,
            encumbrance: 0,
            abilities: Vec::new(),
            modifiers: Vec::new(),
            tags: Vec::new(),
            natural: e.natural,
            mirrors: None,
        })
        .collect();
    let mut gauges = vec![GaugeDef {
        name: "vitality".into(),
        max_base: p.vitality,
        start: 1000,
        ..GaugeDef::default()
    }];
    let mut core = a2_battle::pack::Core {
        vitality: GaugeId(0),
        rate: StatId(0),
        wait: AbilityId(0),
        tag_vital: opt(p.vital_tag).map(|t| tag(&t)),
        tag_limb: opt(p.limb_tag).map(|t| tag(&t)),
        grip: opt(p.grip).map(|c| CapacityId(c as u8)),
        ..Default::default()
    };
    let mut species_gauges = Vec::new();
    if p.blood >= 0 {
        gauges.push(GaugeDef {
            name: "blood".into(),
            max_base: p.blood,
            start: 1000,
            ..GaugeDef::default()
        });
        core.blood = Some(GaugeId(1));
        species_gauges.push(GaugeId(1));
    }
    let pack = BattlePack {
        rules: Rules {
            rate_min: 1,
            rate_max: 2000,
            crit_margin: 100_000,
            upkeep_ticks: 10,
            opening_ticks: 10,
            recovery_floor: 1,
            health_bands: 4,
            guild_cover_share: 1000,
            guild_discipline_strain_share: 1000,
            capacity_wounded: p.capacity_wounded,
            capacity_crippled: p.capacity_crippled,
            ..Rules::default()
        },
        core,
        tags,
        slots: p.slots.clone(),
        capacities: p.capacities.clone(),
        stats: vec![StatDef {
            name: "rate".into(),
            base: 1000,
            min: 1,
            max: 2000,
            ..Default::default()
        }],
        stat_order: vec![StatId(0)],
        gauges,
        bodies: vec![body],
        species: vec![SpeciesDef {
            bulk: p.bulk,
            body: BodyPlanId(0),
            downed: p.downed,
            gauges: species_gauges,
            equipment: p.natural.iter().map(|&e| EquipmentId(e as u16)).collect(),
            name: "creature".into(),
            ..SpeciesDef::default()
        }],
        channels: p
            .channels
            .iter()
            .map(|(name, sever_at)| ChannelDef {
                name: name.clone(),
                sever_at: *sever_at,
                ..ChannelDef::default()
            })
            .collect(),
        wounds,
        prosthetics: p
            .prosthetics
            .iter()
            .enumerate()
            .map(|(i, x)| ProstheticDef {
                name: format!("x{i}"),
                part_tags: x.part_tags.iter().map(tag).collect(),
                capacities: x.capacities.iter().map(|&(c, a)| (CapacityId(c as u8), a)).collect(),
                integrity: x.integrity,
                mirrors: None,
            })
            .collect(),
        equipment,
        families: vec![FamilyDef { name: "family".into(), abilities: Vec::new() }],
        abilities: vec![a2_battle::pack::AbilityDef {
            name: "wait".into(),
            target: a2_battle::pack::TargetKind::Own,
            intents: vec![a2_battle::pack::IntentKind::Idle],
            ..Default::default()
        }],
        doctrines: vec![a2_battle::pack::DoctrineDef { name: "doctrine".into(), ..Default::default() }],
        ..BattlePack::default()
    };
    let combatants: Vec<CombatantSetup> = p
        .actors
        .iter()
        .map(|a| CombatantSetup {
            initial_life: None,
            stabilized_ticks: 0,
            damage_origin: None,
            origins: Vec::new(),
            next_injury: a.next_injury as u32,
            order_scope: Default::default(),
            orders: Vec::new(),
            company: None,
            id: ActorId(a.id as u16),
            side: SideId(a.side as u8),
            species: SpeciesId(0),
            body: BodyPlanId(0),
            attributes: Vec::new(),
            build: Default::default(),
            equipment: a
                .equipment
                .iter()
                .map(|g| Equipped {
                    visor_open: false,
                    part: opt(g.part).map(|v| PartId(v as u8)),
                    slot: EquipSlot(g.slot as u8),
                    equipment: EquipmentId(g.def as u16),
                    integrity: g.integrity,
                    quality: 1000,
                    provenance: 0,
                })
                .collect(),
            consumables: Vec::new(),
            qualities: Vec::new(),
            injuries: a
                .injuries
                .iter()
                .map(|i| Injury {
                    id: InjuryInstanceId(i.id as u32),
                    origin: None,
                    origin_event: None,
                    bled: i.bled as u16,
                    condition: match i.condition {
                        0 => Condition::Sound,
                        1 => Condition::Wounded,
                        2 => Condition::Crippled,
                        _ => Condition::Gone,
                    },
                    damage: i.damage,
                    detached: i.detached,
                    care: i.care as u64,
                    part: PartId(i.part as u8),
                    wound: opt(i.wound).map(|w| WoundId(w as u8)),
                    severity: i.severity as u8,
                    permanent: i.permanent,
                    treated: i.treated,
                    prosthetic: opt(i.prosthetic).map(|x| ProstheticId(x as u8)),
                })
                .collect(),
            start_shares: Vec::new(),
            start_gauges: opt(a.vitality).map(|v| vec![(GaugeId(0), v)]).unwrap_or_default(),
            start_statuses: Vec::new(),
            knowledge: Vec::new(),
            bonds: Vec::new(),
            nerve: None,
            doctrine: Default::default(),
            placement: Placement { band: 0, slot: 0, ..Default::default() },
            leader: false,
            retreat_below: 0,
            potion_below: 0,
        })
        .collect();
    let mut side_ids: Vec<u8> = p.actors.iter().map(|a| a.side as u8).collect();
    side_ids.sort_unstable();
    side_ids.dedup();
    let script = p
        .script
        .iter()
        .map(|st| ScriptStep {
            when: ScriptWhen::At(st.tick as u32),
            action: ScriptAction::Effect(
                ActorId(st.actor as u16),
                match &st.effect {
                    EffectP::Wound { tag: t, wound } => {
                        Effect::Wound { wound: WoundId(*wound as u8), part: tag(t) }
                    }
                    EffectP::Sever { tag: t } => Effect::Sever { part: tag(t) },
                    EffectP::Draw { equipment } => {
                        Effect::Draw { equipment: EquipmentId(*equipment as u16) }
                    }
                    EffectP::Rearm => Effect::Rearm,
                    EffectP::Strike { channel, power } => Effect::Damage(DamageSpec {
                        guard_damage: 0,
                        local_tags: Vec::new(),
                        local_tissues: Vec::new(),
                        on_contact: Vec::new(),
                        on_guard: Vec::new(),
                        power: Power::Fixed(*power),
                        scale: 1000,
                        channel: Some(ChannelId(*channel as u8)),
                        accuracy: 0,
                        penetration: 0,
                        unavoidable: false,
                        on_hit: Vec::new(),
                    }),
                    EffectP::Treat { class } => {
                        Effect::Treat { class: tag(class), who: Who::Target }
                    }
                },
            ),
        })
        .collect();
    let setup = Setup {
        seed: 7,
        limits: Limits { max_events: 1_000_000, max_ticks: 1_000_000 },
        arena: a2_battle::Arena { bands: 1, ..Default::default() },
        sides: side_ids
            .iter()
            .map(|&id| SideSetup { id: SideId(id), objective: Objective::Kill, orders: Vec::new() })
            .collect(),
        combatants,
        script,
        opening: None,
    };
    Ok((pack, setup))
}

/// The class a production refusal message names. The oracle states the same classes.
pub(crate) fn refusal_class(message: &str) -> &'static str {
    const TABLE: &[(&str, &str)] = &[
        ("cyclic anatomy attachment", "cyclic-attachment"),
        ("invalid parent part reference", "dangling-parent"),
        ("part integrity must be positive", "nonpositive-integrity"),
        ("body part count", "part-count"),
        ("duplicate anatomical instance", "duplicate-part"),
        ("part must carry its own name tag", "missing-name-tag"),
        ("prosthetic fits no anatomical part", "prosthetic-fits-nothing"),
        ("invalid tag reference", "invalid-tag-reference"),
        ("invalid capacity reference", "invalid-capacity-reference"),
        ("invalid equipment slot reference", "invalid-slot-reference"),
        ("invalid equipment", "invalid-mount"),
        ("duplicate injury identity", "duplicate-injury"),
        ("invalid injury", "invalid-injury"),
        ("duplicate actor identity", "duplicate-actor"),
        ("invalid actor definition", "invalid-actor"),
        ("outside the current combat frontier", "outside-frontier"),
        ("unknown encounter actor", "unknown-actor"),
        ("unknown encounter body part", "unknown-part"),
    ];
    let class = TABLE
        .iter()
        .find(|(needle, _)| message.contains(needle))
        .map_or("unclassified", |(_, class)| class);
    if class == "unclassified" && std::env::var_os("BATTLE_TRACE").is_some() {
        eprintln!("unclassified refusal: {message}");
    }
    class
}

// ---------------------------------------------------------------- driver state

pub struct State {
    battle: Battle<'static>,
    pack: &'static BattlePack,
    /// The last tick an `advance` reached, `-1` before any: the tick boundary inputs apply at.
    horizon: i64,
    /// The params the battle was built from; the projection carries them so a state is
    /// self-describing for the model.
    params: Json,
    /// Events of the log already reported.
    seen: usize,
    over: bool,
}

pub(crate) fn condition_code(c: Condition) -> i64 {
    match c {
        Condition::Sound => 0,
        Condition::Wounded => 1,
        Condition::Crippled => 2,
        Condition::Gone => 3,
    }
}

pub(crate) fn life_name(l: LifeState) -> &'static str {
    match l {
        LifeState::Active => "active",
        LifeState::Downed => "downed",
        LifeState::Dead => "dead",
        LifeState::Fled => "fled",
        LifeState::Surrendered => "surrendered",
    }
}

pub(crate) fn eq_json(e: &Equipped) -> Json {
    obj(vec![
        ("def", n(e.equipment.0)),
        ("integrity", n(e.integrity)),
        ("part", n(e.part.map_or(-1, |p| i64::from(p.0)))),
        ("slot", n(e.slot.0)),
    ])
}

pub(crate) fn injury_json(i: &Injury) -> Json {
    obj(vec![
        ("bled", n(i.bled)),
        ("care", n(i.care as i64)),
        ("condition", n(condition_code(i.condition))),
        ("damage", n(i.damage)),
        ("detached", Json::Bool(i.detached)),
        ("id", n(i.id.0)),
        ("part", n(i.part.0)),
        ("permanent", Json::Bool(i.permanent)),
        ("prosthetic", n(i.prosthetic.map_or(-1, |p| i64::from(p.0)))),
        ("severity", n(i.severity)),
        ("treated", Json::Bool(i.treated)),
        ("wound", n(i.wound.map_or(-1, |w| i64::from(w.0)))),
    ])
}

pub(crate) fn event_json(kind: &EventKind) -> Option<Json> {
    let c = |c: &Condition| n(condition_code(*c));
    Some(match kind {
        EventKind::WoundCreated { target, part, kind, severity } => obj(vec![
            ("actor", n(target.0)),
            ("kind", s("wound-created")),
            ("part", n(part.0)),
            ("severity", n(*severity)),
            ("wound", n(kind.0)),
        ]),
        EventKind::PartConditionChanged { actor, part, from, to } => obj(vec![
            ("actor", n(actor.0)),
            ("from", c(from)),
            ("kind", s("condition-changed")),
            ("part", n(part.0)),
            ("to", c(to)),
        ]),
        EventKind::PartSevered { actor, part, .. } => {
            obj(vec![("actor", n(actor.0)), ("kind", s("part-severed")), ("part", n(part.0))])
        }
        EventKind::PartDestroyed { actor, part, .. } => {
            obj(vec![("actor", n(actor.0)), ("kind", s("part-destroyed")), ("part", n(part.0))])
        }
        EventKind::ItemDropped { actor, equipment, slot } => obj(vec![
            ("actor", n(actor.0)),
            ("equipment", n(equipment.0)),
            ("kind", s("item-dropped")),
            ("slot", n(slot.0)),
        ]),
        EventKind::WeaponDrawn { actor, equipment, part } => obj(vec![
            ("actor", n(actor.0)),
            ("equipment", n(equipment.0)),
            ("kind", s("weapon-drawn")),
            ("part", n(part.0)),
        ]),
        EventKind::ItemRecovered { actor, equipment, part } => obj(vec![
            ("actor", n(actor.0)),
            ("equipment", n(equipment.0)),
            ("kind", s("item-recovered")),
            ("part", n(part.0)),
        ]),
        EventKind::DamageApplied { target, part, channel, amount, vitality, .. } => obj(vec![
            ("actor", n(target.0)),
            ("amount", n(*amount)),
            ("channel", n(channel.0)),
            ("kind", s("damage-applied")),
            ("part", n(part.map_or(-1, |p| i64::from(p.0)))),
            ("vitality", n(*vitality)),
        ]),
        EventKind::Treated { actor, part, wound, .. } => obj(vec![
            ("actor", n(actor.0)),
            ("kind", s("treated")),
            ("part", n(part.map_or(-1, |p| i64::from(p.0)))),
            ("wound", n(wound.map_or(-1, |w| i64::from(w.0)))),
        ]),
        EventKind::Died { actor, .. } => obj(vec![("actor", n(actor.0)), ("kind", s("died"))]),
        EventKind::Downed { actor, .. } => obj(vec![("actor", n(actor.0)), ("kind", s("downed"))]),
        EventKind::AnatomyChanged {
            actor,
            live_heads,
            working_heads,
            live_eyes,
            working_eyes,
            sight,
        } => obj(vec![
            ("actor", n(actor.0)),
            ("kind", s("anatomy-changed")),
            ("live_eyes", n(*live_eyes)),
            ("live_heads", n(*live_heads)),
            ("sight", Json::Bool(*sight)),
            ("working_eyes", n(*working_eyes)),
            ("working_heads", n(*working_heads)),
        ]),
        _ => return None,
    })
}

/// The anatomy projection of every combatant, in actor order.
pub(crate) fn actor_objects(battle: &Battle<'static>, pack: &BattlePack) -> Vec<Json> {
    let core = &pack.core;
    let carry = battle.carryover();
    battle
            .state()
            .actors
            .iter()
            .zip(carry.iter())
            .map(|(a, c)| {
                let anatomy = a.anatomy.map_or(Json::Null, |(lh, wh, le, we, sight)| {
                    obj(vec![
                        ("live_eyes", n(le)),
                        ("live_heads", n(lh)),
                        ("sight", Json::Bool(sight)),
                        ("working_eyes", n(we)),
                        ("working_heads", n(wh)),
                    ])
                });
                let blood = core.blood.map_or(Json::Null, |g| n(a.gauges[g.index()].cur));
                let carryover = obj(vec![
                    ("alive", Json::Bool(c.alive)),
                    ("broken", arr(c.broken.iter().map(|p| n(p.0)).collect())),
                    ("dropped", arr(c.dropped.iter().map(|s| n(s.0)).collect())),
                    ("equipment", arr(c.equipment.iter().map(eq_json).collect())),
                    ("injuries", arr(c.injuries.iter().map(injury_json).collect())),
                    ("lost_equipment", arr(c.lost_equipment.iter().map(eq_json).collect())),
                    ("next_injury", n(c.next_injury)),
                    ("status", s(life_name(c.status))),
                ]);
                obj(vec![
                    ("anatomy", anatomy),
                    ("blood", blood),
                    (
                        "capacities",
                        arr(a.capacities.iter().map(|&v| n(v)).collect()),
                    ),
                    ("carryover", carryover),
                    (
                        "gear",
                        arr(a
                            .gear
                            .iter()
                            .map(|g| {
                                obj(vec![
                                    ("def", n(g.def.0)),
                                    ("dropped", Json::Bool(g.dropped_at.is_some())),
                                    ("grips", n(g.grips as i64)),
                                    ("integrity", n(g.integrity)),
                                    ("lost", Json::Bool(g.lost)),
                                    ("part", n(g.part.map_or(-1, |p| i64::from(p.0)))),
                                    ("slot", n(g.slot.0)),
                                    ("usable", Json::Bool(g.usable)),
                                ])
                            })
                            .collect()),
                    ),
                    ("hands", n(a.hands)),
                    ("id", n(a.id.0)),
                    ("life", s(life_name(a.life))),
                    ("next_injury", n(a.next_injury)),
                    (
                        "parts",
                        arr(a
                            .parts
                            .iter()
                            .map(|p| {
                                obj(vec![
                                    ("bound", Json::Bool(p.bound)),
                                    ("condition", n(condition_code(p.condition))),
                                    ("damage", n(p.damage)),
                                    ("detached", Json::Bool(p.detached)),
                                    ("injury", n(p.injury.map_or(-1, |i| i64::from(i.0)))),
                                    ("prosthetic", n(p.prosthetic.map_or(-1, |x| i64::from(x.0)))),
                                ])
                            })
                            .collect()),
                    ),
                    ("vitality", n(a.gauges[core.vitality.index()].cur)),
                    (
                        "wounds",
                        arr(a
                            .wounds
                            .iter()
                            .map(|w| {
                                obj(vec![
                                    ("bled", n(w.bled)),
                                    ("care", n(w.care as i64)),
                                    ("id", n(w.id.0)),
                                    ("part", n(w.part.0)),
                                    ("severity", n(w.severity)),
                                    ("treated", Json::Bool(w.treated)),
                                    ("wound", n(w.wound.0)),
                                ])
                            })
                            .collect()),
                    ),
                ])
            })
            .collect()
}

impl BattleDomain {
    fn project_state(&self, st: &State) -> Json {
        let actors = actor_objects(&st.battle, st.pack);
        obj(vec![
            ("actors", arr(actors)),
            ("horizon", n(st.horizon)),
            ("over", Json::Bool(st.over)),
            ("params", st.params.clone()),
            ("schema", s(STATE_SCHEMA)),
        ])
    }

    /// The anatomical events logged since the last report, in log order.
    fn new_events(&self, st: &mut State, fallback: Option<&[a2_battle::Event]>) -> Vec<Json> {
        let events: &[a2_battle::Event] = match fallback {
            Some(events) => events,
            None => &st.battle.log().events,
        };
        let out = events.iter().skip(st.seen).filter_map(|e| event_json(&e.kind)).collect();
        st.seen = events.len();
        out
    }
}

impl Driver for BattleDomain {
    type State = State;

    fn name(&self) -> &'static str {
        "battle"
    }

    fn fields(&self) -> Vec<FieldCoverage> {
        // Exhaustive destructuring keeps this list in step with the driver state; the
        // engine's own fields are covered by the extraction register.
        fn _check(st: &State) {
            let State { battle: _, pack: _, horizon: _, params: _, seen: _, over: _ } = st;
        }
        vec![
            FieldCoverage { field: "battle", status: FieldStatus::Projected("actors") },
            FieldCoverage { field: "horizon", status: FieldStatus::Projected("horizon") },
            FieldCoverage { field: "over", status: FieldStatus::Projected("over") },
            FieldCoverage { field: "params", status: FieldStatus::Projected("params") },
            FieldCoverage {
                field: "pack",
                status: FieldStatus::Omitted("immutable rules built from the params"),
            },
            FieldCoverage {
                field: "seen",
                status: FieldStatus::Omitted("log cursor of the driver; events are reported per step"),
            },
        ]
    }

    fn init(&self, params: &Json) -> Result<State, StartError> {
        let ms = members(params).map_err(StartError::Malformed)?;
        match ms.iter().find(|(k, _)| k == "schema") {
            Some((_, Json::Str(t))) if t == PARAMS_SCHEMA => {}
            Some((_, Json::Str(_))) => return Err(StartError::Unsupported("schema-version".into())),
            _ => return Err(StartError::Malformed(E::WrongType)),
        }
        let p = parse_params(params).map_err(StartError::Malformed)?;
        if p.parts.len() > MAX_PARTS {
            return Err(StartError::Unsupported("wide-body".into()));
        }
        let (pack, setup) = build(&p)?;
        // The pack lives as long as the battle that borrows it; a verification process
        // builds a handful, so leaking is the simplest lifetime.
        let pack: &'static BattlePack = Box::leak(Box::new(pack));
        pack.validate_runtime()
            .map_err(|m| StartError::Refused(refusal_class(&m).to_string()))?;
        let battle = Battle::try_new(pack, &setup, Recorder::Log)
            .map_err(|m| StartError::Refused(refusal_class(&m).to_string()))?;
        let seen = battle.log().events.len();
        Ok(State { battle, pack, horizon: -1, params: params.clone(), seen, over: false })
    }

    fn load(&self, _projection: &Json) -> Result<State, StartError> {
        Err(StartError::Unsupported("battle-load".into()))
    }

    fn project(&self, st: &State) -> Json {
        self.project_state(st)
    }

    fn validity(&self, st: &State) -> Result<(), String> {
        // The engine's own restore validation is its statement of a valid state.
        Battle::try_restore(st.pack, &st.battle.snapshot()).map(|_| ()).map_err(|m| {
            match refusal_class(&m) {
                "unclassified" => "invalid-state".to_string(),
                class => class.to_string(),
            }
        })
    }

    fn step(&self, st: &mut State, input: &Json, _random: &mut Random) -> Result<Stepped, ErrorCode> {
        let [(name, args)] = members(input)? else { return Err(E::WrongType) };
        let plain = |result: ResultClass, events: Vec<Json>| Stepped {
            input: input.clone(),
            result,
            events,
        };
        match name.as_str() {
            "advance" => {
                let to = int(exact(args, &["to"])?[0])?;
                if to < 0 {
                    return Err(E::OutOfRange);
                }
                let to = i64::from(to);
                if to < st.horizon {
                    return Ok(plain(ResultClass::Refused("time-regression".into()), vec![]));
                }
                let mut finished: Option<Vec<a2_battle::Event>> = None;
                if !st.over {
                    loop {
                        match st.battle.advance_through(to as u32, 1_000_000) {
                            a2_battle::engine::BoundedStep::Need(request) => {
                                let intent =
                                    Doctrine::new(st.pack).choose(&request.view);
                                st.battle
                                    .submit(request.actor, intent)
                                    .expect("the doctrine's choice is legal");
                            }
                            a2_battle::engine::BoundedStep::Done(outcome) => {
                                st.over = true;
                                finished = Some(outcome.log.events);
                                break;
                            }
                            a2_battle::engine::BoundedStep::Yield { .. } => break,
                        }
                    }
                }
                st.horizon = to;
                let events = self.new_events(st, finished.as_deref());
                let result = if st.over { ResultClass::Ended } else {
                    ResultClass::Applied(obj(vec![]))
                };
                Ok(plain(result, events))
            }
            "destroy" => {
                let a = exact(args, &["actor", "part"])?;
                let (actor, part) = (int(a[0])?, int(a[1])?);
                let (Ok(actor), Ok(part)) = (u16::try_from(actor), u8::try_from(part)) else {
                    return Err(E::OutOfRange);
                };
                let verdict = st.battle.apply_boundary(
                    st.horizon.max(0) as u32,
                    BoundaryEvent::PartDestroyed { actor: ActorId(actor), part: PartId(part) },
                );
                let events = self.new_events(st, None);
                Ok(match verdict {
                    Ok(()) => plain(ResultClass::Applied(obj(vec![])), events),
                    Err(m) => plain(ResultClass::Refused(refusal_class(&m).to_string()), events),
                })
            }
            "medical-death" => {
                let a = exact(args, &["actor"])?;
                let Ok(actor) = u16::try_from(int(a[0])?) else { return Err(E::OutOfRange) };
                let verdict = st
                    .battle
                    .apply_boundary(st.horizon.max(0) as u32, BoundaryEvent::MedicalDeath { actor: ActorId(actor) });
                let events = self.new_events(st, None);
                Ok(match verdict {
                    Ok(()) => plain(ResultClass::Applied(obj(vec![])), events),
                    Err(m) => plain(ResultClass::Refused(refusal_class(&m).to_string()), events),
                })
            }
            _ => Err(E::UnknownOp),
        }
    }

    fn panic_class(&self, message: &str) -> Option<&'static str> {
        if message.contains("overflow") {
            Some("arithmetic-overflow")
        } else if message.contains("index out of bounds") {
            Some("index-out-of-bounds")
        } else if message.contains("must be unique") || message.contains("must") {
            Some("setup-contract")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::{init_record, step_record, validate_record};
    use crate::trace::parse_case;
    use crate::wire2::encode_record;

    fn corpus(name: &str) -> String {
        let path = format!("{}/../corpus/battle/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// Every authored case builds or is refused by a named class, validates, and steps
    /// without an integrity failure: the production half of the corpus is sound by itself.
    #[test]
    fn corpus_cases_run_on_production_without_integrity_failures() {
        use crate::wire::ResultClass;
        let text = corpus("anatomy.trace.jsonl");
        let mut built = 0;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let case = parse_case(line).expect("case parses");
            let (rec, state) = init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
            if let ResultClass::Refused(class) = &rec.result {
                assert_ne!(class, "unclassified", "{}: refusal names no class", case.id);
                continue;
            }
            let mut state = state.expect("an applied init builds a state");
            built += 1;
            let valid = validate_record(&CLEAN, &case.id, case.profile, &state);
            assert!(matches!(valid.result, ResultClass::Applied(_)), "{}: invalid at entry", case.id);
            for (i, step) in case.steps.iter().enumerate() {
                let id = format!("{}.s{}", case.id, i + 1);
                let rec = step_record(&CLEAN, &id, case.profile, &mut state, &step.input, &step.random)
                    .expect("step");
                assert!(
                    !matches!(rec.result, ResultClass::IntegrityFailure(_)),
                    "{id}: {:?}",
                    rec.result
                );
            }
        }
        assert!(built >= 25, "the corpus builds most of its cases ({built})");
    }

    #[test]
    fn dangling_body_table_references_have_named_refusals() {
        use crate::wire::ResultClass;
        for line in corpus("anatomy.trace.jsonl")
            .lines()
            .filter(|line| {
                line.contains("\"id\":\"body-dangling-tag\"")
                    || line.contains("\"id\":\"body-dangling-capacity\"")
                    || line.contains("\"id\":\"body-dangling-slot\"")
            })
        {
            let case = parse_case(line).expect("case parses");
            let expected = match case.id.as_str() {
                "body-dangling-tag" => "invalid-tag-reference",
                "body-dangling-capacity" => "invalid-capacity-reference",
                "body-dangling-slot" => "invalid-slot-reference",
                _ => panic!("unexpected reference case {}", case.id),
            };
            let (record, state) =
                init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
            assert!(matches!(record.result, ResultClass::Refused(ref class) if class == expected),
                "{}: expected {expected}, got {:?}", case.id, record.result);
            assert!(state.is_none(), "{}: refused input created a battle", case.id);
        }
    }

    /// Values too wide for `PartId` are refused before conversion; representable dangling
    /// parents remain the engine validator's semantic rejection.
    #[test]
    fn parent_ids_respect_engine_width_before_narrowing() {
        use crate::wire::ResultClass;
        for line in corpus("anatomy.trace.jsonl").lines().filter(|line| {
            line.contains("\"id\":\"body-dangling-parent\"")
                || line.contains("\"id\":\"body-parent-width-control\"")
                || line.contains("\"id\":\"body-parent-width-wraparound\"")
        }) {
            let case = parse_case(line).expect("case parses");
            let (record, state) = init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
            match case.id.as_str() {
                "body-dangling-parent" => {
                    assert!(matches!(record.result, ResultClass::Refused(ref class) if class == "dangling-parent"));
                    assert!(state.is_none());
                }
                "body-parent-width-control" => {
                    assert!(matches!(record.result, ResultClass::Applied(_)));
                    assert!(state.is_some());
                }
                "body-parent-width-wraparound" => {
                    assert!(matches!(record.result, ResultClass::Refused(ref class) if class == "unrepresentable-parent-id"),
                        "unexpected wrapped-parent result: {:?}", record.result);
                    assert!(state.is_none());
                }
                _ => panic!("unexpected parent boundary case {}", case.id),
            }
        }
    }

    /// The projection carries a key for every field the driver claims and nothing else.
    #[test]
    fn projection_matches_the_claimed_fields() {
        let text = corpus("anatomy.trace.jsonl");
        let line = text.lines().next().expect("a case");
        let case = parse_case(line).expect("case parses");
        let (_, state) = init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
        let state = state.expect("state");
        assert_eq!(crate::driver::coverage_gaps(&CLEAN, &state), Vec::new());
    }

    /// Debug aid: prints the production side of every case in the file named by
    /// `BATTLE_TRACE`, one record per line. Does nothing when the variable is unset.
    #[test]
    fn print_production_records() {
        let Ok(path) = std::env::var("BATTLE_TRACE") else { return };
        let text = std::fs::read_to_string(path).expect("case file");
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let case = parse_case(line).expect("case parses");
            let (rec, state) = init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
            println!("{}", encode_record(&rec));
            let Some(mut state) = state else { continue };
            println!("{}", encode_record(&validate_record(&CLEAN, &case.id, case.profile, &state)));
            for (i, step) in case.steps.iter().enumerate() {
                let id = format!("{}.s{}", case.id, i + 1);
                let rec = step_record(&CLEAN, &id, case.profile, &mut state, &step.input, &step.random)
                    .expect("step");
                println!("{}", encode_record(&rec));
            }
        }
    }
}

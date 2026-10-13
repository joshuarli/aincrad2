//! The `battle-fight` stateful domain: the timeline of the real `a2_battle` engine (actions,
//! targeting, interception, source loss, released work, a decisive fall, the end of the
//! fight), driven only through its public API.
//!
//! The scenario is the anatomy scenario of the `battle` domain plus authored abilities,
//! clocks, placements and a tide rule. A controller's choices arrive as `submit` inputs;
//! the driver never lets the doctrine decide. Nothing here states an expected answer.

use a2_battle::engine::BoundaryEvent;
use a2_battle::pack::{
    AbilityDef, BattlePack, Delivery, DamageSpec, DoctrineDef, Effect, IntentKind, Interrupt,
    Power, StatusDef, TargetKind,
};
use a2_battle::state::{OccPhase, What};
use a2_battle::{
    AbilityId, AbilityInstanceId, ActionIntent, ActorId, Battle, ChannelId, DoctrineId, EventKind,
    LegalityReason, Recorder, Reject, ScriptAction, ScriptStep, ScriptWhen, SourceGeneration,
    SpeciesId, TagId, TargetSpec,
};

use crate::driver::{Driver, FieldCoverage, FieldStatus, Random, StartError, Stepped};
use crate::ops::battle::{
    EffectP, Params, actor_objects, arr, event_json, exact, flag, int, items, ints, members, n, obj,
    opt, parse_params, refusal_class, s, text,
};
use crate::wire::{ErrorCode, Json, ResultClass};

pub struct FightDomain;

pub static CLEAN: FightDomain = FightDomain;

const PARAMS_SCHEMA: &str = "battle-fight.params/1";
const STATE_SCHEMA: &str = "battle-fight/1";
const MAX_PARTS: usize = 30;

type E = ErrorCode;

struct AbilityP {
    active: i32,
    aimable: bool,
    charges: i32,
    cooldown: i32,
    delivery: String,
    delivery_ticks: i32,
    effects: Vec<(String, i32, i32)>,
    interrupt_by_damage: bool,
    reach: i32,
    recovery: i32,
    restricted: i32,
    shape: String,
    shape_arg: i32,
    startup: i32,
    target: String,
}

struct StepF {
    actor: i32,
    tick: i32,
    kind: String,
    channel: i32,
    power: i32,
}

struct FightP {
    abilities: Vec<AbilityP>,
    decisive: Vec<i32>,
    doctrines: i32,
    grants: Vec<(i32, Vec<i32>)>,
    placements: Vec<(i32, i32, i32)>,
    script: Vec<StepF>,
    sources: Vec<i32>,
    tide: (i32, i32, i32),
    wait: i32,
}

fn parse_fight(v: &Json) -> Result<FightP, E> {
    let f = exact(
        v,
        &["abilities", "decisive", "doctrines", "grants", "placements", "script", "sources", "tide", "wait"],
    )?;
    let mut abilities = Vec::new();
    for a in items(f[0])? {
        let a = exact(
            a,
            &[
                "active", "aimable", "charges", "cooldown", "delivery", "delivery_ticks", "effects",
                "interrupt_by_damage", "reach", "recovery", "restricted", "shape", "shape_arg",
                "startup", "target",
            ],
        )?;
        let mut effects = Vec::new();
        for e in items(a[6])? {
            let [(name, args)] = members(e)? else { return Err(E::WrongType) };
            match name.as_str() {
                "strike" => {
                    let x = exact(args, &["channel", "power"])?;
                    effects.push(("strike".to_string(), int(x[0])?, int(x[1])?));
                }
                "protect" => {
                    let x = exact(args, &["ticks"])?;
                    effects.push(("protect".to_string(), int(x[0])?, 0));
                }
                _ => return Err(E::UnknownOp),
            }
        }
        abilities.push(AbilityP {
            active: int(a[0])?,
            aimable: flag(a[1])?,
            charges: int(a[2])?,
            cooldown: int(a[3])?,
            delivery: text(a[4])?.to_string(),
            delivery_ticks: int(a[5])?,
            effects,
            interrupt_by_damage: flag(a[7])?,
            reach: int(a[8])?,
            recovery: int(a[9])?,
            restricted: int(a[10])?,
            shape: text(a[11])?.to_string(),
            shape_arg: int(a[12])?,
            startup: int(a[13])?,
            target: text(a[14])?.to_string(),
        });
    }
    let mut grants = Vec::new();
    for g in items(f[3])? {
        let g = exact(g, &["abilities", "equipment"])?;
        grants.push((int(g[1])?, ints(g[0])?));
    }
    let mut placements = Vec::new();
    for p in items(f[4])? {
        let p = exact(p, &["actor", "band", "slot"])?;
        placements.push((int(p[0])?, int(p[1])?, int(p[2])?));
    }
    let mut script = Vec::new();
    for st in items(f[5])? {
        let st = exact(st, &["actor", "effect", "tick"])?;
        let [(name, args)] = members(st[1])? else { return Err(E::WrongType) };
        let (kind, channel, power) = match name.as_str() {
            "strike" => {
                let x = exact(args, &["channel", "power"])?;
                ("strike", int(x[0])?, int(x[1])?)
            }
            "doctrine" => ("doctrine", int(exact(args, &["doctrine"])?[0])?, 0),
            "remove" => {
                exact(args, &[])?;
                ("remove", 0, 0)
            }
            _ => return Err(E::UnknownOp),
        };
        script.push(StepF {
            actor: int(st[0])?,
            tick: int(st[2])?,
            kind: kind.to_string(),
            channel,
            power,
        });
    }
    let tide = exact(f[7], &["bound", "step", "surging"])?;
    Ok(FightP {
        abilities,
        decisive: ints(f[1])?,
        doctrines: int(f[2])?,
        grants,
        placements,
        script,
        sources: ints(f[6])?,
        tide: (int(tide[0])?, int(tide[1])?, int(tide[2])?),
        wait: int(f[8])?,
    })
}

pub struct State {
    battle: Battle<'static>,
    pack: &'static BattlePack,
    horizon: i64,
    params: Json,
    seen: usize,
}

fn ability_def(a: &AbilityP, index: usize, wait: bool) -> AbilityDef {
    let target = match a.target.as_str() {
        "enemy" => TargetKind::Enemy,
        "ally" => TargetKind::Ally,
        _ => TargetKind::Own,
    };
    let shape = match a.shape.as_str() {
        "row" => a2_battle::expr::Selector::Row(a.shape_arg as u8),
        "lane" => a2_battle::expr::Selector::Lane(0),
        "enemies" => a2_battle::expr::Selector::Enemies,
        "allies" => a2_battle::expr::Selector::Allies,
        _ => a2_battle::expr::Selector::Enemy,
    };
    let delivery = match a.delivery.as_str() {
        "projectile" => Delivery::Projectile { travel_ticks: a.delivery_ticks as u32 },
        "sustained" => Delivery::Sustained { interval_ticks: a.delivery_ticks as u32 },
        _ => Delivery::Contact,
    };
    let effects = a
        .effects
        .iter()
        .map(|(kind, x, y)| {
            if kind == "strike" {
                Effect::Damage(DamageSpec {
                    guard_damage: 0,
                    local_tags: Vec::new(),
                    local_tissues: Vec::new(),
                    on_contact: Vec::new(),
                    on_guard: Vec::new(),
                    power: Power::Fixed(*y),
                    scale: 1000,
                    channel: Some(ChannelId(*x as u8)),
                    accuracy: 0,
                    penetration: 0,
                    unavoidable: false,
                    on_hit: Vec::new(),
                })
            } else {
                Effect::Protect { status: a2_battle::StatusId(0), ticks: *x as u32 }
            }
        })
        .collect();
    AbilityDef {
        delivery,
        restricted: opt(a.restricted).map(|t| TagId(t as u16)),
        name: if wait { "wait".to_string() } else { format!("ability{index}") },
        intents: if wait { vec![IntentKind::Idle] } else { vec![IntentKind::Damage] },
        startup: a.startup as u32,
        active: a.active as u32,
        recovery: a.recovery as u32,
        target,
        shape,
        reach: Some(a.reach as u8),
        effects,
        interrupt: Interrupt { by_stagger: false, by_damage: a.interrupt_by_damage, refund: false },
        cooldown: a.cooldown as u32,
        charges: a.charges as u8,
        aimable: a.aimable,
        ..AbilityDef::default()
    }
}

fn reason_class(r: LegalityReason) -> &'static str {
    use LegalityReason::*;
    match r {
        UnknownAbility => "unknown-ability",
        UnknownInstance => "unknown-instance",
        StaleSource => "stale-source",
        WrongClock => "wrong-clock",
        Cooldown => "cooldown",
        Spent => "spent",
        Unaffordable => "unaffordable",
        NoWeapon => "no-weapon",
        NoGrip => "no-grip",
        Unskilled => "unskilled",
        Sealed => "sealed",
        Requirement => "requirement",
        BadTarget => "bad-target",
        BadAim => "bad-aim",
        Compelled => "compelled",
        PartAbsent => "part-absent",
        PartLost => "part-lost",
        PartHidden => "part-hidden",
        PartUnreachable => "part-unreachable",
        PartProtected => "part-protected",
        BadStance => "bad-stance",
        BadZone => "bad-zone",
    }
}

fn phase_rank(p: OccPhase) -> i64 {
    match p {
        OccPhase::Script => 0,
        OccPhase::Expire => 1,
        OccPhase::Upkeep => 2,
        OccPhase::Cue => 3,
        OccPhase::Resolve => 4,
        OccPhase::Finish => 5,
        OccPhase::Ready => 6,
    }
}

fn what_json(w: &What) -> Option<Json> {
    let (a, c, g, kind) = match *w {
        What::Script(i) => (i64::from(i), 0, 0, "script"),
        What::Upkeep { actor } => (i64::from(actor), 0, 0, "upkeep"),
        What::Resolve { actor, clock, generation } => {
            (i64::from(actor), i64::from(clock), i64::from(generation), "resolve")
        }
        What::Finish { actor, clock, generation } => {
            (i64::from(actor), i64::from(clock), i64::from(generation), "finish")
        }
        What::Ready { actor, clock, generation } => {
            (i64::from(actor), i64::from(clock), i64::from(generation), "ready")
        }
        What::Work(i) => (i64::from(i), 0, 0, "work"),
        What::Expire { .. } | What::Cue { .. } => return None,
    };
    Some(obj(vec![("a", n(a)), ("c", n(c)), ("gen", n(g)), ("kind", s(kind))]))
}

fn action_json(a: &a2_battle::state::Action) -> Json {
    obj(vec![
        ("ability", n(a.ability.0)),
        ("aim", n(a.aim.map_or(-1, |t| i64::from(t.0)))),
        ("instance", n(a.instance.0)),
        ("part", n(a.part.map_or(-1, |p| i64::from(p.0)))),
        ("released", Json::Bool(a.released)),
        ("resolve_at", n(a.resolve_at)),
        ("source_part", n(a.source_part.map_or(-1, |p| i64::from(p.0)))),
        ("started", n(a.started)),
        ("target", n(a.target.map_or(-1, i64::from))),
        ("via", n(a.via.map_or(-1, i64::from))),
    ])
}

fn fx_json(f: &a2_battle::state::Fighter) -> Json {
    let phase = |p: a2_battle::state::Phase| match p {
        a2_battle::state::Phase::Idle => "idle",
        a2_battle::state::Phase::Startup => "startup",
        a2_battle::state::Phase::Active => "active",
        a2_battle::state::Phase::Recovery => "recovery",
    };
    obj(vec![
        ("assists", n(f.assists)),
        ("attackers", arr(f.attackers.iter().map(|a| n(*a)).collect())),
        ("band", n(f.band)),
        (
            "clocks",
            arr(f
                .clocks
                .iter()
                .map(|k| {
                    obj(vec![
                        ("action", k.action.as_ref().map_or(Json::Null, action_json)),
                        ("generation", n(k.generation)),
                        ("part", n(k.part.map_or(-1, |p| i64::from(p.0)))),
                        ("phase", s(phase(k.phase))),
                        ("ready_at", n(k.ready_at)),
                    ])
                })
                .collect()),
        ),
        ("dealt", n(f.dealt)),
        ("kills", n(f.kills)),
        (
            "known",
            arr(f
                .abilities
                .iter()
                .map(|k| {
                    obj(vec![
                        ("ability", n(k.ability.0)),
                        ("clock", n(k.clock.map_or(-1, i64::from))),
                        ("ready_at", n(k.ready_at)),
                        ("uses", n(k.uses)),
                        ("via", n(k.via.map_or(-1, i64::from))),
                    ])
                })
                .collect()),
        ),
        ("last_attacker", n(f.last_attacker.map_or(-1, i64::from))),
        ("last_hit", Json::Bool(f.last_hit)),
        (
            "part_by",
            arr(f
                .parts
                .iter()
                .enumerate()
                .filter_map(|(i, p)| p.by.map(|b| arr(vec![n(i as i64), n(b)])))
                .collect()),
        ),
        (
            "protecting",
            f.protecting.map_or(Json::Null, |(w, u)| arr(vec![n(w), n(u)])),
        ),
        ("slot", n(f.slot)),
        ("vitality_start", n(f.vitality_start)),
        (
            "wound_by",
            arr(f
                .wounds
                .iter()
                .filter_map(|w| w.by.map(|b| arr(vec![n(w.id.0), n(b)])))
                .collect()),
        ),
    ])
}

fn fight_event(kind: &EventKind) -> Option<Json> {
    let reason = |r: &a2_battle::record::InterruptionReason| match r {
        a2_battle::record::InterruptionReason::Interrupted => "interrupted",
        a2_battle::record::InterruptionReason::SourceLost => "source-lost",
        a2_battle::record::InterruptionReason::TargetLost => "target-lost",
        a2_battle::record::InterruptionReason::Control(_) => "control",
    };
    let by = |b: &Option<ActorId>| n(b.map_or(-1, |a| i64::from(a.0)));
    Some(match kind {
        EventKind::ActionStarted { actor, ability, target, aim, source } => obj(vec![
            ("ability", n(ability.0)),
            ("actor", n(actor.0)),
            ("aim", n(aim.map_or(-1, |t| i64::from(t.0)))),
            ("clock", n(source.clock)),
            ("kind", s("action-started")),
            ("target", n(target.map_or(-1, |t| i64::from(t.0)))),
        ]),
        EventKind::ActionResolved { actor, ability, .. } => obj(vec![
            ("ability", n(ability.0)),
            ("actor", n(actor.0)),
            ("kind", s("action-resolved")),
        ]),
        EventKind::AttackResolved { attacker, target, location, degree, .. } => obj(vec![
            ("attacker", n(attacker.0)),
            (
                "degree",
                s(if matches!(degree, a2_battle::Degree::Miss) { "miss" } else { "hit" }),
            ),
            ("kind", s("attack-resolved")),
            ("location", n(location.map_or(-1, |p| i64::from(p.0)))),
            ("target", n(target.0)),
        ]),
        EventKind::Intercepted { protector, protected, attacker } => obj(vec![
            ("attacker", n(attacker.0)),
            ("kind", s("intercepted")),
            ("protected", n(protected.0)),
            ("protector", n(protector.0)),
        ]),
        EventKind::ActionInterrupted { actor, ability, by: b, reason: r, .. } => obj(vec![
            ("ability", n(ability.0)),
            ("actor", n(actor.0)),
            ("by", by(b)),
            ("kind", s("action-interrupted")),
            ("reason", s(reason(r))),
        ]),
        EventKind::ActionLaunched { actor, ability, impact_at, .. } => obj(vec![
            ("ability", n(ability.0)),
            ("actor", n(actor.0)),
            ("impact_at", n(*impact_at)),
            ("kind", s("action-launched")),
        ]),
        EventKind::Died { actor, by: b } => {
            obj(vec![("actor", n(actor.0)), ("by", by(b)), ("kind", s("died"))])
        }
        EventKind::Downed { actor, by: b } => {
            obj(vec![("actor", n(actor.0)), ("by", by(b)), ("kind", s("downed"))])
        }
        EventKind::BossDefeated { actor, by: b, side } => obj(vec![
            ("actor", n(actor.0)),
            ("by", by(b)),
            ("kind", s("boss-defeated")),
            ("side", n(side.0)),
        ]),
        EventKind::TideChanged { from, to, .. } => {
            obj(vec![("from", n(*from)), ("kind", s("tide-changed")), ("to", n(*to))])
        }
        EventKind::PhaseEntered { actor, doctrine } => obj(vec![
            ("actor", n(actor.0)),
            ("doctrine", n(doctrine.0)),
            ("kind", s("phase-entered")),
        ]),
        EventKind::DamageApplied { target, by: b, part, channel, amount, vitality } => obj(vec![
            ("actor", n(target.0)),
            ("amount", n(*amount)),
            ("by", by(b)),
            ("channel", n(channel.0)),
            ("kind", s("damage-applied")),
            ("part", n(part.map_or(-1, |p| i64::from(p.0)))),
            ("vitality", n(*vitality)),
        ]),
        EventKind::SideResolved { side, result } => obj(vec![
            ("kind", s("side-resolved")),
            (
                "result",
                n(match result {
                    a2_battle::SideResult::Won => 0,
                    _ => 1,
                }),
            ),
            ("side", n(side.0)),
        ]),
        EventKind::BattleEnded { .. } => obj(vec![("kind", s("battle-ended"))]),
        other => return event_json(other),
    })
}

fn build_fight(p: &Params, f: &FightP) -> Result<(BattlePack, a2_battle::Setup), StartError> {
    let (mut pack, mut setup) = crate::ops::battle::build(p)?;
    pack.abilities = f
        .abilities
        .iter()
        .enumerate()
        .map(|(i, a)| ability_def(a, i, i as i32 == f.wait))
        .collect();
    pack.core.wait = AbilityId(f.wait as u16);
    if f.abilities.iter().any(|a| a.effects.iter().any(|e| e.0 == "protect")) {
        pack.statuses = vec![StatusDef { name: "ward".into(), ..StatusDef::default() }];
    }
    for (def, abilities) in &f.grants {
        pack.equipment[*def as usize].abilities =
            abilities.iter().map(|a| AbilityId(*a as u16)).collect();
    }
    for (k, part) in f.sources.iter().enumerate() {
        pack.bodies[0].parts[*part as usize].source = Some(k as u8);
    }
    pack.species[0].sources = (0..f.sources.len()).map(|k| format!("clock{k}")).collect();
    pack.bodies[0].engage = 64;
    pack.doctrines = (0..f.doctrines.max(1))
        .map(|i| DoctrineDef { name: format!("doctrine{i}"), ..DoctrineDef::default() })
        .collect();
    let mut decisive = pack.species[0].clone();
    decisive.decisive = true;
    decisive.name = "decisive".into();
    pack.species.push(decisive);
    pack.rules.tempo_tide_step = f.tide.1;
    pack.rules.tempo_tide_surging = f.tide.2;
    pack.rules.tempo_tide_bound = f.tide.0;
    if f.tide.0 > 0 {
        let r = &mut pack.rules;
        r.tempo_tide_pressing = 1;
        r.tempo_notice_drop = 1;
        r.tempo_notice_ambush = 2;
        r.tempo_heartened_share = 1;
        r.tempo_exultant_share = 2;
    }
    let bands = f.placements.iter().map(|p| p.1).max().unwrap_or(0) + 1;
    setup.arena.bands = bands as u8;
    for c in &mut setup.combatants {
        if let Some(p) = f.placements.iter().find(|p| p.0 == i32::from(c.id.0)) {
            c.placement.band = p.1 as u8;
            c.placement.slot = p.2 as u8;
        }
        if f.decisive.contains(&i32::from(c.id.0)) {
            c.species = SpeciesId(1);
        }
    }
    setup.script = f
        .script
        .iter()
        .map(|st| ScriptStep {
            when: ScriptWhen::At(st.tick as u32),
            action: match st.kind.as_str() {
                "remove" => ScriptAction::Remove(ActorId(st.actor as u16)),
                "doctrine" => ScriptAction::Doctrine(
                    ActorId(st.actor as u16),
                    DoctrineId(st.channel as u16),
                ),
                _ => ScriptAction::Effect(
                    ActorId(st.actor as u16),
                    Effect::Damage(DamageSpec {
                        guard_damage: 0,
                        local_tags: Vec::new(),
                        local_tissues: Vec::new(),
                        on_contact: Vec::new(),
                        on_guard: Vec::new(),
                        power: Power::Fixed(st.power),
                        scale: 1000,
                        channel: Some(ChannelId(st.channel as u8)),
                        accuracy: 0,
                        penetration: 0,
                        unavoidable: false,
                        on_hit: Vec::new(),
                    }),
                ),
            },
        })
        .collect();
    Ok((pack, setup))
}

impl FightDomain {
    fn project(&self, st: &State) -> Json {
        let battle = &st.battle;
        let engine = battle.state();
        let mut actors = actor_objects(battle, st.pack);
        for (a, f) in actors.iter_mut().zip(engine.actors.iter()) {
            if let Json::Obj(ms) = a {
                let at = ms.iter().position(|(k, _)| k == "gear").unwrap_or(ms.len());
                ms.insert(at, ("fx".to_string(), fx_json(f)));
            }
        }
        let mut queue: Vec<_> = engine.queue.iter().map(|r| r.0).collect();
        queue.sort();
        let queue: Vec<Json> = queue
            .iter()
            .filter_map(|o| {
                what_json(&o.what).map(|w| {
                    obj(vec![
                        ("phase", n(phase_rank(o.phase))),
                        ("source", n(o.source)),
                        ("tick", n(o.tick)),
                        ("what", w),
                    ])
                })
            })
            .collect();
        let friendly = engine
            .social
            .iter()
            .filter(|e| matches!(e.kind, a2_battle::SocialKind::FriendlyFire))
            .count();
        obj(vec![
            ("actors", arr(actors)),
            (
                "deaths",
                arr(engine
                    .deaths
                    .iter()
                    .map(|d| arr(vec![n(d.target.0), n(d.by.map_or(-1, |b| i64::from(b.0)))]))
                    .collect()),
            ),
            ("friendly", n(friendly as i64)),
            ("horizon", n(st.horizon)),
            ("now", n(engine.now)),
            ("over", Json::Bool(engine.over)),
            ("params", st.params.clone()),
            (
                "pending",
                engine
                    .pending
                    .map_or(Json::Null, |(a, c)| arr(vec![n(a), n(c)])),
            ),
            (
                "phases",
                arr(engine
                    .phases
                    .iter()
                    .map(|p| {
                        obj(vec![
                            ("actor", n(p.actor.0)),
                            ("doctrine", n(p.doctrine.0)),
                            ("observers", arr(p.observers.iter().map(|o| n(o.0)).collect())),
                        ])
                    })
                    .collect()),
            ),
            ("queue", arr(queue)),
            ("schema", s(STATE_SCHEMA)),
            ("tide", n(engine.tempo.tide)),
            (
                "work",
                arr(engine
                    .work
                    .iter()
                    .map(|w| {
                        w.as_ref().map_or(Json::Null, |w| {
                            obj(vec![
                                ("action", action_json(&w.action)),
                                ("actor", n(w.actor)),
                                ("clock", n(w.clock)),
                                ("source_generation", n(w.source_generation)),
                                ("until", n(w.until)),
                            ])
                        })
                    })
                    .collect()),
            ),
        ])
    }

    fn events(&self, st: &mut State) -> Vec<Json> {
        let log = &st.battle.log().events;
        let out = log.iter().skip(st.seen).filter_map(|e| fight_event(&e.kind)).collect();
        st.seen = log.len();
        out
    }
}

impl Driver for FightDomain {
    type State = State;

    fn name(&self) -> &'static str {
        "battle-fight"
    }

    fn fields(&self) -> Vec<FieldCoverage> {
        fn _check(st: &State) {
            let State { battle: _, pack: _, horizon: _, params: _, seen: _ } = st;
        }
        vec![
            FieldCoverage { field: "battle", status: FieldStatus::Projected("actors") },
            FieldCoverage { field: "horizon", status: FieldStatus::Projected("horizon") },
            FieldCoverage { field: "params", status: FieldStatus::Projected("params") },
            FieldCoverage { field: "pack", status: FieldStatus::Omitted("immutable rules built from the params") },
            FieldCoverage { field: "seen", status: FieldStatus::Omitted("log cursor of the driver") },
        ]
    }

    fn init(&self, params: &Json) -> Result<State, StartError> {
        let ms = members(params).map_err(StartError::Malformed)?;
        match ms.iter().find(|(k, _)| k == "schema") {
            Some((_, Json::Str(t))) if t == PARAMS_SCHEMA => {}
            Some((_, Json::Str(_))) => return Err(StartError::Unsupported("schema-version".into())),
            _ => return Err(StartError::Malformed(E::WrongType)),
        }
        let top = exact(params, &["anatomy", "fight", "schema"]).map_err(StartError::Malformed)?;
        let p = parse_params(top[0]).map_err(StartError::Malformed)?;
        let f = parse_fight(top[1]).map_err(StartError::Malformed)?;
        if p.parts.len() > MAX_PARTS {
            return Err(StartError::Unsupported("wide-body".into()));
        }
        let _ = EffectP::Rearm;
        let (pack, setup) = build_fight(&p, &f)?;
        let pack: &'static BattlePack = Box::leak(Box::new(pack));
        pack.validate_runtime()
            .map_err(|m| StartError::Refused(refusal_class(&m).to_string()))?;
        let battle = Battle::try_new(pack, &setup, Recorder::Log)
            .map_err(|m| StartError::Refused(refusal_class(&m).to_string()))?;
        let seen = battle.log().events.len();
        Ok(State { battle, pack, horizon: -1, params: params.clone(), seen })
    }

    fn load(&self, _projection: &Json) -> Result<State, StartError> {
        Err(StartError::Unsupported("battle-load".into()))
    }

    fn project(&self, st: &State) -> Json {
        FightDomain::project(self, st)
    }

    fn validity(&self, st: &State) -> Result<(), String> {
        Battle::try_restore(st.pack, &st.battle.snapshot())
            .map(|_| ())
            .map_err(|_| "invalid-state".to_string())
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
                if st.battle.state().pending.is_some() && !st.battle.is_over() {
                    return Ok(plain(ResultClass::Refused("decision-pending".into()), vec![]));
                }
                let mut finished: Option<Vec<a2_battle::Event>> = None;
                if !st.battle.is_over() {
                    if let a2_battle::engine::BoundedStep::Done(outcome) =
                        st.battle.advance_through(to as u32, 1_000_000)
                    {
                        // Done moves the log into the outcome.
                        finished = Some(outcome.log.events);
                    }
                }
                st.horizon = to;
                let events = match finished {
                    Some(log) => {
                        let out = log.iter().skip(st.seen).filter_map(|e| fight_event(&e.kind)).collect();
                        st.seen = log.len();
                        out
                    }
                    None => self.events(st),
                };
                let over = st.battle.is_over();
                Ok(plain(
                    if over { ResultClass::Ended } else { ResultClass::Applied(obj(vec![])) },
                    events,
                ))
            }
            "submit" => {
                let a = exact(
                    args,
                    &["ability", "actor", "aim", "generation", "instance", "part", "target"],
                )?;
                let (ability, actor, aim, generation, instance, part, target) = (
                    int(a[0])?, int(a[1])?, int(a[2])?, int(a[3])?, int(a[4])?, int(a[5])?, int(a[6])?,
                );
                let targets = if target < 0 {
                    TargetSpec::SelfOnly
                } else if part >= 0 {
                    TargetSpec::Part { actor: ActorId(target as u16), part: a2_battle::PartId(part as u8) }
                } else {
                    TargetSpec::Actors(vec![ActorId(target as u16)])
                };
                let intent = ActionIntent {
                    instance: AbilityInstanceId(instance as u32),
                    generation: SourceGeneration(generation as u32),
                    ability: AbilityId(ability as u16),
                    targets,
                    aim: opt(aim).map(|t| TagId(t as u16)),
                    stance: None,
                };
                let verdict = st.battle.submit(ActorId(actor as u16), intent);
                let events = self.events(st);
                Ok(match verdict {
                    Ok(()) => plain(ResultClass::Applied(obj(vec![])), events),
                    Err(Reject::NotYourTurn) => plain(ResultClass::Refused("not-your-turn".into()), events),
                    Err(Reject::BattleEnded) => plain(ResultClass::Refused("battle-ended".into()), events),
                    Err(Reject::IllegalIntent(r)) => {
                        plain(ResultClass::Refused(reason_class(r).into()), events)
                    }
                })
            }
            "destroy" | "medical-death" => {
                let destroy = name == "destroy";
                let a = exact(args, if destroy { &["actor", "part"] } else { &["actor"] })?;
                let Ok(actor) = u16::try_from(int(a[0])?) else { return Err(E::OutOfRange) };
                let tick = st.horizon.max(0) as u32;
                let event = if destroy {
                    let Ok(part) = u8::try_from(int(a[1])?) else { return Err(E::OutOfRange) };
                    BoundaryEvent::PartDestroyed { actor: ActorId(actor), part: a2_battle::PartId(part) }
                } else {
                    BoundaryEvent::MedicalDeath { actor: ActorId(actor) }
                };
                let verdict = st.battle.apply_boundary(tick, event);
                let events = self.events(st);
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
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::{init_record, step_record};
    use crate::trace::parse_case;
    use crate::wire2::encode_record;

    fn source_loss_events(id: &str) -> Vec<Json> {
        let path = format!("{}/../corpus/battle/fight.trace.jsonl", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let line = text
            .lines()
            .find(|line| line.contains(&format!("\"id\":\"{id}\"")))
            .unwrap_or_else(|| panic!("missing fight trace {id}"));
        let case = parse_case(line).expect("case parses");
        let (_, state) = init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
        let mut state = state.expect("fight builds");
        let mut events = Vec::new();
        for (index, step) in case.steps.iter().enumerate() {
            let record = step_record(
                &CLEAN,
                &format!("{}.s{}", case.id, index + 1),
                case.profile,
                &mut state,
                &step.input,
                &step.random,
            )
            .expect("step");
            assert!(!matches!(record.result, ResultClass::IntegrityFailure(_)), "{}", case.id);
            events.extend(record.events);
        }
        events
    }

    fn fight_case_post(id: &str) -> Json {
        let path = format!("{}/../corpus/battle/fight.trace.jsonl", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let line = text
            .lines()
            .find(|line| line.contains(&format!("\"id\":\"{id}\"")))
            .unwrap_or_else(|| panic!("missing fight trace {id}"));
        let case = parse_case(line).expect("case parses");
        let (_, state) = init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
        let mut state = state.expect("fight builds");
        let mut post = Json::Null;
        for (index, step) in case.steps.iter().enumerate() {
            let record = step_record(
                &CLEAN,
                &format!("{}.s{}", case.id, index + 1),
                case.profile,
                &mut state,
                &step.input,
                &step.random,
            )
            .expect("step");
            assert!(matches!(&record.result, ResultClass::Applied(_) | ResultClass::Ended), "{}: {:?}", case.id, record.result);
            post = record.post;
        }
        post
    }

    fn event_field<'a>(event: &'a Json, name: &str) -> Option<&'a Json> {
        match event {
            Json::Obj(fields) => fields.iter().find(|(key, _)| key == name).map(|(_, value)| value),
            _ => None,
        }
    }

    fn event_is(event: &Json, kind: &str, actor: i64, ability: i64) -> bool {
        event_field(event, "kind") == Some(&Json::Str(kind.into()))
            && event_field(event, "actor") == Some(&Json::Num(actor.to_string()))
            && event_field(event, "ability") == Some(&Json::Num(ability.to_string()))
    }

    /// A same-side victim helper remains in attacker history and receives an assist when
    /// the opposing side's last attacker causes death.
    #[test]
    fn same_side_helper_is_currently_credited_an_assist() {
        let post = fight_case_post("f-same-side-helper-credited");
        let Json::Arr(actors) = event_field(&post, "actors").expect("actors projection") else {
            panic!("actors projection is not an array");
        };
        let killer = event_field(&actors[0], "fx").expect("killer stats");
        let victim = event_field(&actors[1], "fx").expect("victim stats");
        let helper = event_field(&actors[2], "fx").expect("helper stats");

        assert_eq!(event_field(victim, "attackers"), Some(&Json::Arr(vec![Json::Num("0".into()), Json::Num("2".into())])));
        assert_eq!(event_field(victim, "last_attacker"), Some(&Json::Num("0".into())));
        assert_eq!(event_field(killer, "kills"), Some(&Json::Num("1".into())));
        assert_eq!(event_field(killer, "last_hit"), Some(&Json::Bool(true)));
        assert_eq!(event_field(helper, "assists"), Some(&Json::Num("1".into())));
    }

    /// Both decisive falls emit one milestone and tide change before the killer's next
    /// attack decision; the surviving guard keeps the fight open between them.
    #[test]
    fn decisive_falls_change_tide_before_the_next_attack() {
        let events = source_loss_events("f-second-boss-fall-reaches-the-bound");
        let positions = |matches: &dyn Fn(&Json) -> bool| {
            events.iter().enumerate().filter_map(|(index, event)| matches(event).then_some(index)).collect::<Vec<_>>()
        };
        let boss_falls = positions(&|event| event_field(event, "kind") == Some(&Json::Str("boss-defeated".into())));
        let tide_changes = positions(&|event| event_field(event, "kind") == Some(&Json::Str("tide-changed".into())));
        let attacks = positions(&|event| {
            event_field(event, "kind") == Some(&Json::Str("action-started".into()))
                && event_field(event, "actor") == Some(&Json::Num("0".into()))
                && event_field(event, "ability") == Some(&Json::Num("5".into()))
        });
        assert_eq!(boss_falls.len(), 2);
        assert_eq!(tide_changes.len(), 2);
        assert_eq!(attacks.len(), 2);
        assert!(attacks[0] < boss_falls[0] && boss_falls[0] < tide_changes[0]);
        assert!(tide_changes[0] < attacks[1] && attacks[1] < boss_falls[1] && boss_falls[1] < tide_changes[1]);

        let post = fight_case_post("f-second-boss-fall-reaches-the-bound");
        let Json::Arr(actors) = event_field(&post, "actors").expect("actors projection") else {
            panic!("actors projection is not an array");
        };
        assert_eq!(event_field(&actors[1], "life"), Some(&Json::Str("dead".into())));
        assert_eq!(event_field(&actors[2], "life"), Some(&Json::Str("active".into())));
        assert_eq!(event_field(&actors[3], "life"), Some(&Json::Str("dead".into())));
        assert_eq!(event_field(&post, "tide"), Some(&Json::Num("100".into())));
    }

    /// When one side holds the field, its downed opponents are settled in actor order.
    #[test]
    fn held_field_settles_multiple_downed_opponents_in_actor_order() {
        let events = source_loss_events("f-held-field-ends-the-downed");
        let deaths: Vec<_> = events
            .iter()
            .filter(|event| event_field(event, "kind") == Some(&Json::Str("died".into())))
            .map(|event| event_field(event, "actor").cloned().expect("death actor"))
            .collect();
        assert_eq!(deaths, [Json::Num("1".into()), Json::Num("2".into())]);

        let post = fight_case_post("f-held-field-ends-the-downed");
        let Json::Arr(actors) = event_field(&post, "actors").expect("actors projection") else {
            panic!("actors projection is not an array");
        };
        assert_eq!(event_field(&actors[0], "life"), Some(&Json::Str("active".into())));
        assert_eq!(event_field(&actors[1], "life"), Some(&Json::Str("dead".into())));
        assert_eq!(event_field(&actors[2], "life"), Some(&Json::Str("dead".into())));
        assert_eq!(event_field(&post, "over"), Some(&Json::Bool(true)));
    }

    /// The severed clock cancels its startup action and never starts it again; its intact
    /// source control resolves the same action normally.
    #[test]
    fn source_loss_cancels_startup_and_keeps_the_intact_source_control() {
        let lost = source_loss_events("f-tail-lash-cut-in-startup");
        let lash_starts: Vec<_> = lost
            .iter()
            .filter(|event| {
                event_is(event, "action-started", 1, 1)
                    && event_field(event, "clock") == Some(&Json::Num("1".into()))
            })
            .collect();
        assert_eq!(lash_starts.len(), 1, "the lost clock starts no later action");
        assert!(lost.iter().any(|event| {
            event_is(event, "action-interrupted", 1, 1)
                && event_field(event, "reason") == Some(&Json::Str("source-lost".into()))
        }));
        assert!(!lost
            .iter()
            .any(|event| event_is(event, "action-resolved", 1, 1)));

        let control = source_loss_events("f-tail-lash-control");
        assert!(control
            .iter()
            .any(|event| event_is(event, "action-resolved", 1, 1)));
    }

    /// Debug aid: prints the events of every step of the cases in `FIGHT_TRACE`.
    #[test]
    fn print_production_events() {
        let Ok(path) = std::env::var("FIGHT_TRACE") else { return };
        let text = std::fs::read_to_string(path).expect("case file");
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let case = parse_case(line).expect("case parses");
            println!("== {}", case.id);
            let (_, state) = init_record(&CLEAN, &case.id, case.profile, &case.params).expect("init");
            let Some(mut state) = state else { continue };
            for (i, step) in case.steps.iter().enumerate() {
                let rec = step_record(&CLEAN, &format!("{}.s{}", case.id, i + 1), case.profile, &mut state, &step.input, &step.random).expect("step");
                let ev: Vec<String> = rec
                    .events
                    .iter()
                    .map(|e| {
                        let t = crate::wire::encode_json(e);
                        let kind = t.split("\"kind\":\"").nth(1).unwrap_or("").split('"').next().unwrap_or("");
                        let hint = ["actor", "attacker", "location", "reason", "to", "by"]
                            .iter()
                            .filter_map(|k| {
                                t.split(&format!("\"{k}\":")).nth(1).map(|r| format!("{k}={}", r.split([',', '}']).next().unwrap_or("")))
                            })
                            .collect::<Vec<_>>()
                            .join(",");
                        format!("{kind}[{hint}]")
                    })
                    .collect();
                println!("{} {} {}", encode_record(&rec).len() > 0, crate::wire::encode_result(&rec.result), ev.join(" "));
            }
        }
    }
}

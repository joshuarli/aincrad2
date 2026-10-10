//! Deterministic battle-only qualification rows over joint axes and authored boss cells.
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};

use a2_battle::pack::{BattlePack, BodyPlanDef, EquipKind, IntentKind};
use a2_battle::record::{ActionSource, Event, EventKind};
use a2_battle::scenario::{Cell, MatrixOption, Scenario};
use a2_battle::state::{ControlScope, Fighter, PartState};
use a2_battle::*;
use a2_battlelab::lab::{Lab, Result, Sources};
use a2_battlelab::tournament;
use serde_json::{json, Value};

struct Options { sources: Sources, seeds: u32, first_seed: u64, limit_cells: Option<usize>, suite: String }

fn options() -> Result<Options> {
    let mut out = Options { sources: Sources::default(), seeds: 3, first_seed: 1, limit_cells: None, suite: "all".into() };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().ok_or_else(|| format!("{arg} requires a value"))?;
        match arg.as_str() {
            "--content" => out.sources.content = value.into(),
            "--layer" => out.sources.layer = value.into(),
            "--scenarios" => out.sources.scenarios = value.into(),
            "--text" => out.sources.text = value.into(),
            "--seeds" => out.seeds = value.parse()?,
            "--first-seed" => out.first_seed = value.parse()?,
            "--limit-cells" => out.limit_cells = Some(value.parse()?),
            "--suite" => out.suite = value,
            _ => return Err(format!("unknown argument {arg}").into()),
        }
    }
    if out.seeds == 0 || out.limit_cells == Some(0) { return Err("seeds and cell limit must be positive".into()); }
    if !matches!(out.suite.as_str(),"all"|"joint"|"boss") { return Err("suite must be all, joint or boss".into()); }
    out.first_seed.checked_add(u64::from(out.seeds) - 1).ok_or("seed range overflows")?;
    Ok(out)
}

fn line(out: &mut impl Write, value: &Value) -> Result<()> {
    serde_json::to_writer(&mut *out, value)?;
    writeln!(out)?;
    Ok(())
}

fn digest<T: serde::Serialize>(value: &T) -> Result<String> {
    Ok(blake3::hash(&serde_json::to_vec(value)?).to_hex().to_string())
}

// The first compiled species using a body is a reproducible representative with its
// actual loadout and source clocks. This samples bodies, not every species' balance.
fn representatives(pack: &BattlePack) -> BTreeMap<BodyPlanId, SpeciesId> {
    let mut out = BTreeMap::new();
    for (index, species) in pack.species.iter().enumerate() {
        out.entry(species.body).or_insert(SpeciesId(u16::try_from(index).expect("species id fits")));
    }
    out
}

fn briefing(lab: &Lab, species_id: SpeciesId) -> Result<Vec<KnowledgeFact>> {
    let sample = lab.scenario("boss-floor1")?.matrices.iter().flat_map(|matrix| &matrix.options)
        .find_map(|(name, option)| match option { MatrixOption::Knowledge(facts) if name == "known" => facts.first(), _ => None })
        .ok_or("boss-floor1 has no actual known briefing fact")?;
    let key = lab.pack.core.signature.ok_or("the pack has no signature fact")?;
    let species = &lab.pack.species[species_id.index()];
    let mut abilities: BTreeSet<AbilityId> = species.abilities.iter().copied().collect();
    let phase_equipment = lab.pack.bridge.iter().flat_map(|bridge| &bridge.bosses).filter(|boss| boss.species == species_id)
        .flat_map(|boss| &boss.phases).filter_map(|phase|phase.draw);
    let equipment: BTreeSet<_> = species.loadout.iter().chain(&species.equipment).copied().chain(phase_equipment).collect();
    for equipment in &equipment {
        abilities.extend(lab.pack.equipment[equipment.index()].abilities.iter().copied());
        if let EquipKind::Weapon(weapon) = &lab.pack.equipment[equipment.index()].kind {
            abilities.extend(lab.pack.families[weapon.family.index()].abilities.iter().copied());
        }
    }
    Ok(abilities.into_iter().map(|ability| KnowledgeFact {
        key, subject: Subject::Ability(ability), provenance: Provenance::Briefed, ..*sample
    }).collect())
}

fn joint(lab: &Lab, species: SpeciesId, level: u8, entrant: &tournament::Entrant, party: u8, prepared: bool) -> Result<Scenario> {
    let mut scenario = lab.scenario("floor1-frenzy-boar")?.clone();
    if scenario.sides.len() != 2 || scenario.sides.iter().any(|side| side.combatants.len() != 1) {
        return Err("floor1-frenzy-boar is not a two-template fight".into());
    }
    scenario.vary = None;
    scenario.matrices.clear();
    scenario.script.clear();
    scenario.swap_sides = true;
    let hunter = &mut scenario.sides[0].combatants[0];
    hunter.bindings.clear();
    hunter.level = Some(level);
    hunter.count = party;
    hunter.doctrine = entrant.doctrine;
    hunter.company = (party > 1).then_some(CompanyId(0));
    hunter.leader = true;
    hunter.equipment = std::iter::once(entrant.weapon).chain(entrant.armor).collect();
    hunter.consumables.clear();
    hunter.knowledge = if prepared { briefing(lab, species)? } else { Vec::new() };
    hunter.build = Build::default();
    if let EquipKind::Weapon(weapon) = &lab.pack.equipment[entrant.weapon.index()].kind {
        hunter.build.proficiency.push((weapon.family, 1000));
    }
    let opponent = &mut scenario.sides[1].combatants[0];
    opponent.species = species;
    opponent.doctrine = lab.pack.species[species.index()].doctrine;
    opponent.equipment.clear();
    opponent.count = 1;
    opponent.bindings.clear();
    Ok(scenario)
}

fn effective(pack: &BattlePack, body: &BodyPlanDef, parts: &[PartState], part: usize) -> Condition {
    let mut condition = parts[part].condition;
    let mut above = body.parts[part].parent;
    while let Some(parent) = above {
        let other = parts[parent.index()].condition;
        let limb = pack.core.tag_limb.is_some_and(|tag| body.parts[parent.index()].tags.contains(&tag));
        if other == Condition::Gone || (other == Condition::Crippled && limb) { condition = condition.max(other); }
        above = body.parts[parent.index()].parent;
    }
    condition
}

fn scope_contains(body: &BodyPlanDef, scope: ControlScope, part: Option<PartId>) -> bool {
    let ControlScope::Part(root) = scope else { return true; };
    let mut at = part;
    while let Some(part) = at { if part == root { return true; } at = body.parts[part.index()].parent; }
    false
}

// These are source invariants at commitment, independent of the offered target set.
// The engine's cached weapon usability includes local wound and grip allocation.
fn physical_source(pack: &BattlePack, fighter: &Fighter, ability: AbilityId, source: ActionSource) -> Result<()> {
    let body = &pack.bodies[fighter.body.index()];
    let known = fighter.abilities.get(source.instance.index()).ok_or("chosen instance does not exist")?;
    if fighter.life != LifeState::Active || known.ability != ability || known.generation != source.generation {
        return Err("source actor, ability or generation is invalid at commitment".into());
    }
    let clock = fighter.clocks.get(usize::from(source.clock)).ok_or("source clock does not exist")?;
    let idle = pack.abilities[ability.index()].intents.contains(&IntentKind::Idle);
    if !idle && source.part.is_some_and(|part| effective(pack, body, &fighter.parts, part.index()) >= Condition::Crippled) {
        return Err("disabled physical part began an action".into());
    }
    if known.via.is_some_and(|via| !fighter.gear[usize::from(via)].usable) {
        return Err("unusable equipment source began an action".into());
    }
    if !idle && fighter.statuses.iter().any(|status| pack.statuses[status.status.index()].no_act
        && (scope_contains(body, status.scope, source.part) || scope_contains(body, status.scope, clock.part))) {
        return Err("controlled physical source began an action".into());
    }
    Ok(())
}

#[derive(Default)]
struct Decisions {
    requests: u64,
    offered: u64,
    factorized: u64,
    round_trips: u64,
    max_offered: u64,
    sources: u64,
    groups: u64,
    anatomical_parts: u64,
    physical_starts_checked: u64,
    disabled_sources: Vec<Value>,
    rejected_offers: Vec<Value>,
    chosen: Vec<Value>,
    distinct_offers: BTreeSet<(ActorId, a2_battle::LegalIntent)>,
    factorization_records: Vec<Value>,
}

fn run(lab: &Lab, setup: &Setup, party_side: SideId, axes: Value, fingerprint: &str) -> Result<Value> {
    setup.validate(&lab.pack).map_err(|error| format!("invalid setup {axes}: {error}"))?;
    let mut battle = Battle::try_new(&lab.pack, setup, Recorder::Log)?;
    let mut doctrine = Doctrine::new(&lab.pack);
    let mut decisions = Decisions::default();
    let outcome = loop {
        match battle.advance() {
            Step::Done(outcome) => break outcome,
            Step::Need(request) => {
                request.view.validate(&lab.pack).map_err(|error| format!("invalid view {axes}: {error}"))?;
                let offers: Vec<_> = request.view.legal.iter().collect();
                let count = u64::try_from(offers.len())?;
                let factored = request.view.legal.sources.iter().map(|source| request.view.legal.groups[source.group as usize].targets.len() as u64).sum::<u64>();
                if count != request.view.legal.len() || count != factored { return Err("offer expansion count differs from factorization".into()); }
                for offer in &offers {
                    if request.view.legal_intent(offer.instance, offer.target) != Some(*offer) { return Err("exact offer lookup differs from iteration".into()); }
                    decisions.distinct_offers.insert((request.actor, *offer));
                }
                decisions.requests += 1;
                decisions.offered += count;
                decisions.factorized += factored;
                decisions.round_trips += count;
                decisions.max_offered = decisions.max_offered.max(count);
                decisions.sources += request.view.legal.sources.len() as u64;
                decisions.groups += request.view.legal.groups.len() as u64;
                let parts = request.view.anatomy.iter().flat_map(|group| &group.targets).map(|target| target.parts.len() as u64).sum::<u64>();
                decisions.anatomical_parts += parts;
                decisions.factorization_records.push(json!({"tick":request.view.now,"actor":request.actor,
                    "clock":request.view.me.clock,"expanded_offers":count,"factorized_offers":factored,
                    "sources":request.view.legal.sources.len(),"groups":request.view.legal.groups.len(),
                    "anatomical_parts":parts,"offer_digest":digest(&offers)?}));
                let intent = doctrine.choose(&request.view);
                let target = match &intent.targets {
                    TargetSpec::SelfOnly | TargetSpec::Zone(_) => None,
                    TargetSpec::Actors(actors) if actors.len() == 1 => Some(actors[0]),
                    TargetSpec::Part {actor, ..} => Some(*actor),
                    _ => return Err("doctrine chose an unsupported target list".into()),
                };
                let offer = request.view.legal_intent(intent.instance, target).ok_or("doctrine chose an unoffered instance/target")?;
                if offer.ability != intent.ability || offer.generation != intent.generation { return Err("doctrine choice differs from its offer".into()); }
                let fighter = battle.state().actors.iter().find(|fighter| fighter.id == request.actor).ok_or("requested actor does not exist")?;
                if let Err(error) = physical_source(&lab.pack, fighter, intent.ability, offer.source) {
                    decisions.disabled_sources.push(json!({"tick":request.view.now,"actor":request.actor,"source":offer.source,"error":error.to_string()}));
                    return Err(format!("seed {} axes {axes} disabled_physical_source_records={}", setup.seed, json!(decisions.disabled_sources)).into());
                }
                let cursor = battle.log().events.len();
                let chosen = json!({"tick":request.view.now,"actor":request.actor,"intent":intent,"source":offer.source});
                if let Err(rejection) = battle.submit(request.actor, intent) {
                    decisions.rejected_offers.push(json!({"chosen":chosen,"rejection":format!("{rejection:?}")}));
                    return Err(format!("seed={} axes={axes} rejected_chosen_offer_records={}", setup.seed, json!(decisions.rejected_offers)).into());
                }
                let starts: Vec<_> = battle.log().events[cursor..].iter().filter(|event| matches!(event.kind, EventKind::ActionStarted {..})).collect();
                if starts.len() != 1 { return Err("one successful submission must record exactly one action start".into()); }
                if !matches!(starts[0].kind, EventKind::ActionStarted {actor,ability,source,..} if actor==request.actor&&ability==offer.ability&&source==offer.source) {
                    return Err("recorded source differs from the checked source at commitment".into());
                }
                decisions.physical_starts_checked += 1;
                decisions.chosen.push(chosen);
            }
        }
    };
    summarize(lab, setup, party_side, &outcome, axes, fingerprint, decisions)
}

fn consequence(kind: &EventKind) -> bool {
    use EventKind::*;
    match kind {
        DamageApplied {amount,vitality,..} => *amount > 0 || *vitality > 0,
        ArmorDamaged {amount,..} => *amount > 0,
        GaugeChanged {from,to,..} => from != to,
        WoundCreated {..} | PartConditionChanged {..} | PartSevered {..} | PartDestroyed {..}
        | StatusApplied {..} | StatusExpired {..} | Moved {..} | Engaged {..} | Disengaged {..}
        | Downed {..} | Stabilized {..} | Died {..} | Fled {..} | Routed {..} | Surrendered {..}
        | Treated {..} | Summoned {..} | ZoneChanged {..} | TempoGranted {..} | MercyShown {..}
        | Switched {..} | Covered {..} | WeaponDrawn {..} | ItemRecovered {..} | ItemDropped {..}
        | SpeechAct {..} | FactLearned {..} | BossDefeated {..} | PhaseEntered {..} | DefeatReported {..} => true,
        _ => false,
    }
}

// A resolution has zero recorded consequences when no consequence event follows the
// resolution event in its start's causal tree. Startup costs and observer bookkeeping
// do not count. Misses and defensive/preparation actions can legitimately satisfy it.
fn zero_consequences(pack: &BattlePack, events: &[Event]) -> Result<Vec<Value>> {
    let mut roots: BTreeMap<EventId,Option<EventId>> = BTreeMap::new();
    let mut last_consequence = BTreeMap::new();
    let mut starts = BTreeSet::new();
    for (index,event) in events.iter().enumerate() {
        let root = if matches!(event.kind,EventKind::ActionStarted {..}) {
            starts.insert(event.id);
            Some(event.id)
        } else {
            event.cause.and_then(|cause|roots.get(&cause).copied().flatten())
        };
        roots.insert(event.id,root);
        // Resource payment is emitted directly by commitment, before resolution.
        let cost = matches!(event.kind,EventKind::GaugeChanged {..}) && event.cause.is_some_and(|cause|starts.contains(&cause));
        if let Some(root) = root && consequence(&event.kind) && !cost { last_consequence.insert(root,index); }
    }
    let mut out = Vec::new();
    for (index,resolution) in events.iter().enumerate() {
        let EventKind::ActionResolved {actor,ability,source} = resolution.kind else { continue; };
        let def = &pack.abilities[ability.index()];
        if def.intents.contains(&IntentKind::Idle) { continue; }
        let root = roots.get(&resolution.id).copied().flatten().ok_or("action resolution lacks a recorded start cause")?;
        let effect = last_consequence.get(&root).is_some_and(|last|*last>index);
        if !effect {
            out.push(json!({"event":resolution.id,"tick":resolution.tick,"actor":actor,"ability":ability,
                "source":source,"intents":def.intents,"defensive_or_preparation":def.intents.iter().any(|kind| matches!(kind,IntentKind::Defense|IntentKind::Support|IntentKind::Speech|IntentKind::Work))}));
        }
    }
    Ok(out)
}

fn summarize(lab: &Lab, setup: &Setup, party_side: SideId, outcome: &Outcome, axes: Value, fingerprint: &str, decisions: Decisions) -> Result<Value> {
    let actors: BTreeMap<_,_> = setup.combatants.iter().map(|actor| (actor.id,(actor.side,actor.body,actor.species)))
        .chain(setup.script.iter().filter_map(|step| match &step.action {ScriptAction::Spawn(actor) => Some((actor.id,(actor.side,actor.body,actor.species))),_=>None})).collect();
    let party = |actor: ActorId| actors.get(&actor).is_some_and(|(side,_,_)| *side == party_side);
    let guard = |actor: ActorId| actors.get(&actor).is_some_and(|(side,_,species)| *side != party_side && !lab.pack.species[species.index()].decisive);
    let events = &outcome.log.events;
    let event_count = |predicate: &dyn Fn(&EventKind) -> bool| events.iter().filter(|event| predicate(&event.kind)).count();
    let starts = event_count(&|kind| matches!(kind,EventKind::ActionStarted {..}));
    if starts as u64 != decisions.physical_starts_checked { return Err("a recorded action start escaped source inspection".into()); }
    let injuries: Vec<_> = outcome.carryover.iter().flat_map(|carry| carry.injuries.iter().map(move |injury| (carry.actor,*injury))).collect();
    let serious_temporary = injuries.iter().filter(|(_,injury)| !injury.permanent && (injury.severity >= 2 || injury.condition >= Condition::Crippled)).count();
    let permanent = injuries.iter().filter(|(_,injury)| injury.permanent).count();
    let organ_injuries: Vec<_> = injuries.iter().filter(|(actor,injury)| actors.get(actor).is_some_and(|(_,body,_)| {
        let part = &lab.pack.bodies[body.index()].parts[injury.part.index()];
        part.tags.iter().any(|tag| matches!(lab.pack.tags[tag.index()].as_str(),"eye"|"head"|"organ"))
    })).collect();
    let defeats: Vec<_> = events.iter().filter(|event| matches!(event.kind,EventKind::BossDefeated {..})).map(|event| json!({"event":event,
        "defeat_to_end_ticks":outcome.duration.checked_sub(event.tick).expect("defeat precedes battle end")})).collect();
    let guard_records: Vec<_> = events.iter().filter(|event| matches!(event.kind,
        EventKind::Fled {actor}|EventKind::Routed {actor}|EventKind::Surrendered {actor} if guard(actor))).collect();
    let damage_records: Vec<_> = events.iter().filter(|event| matches!(event.kind,EventKind::DamageApplied {..})).collect();
    let zero = zero_consequences(&lab.pack, events)?;
    Ok(json!({"schema":1,"kind":"battle-row","fingerprint":fingerprint,"seed":setup.seed,"party_side":party_side,"axes":axes,
        "setup_digest":digest(setup)?,"setup":setup,"duration_ticks":outcome.duration,"stalled":outcome.stalled,
        "state_digest":hex(&outcome.state_digest),"log_digest":outcome.log_digest.map(|digest|hex(&digest)),
        "counters":{"party_win":outcome.results.iter().any(|(side,result)|*side==party_side&&*result==SideResult::Won),
            "party_escape":outcome.carryover.iter().filter(|carry|party(carry.actor)&&carry.status==LifeState::Fled).count(),
            "party_death":outcome.carryover.iter().filter(|carry|party(carry.actor)&&!carry.alive).count(),
            "all_deaths":outcome.deaths.len(),"serious_temporary_injuries":serious_temporary,"permanent_injuries":permanent,
            "organ_injuries":organ_injuries.len(),"part_loss":injuries.iter().filter(|(_,injury)|injury.condition==Condition::Gone).count(),
            "guard_flee":guard_records.iter().filter(|event|matches!(event.kind,EventKind::Fled {..}|EventKind::Routed {..})).count(),
            "guard_surrender":guard_records.iter().filter(|event|matches!(event.kind,EventKind::Surrendered {..})).count(),
            "action_starts":starts,"physical_source_starts_checked":decisions.physical_starts_checked,
            "disabled_physical_source_starts":decisions.disabled_sources.len(),"rejected_chosen_offers":decisions.rejected_offers.len(),"zero_consequence_nonidle_resolutions":zero.len(),
            "decision_requests":decisions.requests,"offered_choices":decisions.offered,"factorized_choices":decisions.factorized,
            "exact_offer_lookup_checks":decisions.round_trips,"max_offered_choices":decisions.max_offered,
            "source_entries":decisions.sources,"target_groups":decisions.groups,"anatomical_part_entries":decisions.anatomical_parts},
        "legal_coverage":{"scope":"offered-list factorization, iteration and exact lookup equivalence; chosen-offer submit validation",
            "independent_legal_omission_oracle":"unavailable","legal_omission_count":null,
            "distinct_exact_offers":decisions.distinct_offers,"decision_records":decisions.factorization_records},
        "chosen_offers":decisions.chosen,"disabled_physical_source_records":decisions.disabled_sources,
        "rejected_chosen_offer_records":decisions.rejected_offers,"zero_consequence_records":zero,"decisive_defeats":defeats,
        "guard_exit_records":guard_records,"damage_credit_records":damage_records,"death_credit_records":outcome.deaths,
        "impacts":outcome.impacts,"contribution":outcome.contribution,"injury_records":injuries,"organ_injury_records":organ_injuries,
        "carryover":outcome.carryover,"results":outcome.results,"phases":outcome.phases,
        "world_credit_loot":{"status":"separate World artifact required","artifact":null}}))
}

fn main() -> Result<()> {
    let options = options()?;
    let lab = Lab::load(&options.sources)?;
    let world = a2_cardinal::compile(&options.sources.content)?;
    let world_fingerprint = hex(&world.fingerprint());
    let fingerprint = hex(&lab.pack.fingerprint());
    let bodies = representatives(&lab.pack);
    let unused_bodies:Vec<_>=lab.pack.bodies.iter().enumerate().filter(|(index,_)|!bodies.contains_key(&BodyPlanId(*index as u16))).map(|(index,body)|json!({"body":index,"name":body.name,"disposition":"no compiled species; semantic review and mechanical fixtures required separately"})).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let weapons = tournament::weapons(&lab, None, "adventurer")?;
    if weapons.is_empty() { return Err("the tournament has no plain weapons".into()); }
    let armor = lab.pack.equipment.iter().find(|piece| piece.name == "mail-shirt").ok_or("the pack has no standard mail-shirt")?;
    if !matches!(armor.kind,EquipKind::Armor(_)) { return Err("mail-shirt is not armor".into()); }
    let bosses: Vec<_> = lab.scenarios.scenarios.iter().filter(|scenario| scenario.sides.iter().flat_map(|side| &side.combatants)
        .any(|actor| actor.boss.is_some() || lab.pack.species[actor.species.index()].decisive)).collect();
    if bosses.is_empty() { return Err("the scenario pack has no boss scenarios".into()); }
    let bridge = lab.pack.bridge.as_ref().ok_or("the pack has no world bridge")?;
    let mut required_levels = BTreeMap::new();
    let mut reference_levels = BTreeMap::new();
    for (index,mapping) in bridge.bosses.iter().enumerate() {
        let matches: Vec<_> = world.bosses.iter().filter(|boss|boss.name==mapping.mirrors).collect();
        if matches.len()!=1 { return Err(format!("bridge boss {} matches {} world bosses",mapping.mirrors,matches.len()).into()); }
        let ask = matches[0].raid_min_level;
        if ask==0 { return Err(format!("world boss {} has zero raid_min_level",mapping.mirrors).into()); }
        let upper = ask.checked_add(1).ok_or_else(||format!("world boss {} level ask overflows",mapping.mirrors))?;
        let levels: BTreeSet<_> = [ask.saturating_sub(1).max(1),ask,upper].into_iter().map(|level|
            u8::try_from(level).map_err(|_|format!("world boss {} qualification level {level} exceeds the scenario level domain",mapping.mirrors))).collect::<std::result::Result<_,_>>()?;
        required_levels.insert(index,ask);
        reference_levels.insert(index,levels);
    }
    for index in 0..bridge.bosses.len() {
        if !bosses.iter().any(|scenario|scenario.sides.iter().flat_map(|side|&side.combatants).any(|actor|actor.boss==Some(index as u16))) {
            return Err(format!("bridge boss {} has no authored qualification scenario",bridge.bosses[index].mirrors).into());
        }
    }
    let joint_cells = if options.suite!="boss" {bodies.len()*3*weapons.len()*2*3*2*2} else {0};
    let boss_cells = if options.suite!="joint" {bosses.iter().map(|scenario|scenario.cells().len()).sum::<usize>()} else {0};
    let total_cells = joint_cells + boss_cells;
    line(&mut out, &json!({"schema":1,"kind":"manifest","fingerprint":fingerprint,"world_metadata_fingerprint":world_fingerprint,"pack_format":a2_battle::pack::BATTLE_PACK_FORMAT,
        "sources":{"content":options.sources.content,"layer":options.sources.layer,"scenarios":options.sources.scenarios,"text":options.sources.text},
        "seed_count":options.seeds,"first_seed":options.first_seed,"suite":options.suite,"limit_cells":options.limit_cells,"planned_cells":total_cells,"unused_body_templates":unused_bodies,
        "joint_axes":{"levels":[1,5,10],"weapons":weapons.iter().map(|weapon|&weapon.name).collect::<Vec<_>>(),
            "armor":["none","mail-shirt"],"doctrines":["adventurer","bold","cautious"],"party_size":[1,3],"preparation":["none","actual-signatures"],
            "opponent_bodies":bodies.iter().map(|(body,species)|json!({"body":body,"body_name":lab.pack.bodies[body.index()].name,
                "species":species,"species_name":lab.pack.species[species.index()].name})).collect::<Vec<_>>()},
        "bridge_boss_requirements":bridge.bosses.iter().enumerate().map(|(index,mapping)|json!({"bridge":index,"world_boss":mapping.mirrors,
            "required_level":required_levels[&index],"expected_reference_levels":reference_levels[&index]})).collect::<Vec<_>>(),
        "boss_scenarios":bosses.iter().map(|scenario|json!({"name":scenario.name,"cells":scenario.cells().len(),
            "world_boss_requirements":scenario.sides.iter().flat_map(|side|&side.combatants).filter_map(|actor|actor.boss).map(|boss|
                json!({"bridge":boss,"world_boss":bridge.bosses[usize::from(boss)].mirrors,"required_level":required_levels[&usize::from(boss)]})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "definitions":{"serious_temporary_injury":"nonpermanent carried injury with severity >= 2 or condition >= Crippled",
            "organ_injury":"carried injury on a part tagged eye, head or organ","guards":"nondecisive combatants on a nonparty side, including script spawns",
            "zero_consequence_nonidle":"nonidle ActionResolved with no listed consequence after its resolution event in the start causal tree; direct commitment gauge costs and observer bookkeeping excluded; not automatically a bug",
            "disabled_physical_source":"live source actor/identity/generation, effective part condition, cached equipment usability, scoped no_act at pre-submit commitment; every logged ActionStarted is matched to this check"},
        "limitations":["body representatives do not cover every species balance","independent legal-omission oracle unavailable",
            "World persistence, credit and loot qualification requires a separate actual World artifact","smoke cell limits do not qualify the full matrix"]}))?;
    let mut cells = 0usize;
    let mut fights = 0u64;
    for (&body,&species) in bodies.iter().filter(|_|options.suite!="boss") {
        for level in [1,5,10] {
            for armor in [None,Some("mail-shirt")] {
                for doctrine in ["adventurer","bold","cautious"] {
                    for entrant in tournament::weapons(&lab, armor, doctrine)? {
                        for party in [1,3] {
                            for prepared in [false,true] {
                                if options.limit_cells.is_some_and(|limit|cells>=limit) { break; }
                                let scenario = joint(&lab,species,level,&entrant,party,prepared)?;
                                let axes = json!({"suite":"joint","template":"floor1-frenzy-boar","level":level,"weapon":entrant.name,
                                    "armor":armor,"doctrine":doctrine,"party_size":party,"company":if party>1 {Some(CompanyId(0))} else {None},
                                    "preparation":if prepared {"actual-signatures"} else {"none"},
                                    "opponent_body":body,"opponent_body_name":lab.pack.bodies[body.index()].name,
                                    "opponent_species":species,"opponent_species_name":lab.pack.species[species.index()].name});
                                for offset in 0..options.seeds {
                                    let instance = scenario.instantiate(&lab.pack,options.first_seed+u64::from(offset),&Cell::default());
                                    line(&mut out,&run(&lab,&instance.setup,SideId(0),axes.clone(),&fingerprint)?)?;
                                    fights += 1;
                                }
                                cells += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    for scenario in bosses.into_iter().filter(|_|options.suite!="joint") {
        let party_side = SideId(u8::try_from(scenario.sides.iter().position(|side|side.combatants.iter().any(|actor|
            lab.pack.species[actor.species.index()].name=="human")).ok_or("boss scenario has no human party side")?)?);
        for cell in scenario.cells() {
            if options.limit_cells.is_some_and(|limit|cells>=limit) { break; }
            let axes = json!({"suite":"authored-boss","scenario":scenario.name,"cell":cell,"cell_label":scenario.cell_label(&cell),
                "world_metadata_fingerprint":world_fingerprint,
                "world_boss_requirements":scenario.sides.iter().flat_map(|side|&side.combatants).filter_map(|actor|actor.boss).map(|boss|
                    json!({"bridge":boss,"world_boss":lab.pack.bridge.as_ref().expect("validated bridge").bosses[usize::from(boss)].mirrors,
                        "required_level":required_levels[&usize::from(boss)]})).collect::<Vec<_>>(),
                "authored_templates":scenario.sides});
            for offset in 0..options.seeds {
                let instance = scenario.instantiate(&lab.pack,options.first_seed+u64::from(offset),&cell);
                line(&mut out,&run(&lab,&instance.setup,party_side,axes.clone(),&fingerprint)?)?;
                fights += 1;
            }
            cells += 1;
        }
    }
    line(&mut out,&json!({"schema":1,"kind":"completion","fingerprint":fingerprint,"completed_cells":cells,"completed_fights":fights,
        "selected_suite_executed":cells==total_cells,"full_matrix_executed":options.suite=="all"&&cells==total_cells,
        "independent_legal_omission_oracle":"unavailable","world_artifact_required":true}))?;
    out.flush()?;
    Ok(())
}

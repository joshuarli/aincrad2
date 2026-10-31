//! Validation for untrusted setup and snapshot indices. Positional layouts never cross packs.
use crate::{pack::BattlePack,setup::*,state::*};
fn require(ok:bool,message:&str)->Result<(),String> {if ok {Ok(())} else {Err(message.into())}}
/// A piece a combatant brings must be a known piece in a known slot, unbroken, of no negative
/// make, and, where it names a body part, on a part the body has that offers that slot. The
/// refusal names the combatant, the piece and the first of these it fails.
fn equipped_fits(pack:&BattlePack,actor:&CombatantSetup,parts:usize,gear:&Equipped)->Result<(),String> {
    let failed=if gear.equipment.index()>=pack.equipment.len() {Some("is no known equipment".to_string())}
        else if gear.slot.index()>=pack.slots.len() {Some(format!("names unknown slot {}",gear.slot.0))}
        else if gear.integrity<0 {Some(format!("has negative integrity {}",gear.integrity))}
        else if gear.quality<0 {Some(format!("has negative quality {}",gear.quality))}
        else if let Some(part)=gear.part {
            if part.index()>=parts {Some(format!("names part {} of a body with {parts}",part.0))}
            else {let def=&pack.bodies[actor.body.index()].parts[part.index()];(!def.slots.contains(&gear.slot)).then(||format!("is mounted on {} (part {}), which has no {} slot",def.name,part.0,pack.slots[gear.slot.index()]))}
        } else {None};
    let Some(failed)=failed else {return Ok(());};
    let piece=pack.equipment.get(gear.equipment.index()).map_or("?",|def|def.name.as_str());
    let species=&pack.species[actor.species.index()].name;
    Err(format!("invalid equipment: actor {} ({species}) carries {piece} (equipment {}) in slot {} that {failed}",actor.id.0,gear.equipment.0,gear.slot.0))
}
pub(crate) fn validate_setup(pack:&BattlePack,setup:&Setup)->Result<(),String> {
    let actors:Vec<_>=setup.combatants.iter().chain(setup.script.iter().filter_map(|step|match &step.action {ScriptAction::Spawn(actor)=>Some(actor.as_ref()),_=>None})).map(|actor|actor.id).collect();
    validate_setup_context(pack,setup,&actors)
}
fn validate_setup_context(pack:&BattlePack,setup:&Setup,actors:&[crate::ids::ActorId])->Result<(),String> {
    require(setup.combatants.len()<=65536&&setup.sides.len()<=64,"too many actors or sides")?;
    require(setup.script.len()<=65536&&setup.sides.iter().enumerate().all(|(i,side)|setup.sides[..i].iter().all(|other|other.id!=side.id)),"duplicate side or too many script steps")?;
    validate_zones(pack,&setup.arena.zones)?;
    validate_script(pack,&setup.script,&setup.sides,actors)?;
    let mut ids:Vec<_>=setup.combatants.iter().map(|actor|actor.id).collect();ids.sort();
    require(ids.windows(2).all(|pair|pair[0]!=pair[1]),"duplicate actor identity")?;
    let mut origins=Vec::new();
    for actor in setup.combatants.iter().chain(setup.script.iter().filter_map(|step|match &step.action {ScriptAction::Spawn(actor)=>Some(actor.as_ref()),_=>None})) {
        for &(id,source) in &actor.origins {
            require(source.is_none_or(|source|actors.contains(&source)),"damage origin names an absent actor")?;
            match origins.binary_search_by_key(&id,|(id,_)|*id) {Ok(at)=>require(origins[at].1==source,"inconsistent damage origin mapping")?,Err(at)=>origins.insert(at,(id,source))}
        }
        require(actor.damage_origin.is_none_or(|id|actor.origins.iter().any(|(known,source)|*known==id&&*source==Some(actor.id))),"damage origin does not name its source")?;
    }
    for side in &setup.sides {if let Objective::BreakPart(id,part)=side.objective {require(setup.combatants.iter().any(|actor|actor.id==id&&actor.body.index()<pack.bodies.len()&&part.index()<pack.bodies[actor.body.index()].parts.len()),"invalid part objective")?;}}
    for actor in &setup.combatants {
        require(actor.species.index()<pack.species.len()&&actor.body.index()<pack.bodies.len()&&actor.doctrine.index()<pack.doctrines.len(),"invalid actor definition")?;
        let body=&pack.bodies[actor.body.index()];let parts=body.parts.len();
        require(actor.bonds.iter().all(|bond|bond.other!=actor.id&&(0..=1000).contains(&bond.strength))&&actor.bonds.windows(2).all(|pair|pair[0].other<pair[1].other),"invalid bonds")?;
        require(actor.nerve.as_ref().is_none_or(|nerve|nerve.levels.windows(2).all(|pair|pair[0].level<pair[1].level&&pair[0].threshold<=pair[1].threshold)&&nerve.levels.iter().all(|level|(1..=5).contains(&level.level)&&level.hold_permille<=1000&&level.rearm_below<=level.threshold&&level.entries.iter().all(|entry|entry.held==matches!(entry.effect,NerveEffect::Hold)&&match entry.effect {NerveEffect::Berserk {status,..}=>status.index()<pack.statuses.len(),_=>true}))),"invalid nerve entries")?;
        require(parts>0&&parts<=64&&pack.species[actor.species.index()].sources.len()<=256&&body.parts.iter().all(|part|part.source.is_none_or(|source|usize::from(source)<pack.species[actor.species.index()].sources.len().max(1))),"too many parts or sources")?;
        let mounts=pack.species[actor.species.index()].equipment.iter().map(|id|body.parts.iter().filter(|part|part.slots.contains(&pack.equipment[id.index()].slot)).count().max(1)).sum::<usize>();
        require(mounts+actor.equipment.len()<=256,"too many mounted gear instances")?;
        require(actor.orders.len()<=setup.combatants.len()&&actor.orders.windows(2).all(|pair|pair[0].by<pair[1].by)&&actor.orders.iter().all(|command|(0..=1000).contains(&command.authority)&&setup.combatants.iter().any(|issuer|issuer.id==command.by&&issuer.side==actor.side&&issuer.order_scope==OrderScope::Recipients)&&order_ok(pack,command.order)),"invalid scoped commands")?;
        require(actor.nerve.as_ref().is_none_or(|nerve|pack.core.stress.is_some()&&nerve.armed&!31==0&&nerve.strain_share>=0),"invalid nerve state")?;
        require(actor.nerve.as_ref().is_none_or(|nerve|nerve.reprieve_ticks<=MAX_NERVE_REPRIEVE_TICKS&&nerve.reprieve_remaining<=MAX_NERVE_REPRIEVE_TICKS),"invalid nerve reprieve duration")?;
        require(actor.build.proficiency.iter().all(|(id,_)|id.index()<pack.families.len())&&actor.knowledge.iter().all(|fact|fact.key.index()<pack.facts.len()&&subject_ok(pack,fact.subject)),"invalid proficiency or knowledge")?;
        require(setup.sides.iter().any(|side|side.id==actor.side),"actor side is absent")?;
        require(actor.attributes.iter().all(|(id,_)|id.index()<pack.attributes.len())&&actor.build.abilities.iter().all(|id|id.index()<pack.abilities.len())&&actor.build.nodes.iter().all(|node|node.node.index()<pack.spec_nodes.len()&&node.level>0&&node.level<=pack.spec_nodes[node.node.index()].levels.max(1)),"invalid build")?;
        require(actor.equipment.len()+pack.species[actor.species.index()].equipment.len()<=256,"invalid equipment: too many pieces")?;
        for gear in &actor.equipment {equipped_fits(pack,actor,parts,gear)?;}
        require(actor.injuries.iter().all(|injury|injury.part.index()<parts&&injury.wound.is_none_or(|id|id.index()<pack.wounds.len())&&injury.prosthetic.is_none_or(|id|id.index()<pack.prosthetics.len())&&injury.damage>=0&&injury.id.0<u32::MAX&&injury.prosthetic.is_none_or(|id|pack.prosthetics[id.index()].part_tags.iter().all(|tag|body.parts[injury.part.index()].tags.contains(tag)))),"invalid injury")?;
        require(actor.injuries.iter().enumerate().all(|(i,injury)|actor.injuries[..i].iter().all(|known|known.id!=injury.id)),"duplicate injury identity")?;
        require(actor.origins.windows(2).all(|pair|pair[0].0<pair[1].0)&&actor.damage_origin.is_none_or(|id|actor.origins.iter().any(|(known,_)|*known==id))&&actor.injuries.iter().all(|injury|injury.origin.is_none_or(|id|actor.origins.iter().any(|(known,_)|*known==id))),"invalid damage origin")?;
        require((actor.initial_life!=Some(LifeState::Dead)||actor.stabilized_ticks==0)&&(actor.stabilized_ticks==0||pack.core.stabilized.is_some_and(|id|pack.statuses[id.index()].duration>0&&actor.stabilized_ticks<=pack.statuses[id.index()].duration)),"invalid stabilization window")?;
        require(actor.consumables.iter().all(|(id,_)|id.index()<pack.items.len())&&actor.qualities.iter().all(|(id,quality)|id.index()<pack.items.len()&&*quality>=0),"invalid carried item")?;
        require(actor.build.nodes.iter().enumerate().all(|(i,node)|actor.build.nodes[..i].iter().all(|other|other.node!=node.node)),"duplicate specialization")?;
        require(actor.start_statuses.iter().all(|(id,_)|id.index()<pack.statuses.len())&&actor.start_gauges.iter().chain(&actor.start_shares).all(|(id,_)|id.index()<pack.gauges.len()),"invalid initial gauge or status")?;
    }
    Ok(())
}
pub(crate) fn validate_state(pack:&BattlePack,st:&State)->Result<(),String> {
    require(st.origins.windows(2).all(|pair|pair[0].0<pair[1].0)&&st.origins.iter().all(|(_,source)|source.is_none_or(|source|st.actors.iter().any(|actor|actor.id==source)||st.script.iter().any(|(step,_)|matches!(&step.action,ScriptAction::Spawn(actor) if actor.id==source)))),"invalid damage origin registry")?;
    let origin_ok=|origin:Option<crate::ids::DamageOriginId>|origin.is_none_or(|id|st.origins.binary_search_by_key(&id,|(id,_)|*id).is_ok());
    require(st.bands>0&&st.sides.len()<=64&&st.actors.len()<=65536,"invalid state bounds")?;
    require(st.actors.windows(2).all(|pair|pair[0].id<pair[1].id),"actors must have unique sorted IDs")?;
    // Audience membership is historical: departed viewers still own earlier sightings.
    // Ordered membership is required by the read-side binary search.
    let recorded_actor=|id|st.actors.binary_search_by_key(&id,|actor|actor.id).is_ok();
    require(st.log.audiences.iter().all(|audience|audience.windows(2).all(|pair|pair[0]<pair[1])&&audience.iter().copied().all(recorded_actor)),"invalid observation audience membership")?;
    require(st.log.events.iter().all(|event|match event.kind {
        crate::record::EventKind::AnatomyObserved {audience,actor,..}|crate::record::EventKind::DefeatReported {audience,actor,..}=>recorded_actor(actor)&&match audience {
            crate::record::ObservationAudience::One(viewer)=>recorded_actor(viewer),
            crate::record::ObservationAudience::Set(set)=>set.index()<st.log.audiences.len(),
        },
        _=>true,
    }),"invalid observation audience reference")?;
    require(st.tempo.informed_defeats.iter().all(|(actor,target)|actor!=target&&recorded_actor(*actor)&&st.actors.iter().find(|subject|subject.id==*target).is_some_and(|subject|subject.life==LifeState::Dead&&pack.species.get(subject.species.index()).is_some_and(|species|species.decisive))&&st.deaths.iter().any(|death|death.target==*target))&&st.tempo.reported_defeats.is_subset(&st.tempo.informed_defeats),"invalid defeat report receipt")?;
    require(st.log.events.iter().all(|event|match event.kind {
        crate::record::EventKind::DefeatReported {defeated,defeat,..}=>recorded_actor(defeated)&&defeat<event.id&&st.log.get(defeat).is_some_and(|death|matches!(death.kind,crate::record::EventKind::Died {actor,..} if actor==defeated))&&st.deaths.iter().any(|death|death.target==defeated&&death.cause==defeat),
        _=>true,
    }),"invalid decisive defeat report evidence")?;
    validate_zones(pack,&st.zones.iter().map(|zone|{let mut def=zone.def.clone();def.states=zone.states.clone();def}).collect::<Vec<_>>())?;
    let actors:Vec<_>=st.actors.iter().map(|actor|actor.id).chain(st.script.iter().filter_map(|(step,_)|match &step.action {ScriptAction::Spawn(actor)=>Some(actor.id),_=>None})).collect();
    validate_script(pack,&st.script.iter().map(|(step,_)|step.clone()).collect::<Vec<_>>(),&st.sides.iter().map(|side|SideSetup {id:side.id,objective:side.objective,orders:side.orders.clone()}).collect::<Vec<_>>(),&actors)?;
    let actor_ok=|index:u16|usize::from(index)<st.actors.len();
    let clock_ok=|index:u16,clock:u8|actor_ok(index)&&usize::from(clock)<st.actors[usize::from(index)].clocks.len();
    require(st.active_work.windows(2).all(|pair|pair[0]<pair[1])&&st.active_work.iter().all(|index|st.work.get(*index as usize).is_some_and(Option::is_some))&&st.work.iter().enumerate().all(|(index,work)|work.is_some()==st.active_work.binary_search(&(index as u32)).is_ok()),"invalid released work ownership")?;
    for work in st.work.iter().flatten() {
        require(clock_ok(work.actor,work.clock)&&work.until>=st.now,"invalid released work source or duration")?;
        let fighter=&st.actors[usize::from(work.actor)];let action=work.action;
        require(action.ability.index()<pack.abilities.len()&&fighter.abilities.get(action.instance.index()).is_some_and(|known|known.ability==action.ability&&known.generation==action.generation)&&action.target.is_none_or(actor_ok)&&action.part.is_none_or(|part|action.target.is_some_and(|target|part.index()<st.actors[usize::from(target)].parts.len())),"invalid released ability instance or target")?;
        require(fighter.parts.len()<=64&&action.released&&action.via.is_none_or(|via|usize::from(via)<fighter.gear.len())&&action.source_part.is_none_or(|part|part.index()<fighter.parts.len())&&action.hands==action.grips.count_ones() as u8&&action.grips&(if fighter.parts.len()==64 {0}else{!((1u64<<fighter.parts.len())-1)})==0&&offense_ok(pack,st,action.offense,fighter.parts.len()),"invalid released payload")?;
        require(match pack.abilities[action.ability.index()].delivery {crate::pack::Delivery::Projectile {travel_ticks}=>travel_ticks>0&&action.offense.is_some(),crate::pack::Delivery::Sustained {interval_ticks}=>interval_ticks>0&&action.offense.is_none(),crate::pack::Delivery::Contact=>false},"invalid released delivery")?;
    }
    for actor in &st.actors {
        require(actor.anatomy_ready,"incomplete actor anatomy admission")?;
        require(actor.species.index()<pack.species.len()&&actor.body.index()<pack.bodies.len()&&actor.doctrine.index()<pack.doctrines.len(),"invalid actor definition")?;
        let parts=pack.bodies[actor.body.index()].parts.len();
        require(actor.parts.len()==parts&&parts<=64&&actor.capacities.len()==pack.capacities.len()&&actor.stats.len()==pack.stats.len()&&actor.gauges.len()==pack.gauges.len()&&actor.attributes.len()==pack.attributes.len(),"invalid state vector layout")?;
        require(usize::from(actor.side)<st.sides.len()&&actor.band<st.bands&&actor.clocks.len()<=256,"invalid actor location or sources")?;
        require(actor.parts.iter().all(|part|part.damage>=0&&part.by.is_none_or(actor_ok)&&part.prosthetic.is_none_or(|id|id.index()<pack.prosthetics.len()))&&actor.wounds.iter().all(|wound|wound.part.index()<parts&&wound.wound.index()<pack.wounds.len()&&wound.by.is_none_or(actor_ok)),"invalid anatomy")?;
        require(origin_ok(actor.damage_origin)&&origin_ok(actor.last_origin)&&actor.parts.iter().all(|part|origin_ok(part.origin))&&actor.wounds.iter().all(|wound|origin_ok(wound.origin)),"invalid state damage origin")?;
        require(actor.damage_origin.is_none_or(|origin|st.origins.iter().any(|(known,source)|*known==origin&&*source==Some(actor.id))),"invalid state damage source")?;
        require(actor.nerve.as_ref().is_none_or(|nerve|nerve.reprieve_ticks<=MAX_NERVE_REPRIEVE_TICKS&&nerve.reprieve_remaining<=MAX_NERVE_REPRIEVE_TICKS)&&actor.nerve_reprieve_until<=MAX_NERVE_REPRIEVE_TICKS+u64::from(u32::MAX)&&(actor.nerve.is_some()||actor.nerve_reprieve_until==0),"invalid state nerve reprieve")?;
        require(actor.wounds.iter().enumerate().all(|(i,wound)|wound.id.0<actor.next_injury&&actor.wounds[..i].iter().all(|known|known.id!=wound.id))&&actor.parts.iter().all(|part|part.injury.is_none_or(|id|id.0<actor.next_injury)),"invalid injury identity")?;
        require(actor.gear.len()<=256&&actor.gear.iter().all(|gear|gear.def.index()<pack.equipment.len()&&gear.slot.index()<pack.slots.len()&&gear.part.is_none_or(|id|id.index()<parts)&&gear.dropped_at.is_none_or(|band|band<st.bands)),"invalid gear instance")?;
        // Each piece can grant each definition once; unbound definitions and
        // distinct consumable definitions supply the remaining source slots.
        let max_instances=(actor.gear.len()+1).checked_mul(pack.abilities.len()).and_then(|count|count.checked_add(pack.items.len())).ok_or("ability instance cardinality exceeds the native domain")?;
        require(actor.abilities.len()<=max_instances&&actor.abilities.len()<=258*65536,"invalid ability instance cardinality")?;
        require(actor.abilities.iter().all(|known|known.generation==crate::ids::SourceGeneration(0)&&known.ability.index()<pack.abilities.len()&&known.via.is_none_or(|via|usize::from(via)<actor.gear.len())&&known.clock.is_none_or(|clock|usize::from(clock)<actor.clocks.len())&&known.item.is_none_or(|id|id.index()<pack.items.len())),"invalid ability instance")?;
        require(actor.abilities.windows(2).all(|pair|pair[0].slot_key(pack,&actor.gear)<pair[1].slot_key(pack,&actor.gear)),"ability instances must retain their unique canonical slots")?;
        require(actor.items.iter().all(|(id,_,_)|id.index()<pack.items.len())&&actor.qualities.iter().all(|(id,_)|id.index()<pack.items.len()),"invalid carried item")?;
        require(actor.statuses.iter().all(|status|status.status.index()<pack.statuses.len()&&status.by.is_none_or(actor_ok)&&match status.scope {ControlScope::Body=>true,ControlScope::Part(part)=>part.index()<parts}&&status.owner.is_none_or(|owner|st.active_work.binary_search(&owner).is_ok()))&&actor.stance.is_none_or(|id|id.index()<pack.stances.len())&&actor.drifting.iter().all(|id|id.index()<pack.gauges.len()),"invalid status or gauge")?;
        require(actor.engaged.iter().chain(&actor.attackers).all(|id|actor_ok(*id))&&actor.last_attacker.is_none_or(actor_ok)&&actor.protecting.is_none_or(|(id,_)|actor_ok(id)),"invalid actor reference")?;
        require(actor.nodes.iter().all(|node|node.node.index()<pack.spec_nodes.len())&&actor.proficiency.iter().chain(&actor.family_uses.iter().map(|(id,uses)|(*id,i32::from(*uses))).collect::<Vec<_>>()).all(|(id,_)|id.index()<pack.families.len()),"invalid specialization or family")?;
        require(actor.facts.iter().all(|fact|fact.key.index()<pack.facts.len()&&subject_ok(pack,fact.subject))&&actor.patterns.iter().all(|pattern|subject_ok(pack,pattern.source)&&pattern.ability.index()<pack.abilities.len()),"invalid learned fact or pattern")?;
        require(actor.intents.iter().all(|tracked| {
            let intent=&tracked.observed;
            st.actors.iter().find(|source|source.id==intent.source).is_some_and(|source|usize::from(tracked.clock)<source.clocks.len())
                &&intent.cue.index()<pack.cues.len()&&intent.ability.is_none_or(|id|id.index()<pack.abilities.len())
                &&intent.clock.is_none_or(|clock|clock==tracked.clock)
                &&intent.detail.is_none_or(|detail|Some(detail.clock)==intent.clock&&detail.hands<=64&&detail.part.is_none_or(|part|st.actors.iter().find(|source|source.id==intent.source).is_some_and(|source|part.index()<pack.bodies[source.body.index()].parts.len())))
        }),"invalid perceived cue")?;
        for clock in &actor.clocks {
            require(clock.part.is_none_or(|id|id.index()<parts)&&(clock.reaction_delay==0||clock.phase==Phase::Active),"invalid source part or reaction recovery")?;
            if let Some(action)=clock.action {
                require(actor.abilities.get(action.instance.index()).is_some_and(|known|known.ability==action.ability&&known.generation==action.generation)&&actor.abilities[action.instance.index()].via==action.via&&actor.abilities[action.instance.index()].item==action.item&&action.hands==action.grips.count_ones() as u8&&action.grips&(if parts==64 {0}else{!((1u64<<parts)-1)})==0&&action.source_part.is_none_or(|part|part.index()<parts)&&action.ability.index()<pack.abilities.len()&&usize::from(action.costs)<=MAX_COSTS&&action.paid.iter().take(usize::from(action.costs)).all(|(id,_)|id.index()<pack.gauges.len())&&action.via.is_none_or(|via|usize::from(via)<actor.gear.len())&&action.target.is_none_or(actor_ok)&&action.aim.is_none_or(|id|id.index()<pack.tags.len())&&action.item.is_none_or(|id|id.index()<pack.items.len()),"invalid pending action")?;
                require(action.part.is_none_or(|part|action.target.is_some_and(|target|part.index()<st.actors[usize::from(target)].parts.len()))&&offense_ok(pack,st,action.offense,parts)&&action.offense.is_none_or(|_|action.released),"invalid anatomical target or released payload")?;
            }
        }
    }
    require(st.pending.is_none_or(|(actor,clock)|clock_ok(actor,clock)),"invalid pending choice")?;
    for occurrence in &st.queue {
        let valid=match occurrence.0.what {
            What::Work(index)=>st.work.get(index as usize).is_some_and(|work|work.as_ref().is_none_or(|work|clock_ok(work.actor,work.clock))),
            What::Script(index)=>usize::from(index)<st.script.len(),
            What::Expire {actor,..}|What::Upkeep {actor}=>actor_ok(actor),
            What::Cue {actor,clock,..}|What::Resolve {actor,clock,..}|What::Finish {actor,clock,..}|What::Ready {actor,clock,..}=>clock_ok(actor,clock),
        };
        require(valid&&occurrence.0.tick>=st.now,"invalid scheduled occurrence")?;
    }
    Ok(())
}

fn offense_ok(pack:&BattlePack,st:&State,offense:Option<FrozenOffense>,parts:usize)->bool {
    offense.is_none_or(|offense|offense.band<st.bands&&offense.worth>=0&&offense.quality>=0&&offense.damage_scale>=0&&offense.gear.is_none_or(|gear|gear.def.index()<pack.equipment.len()&&gear.slot.index()<pack.slots.len()&&gear.part.is_none_or(|part|part.index()<parts)&&gear.integrity>=0&&gear.quality>=0))
}
fn order_ok(pack:&BattlePack,order:Order)->bool {match order {Order::FocusPart(id)=>id.index()<pack.tags.len(),Order::RetreatAt(share)=>(0..=1000).contains(&share),_=>true}}
fn subject_ok(pack:&BattlePack,subject:Subject)->bool {match subject {Subject::Species(id)=>id.index()<pack.species.len(),Subject::Ability(id)=>id.index()<pack.abilities.len(),_=>true}}
fn validate_zones(pack:&BattlePack,zones:&[ZoneDef])->Result<(),String> {require(zones.iter().enumerate().all(|(i,zone)|zone.from<=zone.to&&zones[..i].iter().all(|other|other.id!=zone.id)&&zone.states.iter().all(|state|usize::from(*state)<pack.zone_tags.len())&&zone.features.iter().all(|tag|tag.index()<pack.tags.len())),"invalid environment zone")}
fn validate_script(pack:&BattlePack,script:&[ScriptStep],sides:&[SideSetup],actors:&[crate::ids::ActorId])->Result<(),String> {
    for step in script {
        if let ScriptWhen::Once(_,predicate)=&step.when {require(predicate_ok(pack,predicate),"invalid script predicate")?;}
        match &step.action {
            ScriptAction::Effect(_,effect)=>require(effect_ok(pack,effect),"invalid script effect")?,
            ScriptAction::Doctrine(_,id)=>require(id.index()<pack.doctrines.len(),"invalid script doctrine")?,
            ScriptAction::Spawn(actor)=>{let setup=Setup {seed:0,limits:Limits {max_events:1,max_ticks:1},arena:Arena::default(),sides:sides.to_vec(),combatants:vec![(**actor).clone()],script:Vec::new(),opening:None};validate_setup_context(pack,&setup,actors)?;},
            _=>{}
        }
    }Ok(())
}
fn quantity_ok(pack:&BattlePack,q:&crate::expr::Quantity)->bool {use crate::expr::Quantity::*;match q {Stat(id)=>id.index()<pack.stats.len(),Gauge(id)|GaugeShare(id)=>id.index()<pack.gauges.len(),StatusStacks(id)=>id.index()<pack.statuses.len(),PartCondition(id)|PartIntegrityShare(id)=>id.index()<pack.tags.len(),Capacity(id)=>id.index()<pack.capacities.len(),KnownConfidence(id)=>id.index()<pack.facts.len(),OfActor(q)=>quantity_ok(pack,q),Count(selector)=>selector_ok(pack,selector),_=>true}}
fn selector_ok(pack:&BattlePack,selector:&crate::expr::Selector)->bool {use crate::expr::Selector::*;match selector {Lowest(q)|Highest(q)=>quantity_ok(pack,q),Part(tag)=>tag.is_none_or(|id|id.index()<pack.tags.len()),_=>true}}
fn predicate_ok(pack:&BattlePack,p:&crate::expr::Predicate)->bool {use crate::expr::Predicate::*;match p {Cmp(a,_,b)=>quantity_ok(pack,a)&&quantity_ok(pack,b),HasTag(id)|Expects(id)=>id.index()<pack.tags.len(),Known(id)|Believes(id,_)=>id.index()<pack.facts.len(),Exposed(id)=>id.is_none_or(|id|id.index()<pack.tags.len()),AbilityReady(id)=>id.index()<pack.abilities.len(),Not(p)=>predicate_ok(pack,p),And(parts)|Or(parts)=>parts.iter().all(|p|predicate_ok(pack,p)),_=>true}}
fn effect_ok(pack:&BattlePack,effect:&crate::pack::Effect)->bool {use crate::pack::{Effect::*};match effect {
    Damage(spec)=>spec.channel.is_none_or(|id|id.index()<pack.channels.len())&&spec.on_hit.iter().chain(&spec.on_contact).chain(&spec.on_guard).chain(&spec.on_miss).all(|effect|effect_ok(pack,effect))&&spec.local_tags.iter().chain(&spec.local_tissues).all(|id|id.index()<pack.tags.len()),
    Gauge {gauge,amount,..}=>gauge.index()<pack.gauges.len()&&quantity_ok(pack,amount),ReportDefeat {share}=>pack.core.defeat.is_some_and(|key|key.index()<pack.facts.len())&&(0..=1000).contains(share),
    Treat {class,..}=>class.index()<pack.tags.len(),ApplyStatus {status,..}|Protect {status,..}=>status.index()<pack.statuses.len(),RemoveStatus {tag,..}=>tag.index()<pack.tags.len(),Wound {wound,part}=>wound.index()<pack.wounds.len()&&part.index()<pack.tags.len(),Sever {part}=>part.index()<pack.tags.len(),Summon {species,..}=>species.index()<pack.species.len(),Reveal {fact,..}=>fact.index()<pack.facts.len(),Trigger {ability}=>ability.index()<pack.abilities.len(),If {when,then,otherwise}=>predicate_ok(pack,when)&&then.iter().chain(otherwise).all(|effect|effect_ok(pack,effect)),Repeat {effects,..}=>effects.iter().all(|effect|effect_ok(pack,effect)),Zone {state,..}=>usize::from(*state)<pack.zone_tags.len(),Draw {equipment}=>equipment.index()<pack.equipment.len(),Order {part}=>part.is_none_or(|id|id.index()<pack.tags.len()),_=>true
}}

#[cfg(test)]
mod audience_tests {
    use super::*;
    use crate::{Battle,LifeState,ids::*,pack::*,record::{EventKind,ObservationAudience}};

    fn fixture()->(BattlePack,Setup) {
        let pack=BattlePack {
            rules:Rules {rate_min:1,rate_max:2000,upkeep_ticks:10,..Default::default()},
            core:Core {vitality:GaugeId(0),..Default::default()},
            stats:vec![StatDef {base:1000,min:1,max:2000,..Default::default()}],stat_order:vec![StatId(0)],
            gauges:vec![GaugeDef {max_base:1000,start:1000,..Default::default()}],
            bodies:vec![BodyPlanDef {parts:vec![PartDef {weight:1,integrity:1000,vital_share:1000,..Default::default()}],engage:1,..Default::default()}],
            species:vec![SpeciesDef {bulk:1000,..Default::default()}],
            abilities:vec![AbilityDef {target:TargetKind::Own,intents:vec![IntentKind::Idle],..Default::default()}],
            doctrines:vec![DoctrineDef::default()],..Default::default()
        };
        let setup=Setup {
            seed:7,limits:Limits {max_events:100,max_ticks:100},arena:Arena {bands:1,..Default::default()},
            sides:(0..2).map(|raw|SideSetup {id:SideId(raw),objective:Objective::Kill,orders:Vec::new()}).collect(),
            combatants:(0..2).map(|raw|CombatantSetup {
                initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
                order_scope:Default::default(),orders:Vec::new(),company:None,id:ActorId(u16::from(raw)),side:SideId(raw),species:SpeciesId(0),body:BodyPlanId(0),
                attributes:Vec::new(),build:Default::default(),equipment:Vec::new(),consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),
                start_shares:Vec::new(),start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,
                doctrine:DoctrineId(0),placement:Placement {band:0,slot:0,..Default::default()},leader:false,retreat_below:0,potion_below:0
            }).collect(),
            script:Vec::new(),opening:None
        };
        (pack,setup)
    }

    #[test]
    fn snapshot_restore_rejects_malformed_observation_audiences() {
        let (pack,setup)=fixture();
        let battle=Battle::new(&pack,&setup,Recorder::Log);
        assert!(!battle.log().audiences.is_empty());
        assert!(Battle::try_restore(&pack,&battle.snapshot()).is_ok());
        for members in [vec![ActorId(1),ActorId(0)],vec![ActorId(0),ActorId(0)],vec![ActorId(2)]] {
            let mut changed=Battle::restore(&pack,&battle.snapshot());changed.st.log.audiences[0]=members;
            assert!(Battle::try_restore(&pack,&changed.snapshot()).is_err(),"malformed audience membership must be rejected");
        }
        for audience in [ObservationAudience::Set(ObservationAudienceId(u32::MAX)),ObservationAudience::One(ActorId(2))] {
            let mut changed=Battle::restore(&pack,&battle.snapshot());
            let event=changed.st.log.events.iter_mut().find(|event|matches!(event.kind,EventKind::AnatomyObserved {..})).unwrap();
            if let EventKind::AnatomyObserved {audience:known,..}=&mut event.kind {*known=audience;}
            assert!(Battle::try_restore(&pack,&changed.snapshot()).is_err(),"malformed observation reference must be rejected");
        }
        let mut changed=Battle::restore(&pack,&battle.snapshot());
        let event=changed.st.log.events.iter_mut().find(|event|matches!(event.kind,EventKind::AnatomyObserved {..})).unwrap();
        if let EventKind::AnatomyObserved {actor,..}=&mut event.kind {*actor=ActorId(2);}
        assert!(Battle::try_restore(&pack,&changed.snapshot()).is_err(),"an observation subject must belong to the retained roster");
    }

    #[test]
    fn snapshot_restore_preserves_historical_audiences_and_visibility() {
        let (pack,setup)=fixture();let mut battle=Battle::new(&pack,&setup,Recorder::Log);
        battle.st.actors[1].life=LifeState::Fled;
        let restored=Battle::try_restore(&pack,&battle.snapshot()).unwrap();
        assert_eq!(restored.log(),battle.log());
        for event in &restored.log().events {if let EventKind::AnatomyObserved {audience,..}=event.kind {
            for observer in [ActorId(0),ActorId(1),ActorId(2)] {assert_eq!(restored.log().observes(audience,observer),battle.log().observes(audience,observer));}
        }}
    }

    #[test]
    fn snapshot_restore_rejects_more_source_slots_than_admission_can_grant() {
        let (pack,setup)=fixture();let mut battle=Battle::new(&pack,&setup,Recorder::Log);
        assert!(Battle::try_restore(&pack,&battle.snapshot()).is_ok());
        assert_eq!(battle.st.actors[0].abilities.len(),1);
        let known=battle.st.actors[0].abilities[0];battle.st.actors[0].abilities.push(known);
        assert!(Battle::try_restore(&pack,&battle.snapshot()).is_err(),"one unbound definition cannot create two distinct source slots");
    }

    #[test]
    fn snapshot_restore_rejects_aliased_sources_below_the_cardinality_bound() {
        let (mut pack,mut setup)=fixture();pack.slots.push("armor".into());
        pack.equipment.push(EquipmentDef {name:"coat".into(),slot:EquipSlot(0),kind:EquipKind::Armor(ArmorDef::default()),integrity:100,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),natural:false,mirrors:None});
        setup.combatants[1].equipment.push(Equipped {visor_open:false,part:None,slot:EquipSlot(0),equipment:EquipmentId(0),integrity:100,quality:1000,provenance:0});
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);assert!(Battle::try_restore(&pack,&battle.snapshot()).is_ok());
        let known=battle.st.actors[1].abilities[0];battle.st.actors[1].abilities.push(known);
        assert_eq!(battle.st.actors[1].abilities.len(),2,"the loose gear-plus-unbound bound permits two slots");
        assert!(Battle::try_restore(&pack,&battle.snapshot()).is_err(),"two instance IDs cannot alias the same actual grant");
    }

    #[test]
    fn snapshot_restore_rejects_reordered_immutable_source_slots() {
        let (mut pack,mut setup)=fixture();pack.abilities.push(pack.abilities[0].clone());setup.combatants[0].build.abilities.push(AbilityId(1));
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);assert!(Battle::try_restore(&pack,&battle.snapshot()).is_ok());
        assert_eq!(battle.st.actors[0].abilities.len(),2);battle.st.actors[0].abilities.swap(0,1);
        assert!(Battle::try_restore(&pack,&battle.snapshot()).is_err(),"restoration cannot reassign stable instance IDs to other grants");
    }
}

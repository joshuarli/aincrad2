//! Validation for untrusted setup and snapshot indices. Positional layouts never cross packs.
use crate::{pack::BattlePack,setup::*,state::*};
fn require(ok:bool,message:&str)->Result<(),String> {if ok {Ok(())} else {Err(message.into())}}
pub(crate) fn validate_setup(pack:&BattlePack,setup:&Setup)->Result<(),String> {
    require(setup.combatants.len()<=65536&&setup.sides.len()<=64,"too many actors or sides")?;
    require(setup.script.len()<=65536&&setup.sides.iter().enumerate().all(|(i,side)|setup.sides[..i].iter().all(|other|other.id!=side.id)),"duplicate side or too many script steps")?;
    validate_zones(pack,&setup.arena.zones)?;
    validate_script(pack,&setup.script,&setup.sides)?;
    let mut ids:Vec<_>=setup.combatants.iter().map(|actor|actor.id).collect();ids.sort();
    require(ids.windows(2).all(|pair|pair[0]!=pair[1]),"duplicate actor identity")?;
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
        require(actor.build.proficiency.iter().all(|(id,_)|id.index()<pack.families.len())&&actor.knowledge.iter().all(|fact|fact.key.index()<pack.facts.len()&&subject_ok(pack,fact.subject)),"invalid proficiency or knowledge")?;
        require(setup.sides.iter().any(|side|side.id==actor.side),"actor side is absent")?;
        require(actor.attributes.iter().all(|(id,_)|id.index()<pack.attributes.len())&&actor.build.abilities.iter().all(|id|id.index()<pack.abilities.len())&&actor.build.nodes.iter().all(|node|node.node.index()<pack.spec_nodes.len()&&node.level>0&&node.level<=pack.spec_nodes[node.node.index()].levels.max(1)),"invalid build")?;
        require(actor.equipment.len()+pack.species[actor.species.index()].equipment.len()<=256&&actor.equipment.iter().all(|gear|gear.equipment.index()<pack.equipment.len()&&gear.slot.index()<pack.slots.len()&&gear.integrity>=0&&gear.quality>=0&&gear.part.is_none_or(|part|part.index()<parts&&pack.bodies[actor.body.index()].parts[part.index()].slots.contains(&gear.slot))),"invalid equipment")?;
        require(actor.injuries.iter().all(|injury|injury.part.index()<parts&&injury.wound.is_none_or(|id|id.index()<pack.wounds.len())&&injury.prosthetic.is_none_or(|id|id.index()<pack.prosthetics.len())&&injury.damage>=0&&injury.prosthetic.is_none_or(|id|pack.prosthetics[id.index()].part_tags.iter().all(|tag|body.parts[injury.part.index()].tags.contains(tag)))),"invalid injury")?;
        require(actor.consumables.iter().all(|(id,_)|id.index()<pack.items.len())&&actor.qualities.iter().all(|(id,quality)|id.index()<pack.items.len()&&*quality>=0),"invalid carried item")?;
        require(actor.build.nodes.iter().enumerate().all(|(i,node)|actor.build.nodes[..i].iter().all(|other|other.node!=node.node)),"duplicate specialization")?;
        require(actor.start_statuses.iter().all(|(id,_)|id.index()<pack.statuses.len())&&actor.start_gauges.iter().chain(&actor.start_shares).all(|(id,_)|id.index()<pack.gauges.len()),"invalid initial gauge or status")?;
    }
    Ok(())
}
pub(crate) fn validate_state(pack:&BattlePack,st:&State)->Result<(),String> {
    require(st.bands>0&&st.sides.len()<=64&&st.actors.len()<=65536,"invalid state bounds")?;
    require(st.actors.windows(2).all(|pair|pair[0].id<pair[1].id),"actors must have unique sorted IDs")?;
    validate_zones(pack,&st.zones.iter().map(|zone|{let mut def=zone.def.clone();def.states=zone.states.clone();def}).collect::<Vec<_>>())?;
    validate_script(pack,&st.script.iter().map(|(step,_)|step.clone()).collect::<Vec<_>>(),&st.sides.iter().map(|side|SideSetup {id:side.id,objective:side.objective,orders:side.orders.clone()}).collect::<Vec<_>>())?;
    let actor_ok=|index:u16|usize::from(index)<st.actors.len();
    let clock_ok=|index:u16,clock:u8|actor_ok(index)&&usize::from(clock)<st.actors[usize::from(index)].clocks.len();
    for actor in &st.actors {
        require(actor.species.index()<pack.species.len()&&actor.body.index()<pack.bodies.len()&&actor.doctrine.index()<pack.doctrines.len(),"invalid actor definition")?;
        let parts=pack.bodies[actor.body.index()].parts.len();
        require(actor.parts.len()==parts&&parts<=64&&actor.capacities.len()==pack.capacities.len()&&actor.stats.len()==pack.stats.len()&&actor.gauges.len()==pack.gauges.len()&&actor.attributes.len()==pack.attributes.len(),"invalid state vector layout")?;
        require(usize::from(actor.side)<st.sides.len()&&actor.band<st.bands&&actor.clocks.len()<=256,"invalid actor location or sources")?;
        require(actor.parts.iter().all(|part|part.damage>=0&&part.by.is_none_or(actor_ok)&&part.prosthetic.is_none_or(|id|id.index()<pack.prosthetics.len()))&&actor.wounds.iter().all(|wound|wound.part.index()<parts&&wound.wound.index()<pack.wounds.len()&&wound.by.is_none_or(actor_ok)),"invalid anatomy")?;
        require(actor.gear.len()<=256&&actor.gear.iter().all(|gear|gear.def.index()<pack.equipment.len()&&gear.slot.index()<pack.slots.len()&&gear.part.is_none_or(|id|id.index()<parts)&&gear.dropped_at.is_none_or(|band|band<st.bands)),"invalid gear instance")?;
        require(actor.abilities.iter().all(|known|known.ability.index()<pack.abilities.len()&&known.via.is_none_or(|via|usize::from(via)<actor.gear.len())&&known.clock.is_none_or(|clock|usize::from(clock)<actor.clocks.len())&&known.item.is_none_or(|id|id.index()<pack.items.len())),"invalid ability instance")?;
        require(actor.items.iter().all(|(id,_,_)|id.index()<pack.items.len())&&actor.qualities.iter().all(|(id,_)|id.index()<pack.items.len()),"invalid carried item")?;
        require(actor.statuses.iter().all(|status|status.status.index()<pack.statuses.len()&&status.by.is_none_or(actor_ok))&&actor.stance.is_none_or(|id|id.index()<pack.stances.len())&&actor.drifting.iter().all(|id|id.index()<pack.gauges.len()),"invalid status or gauge")?;
        require(actor.engaged.iter().chain(&actor.attackers).all(|id|actor_ok(*id))&&actor.last_attacker.is_none_or(actor_ok)&&actor.protecting.is_none_or(|(id,_)|actor_ok(id)),"invalid actor reference")?;
        require(actor.nodes.iter().all(|node|node.node.index()<pack.spec_nodes.len())&&actor.proficiency.iter().chain(&actor.family_uses.iter().map(|(id,uses)|(*id,i32::from(*uses))).collect::<Vec<_>>()).all(|(id,_)|id.index()<pack.families.len()),"invalid specialization or family")?;
        require(actor.facts.iter().all(|fact|fact.key.index()<pack.facts.len()&&subject_ok(pack,fact.subject))&&actor.patterns.iter().all(|pattern|subject_ok(pack,pattern.source)&&pattern.ability.index()<pack.abilities.len()),"invalid learned fact or pattern")?;
        require(actor.intents.iter().all(|intent|intent.cue.index()<pack.cues.len()&&intent.ability.is_none_or(|id|id.index()<pack.abilities.len())),"invalid perceived cue")?;
        for clock in &actor.clocks {
            require(clock.part.is_none_or(|id|id.index()<parts),"invalid source part")?;
            if let Some(action)=clock.action {
                require(action.ability.index()<pack.abilities.len()&&usize::from(action.costs)<=MAX_COSTS&&action.paid.iter().take(usize::from(action.costs)).all(|(id,_)|id.index()<pack.gauges.len())&&action.via.is_none_or(|via|usize::from(via)<actor.gear.len())&&action.target.is_none_or(actor_ok)&&action.aim.is_none_or(|id|id.index()<pack.tags.len())&&action.item.is_none_or(|id|id.index()<pack.items.len()),"invalid pending action")?;
                require(action.part.is_none_or(|part|action.target.is_some_and(|target|part.index()<st.actors[usize::from(target)].parts.len())),"invalid anatomical target")?;
            }
        }
    }
    require(st.pending.is_none_or(|(actor,clock)|clock_ok(actor,clock)),"invalid pending choice")?;
    for occurrence in &st.queue {
        let valid=match occurrence.0.what {
            What::Script(index)=>usize::from(index)<st.script.len(),
            What::Expire {actor,..}|What::Upkeep {actor}=>actor_ok(actor),
            What::Cue {actor,clock,..}|What::Resolve {actor,clock,..}|What::Finish {actor,clock,..}|What::Ready {actor,clock,..}=>clock_ok(actor,clock),
        };
        require(valid&&occurrence.0.tick>=st.now,"invalid scheduled occurrence")?;
    }
    Ok(())
}

fn order_ok(pack:&BattlePack,order:Order)->bool {match order {Order::FocusPart(id)=>id.index()<pack.tags.len(),Order::RetreatAt(share)=>(0..=1000).contains(&share),_=>true}}
fn subject_ok(pack:&BattlePack,subject:Subject)->bool {match subject {Subject::Species(id)=>id.index()<pack.species.len(),Subject::Ability(id)=>id.index()<pack.abilities.len(),_=>true}}
fn validate_zones(pack:&BattlePack,zones:&[ZoneDef])->Result<(),String> {require(zones.iter().enumerate().all(|(i,zone)|zone.from<=zone.to&&zones[..i].iter().all(|other|other.id!=zone.id)&&zone.states.iter().all(|state|usize::from(*state)<pack.zone_tags.len())&&zone.features.iter().all(|tag|tag.index()<pack.tags.len())),"invalid environment zone")}
fn validate_script(pack:&BattlePack,script:&[ScriptStep],sides:&[SideSetup])->Result<(),String> {
    for step in script {
        if let ScriptWhen::Once(_,predicate)=&step.when {require(predicate_ok(pack,predicate),"invalid script predicate")?;}
        match &step.action {
            ScriptAction::Effect(_,effect)=>require(effect_ok(pack,effect),"invalid script effect")?,
            ScriptAction::Doctrine(_,id)=>require(id.index()<pack.doctrines.len(),"invalid script doctrine")?,
            ScriptAction::Spawn(actor)=>{let setup=Setup {seed:0,limits:Limits {max_events:1,max_ticks:1},arena:Arena::default(),sides:sides.to_vec(),combatants:vec![(**actor).clone()],script:Vec::new(),opening:None};validate_setup(pack,&setup)?;},
            _=>{}
        }
    }Ok(())
}
fn quantity_ok(pack:&BattlePack,q:&crate::expr::Quantity)->bool {use crate::expr::Quantity::*;match q {Stat(id)=>id.index()<pack.stats.len(),Gauge(id)|GaugeShare(id)=>id.index()<pack.gauges.len(),StatusStacks(id)=>id.index()<pack.statuses.len(),PartCondition(id)|PartIntegrityShare(id)=>id.index()<pack.tags.len(),Capacity(id)=>id.index()<pack.capacities.len(),KnownConfidence(id)=>id.index()<pack.facts.len(),OfActor(q)=>quantity_ok(pack,q),Count(selector)=>selector_ok(pack,selector),_=>true}}
fn selector_ok(pack:&BattlePack,selector:&crate::expr::Selector)->bool {use crate::expr::Selector::*;match selector {Lowest(q)|Highest(q)=>quantity_ok(pack,q),Part(tag)=>tag.is_none_or(|id|id.index()<pack.tags.len()),_=>true}}
fn predicate_ok(pack:&BattlePack,p:&crate::expr::Predicate)->bool {use crate::expr::Predicate::*;match p {Cmp(a,_,b)=>quantity_ok(pack,a)&&quantity_ok(pack,b),HasTag(id)|Expects(id)=>id.index()<pack.tags.len(),Known(id)|Believes(id,_)=>id.index()<pack.facts.len(),Exposed(id)=>id.is_none_or(|id|id.index()<pack.tags.len()),AbilityReady(id)=>id.index()<pack.abilities.len(),Not(p)=>predicate_ok(pack,p),And(parts)|Or(parts)=>parts.iter().all(|p|predicate_ok(pack,p)),_=>true}}
fn effect_ok(pack:&BattlePack,effect:&crate::pack::Effect)->bool {use crate::pack::{Effect::*};match effect {
    Damage(spec)=>spec.channel.is_none_or(|id|id.index()<pack.channels.len())&&spec.on_hit.iter().chain(&spec.on_contact).chain(&spec.on_guard).all(|effect|effect_ok(pack,effect))&&spec.local_tags.iter().chain(&spec.local_tissues).all(|id|id.index()<pack.tags.len()),
    Gauge {gauge,amount,..}=>gauge.index()<pack.gauges.len()&&quantity_ok(pack,amount),
    Treat {class,..}=>class.index()<pack.tags.len(),ApplyStatus {status,..}|Protect {status,..}=>status.index()<pack.statuses.len(),RemoveStatus {tag,..}=>tag.index()<pack.tags.len(),Wound {wound,part}=>wound.index()<pack.wounds.len()&&part.index()<pack.tags.len(),Sever {part}=>part.index()<pack.tags.len(),Summon {species,..}=>species.index()<pack.species.len(),Reveal {fact,..}=>fact.index()<pack.facts.len(),Trigger {ability}=>ability.index()<pack.abilities.len(),If {when,then,otherwise}=>predicate_ok(pack,when)&&then.iter().chain(otherwise).all(|effect|effect_ok(pack,effect)),Repeat {effects,..}=>effects.iter().all(|effect|effect_ok(pack,effect)),Zone {state,..}=>usize::from(*state)<pack.zone_tags.len(),Draw {equipment}=>equipment.index()<pack.equipment.len(),Order {part}=>part.is_none_or(|id|id.index()<pack.tags.len()),_=>true
}}

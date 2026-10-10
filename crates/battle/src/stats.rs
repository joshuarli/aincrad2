//! Stats and modifiers: one stack, `base → flat → stage/percent → clamp`, with every
//! contribution nameable for the trace. Also the truth lens the rules read through.

use crate::engine::Battle;
use crate::expr::{FAR, Lens, Moment, Quantity, Selector};
use crate::ids::*;
use crate::num::{pm, share};
use crate::pack::*;
use crate::record::{Condition, StatPart};
use crate::setup::LifeState;

/// A modifier and where it came from.
#[derive(Clone, Copy)]
struct Sourced {
    modifier: Modifier,
    amount: i32,
    from: From,
}

#[derive(Clone, Copy)]
enum From {
    Species(SpeciesId),
    Status(StatusId),
    Equipment(EquipmentId),
    Stance(StanceId),
    Node(SpecNodeId),
}

impl Battle<'_> {
    /// Recomputes a combatant's capacities, stats and gauge maxima from its current
    /// body, gear and statuses. Called whenever any of those change.
    pub(crate) fn refresh(&mut self, actor: usize) {
        let pack = self.pack;
        let before = std::mem::take(&mut self.st.actors[actor].capacities);
        let mut after = before.clone();
        self.recompute_capacities(actor, &mut after);
        let fighter = &mut self.st.actors[actor];
        // Most wounds leave capacities where they were; stats only move when something they read did.
        let unchanged = after == before && !fighter.mods_dirty;
        fighter.capacities = after;
        fighter.dirty = false;
        if unchanged {self.record_anatomy(actor);return;}
        fighter.mods_dirty = false;
        let body = &pack.bodies[fighter.body.index()];
        fighter.hands = match pack.core.grip {
            None => u8::MAX,
            Some(grip) => body.parts.iter().enumerate().filter(|(part, def)| def.capacities.iter().any(|(capacity, amount)| *capacity == grip && *amount > 0) && effective(pack, body, &fighter.parts, *part) < Condition::Crippled && local_capacity(pack,fighter,*part,grip)>0).count() as u8,
        };
        fighter.covered = 0;
        for (part, _def) in body.parts.iter().enumerate() {
            let covered = fighter.parts[part].condition != Condition::Gone && fighter.gear.iter().filter(|gear| !gear.lost && gear.integrity > 0 && mount_covers(pack,fighter,gear,part)).any(|gear| match &pack.equipment[gear.def.index()].kind {
                EquipKind::Armor(armor) => armor.covers.iter().any(|(tag, coverage)| *coverage > 0 && protection_tags(body,part).contains(tag)),
                EquipKind::Weapon(_) => false,
            });
            if covered { fighter.covered |= 1 << part; }
        }
        let holding:Vec<_>=fighter.gear.iter().map(|gear|!pack.equipment[gear.def.index()].natural&&matches!(pack.equipment[gear.def.index()].kind,EquipKind::Armor(_))&&matches!(pack.slots[gear.slot.index()].as_str(),"main-hand"|"off-hand")&&gear.part.is_some_and(|part|effective(pack,body,&fighter.parts,part.index())<Condition::Crippled&&pack.core.grip.is_none_or(|grip|local_capacity(pack,fighter,part.index(),grip)>0))).collect();
        let mut allocated=fighter.gear.iter().enumerate().filter(|(index,gear)|!gear.lost&&holding[*index]).fold(0u64,|bits,(_,gear)|bits|gear.part.map_or(0,|part|1u64<<part.0));
        for index in 0..fighter.gear.len() {
            let gear = fighter.gear[index];
            let def = &pack.equipment[gear.def.index()];
            // A carried weapon needs a hand that can close around it; a natural one works until its part is gone.
            let broken = Condition::Crippled;
            let mounted = gear.part.is_none_or(|part| effective(pack, body, &fighter.parts, part.index()) < broken);
            let in_hand = def.natural || !matches!(def.kind, EquipKind::Weapon(_)) || pack.core.grip.is_none_or(|grip| gear.part.is_some_and(|part| body.parts[part.index()].capacities.iter().any(|(capacity, amount)| *capacity == grip && *amount > 0)));
            let mut usable=!gear.lost&&mounted&&in_hand&&gear.part.is_none_or(|part|def.natural||!matches!(def.kind,EquipKind::Weapon(_))||pack.core.grip.is_none_or(|grip|local_capacity(pack,fighter,part.index(),grip)>0));
            let mut grips=if usable&&holding[index] {gear.part.map_or(0,|part|1u64<<part.0)} else {0};
            if usable&&!def.natural&&let EquipKind::Weapon(weapon)=&def.kind&&let Some(grip)=pack.core.grip {
                if let Some(part)=gear.part {grips=1u64<<part.0;}
                if grips&allocated!=0 {usable=false;} else {
                    for part in 0..body.parts.len() {
                        if grips.count_ones()>=u32::from(weapon.hands.max(1)) {break;}
                        let bit=1u64<<part;
                        if (allocated|grips)&bit==0&&effective(pack,body,&fighter.parts,part)<Condition::Crippled&&local_capacity(pack,fighter,part,grip)>0 {grips|=bit;}
                    }
                    usable=grips.count_ones()>=u32::from(weapon.hands.max(1));
                }
            }
            if usable {allocated|=grips;} else {grips=0;}
            fighter.gear[index].grips=grips;fighter.gear[index].usable=usable;
        }
        let modifiers = self.modifiers(actor);
        let mut values = std::mem::take(&mut self.st.actors[actor].stats);
        for &stat in &pack.stat_order {
            values[stat.index()] = self.compute_stat(actor, stat, &modifiers, &values, None);
        }
        let fighter = &mut self.st.actors[actor];
        fighter.stats = values;
        let mut changes=Vec::new();
        for gauge in 0..pack.gauges.len() {
            if !fighter.gauges[gauge].present || pack.gauges[gauge].max_stat.is_none() { continue; }
            let max = pm(pack.gauges[gauge].max_base + pack.gauges[gauge].max_stat.map_or(0, |stat| fighter.stats[stat.index()]), pack.species[fighter.species.index()].gauge_scale(GaugeId(gauge as u8)));
            let state = &mut fighter.gauges[gauge];
            if state.max != 0 && state.max != max.max(0) { let from=state.cur; state.max = max.max(0); state.cur = state.cur.min(state.max); if from!=state.cur {changes.push((GaugeId(gauge as u8),from,state.cur));} }
        }
        let id=fighter.id;
        for (gauge,from,to) in changes {self.emit(crate::record::EventKind::GaugeChanged {actor:id,gauge,from,to},None);}
        self.record_anatomy(actor);
    }

    pub(crate) fn record_anatomy(&mut self,actor:usize) {
        if !self.st.actors[actor].anatomy_ready {return;}
        let fighter=&self.st.actors[actor];let body=&self.pack.bodies[fighter.body.index()];
        let count=|tag:&str,working:bool|body.parts.iter().enumerate().filter(|(part,def)|def.tags.iter().any(|id|self.pack.tags[id.index()]==tag)&&effective(self.pack,body,&fighter.parts,*part)!=Condition::Gone&&(!working||fighter.life!=LifeState::Dead&&effective(self.pack,body,&fighter.parts,*part)<Condition::Crippled&&!fighter.statuses.iter().any(|status|scope_contains(body,status.scope,Some(PartId(*part as u8)))&&self.pack.statuses[status.status.index()].no_act)&&self.pack.capacities.iter().position(|capacity|capacity=="vision").is_none_or(|vision|tag!="eye"||local_capacity(self.pack,fighter,*part,CapacityId(vision as u8))>0))).count() as u8;
        let values=(count("head",false),count("head",true),count("eye",false),count("eye",true),fighter.life!=LifeState::Dead&&self.visual(actor));
        let before=fighter.anatomy;if before==Some(values) {return;}
        let id=fighter.id;if before.is_none_or(|before|before.4!=values.4) {self.visual_audience=None;}self.st.actors[actor].anatomy=Some(values);
        let (live_heads,working_heads,live_eyes,working_eyes,sight)=values;
        self.emit(crate::record::EventKind::AnatomyChanged {actor:id,live_heads,working_heads,live_eyes,working_eyes,sight},None);
        self.observe_anatomy(actor);
        if before.is_some_and(|before|!before.4&&sight) {for subject in 0..self.st.actors.len() {if subject!=actor {self.observe_anatomy(subject);}}}
    }

    pub(crate) fn observe_anatomy(&mut self,actor:usize) {
        if !self.observing_admission()||!self.admission_event() {return;}
        let Some((live_heads,working_heads,live_eyes,working_eyes,sight))=self.st.actors[actor].anatomy else {return;};
        let id=self.st.actors[actor].id;
        let (audience,viewer)=self.anatomy_audience();
        if let Some(viewer)=viewer {
            let mut seen=crate::perception::Perceived::default();self.perceive(usize::from(viewer),actor,&mut seen);
            let body=&self.pack.bodies[self.st.actors[actor].body.index()];
            let count=|tag:&str|body.parts.iter().enumerate().filter(|(part,def)|def.tags.iter().any(|id|self.pack.tags[id.index()]==tag)&&!seen.concealed.contains(&PartId(*part as u8))&&!seen.injuries.contains(&(PartId(*part as u8),Condition::Gone))).count() as u8;
            let concealed=|tag:&str|seen.concealed.iter().any(|part|body.parts[part.index()].tags.iter().any(|id|self.pack.tags[id.index()]==tag));
            let dead=self.st.actors[actor].life==LifeState::Dead;
            self.emit(crate::record::EventKind::AnatomyObserved {audience:crate::record::ObservationAudience::Set(audience),actor:id,live_heads:(!concealed("head")).then(||count("head")),working_heads:dead.then_some(working_heads),live_eyes:(!concealed("eye")).then(||count("eye")),working_eyes:dead.then_some(working_eyes),sight:dead.then_some(sight)},None);
        }
        // Public sightings never erase what a person knows of their own body.
        self.emit(crate::record::EventKind::AnatomyObserved {audience:crate::record::ObservationAudience::One(id),actor:id,live_heads:Some(live_heads),working_heads:Some(working_heads),live_eyes:Some(live_eyes),working_eyes:Some(working_eyes),sight:Some(sight)},None);
    }

    fn anatomy_audience(&mut self)->(ObservationAudienceId,Option<u16>) {
        if let Some(audience)=self.visual_audience {return audience;}
        let actors:Vec<_>=self.st.actors.iter().filter(|actor|actor.anatomy_ready&&actor.life==LifeState::Active&&actor.anatomy.is_some_and(|anatomy|anatomy.4)).map(|actor|actor.id).collect();
        let viewer=actors.first().map(|actor|self.index_of(*actor).expect("cohort actor exists") as u16);
        let id=if self.st.recorder==crate::setup::Recorder::Off||viewer.is_none() {ObservationAudienceId(0)}else {
            let index=if let Some(index)=self.st.log.audiences.iter().position(|known|*known==actors) {index}else {self.st.log.audiences.push(actors);self.st.log.audiences.len()-1};ObservationAudienceId(u32::try_from(index).expect("audience count cannot exceed event count"))
        };
        self.visual_audience=Some((id,viewer));(id,viewer)
    }

    pub(crate) fn source_stat(&self,actor:usize,source:Option<PartId>,stat:Option<StatId>)->i32 {
        let Some(stat)=stat else {return 0;};
        self.compute_source_stat(actor,source,stat,None)
    }

    pub(crate) fn explain_source_stat(&self,actor:usize,source:Option<PartId>,stat:StatId)->(i32,Vec<StatPart>) {
        let mut parts=Vec::new();let value=self.compute_source_stat(actor,source,stat,Some(&mut parts));(value,parts)
    }

    fn compute_source_stat(&self,actor:usize,source:Option<PartId>,stat:StatId,mut sink:Option<&mut Vec<StatPart>>)->i32 {
        let fighter=&self.st.actors[actor];let modifiers=self.modifiers_for(actor,source);
        if source.is_none()||!fighter.statuses.iter().any(|status|matches!(status.scope,crate::state::ControlScope::Part(_))&&!self.pack.statuses[status.status.index()].modifiers.is_empty()) {return self.compute_stat(actor,stat,&modifiers,&fighter.stats,sink);}
        // A local input also changes stats derived from it. Reusing the body's
        // aggregate prerequisites would discard that part's modifiers.
        let mut values=fighter.stats.clone();
        for &next in &self.pack.stat_order {values[next.index()]=self.compute_stat(actor,next,&modifiers,&values,if next==stat {sink.take()}else {None});if next==stat {return values[next.index()];}}
        unreachable!("the compiled stat order contains every requested stat")
    }

    pub(crate) fn gauge_max(&self, actor: usize, gauge: GaugeId) -> i32 {
        let def = &self.pack.gauges[gauge.index()];
        let scale = self.pack.species[self.st.actors[actor].species.index()].gauge_scale(gauge);
        pm(def.max_base + def.max_stat.map_or(0, |stat| self.st.actors[actor].stats[stat.index()]), scale).max(0)
    }

    fn recompute_capacities(&self, actor: usize, out: &mut [i32]) {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        let body = &pack.bodies[fighter.body.index()];
        out.iter_mut().for_each(|value| *value = 0);
        for (part, def) in body.parts.iter().enumerate() {
            if def.capacities.is_empty() { continue; }
            for &(capacity, _amount) in &def.capacities {
                out[capacity.index()] += local_capacity(pack,fighter,part,capacity);

            }
        }
    }

    fn modifiers(&self,actor:usize)->Vec<Sourced> {self.modifiers_for(actor,None)}

    fn modifiers_for(&self, actor: usize,source:Option<PartId>) -> Vec<Sourced> {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        let anchor=source.and_then(|part| {
            let mut at=Some(part);let mut clock=0;while let Some(part)=at {if let Some(found)=pack.bodies[fighter.body.index()].parts[part.index()].source {clock=found;break;}at=pack.bodies[fighter.body.index()].parts[part.index()].parent;}
            fighter.clocks.get(usize::from(clock)).and_then(|clock|clock.part)
        });
        let mut out = Vec::new();
        for modifier in &pack.species[fighter.species.index()].modifiers {
            out.push(Sourced {modifier:*modifier,amount:modifier.amount,from:From::Species(fighter.species)});
        }
        for status in &fighter.statuses {
            if !scope_contains(&pack.bodies[fighter.body.index()],status.scope,source)&&!scope_contains(&pack.bodies[fighter.body.index()],status.scope,anchor) {continue;}
            if self.pack.core.guild_standards[0].is_some_and(|tag|pack.statuses[status.status.index()].tags.contains(&tag))&&!self.shield_neighbour(actor) {continue;}
            for modifier in &pack.statuses[status.status.index()].modifiers {
                let amount = if modifier.per_stack { modifier.amount * i32::from(status.stacks) } else { modifier.amount };
                out.push(Sourced { modifier: *modifier, amount, from: From::Status(status.status) });
            }
        }
        for gear in fighter.gear.iter().filter(|gear| !gear.lost) {
            let def = &pack.equipment[gear.def.index()];
            for modifier in &def.modifiers { out.push(Sourced { modifier: *modifier, amount: modifier.amount, from: From::Equipment(gear.def) }); }
            if def.encumbrance != 0 {
                let modifier = Modifier { stat: pack.core.rate, kind: ModKind::Flat, amount: -def.encumbrance, category: 0, per_stack: false };
                out.push(Sourced { modifier, amount: -def.encumbrance, from: From::Equipment(gear.def) });
            }
        }
        if let Some(stance) = fighter.stance {
            for modifier in &pack.stances[stance.index()].modifiers { out.push(Sourced { modifier: *modifier, amount: modifier.amount, from: From::Stance(stance) }); }
        }
        for held in &fighter.nodes {
            let def = &pack.spec_nodes[held.node.index()];
            if !self.node_applies(actor, def) { continue; }
            for modifier in &def.modifiers {
                let amount = if modifier.per_stack { modifier.amount * i32::from(held.level) } else { modifier.amount };
                out.push(Sourced { modifier: *modifier, amount, from: From::Node(held.node) });
            }
        }
        // Within a stacking category only the strongest contribution of each kind counts;
        // the earliest wins a tie so the result does not depend on later additions.
        let mut kept: Vec<Sourced> = Vec::with_capacity(out.len());
        for candidate in out {
            if candidate.modifier.category == 0 { kept.push(candidate); continue; }
            let same = |other: &Sourced| other.modifier.category == candidate.modifier.category && other.modifier.kind == candidate.modifier.kind && other.modifier.stat == candidate.modifier.stat;
            match kept.iter_mut().find(|other| same(other)) {
                Some(existing) => if candidate.amount.abs() > existing.amount.abs() { *existing = candidate; },
                None => kept.push(candidate),
            }
        }
        kept
    }

    fn compute_stat(&self, actor: usize, stat: StatId, modifiers: &[Sourced], values: &[i32], mut sink: Option<&mut Vec<StatPart>>) -> i32 {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        let def = &pack.stats[stat.index()];
        let mut note = |part: StatPart| if let Some(sink) = sink.as_deref_mut() { sink.push(part); };
        let mut value = def.base;
        note(StatPart::Base(def.base));
        for term in &def.terms {
            let add = match term.source {
                StatSource::Attribute(attribute) => { let add = pm(fighter.attributes[attribute.index()], term.permille); note(StatPart::Attribute(attribute, add)); add }
                StatSource::Stat(other) => { let add = pm(values[other.index()], term.permille); note(StatPart::Stat(other, add)); add }
            };
            value += add;
        }
        let part_of = |from: From, amount: i32| match from {
            From::Species(species) => StatPart::Species(species, amount),
            From::Status(status) => StatPart::Status(status, amount),
            From::Equipment(equipment) => StatPart::Equipment(equipment, amount),
            From::Stance(stance) => StatPart::Stance(stance, amount),
            From::Node(node) => StatPart::Node(node, amount),
        };
        let mine = || modifiers.iter().filter(move |sourced| sourced.modifier.stat == stat);
        for sourced in mine().filter(|sourced| sourced.modifier.kind == ModKind::Flat) { value += sourced.amount; note(part_of(sourced.from, sourced.amount)); }
        // The ordinary rate band applies before haste and slow, which may briefly leave it.
        if stat == pack.core.rate { value = value.clamp(pack.rules.rate_min, pack.rules.rate_max); }
        let body = &pack.bodies[fighter.body.index()];
        for &capacity in &def.scale_by {
            let portion = share(fighter.capacities[capacity.index()], body.capacity_full[capacity.index()]).min(1000);
            value = pm(value, portion);
            note(StatPart::Capacity(capacity, portion));
        }
        let stages: i32 = mine().filter(|sourced| sourced.modifier.kind == ModKind::Stage).map(|sourced| sourced.amount).sum();
        let stages = stages.clamp(-i32::from(def.stage_cap), i32::from(def.stage_cap));
        if stages != 0 { value = pm(value, (1000 + stages * def.stage_step).max(0)); note(StatPart::Stages(stages, def.stage_step)); }
        let permille: i32 = mine().filter(|sourced| sourced.modifier.kind == ModKind::Permille).map(|sourced| { note(part_of(sourced.from, sourced.amount)); sourced.amount }).sum();
        if permille != 0 { value = pm(value, (1000 + permille).max(0)); }
        let clamped = value.clamp(def.min, def.max);
        if clamped != value { note(StatPart::Clamp(clamped)); }
        clamped
    }

    /// The contributions behind a stat's current value, for the trace.
    pub(crate) fn explain_stat(&self, actor: usize, stat: StatId) -> Vec<StatPart> {
        let mut parts = Vec::new();
        let modifiers = self.modifiers(actor);
        self.compute_stat(actor, stat, &modifiers, &self.st.actors[actor].stats, Some(&mut parts));
        parts
    }

    pub(crate) fn stat(&self, actor: usize, stat: Option<StatId>) -> i32 { stat.map_or(0, |stat| self.st.actors[actor].stats[stat.index()]) }

    /// Whether any working armor covers the part at all.
    pub(crate) fn armored(&self, actor: usize, part: usize) -> bool { self.st.actors[actor].covered & (1 << part) != 0 }

    /// Parts that can still close around a grip.
    pub(crate) fn usable_hands(&self, actor: usize) -> u8 { self.st.actors[actor].hands }

    /// Proficiency with the family of the carried weapon, permille; 0 unarmed.
    /// What a weapon delivers of its authored power and block, permille: its make, and
    /// whether there is anything left of its edge.
    pub(crate) fn gear_worth(&self, actor: usize, index: usize) -> i32 {
        let gear = &self.st.actors[actor].gear[index];
        let spent = !self.pack.equipment[gear.def.index()].natural && gear.integrity <= 0;
        if spent { pm(gear.quality, self.pack.rules.worn_power) } else { gear.quality }
    }

    pub(crate) fn wielded_proficiency(&self, actor: usize) -> i32 {
        let fighter = &self.st.actors[actor];
        fighter.gear.iter().filter(|gear| gear.usable).find_map(|gear| {
            let def = &self.pack.equipment[gear.def.index()];
            match &def.kind { EquipKind::Weapon(weapon) if !def.natural => Some(self.proficiency(actor, weapon.family)), _ => None }
        }).unwrap_or(0)
    }

    /// Whether a node gives its holder anything right now: always, unless it asks for a
    /// weapon family, and then only with a weapon of that family in a hand that can use it.
    fn node_applies(&self, actor: usize, node: &SpecNodeDef) -> bool {
        let Some(family) = node.requires_family else { return true; };
        self.st.actors[actor].gear.iter().any(|gear| gear.usable && matches!(&self.pack.equipment[gear.def.index()].kind, EquipKind::Weapon(weapon) if weapon.family == family))
    }

    /// The technique a combatant is holding at this moment (a guard up, a dodge under
    /// way): the action of a clock in its active phase.
    pub(crate) fn holding(&self, actor: usize) -> Option<AbilityId> {
        self.st.actors[actor].clocks.iter().find(|clock| clock.phase == crate::state::Phase::Active).and_then(|clock| clock.action).map(|action| action.ability)
    }

    /// What each node `actor` holds adds to `what` of its own use of `ability`: one entry
    /// per node that adds anything. A node counts when the technique carries a tag the
    /// node tunes, its family requirement is met and the tune's condition holds of the
    /// holder now.
    fn tunes(&self, actor: usize, ability: AbilityId, what: Tuned) -> impl Iterator<Item = (SpecNodeId, i32)> + '_ {
        let pack = self.pack;
        let tags = &pack.abilities[ability.index()].tags;
        self.st.actors[actor].nodes.iter().filter_map(move |held| {
            let def = &pack.spec_nodes[held.node.index()];
            if !def.tunes.iter().any(|tune| tune.what == what && tags.contains(&tune.tag)) || !self.node_applies(actor, def) { return None; }
            let amount: i32 = def.tunes.iter().filter(|tune| tune.what == what && tags.contains(&tune.tag))
                .filter(|tune| matches!(tune.when, crate::expr::Predicate::True) || crate::expr::holds(&tune.when, &TruthLens { battle: self, who: actor, actor }))
                .map(|tune| if tune.per_level { tune.amount * i32::from(held.level) } else { tune.amount }).sum();
            (amount != 0).then_some((held.node, amount))
        })
    }

    /// The sum of what the nodes `actor` holds add to `what` of `ability`; 0 for someone
    /// who holds none, and for no technique.
    pub(crate) fn tuned(&self, actor: usize, ability: Option<AbilityId>, what: Tuned) -> i32 {
        let Some(ability) = ability else { return 0; };
        if self.st.actors[actor].nodes.is_empty() { return 0; }
        self.tunes(actor, ability, what).map(|(_, amount)| amount).sum()
    }

    pub(crate) fn tuned_source(&self,actor:usize,ability:Option<AbilityId>,via:Option<u8>,what:Tuned)->i32 {
        let Some(ability)=ability else {return 0;};
        let family=via.and_then(|via|match &self.pack.equipment[self.st.actors[actor].gear[usize::from(via)].def.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.family),_=>None});
        self.tunes(actor,ability,what).filter(|(node,_)|self.pack.spec_nodes[node.index()].requires_family.is_none_or(|required|family==Some(required))).map(|(_,amount)|amount).sum()
    }

    pub(crate) fn tuned_ticks_source(&self,actor:usize,ability:AbilityId,via:Option<u8>,what:Tuned,base:u32)->u32 {
        let shift=self.tuned_source(actor,Some(ability),via,what);
        if shift==0 {base}else{u32::try_from(pm(i32::try_from(base).expect("authored duration fits"),(1000+shift).max(0))).expect("scaled duration is nonnegative")}
    }

    /// Records, for the trace, each node's part in `tuned`.
    pub(crate) fn note_tuned(&mut self, actor: usize, ability: Option<AbilityId>, what: Tuned, event: EventId) {
        let Some(ability) = ability else { return; };
        if !self.tracing() || self.st.actors[actor].nodes.is_empty() { return; }
        let id = self.st.actors[actor].id;
        let parts: Vec<(SpecNodeId, i32)> = self.tunes(actor, ability, what).collect();
        for (node, amount) in parts { self.detail(event, crate::record::Detail::Tuned { actor: id, node, what, amount }); }
    }

    pub(crate) fn note_tuned_source(&mut self,actor:usize,ability:Option<AbilityId>,via:Option<u8>,what:Tuned,event:EventId) {
        let Some(ability)=ability else {return;};if !self.tracing() {return;}
        let family=via.and_then(|via|match &self.pack.equipment[self.st.actors[actor].gear[usize::from(via)].def.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.family),_=>None});
        let parts:Vec<_>=self.tunes(actor,ability,what).filter(|(node,_)|self.pack.spec_nodes[node.index()].requires_family.is_none_or(|required|family==Some(required))).collect();
        for (node,amount) in parts {self.detail(event,crate::record::Detail::Tuned {actor:self.st.actors[actor].id,node,what,amount});}
    }

    pub(crate) fn proficiency(&self, actor: usize, family: FamilyId) -> i32 {
        self.st.actors[actor].proficiency.iter().find(|(known, _)| *known == family).map_or(0, |(_, value)| *value)
    }

    pub(crate) fn has_flag(&self, actor: usize, test: fn(&StatusDef) -> bool) -> bool {
        self.st.actors[actor].statuses.iter().any(|status| status.scope==crate::state::ControlScope::Body&&test(&self.pack.statuses[status.status.index()]))
    }

    pub(crate) fn scope_applies(&self,actor:usize,scope:crate::state::ControlScope,part:Option<PartId>)->bool {
        scope_contains(&self.pack.bodies[self.st.actors[actor].body.index()],scope,part)
    }

    /// Cannot avoid, guard or react: under a helpless status, or down.
    pub(crate) fn helpless(&self, actor: usize) -> bool {
        self.st.now < self.st.actors[actor].frozen_until || self.st.actors[actor].life == LifeState::Downed || self.has_flag(actor, |def| def.helpless)
    }
}

/// The condition a part works at: its own, or worse because of what it hangs from.
/// A sound hand on a broken arm grips nothing; a hand is not disabled by a hurt torso.
/// Anything hanging from a part that is gone is gone.
pub(crate) fn effective(pack: &BattlePack, body: &BodyPlanDef, parts: &[crate::state::PartState], part: usize) -> Condition {
    let mut worst = parts[part].condition;
    let mut at = body.parts[part].parent;
    while let Some(parent) = at {
        let above = parts[parent.index()].condition;
        let limb = pack.core.tag_limb.is_some_and(|limb| body.parts[parent.index()].tags.contains(&limb));
        if above == Condition::Gone || (above == Condition::Crippled && limb) { worst = worst.max(above); }
        at = body.parts[parent.index()].parent;
    }
    worst
}

/// Reads quantities from truth. `who` is the subject; `actor` is whoever is acting.
pub struct TruthLens<'a, 'p> {
    pub battle: &'a Battle<'p>,
    pub who: usize,
    pub actor: usize,
}

/// The parts cut off a combatant whose stumps nobody has bound: each the topmost part
/// lost, of flesh, on a body whose stumps bleed.
pub(crate) fn open_stumps<'a>(pack: &'a BattlePack, fighter: &'a crate::state::Fighter) -> impl Iterator<Item = usize> + 'a {
    let body = &pack.bodies[fighter.body.index()];
    fighter.parts.iter().enumerate().filter(move |(part, state)| {
        let def = &body.parts[*part];
        body.stump_bleed > 0 && def.tissues.iter().any(|tag|pack.tags[tag.index()]=="blood") && state.condition == Condition::Gone && !state.bound && state.prosthetic.is_none() && def.severable
            && !def.parent.is_some_and(|parent| fighter.parts[parent.index()].condition == Condition::Gone)
    }).map(|(part, _)| part)
}

/// Whether a combatant has a wound nobody has closed that is still losing blood, or a stump nobody has bound.
pub(crate) fn bleeding(pack: &BattlePack, fighter: &crate::state::Fighter) -> bool {
    fighter.wounds.iter().any(|wound| { let def = &pack.wounds[wound.wound.index()]; fighter.parts[wound.part.index()].condition!=Condition::Gone && fighter.parts[wound.part.index()].prosthetic.is_none() && !bleeding_controlled(pack,wound) && def.bleed > 0 && (def.clots == 0 || wound.bled < def.clots) })
        || open_stumps(pack, fighter).next().is_some()
}

impl Lens for TruthLens<'_, '_> {
    fn switch_opening(&self)->bool {self.battle.st.actors[self.who].switching.is_some_and(|(_,_,until,timely,_)|timely&&until>self.battle.st.now)}
    fn awaiting_switch(&self)->bool {self.battle.st.actors[self.who].incoming_switch.is_some_and(|(_,until)|until>=self.battle.st.now)}
    fn ally_shaken(&self)->bool {self.battle.st.actors.iter().enumerate().any(|(index,other)|index!=self.who&&other.side==self.battle.st.actors[self.who].side&&other.life==LifeState::Active&&matches!(other.morale,crate::record::MoraleState::Shaken|crate::record::MoraleState::Broken))}
    fn stat(&self, stat: StatId) -> i32 { self.battle.st.actors[self.who].stats[stat.index()] }
    fn gauge(&self, gauge: GaugeId) -> (i32, i32) { let state = self.battle.st.actors[self.who].gauges[gauge.index()]; (state.cur, state.max) }
    fn status_stacks(&self, status: StatusId) -> i32 {
        self.battle.st.actors[self.who].statuses.iter().find(|state| state.status == status).map_or(0, |state| i32::from(state.stacks))
    }
    fn part_condition(&self, tag: TagId) -> i32 {
        let fighter = &self.battle.st.actors[self.who];
        let body = &self.battle.pack.bodies[fighter.body.index()];
        body.parts.iter().zip(&fighter.parts).filter(|(def, _)| def.tags.contains(&tag)).map(|(_, state)| state.condition as i32).max().unwrap_or(0)
    }
    fn part_integrity_share(&self, tag: TagId) -> i32 {
        let fighter = &self.battle.st.actors[self.who];
        let body = &self.battle.pack.bodies[fighter.body.index()];
        body.parts.iter().zip(&fighter.parts).filter(|(def, _)| def.tags.contains(&tag))
            .map(|(def, state)| { let whole = pm(def.integrity, fighter.bulk).max(1); if state.condition == Condition::Gone { 0 } else { share((whole - state.damage).max(0), whole) } }).min().unwrap_or(0)
    }
    fn capacity(&self, capacity: CapacityId) -> i32 {
        let fighter = &self.battle.st.actors[self.who];
        share(fighter.capacities[capacity.index()], self.battle.pack.bodies[fighter.body.index()].capacity_full[capacity.index()])
    }
    fn count(&self, selector: &Selector) -> i32 {
        let side = self.battle.st.actors[self.who].side;
        let active = |same: bool| self.battle.st.actors.iter().enumerate().filter(|(index, other)| *index != self.who && (other.side == side) == same && other.life == LifeState::Active).count() as i32;
        match selector {
            Selector::Own => 1,
            Selector::Ally | Selector::Allies => active(true),
            Selector::Enemy | Selector::Enemies => active(false),
            Selector::Nearest => self.battle.st.actors[self.who].engaged.len() as i32,
            _ => 0,
        }
    }
    fn ticks_since(&self, moment: Moment) -> i32 {
        let at = self.battle.st.actors[self.who].moments[moment as usize];
        if at == 0 { FAR } else { i32::try_from(self.battle.st.now + 1 - at).expect("tick distance fits") }
    }
    fn known_confidence(&self, fact: FactKey) -> i32 {
        self.battle.st.actors[self.who].facts.iter().filter(|known| known.key == fact).map(|known| i32::from(known.confidence)).max().unwrap_or(0)
    }
    fn threat_eta(&self) -> i32 {
        let unread = self.battle.pack.rules.unread_eta;
        self.battle.st.actors[self.who].intents.iter().map(|intent|&intent.observed).filter(|intent| intent.at_me).map(|intent| intent.eta.unwrap_or(intent.seen + unread))
            .map(|eta| i32::try_from(eta.saturating_sub(self.battle.st.now)).expect("eta fits")).min().unwrap_or(FAR)
    }
    fn threat_read(&self) -> i32 { self.battle.st.actors[self.who].intents.iter().map(|intent|&intent.observed).filter(|intent| intent.at_me).map(|intent| i32::from(intent.specificity)).max().unwrap_or(0) }
    fn believes(&self, fact: FactKey, value: i32) -> bool {
        let sure = self.battle.pack.rules.known_confidence;
        self.battle.st.actors[self.who].facts.iter().any(|known| known.key == fact && known.value == value && known.confidence >= sure)
    }
    fn expects(&self, tag: TagId) -> bool { self.battle.expects(self.who, tag) }
    fn watched_read(&self) -> i32 { self.battle.st.actors[self.who].intents.iter().map(|intent|&intent.observed).filter(|intent| !intent.at_me).map(|intent| i32::from(intent.specificity)).max().unwrap_or(0) }
    fn tide(&self) -> i32 {match self.battle.st.actors[self.who].side {0=>self.battle.st.tempo.tide,1=>-self.battle.st.tempo.tide,_=>0}}
    fn leads(&self) -> bool { self.battle.st.actors[self.who].leader }
    fn proficiency(&self) -> i32 { self.battle.wielded_proficiency(self.who) }
    fn thresholds(&self) -> (i32, i32) { let fighter = &self.battle.st.actors[self.who]; (fighter.retreat_below, fighter.potion_below) }
    fn regard(&self) -> (i32, i32) { (0, i32::from(self.battle.distance(self.actor, self.who))) }
    fn has_tag(&self, tag: TagId) -> bool {
        let pack = self.battle.pack;
        let fighter = &self.battle.st.actors[self.who];
        pack.species[fighter.species.index()].tags.contains(&tag)
            || fighter.statuses.iter().any(|status| pack.statuses[status.status.index()].tags.contains(&tag))
            || fighter.gear.iter().any(|gear| !gear.lost && pack.equipment[gear.def.index()].tags.contains(&tag))
            || pack.core.tag_bleeding == Some(tag) && bleeding(pack, fighter)
    }
    fn exposed(&self, tag: Option<TagId>) -> bool {
        let fighter = &self.battle.st.actors[self.who];
        let body = &self.battle.pack.bodies[fighter.body.index()];
        (0..body.parts.len()).any(|part| fighter.parts[part].condition != Condition::Gone && tag.is_none_or(|tag| body.parts[part].tags.contains(&tag)) && !self.battle.armored(self.who, part))
    }
    fn in_range(&self, bands: u8) -> bool {
        let me = &self.battle.st.actors[self.who];
        self.battle.st.actors.iter().any(|other| other.side != me.side && other.life == LifeState::Active && other.band.abs_diff(me.band) <= bands)
    }
    fn ability_ready(&self, ability: AbilityId) -> bool { self.battle.st.actors[self.who].abilities.iter().enumerate().any(|(slot,known)|known.ability==ability&&self.battle.unusable(self.who,known.clock.unwrap_or(0),AbilityInstanceId(slot as u32)).is_none()) }
    fn opening(&self, bands: u8) -> bool {
        let me = &self.battle.st.actors[self.who];
        self.battle.st.actors.iter().enumerate().any(|(index, other)| other.side != me.side && other.life == LifeState::Active && other.band.abs_diff(me.band) <= bands
            && (self.battle.helpless(index) || self.battle.has_flag(index, |def| def.open) || other.clocks.first().is_some_and(|clock| clock.phase == crate::state::Phase::Recovery)))
    }
    fn known_threshold(&self) -> i32 { i32::from(self.battle.pack.rules.known_confidence) }
    fn of_actor(&self, quantity: &Quantity) -> i32 {
        crate::expr::quantity(quantity, &TruthLens { battle: self.battle, who: self.actor, actor: self.actor })
    }
}

/// Treatment of bleeding does not imply treatment of an accompanying fracture.
pub(crate) fn bleeding_controlled(pack:&BattlePack,wound:&crate::state::WoundState)->bool {
    wound.treated||pack.wounds[wound.wound.index()].treat_tags.iter().enumerate().any(|(dimension,tag)|pack.tags[tag.index()]=="treat:bleed"&&wound.care&(1u64<<dimension)!=0)
}

pub(crate) fn local_capacity(pack:&BattlePack,fighter:&crate::state::Fighter,part:usize,capacity:CapacityId)->i32 {
    let body=&pack.bodies[fighter.body.index()];let def=&body.parts[part];
    let condition=effective(pack,body,&fighter.parts,part);
    let keep=match condition {Condition::Sound=>1000,Condition::Wounded=>pack.rules.capacity_wounded,Condition::Crippled=>pack.rules.capacity_crippled,Condition::Gone=>0};
    let penalty:i32=wound_penalty(pack,fighter,part,capacity)+fighter.statuses.iter().filter(|status|scope_contains(body,status.scope,Some(PartId(part as u8)))).map(|status|pack.statuses[status.status.index()].impairs.iter().filter(|(id,_)|*id==capacity).map(|(_,share)|*share*i32::from(status.stacks)).sum::<i32>()).sum::<i32>();
    let inhibited=fighter.statuses.iter().any(|status|scope_contains(body,status.scope,Some(PartId(part as u8)))&&{
        let def=&pack.statuses[status.status.index()];
        def.no_act||def.name=="blinded"&&pack.capacities[capacity.index()]=="vision"||def.no_move&&pack.capacities[capacity.index()]=="locomotion"
    });
    if inhibited {return 0;}
    let restored=fighter.parts[part].prosthetic.map_or(1000,|prosthetic|pack.prosthetics[prosthetic.index()].capacities.iter().find(|(id,_)|*id==capacity).map_or(0,|(_,value)|*value));
    pm(pm(pm(def.capacities.iter().find(|(id,_)|*id==capacity).map_or(0,|(_,value)|*value),keep),(1000-penalty).max(0)),restored)
}

pub(crate) fn protection_tags(body:&BodyPlanDef,part:usize)->Vec<TagId> {
    let mut tags=body.parts[part].tags.clone();
    if body.parts[part].inherit_protection {if let Some(parent)=body.parts[part].parent {tags.extend(&body.parts[parent.index()].tags);}}
    tags.sort_unstable();tags.dedup();tags
}

pub(crate) fn mount_covers(pack:&BattlePack,fighter:&crate::state::Fighter,gear:&crate::state::Gear,part:usize)->bool {
    let body=&pack.bodies[fighter.body.index()];
    if gear.visor_open&&matches!(&pack.equipment[gear.def.index()].kind,EquipKind::Armor(armor) if armor.occludes.iter().any(|tag|body.parts[part].tags.contains(tag))) {return false;}
    if pack.slots[gear.slot.index()]!="head" {return true;}
    let Some(mount)=gear.part else {return false;};
    let body=&pack.bodies[fighter.body.index()];let mut at=Some(PartId(part as u8));
    while let Some(here)=at {if here==mount {return true;}at=body.parts[here.index()].parent;}false
}

fn wound_penalty(pack:&BattlePack,fighter:&crate::state::Fighter,part:usize,capacity:CapacityId)->i32 {
    let body=&pack.bodies[fighter.body.index()];
    fighter.wounds.iter().filter(|wound|fighter.parts[wound.part.index()].prosthetic.is_none()).filter(|wound|{let mut at=Some(PartId(part as u8));while let Some(part)=at {if part==wound.part {return true;}at=body.parts[part.index()].parent;}false}).map(|wound|&pack.wounds[wound.wound.index()]).filter(|wound|wound.impairs.is_empty()||wound.impairs.contains(&capacity)).fold(0i32,|sum,wound|sum.saturating_add(wound.penalty)).clamp(0,1000)
}

pub(crate) fn scope_contains(body:&BodyPlanDef,scope:crate::state::ControlScope,part:Option<PartId>)->bool {
    let crate::state::ControlScope::Part(root)=scope else {return true;};
    let mut at=part;while let Some(part)=at {if part==root {return true;}at=body.parts[part.index()].parent;}false
}

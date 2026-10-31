//! What a combatant can tell about a fight. Decisions consume a [`CombatView`] and
//! nothing else: no hidden gauges, no unobserved cooldowns, no doctrine of others, no
//! random state. Two battles that differ only in what cannot be observed produce
//! byte-identical views.

use serde::{Deserialize, Serialize};

use crate::engine::Battle;
use crate::expr::{FAR, Lens, MOMENTS, Moment, Quantity, Selector};
use crate::ids::*;
use crate::num::share;
use crate::pack::EquipKind;
use crate::record::{Condition, MoraleState};
use crate::setup::{KnowledgeFact, LifeState, Order, Subject};
use crate::state::Phase;

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct CombatView {
    /// Signed run of play from the viewer's side; zero for a third side.
    pub tide: i32,
    pub now: u32,
    pub me: SelfState,
    pub allies: Vec<PerceivedAlly>,
    pub enemies: Vec<PerceivedEnemy>,
    pub intents: Vec<ObservedIntent>,
    pub environment: Vec<ZoneTag>,
    pub facts: Vec<KnowledgeFact>,
    /// What the viewer has watched each opponent do, most-watched first.
    pub patterns: Vec<crate::state::Pattern>,
    pub legal: LegalChoices,
    /// Factored live anatomical choices; never truncates ability/actor legality.
    pub anatomy: Vec<AnatomicalChoice>,
}

/// The decider's own exact state.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SelfState {
    pub body:BodyPlanId,
    pub part_statuses:Vec<PartStatus>,    pub incoming_switch: Option<ActorId>,
    pub switch_enemy: Option<ActorId>,
    pub id: ActorId,
    pub side: SideId,
    pub species: SpeciesId,
    /// Which of the body's action clocks is deciding.
    pub clock: u8,
    pub doctrine: DoctrineId,
    pub secondary_doctrine: Option<DoctrineId>,
    pub retreat_below: i32,
    pub potion_below: i32,
    /// `(current, maximum)` by gauge id; `(0, 0)` for gauges this body lacks.
    pub gauges: Vec<(i32, i32)>,
    pub stats: Vec<i32>,
    /// Permille of the body's full capacity, by capacity id.
    pub capacities: Vec<i32>,
    pub parts: Vec<Condition>,
    pub statuses: Vec<(StatusId, u8)>,
    pub tags: Vec<TagId>,
    pub band: u8,
    pub slot: u8,
    pub engaged: Vec<ActorId>,
    pub stance: Option<StanceId>,
    pub orders: Vec<Order>,
    pub scoped_orders: Vec<crate::setup::ScopedOrder>,
    pub order_scope:crate::setup::OrderScope,
    pub items: Vec<(ItemRef, u16)>,
    pub morale: MoraleState,
    pub leader: bool,
    /// Ticks since each remembered moment; `FAR` when it never happened.
    pub since: [i32; MOMENTS],
    /// Proficiency with the weapon family in hand, permille.
    pub proficiency: i32,
    /// Techniques granted by usable carried weapons, for source-aware doctrine preference.
    pub weapon_abilities: Vec<AbilityId>,
}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct PartStatus {pub status:StatusId,pub part:PartId,pub stacks:u8,pub until:u32}

/// Another combatant at the viewer's precision.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Perceived {
    pub id: ActorId,
    pub side: SideId,
    pub species: SpeciesId,
    pub life: Option<LifeState>,
    /// Vitality in coarse bands: 0 is nearly gone, the pack's band count is unhurt.
    pub health: u8,
    pub posture: Phase,
    pub postures: Vec<(u8,Option<PartId>,Phase)>,
    pub visible: bool,
    pub band: u8,
    pub slot: u8,
    pub distance: u8,
    pub engaged_with_me: bool,
    /// How many of the viewer's allies are locked with it.
    pub pressed_by: u8,
    /// Parts visibly not sound.
    pub injuries: Vec<(PartId, Condition)>,
    pub concealed: Vec<PartId>,
    /// Parts with no working armor over them.
    pub exposed: Vec<PartId>,
    pub weapon: Option<EquipmentId>,
    pub armor: Vec<EquipmentId>,
    pub guarding: bool,
    pub open: bool,
    pub helpless: bool,
    pub morale: MoraleState,
    pub leader: bool,
    /// How much this combatant has hurt the viewer so far, in coarse steps.
    pub threat: u8,
}
pub type PerceivedAlly = Perceived;
pub type PerceivedEnemy = Perceived;

/// A telegraph as one observer read it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ObservedIntent {
    pub source: ActorId,
    pub detail: Option<crate::record::ObservedActionSource>,
    /// Distinguishes independently acting sources only when their posture is visible.
    pub clock: Option<u8>,
    pub cue: CueId,
    pub specificity: u8,
    /// Known only when the reading named the technique.
    pub ability: Option<AbilityId>,
    pub at_me: bool,
    /// Tick the action lands, when the reading was good enough to time it.
    pub eta: Option<u32>,
    /// Tick from which the watcher has believed that landing time.
    pub timed: u32,
    pub seen: u32,
}

/// Exact tracking identity stays inside the engine when the emitting source is concealed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TrackedIntent {
    pub clock: u8,
    pub observed: ObservedIntent,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ZoneTag {
    pub zone: ZoneId,
    pub from: u8,
    pub to: u8,
    pub feature: Option<TagId>,
    pub state: Option<u8>,
}

/// One thing the decider may do now: an ability and a primary target.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct LegalIntent {
    pub instance: AbilityInstanceId,
    pub generation: SourceGeneration,
    pub source:crate::record::ActionSource,
    pub ability: AbilityId,
    pub target: Option<ActorId>,
}

/// Identical subjective target sets share one list across granted techniques.
/// Sources reference it instead of allocating their Cartesian product.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct LegalGroup {pub targets:Vec<Option<ActorId>>}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct LegalSource {pub ability:AbilityId,pub source:crate::record::ActionSource,pub group:u32,pub anatomy:Option<u32>}

#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct LegalChoices {pub groups:Vec<LegalGroup>,pub sources:Vec<LegalSource>}

impl LegalChoices {
    pub fn clear(&mut self) {self.groups.clear();self.sources.clear();}
    /// At most u32 source slots times u16 actor choices, so the count fits u64.
    pub fn len(&self)->u64 {self.sources.iter().map(|source|self.groups[source.group as usize].targets.len() as u64).sum()}
    pub fn is_empty(&self)->bool {self.sources.is_empty()}
    pub fn iter(&self)->impl Iterator<Item=LegalIntent>+'_ {
        self.sources.iter().flat_map(|choice| {let group=&self.groups[choice.group as usize];let source=choice.source;group.targets.iter().map(move |target|LegalIntent {instance:source.instance,generation:source.generation,source,ability:choice.ability,target:*target})})
    }
    pub fn first(&self)->Option<LegalIntent> {self.iter().next()}
    pub(crate) fn offer(&mut self,ability:AbilityId,source:crate::record::ActionSource,mut targets:Vec<Option<ActorId>>) {
        targets.sort();targets.dedup();if targets.is_empty() {return;}
        let group=match self.groups.iter().position(|group|group.targets==targets) {Some(group)=>group,None=>{self.groups.push(LegalGroup {targets});self.groups.len()-1}};
        self.sources.push(LegalSource {ability,source,group:u32::try_from(group).expect("target groups cannot exceed source slots"),anatomy:None});
    }
    pub(crate) fn selected(&self,instance:AbilityInstanceId,generation:SourceGeneration,ability:AbilityId,target:Option<ActorId>)->Option<LegalIntent> {
        let choice=self.sources.binary_search_by_key(&instance,|choice|choice.source.instance).ok().map(|at|self.sources[at])?;let group=&self.groups[choice.group as usize];let source=choice.source;
        (source.generation==generation&&choice.ability==ability&&group.targets.binary_search(&target).is_ok()).then_some(LegalIntent {instance,generation,source,ability,target})
    }
    /// Compulsion filters abilities and targets equally for every source in a group.
    pub(crate) fn retain_targets(&mut self,keep:impl Fn(&LegalIntent)->bool) {
        let old=std::mem::take(self);
        for choice in old.sources {let source=choice.source;let targets=old.groups[choice.group as usize].targets.iter().copied().filter(|target|keep(&LegalIntent {instance:source.instance,generation:source.generation,source,ability:choice.ability,target:*target})).collect();self.offer(choice.ability,source,targets);}
    }
}

impl TryFrom<Vec<LegalIntent>> for LegalChoices {
    type Error=&'static str;
    fn try_from(mut intents:Vec<LegalIntent>)->Result<Self,Self::Error> {
        intents.sort_by_key(|intent|(intent.instance,intent.target));let mut out=Self::default();let mut at=0;
        while at<intents.len() {
            let first=intents[at];if first.source.instance!=first.instance||first.source.generation!=first.generation {return Err("offer source identity differs from its instance");}
            let mut end=at+1;while end<intents.len()&&intents[end].instance==first.instance {end+=1;}
            if intents[at..end].iter().any(|intent|intent.source!=first.source||intent.ability!=first.ability||intent.generation!=first.generation) {return Err("one offer instance has conflicting source metadata");}
            out.offer(first.ability,first.source,intents[at..end].iter().map(|intent|intent.target).collect());at=end;
        }
        Ok(out)
    }
}

impl CombatView {
    /// Rejects malformed cached projection indexes before a controller reads them.
    pub fn validate(&self,pack:&crate::pack::BattlePack)->Result<(),String> {
        let invalid=||Err("invalid subjective battle offer layout".into());
        let Some(body)=pack.bodies.get(self.me.body.index()) else {return invalid();};let Some(species)=pack.species.get(self.me.species.index()) else {return invalid();};let clocks=species.sources.len().max(1);
        if usize::from(self.me.clock)>=clocks||self.me.parts.len()!=body.parts.len()||self.me.gauges.len()!=pack.gauges.len()||self.me.capacities.len()!=pack.capacities.len()||self.me.stats.len()!=pack.stats.len()||self.me.doctrine.index()>=pack.doctrines.len() {return invalid();}
        if self.me.statuses.iter().any(|(status,_)|status.index()>=pack.statuses.len())||self.me.part_statuses.iter().any(|status|status.status.index()>=pack.statuses.len()||status.part.index()>=body.parts.len())||self.me.tags.iter().any(|tag|tag.index()>=pack.tags.len())||self.me.items.iter().any(|(item,_)|item.index()>=pack.items.len()) {return invalid();}
        let others:Vec<_>=self.allies.iter().chain(&self.enemies).collect();
        let mut by_actor=std::collections::BTreeMap::new();
        for seen in &others {if seen.id==self.me.id||seen.species.index()>=pack.species.len()||by_actor.insert(seen.id,*seen).is_some() {return invalid();}}
        for seen in &others {
            let species=&pack.species[seen.species.index()];let parts=pack.bodies[species.body.index()].parts.len();
            if seen.injuries.iter().any(|(part,_)|part.index()>=parts)||seen.exposed.iter().chain(&seen.concealed).any(|part|part.index()>=parts)||seen.postures.iter().any(|(clock,part,_)|usize::from(*clock)>=species.sources.len().max(1)||part.is_some_and(|part|part.index()>=parts))||seen.weapon.is_some_and(|equipment|equipment.index()>=pack.equipment.len())||seen.armor.iter().any(|equipment|equipment.index()>=pack.equipment.len()) {return invalid();}
        }
        let actor_ok=|actor:ActorId|actor==self.me.id||by_actor.contains_key(&actor);
        if self.legal.sources.len()>258*65536||!self.legal.sources.windows(2).all(|pair|pair[0].source.instance<pair[1].source.instance) {return invalid();}
        if self.legal.groups.iter().any(|group|group.targets.len()>65537||!group.targets.windows(2).all(|pair|pair[0]<pair[1])||group.targets.iter().flatten().any(|target|!actor_ok(*target))) {return invalid();}
        if self.legal.sources.iter().any(|choice|choice.ability.index()>=pack.abilities.len()||choice.source.instance.0>=258*65536||choice.source.generation!=SourceGeneration(0)||choice.source.clock!=self.me.clock||choice.source.hands>64||choice.group as usize>=self.legal.groups.len()||choice.anatomy.is_some_and(|index|index as usize>=self.anatomy.len())||choice.source.part.is_some_and(|part|part.index()>=body.parts.len())) {return invalid();}
        if self.intents.iter().any(|intent|!actor_ok(intent.source)||intent.clock.is_some_and(|clock|by_actor.get(&intent.source).is_none_or(|seen|!seen.visible||!seen.postures.iter().any(|(known,_,_)|*known==clock)))||intent.cue.index()>=pack.cues.len()||intent.ability.is_some_and(|ability|ability.index()>=pack.abilities.len())||intent.detail.is_some_and(|detail|Some(detail.clock)!=intent.clock||detail.hands>64||detail.part.is_some_and(|part|by_actor.get(&intent.source).is_none_or(|seen|part.index()>=pack.bodies[pack.species[seen.species.index()].body.index()].parts.len())))) {return invalid();}
        for group in &self.anatomy {
            if !group.targets.windows(2).all(|pair|pair[0].actor<pair[1].actor) {return invalid();}
            for choice in &group.targets {let body=if choice.actor==self.me.id {self.me.body}else {let Some(seen)=by_actor.get(&choice.actor) else {return invalid();};pack.species[seen.species.index()].body};
                if choice.parts.iter().any(|part|part.index()>=pack.bodies[body.index()].parts.len())||!choice.parts.windows(2).all(|pair|pair[0]<pair[1]) {return invalid();}
            }
        }
        Ok(())
    }
    pub fn legal_intent(&self,instance:AbilityInstanceId,target:Option<ActorId>)->Option<LegalIntent> {
        let at=self.legal.sources.binary_search_by_key(&instance,|choice|choice.source.instance).ok()?;let choice=self.legal.sources[at];
        self.legal.selected(instance,choice.source.generation,choice.ability,target)
    }
    pub fn part_choices(&self,instance:AbilityInstanceId,target:ActorId)->&[PartId] {
        let Some(choice)=self.legal.sources.binary_search_by_key(&instance,|choice|choice.source.instance).ok().map(|at|self.legal.sources[at]) else {return &[];};
        choice.anatomy.and_then(|index|self.anatomy[index as usize].targets.iter().find(|choice|choice.actor==target)).map_or(&[],|choice|choice.parts.as_slice())
    }
    /// Side commands keep full weight; delivered commands use the recipient's regard.
    /// Matching commands reinforce by strongest authority, never by count.
    pub fn order_authority(&self,matches:impl Fn(&Order)->bool)->i32 {
        if self.me.orders.iter().any(&matches) {1000} else {self.me.scoped_orders.iter().filter(|command|matches(&command.order)).map(|command|command.authority).max().unwrap_or(0)}
    }
    pub fn gauge_share(&self, gauge: GaugeId) -> i32 {
        self.me.gauges.get(gauge.index()).map_or(0, |&(cur, max)| share(cur, max))
    }
    pub fn enemy(&self, id: ActorId) -> Option<&Perceived> { self.enemies.iter().find(|enemy| enemy.id == id) }
    pub fn other(&self, id: ActorId) -> Option<&Perceived> { self.enemy(id).or_else(|| self.allies.iter().find(|ally| ally.id == id)) }
    pub fn confidence(&self, key: FactKey, subject: Option<Subject>) -> u8 {
        self.facts.iter().filter(|fact| fact.key == key && subject.is_none_or(|subject| fact.subject == subject)).map(|fact| fact.confidence).max().unwrap_or(0)
    }
}

impl Battle<'_> {
    /// Projects truth into what combatant `a` can tell, deciding for `clock`.
    pub(crate) fn build_view(&self, a: usize, clock: u8, view: &mut CombatView, spare: &mut Vec<Perceived>) {
        let pack = self.pack;
        let me = &self.st.actors[a];
        view.now = self.st.now;
        let own = &mut view.me;
        own.id = me.id;
        own.side = self.st.sides[usize::from(me.side)].id;
        own.species = me.species;own.body=me.body;
        own.clock = clock;
        own.doctrine = me.doctrine;
        own.secondary_doctrine = me.secondary_doctrine;
        own.retreat_below = me.retreat_below;
        own.potion_below = me.potion_below;
        own.gauges.clear();
        own.gauges.extend(me.gauges.iter().map(|gauge| if gauge.present { (gauge.cur, gauge.max) } else { (0, 0) }));
        own.stats.clear();
        own.stats.extend_from_slice(&me.stats);
        own.capacities.clear();
        let body = &pack.bodies[me.body.index()];
        own.capacities.extend(me.capacities.iter().zip(&body.capacity_full).map(|(&value, &full)| share(value, full)));
        own.parts.clear();
        own.parts.extend(me.parts.iter().map(|part| part.condition));
        own.statuses.clear();
        own.statuses.extend(me.statuses.iter().filter(|status|status.scope==crate::state::ControlScope::Body).map(|status| (status.status, status.stacks)));
        own.part_statuses.clear();own.part_statuses.extend(me.statuses.iter().filter_map(|status|match status.scope {crate::state::ControlScope::Body=>None,crate::state::ControlScope::Part(part)=>Some(PartStatus {status:status.status,part,stacks:status.stacks,until:status.until})}));
        own.weapon_abilities.clear();
        for known in &me.abilities {if known.clock.is_none_or(|source|source==clock)&&known.via.is_some_and(|via| {let gear=&me.gear[usize::from(via)];gear.usable&&!pack.equipment[gear.def.index()].natural}) {own.weapon_abilities.push(known.ability);}}
        own.weapon_abilities.sort_unstable();own.weapon_abilities.dedup();
        own.tags.clear();
        own.tags.extend_from_slice(&pack.species[me.species.index()].tags);
        for status in me.statuses.iter().filter(|status|status.scope==crate::state::ControlScope::Body) { own.tags.extend_from_slice(&pack.statuses[status.status.index()].tags); }
        for gear in me.gear.iter().filter(|gear| !gear.lost) { own.tags.extend_from_slice(&pack.equipment[gear.def.index()].tags); }
        if let Some(tag) = pack.core.tag_bleeding && crate::stats::bleeding(pack, me) { own.tags.push(tag); }
        own.tags.sort_unstable();
        own.tags.dedup();
        own.band = me.band;
        own.slot = me.slot;
        own.engaged.clear();
        own.engaged.extend(me.engaged.iter().map(|&other| self.st.actors[usize::from(other)].id));
        own.stance = me.stance;
        own.orders.clear();
        own.orders.extend_from_slice(&self.st.sides[usize::from(me.side)].orders);
        own.scoped_orders.clear();
        own.scoped_orders.extend_from_slice(&me.orders);
        own.order_scope=me.order_scope;
        own.items.clear();
        own.items.extend(me.items.iter().map(|&(item, carried, used)| (item, carried - used)));
        own.morale = me.morale;
        view.tide = match me.side {0=>self.st.tempo.tide,1=>-self.st.tempo.tide,_=>0};
        own.leader = me.leader;
        own.switch_enemy=me.switching.filter(|(_,_,until,timely,_)|*timely&&*until>self.st.now).map(|(_,enemy,_,_,_)|enemy);
        own.incoming_switch=me.incoming_switch.filter(|(_,until)|*until>=self.st.now).map(|(actor,_)|actor);
        for (slot, &moment) in own.since.iter_mut().zip(&me.moments) {
            *slot = if moment == 0 { FAR } else { i32::try_from(self.st.now + 1 - moment).expect("tick distance fits") };
        }
        own.proficiency = self.wielded_proficiency(a);

        // Perceptions are refilled in place so their buffers survive from one decision to the next.
        spare.append(&mut view.allies);
        spare.append(&mut view.enemies);
        for (index, other) in self.st.actors.iter().enumerate() {
            if index == a || matches!(other.life, LifeState::Fled) || !self.detects(a,index) { continue; }
            let mut perceived = spare.pop().unwrap_or_default();
            self.perceive(a, index, &mut perceived);
            if other.side == me.side { view.allies.push(perceived); } else { view.enemies.push(perceived); }
        }
        view.intents.clear();
        if self.visual(a) {
            view.intents.extend(me.intents.iter().map(|tracked| {
                let mut intent=tracked.observed;
                let visible_clock=view.allies.iter().chain(&view.enemies).find(|seen|seen.id==intent.source).is_some_and(|seen|seen.visible&&seen.postures.iter().any(|(clock,_,_)|*clock==tracked.clock));
                if !visible_clock {intent.clock=None;intent.detail=None;}
                intent
            }));
        }
        view.environment.clear();
        for zone in &self.st.zones {
            if !self.visual(a)&&!(zone.def.from..=zone.def.to).contains(&me.band) {continue;}
            for &feature in &zone.def.features { view.environment.push(ZoneTag { zone: zone.def.id, from: zone.def.from, to: zone.def.to, feature: Some(feature), state: None }); }
            for &state in &zone.states { view.environment.push(ZoneTag { zone: zone.def.id, from: zone.def.from, to: zone.def.to, feature: None, state: Some(state) }); }
        }
        view.facts.clear();
        view.facts.extend_from_slice(&me.facts);
        view.patterns.clear();
        view.patterns.extend_from_slice(&me.patterns);
        let mut legal=std::mem::take(&mut view.legal);legal.clear();
        self.legal(a, clock, view,&mut legal);view.legal=legal;
        view.anatomy.clear();
        let mut anatomy_keys:Vec<(u32,Option<PartTag>,Option<u8>,bool)>=Vec::new();
        for source_index in 0..view.legal.sources.len() {
            let choice=view.legal.sources[source_index];let def=&pack.abilities[choice.ability.index()];
            if !def.aimable&&def.restricted.is_none() {continue;}
            let known=&me.abilities[choice.source.instance.index()];
            let key=(choice.group,def.restricted,def.height,self.reach(a,known.ability,known.via)>0);
            let anatomy=if let Some(index)=anatomy_keys.iter().position(|found|*found==key) {index} else {
                let targets=view.legal.groups[choice.group as usize].targets.iter().filter_map(|target|*target).filter_map(|id|view.other(id).map(|seen|(id,seen))).map(|(id,seen)|AnatomicalTarget {actor:id,parts:(0..pack.bodies[pack.species[seen.species.index()].body.index()].parts.len()).map(|part|PartId(part as u8)).filter(|part|self.sensed_part_reason(a,choice.source.instance,seen,*part).is_none()).collect()}).collect();
                anatomy_keys.push(key);view.anatomy.push(AnatomicalChoice {targets});view.anatomy.len()-1
            };
            view.legal.sources[source_index].anatomy=Some(u32::try_from(anatomy).expect("anatomical groups cannot exceed source slots"));
        }

    }

    /// What `viewer` can see of `index`: bands, posture, visible gear and injuries.
    pub(crate) fn perceive(&self, viewer: usize, index: usize, out: &mut Perceived) {
        let pack = self.pack;
        let (me, other) = (&self.st.actors[viewer], &self.st.actors[index]);
        let bands = i32::from(pack.rules.health_bands.max(1));
        let vitality = other.gauges[pack.core.vitality.index()];
        // The band is the ceiling of the share, so a living combatant never reads as band 0
        // and exact vitality inside a band is invisible.
        out.health = if vitality.max <= 0 || vitality.cur <= 0 { 0 } else {
            u8::try_from((i64::from(vitality.cur) * i64::from(bands) + i64::from(vitality.max) - 1) / i64::from(vitality.max)).expect("band fits")
        };
        out.injuries.clear();
        out.exposed.clear();out.concealed.clear();
        for part in 0..other.parts.len() {
            if other.gear.iter().any(|gear|!gear.lost&&gear.integrity>0&&!gear.visor_open&&crate::stats::mount_covers(pack,other,gear,part)&&matches!(&pack.equipment[gear.def.index()].kind,EquipKind::Armor(armor) if armor.occludes.iter().any(|tag|pack.bodies[other.body.index()].parts[part].tags.contains(tag)))) {out.concealed.push(PartId(part as u8));}
        }
        for (part, state) in other.parts.iter().enumerate() {
            let id = PartId(part as u8);
            if out.concealed.contains(&id) {continue;}
            if state.condition != Condition::Sound { out.injuries.push((id, state.condition)); }
            if state.condition != Condition::Gone && !self.armored(index, part) { out.exposed.push(id); }
        }
        out.weapon = None;
        out.armor.clear();
        for gear in other.gear.iter().filter(|gear| !gear.lost) {
            let def = &pack.equipment[gear.def.index()];
            match def.kind {
                EquipKind::Weapon(_) if !def.natural && out.weapon.is_none() => out.weapon = Some(gear.def),
                EquipKind::Armor(_) if gear.integrity > 0 => out.armor.push(gear.def),
                _ => {}
            }
        }
        let flag = |test: fn(&crate::pack::StatusDef) -> bool| other.statuses.iter().any(|status| status.scope==crate::state::ControlScope::Body&&test(&pack.statuses[status.status.index()]));
        let pressed_by = other.engaged.iter().filter(|&&engager| self.st.actors[usize::from(engager)].side == me.side && usize::from(engager) != viewer).count();
        out.id = other.id;
        out.side = self.st.sides[usize::from(other.side)].id;
        out.species = other.species;
        out.life = Some(other.life);
        out.postures.clear();out.postures.extend(other.clocks.iter().enumerate().filter(|(_,state)|state.part.is_none_or(|part|!out.concealed.contains(&part))).map(|(clock,state)|(clock as u8,state.part,state.phase)));
        out.visible=self.visual(viewer);
        out.posture=out.postures.iter().find(|(_,_,phase)|*phase==Phase::Startup).or_else(||out.postures.first()).map_or(Phase::Idle,|(_,_,phase)|*phase);
        out.band = other.band;
        out.slot = other.slot;
        out.distance = me.band.abs_diff(other.band);
        out.engaged_with_me = me.engaged.binary_search(&(index as u16)).is_ok();
        out.pressed_by = u8::try_from(pressed_by).unwrap_or(u8::MAX);
        out.guarding = flag(|def| def.defend.is_some());
        out.open = flag(|def| def.open);
        out.helpless = self.st.now<other.frozen_until || flag(|def| def.helpless) || other.life == LifeState::Downed;
        out.morale = other.morale;
        out.leader = other.leader;
        if !out.visible {
            out.health=0;out.life=None;out.posture=Phase::Idle;out.postures.clear();out.injuries.clear();out.exposed.clear();out.concealed.clear();out.weapon=None;out.armor.clear();out.guarding=false;out.open=false;out.helpless=false;out.morale=MoraleState::Steady;out.leader=false;out.pressed_by=0;out.slot=0;
            // Contact supplies proximity, never a visual inventory or exact telegraph.
            out.band=me.band;out.distance=if out.engaged_with_me {0} else {u8::MAX};
        }
        let hurt = me.threat.iter().find(|(enemy, _)| usize::from(*enemy) == index).map_or(0, |(_, lost)| *lost);
        out.threat = u8::try_from((hurt / pack.rules.threat_step.max(1)).min(255)).expect("clamped");
    }
}

/// Reads quantities from what a view shows. `who` selects the decider or one of the others.
pub struct ViewLens<'a> {
    pub view: &'a CombatView,
    pub other: Option<&'a Perceived>,
    pub rules: &'a crate::pack::Rules,
    pub pack: &'a crate::pack::BattlePack,
}

impl Lens for ViewLens<'_> {
    fn switch_opening(&self)->bool {self.view.me.switch_enemy.is_some()}
    fn awaiting_switch(&self)->bool {self.view.me.incoming_switch.is_some()}
    fn ally_shaken(&self)->bool {self.view.allies.iter().any(|ally|ally.life==Some(LifeState::Active)&&matches!(ally.morale,crate::record::MoraleState::Shaken|crate::record::MoraleState::Broken))}
    fn stat(&self, stat: StatId) -> i32 {
        if self.other.is_some() { 0 } else { self.view.me.stats.get(stat.index()).copied().unwrap_or(0) }
    }
    fn gauge(&self, gauge: GaugeId) -> (i32, i32) {
        match self.other {
            None => self.view.me.gauges.get(gauge.index()).copied().unwrap_or((0, 0)),
            // Only vitality is perceptible in others, and only as a band.
            Some(other) if gauge == self.pack.core.vitality => (i32::from(other.health), i32::from(self.rules.health_bands.max(1))),
            Some(_) => (0, 0),
        }
    }
    fn status_stacks(&self, status: StatusId) -> i32 {
        if self.other.is_some() { return 0; }
        self.view.me.statuses.iter().find(|(id, _)| *id == status).map_or(0, |(_, stacks)| i32::from(*stacks))
    }
    fn part_condition(&self, tag: TagId) -> i32 {
        let body = match self.other { None => self.pack.species[self.view.me.species.index()].body, Some(other) => self.pack.species[other.species.index()].body };
        let parts = &self.pack.bodies[body.index()].parts;
        let tagged = |part: usize| parts.get(part).is_some_and(|def| def.tags.contains(&tag));
        match self.other {
            None => self.view.me.parts.iter().enumerate().filter(|(part, _)| tagged(*part)).map(|(_, condition)| *condition as i32).max().unwrap_or(0),
            Some(other) => other.injuries.iter().filter(|(part, _)| tagged(part.index())).map(|(_, condition)| *condition as i32).max().unwrap_or(0),
        }
    }
    fn part_integrity_share(&self, tag: TagId) -> i32 {
        // Integrity is not perceptible beyond the condition ladder; read it from the rung.
        match self.part_condition(tag) { 0 => 1000, 1 => i32::from(self.pack.battle_physics.wounded_integrity_estimate), 2 => i32::from(self.pack.battle_physics.crippled_integrity_estimate), _ => 0 }
    }
    fn capacity(&self, capacity: CapacityId) -> i32 {
        if self.other.is_some() { 1000 } else { self.view.me.capacities.get(capacity.index()).copied().unwrap_or(0) }
    }
    fn count(&self, selector: &Selector) -> i32 {
        let active = |list: &[Perceived]| list.iter().filter(|other| other.life == Some(LifeState::Active)).count() as i32;
        match selector {
            Selector::Own => 1,
            Selector::Ally | Selector::Allies => active(&self.view.allies),
            Selector::Enemy | Selector::Enemies => active(&self.view.enemies),
            Selector::Nearest => self.view.me.engaged.len() as i32,
            _ => 0,
        }
    }
    fn ticks_since(&self, moment: Moment) -> i32 { if self.other.is_some() { FAR } else { self.view.me.since[moment as usize] } }
    fn known_confidence(&self, fact: FactKey) -> i32 {
        let subject = self.other.map(|other| Subject::Species(other.species));
        i32::from(self.view.confidence(fact, subject))
    }
    fn threat_eta(&self) -> i32 {
        // A blow that could not be timed is assumed to need the usual moment from when it was first seen.
        self.view.intents.iter().filter(|intent| intent.at_me).map(|intent| intent.eta.unwrap_or(intent.seen + self.rules.unread_eta))
            .map(|eta| i32::try_from(eta.saturating_sub(self.view.now)).expect("eta fits")).min().unwrap_or(FAR)
    }
    fn threat_read(&self) -> i32 { if self.other.is_some() { 0 } else { self.view.intents.iter().filter(|intent| intent.at_me).map(|intent| i32::from(intent.specificity)).max().unwrap_or(0) } }
    fn believes(&self, fact: FactKey, value: i32) -> bool {
        let sure = self.rules.known_confidence;
        let held = |subject: Subject| self.view.facts.iter().any(|known| known.key == fact && known.value == value && known.confidence >= sure && (known.subject == subject || known.subject == Subject::None));
        match self.other {
            Some(other) => held(Subject::Species(other.species)),
            None => self.view.enemies.iter().filter(|enemy| enemy.life == Some(LifeState::Active)).any(|enemy| held(Subject::Species(enemy.species))),
        }
    }
    fn expects(&self, tag: TagId) -> bool {
        // The habit that counts is the one watched most, in whoever is still there to repeat it.
        let standing = |subject: Subject| self.view.enemies.iter().any(|enemy| enemy.life == Some(LifeState::Active) && Subject::Actor(enemy.id) == subject && self.other.is_none_or(|other| other.id == enemy.id));
        self.view.patterns.iter().filter(|pattern| standing(pattern.source)).max_by_key(|pattern| (pattern.seen, pattern.last, std::cmp::Reverse(pattern.ability)))
            .is_some_and(|pattern| u32::from(pattern.seen) >= self.rules.pattern_habit && self.pack.abilities[pattern.ability.index()].tags.contains(&tag))
    }
    fn proficiency(&self) -> i32 { if self.other.is_some() { 0 } else { self.view.me.proficiency } }
    fn thresholds(&self) -> (i32, i32) { if self.other.is_some() { (0, 0) } else { (if matches!(self.view.me.morale,MoraleState::Heartened|MoraleState::Exultant) {crate::num::pm(self.view.me.retreat_below,self.pack.rules.tempo_heartened_retreat_share)} else {self.view.me.retreat_below}, self.view.me.potion_below) } }
    fn watched_read(&self) -> i32 { if self.other.is_some() { 0 } else { self.view.intents.iter().filter(|intent| !intent.at_me).map(|intent| i32::from(intent.specificity)).max().unwrap_or(0) } }
    fn tide(&self) -> i32 {self.view.tide}
    fn leads(&self) -> bool { self.other.map_or(self.view.me.leader, |other| other.leader) }
    fn regard(&self) -> (i32, i32) { self.other.map_or((0, 0), |other| (i32::from(other.threat), i32::from(other.distance))) }
    fn has_tag(&self, tag: TagId) -> bool {
        match self.other { None => self.view.me.tags.binary_search(&tag).is_ok(), Some(other) => self.pack.species[other.species.index()].tags.contains(&tag) }
    }
    fn exposed(&self, tag: Option<TagId>) -> bool {
        let shows = |other: &Perceived| {
            let parts = &self.pack.bodies[self.pack.species[other.species.index()].body.index()].parts;
            other.exposed.iter().any(|part| tag.is_none_or(|tag| parts[part.index()].tags.contains(&tag)))
        };
        match self.other { Some(other) => shows(other), None => self.view.enemies.iter().filter(|enemy| enemy.life == Some(LifeState::Active)).any(shows) }
    }
    fn in_range(&self, bands: u8) -> bool {
        self.view.enemies.iter().any(|enemy| enemy.life == Some(LifeState::Active) && enemy.distance <= bands)
    }
    fn ability_ready(&self, ability: AbilityId) -> bool { self.view.legal.iter().any(|legal| legal.ability == ability) }
    fn opening(&self, bands: u8) -> bool {
        self.view.enemies.iter().any(|enemy| enemy.life == Some(LifeState::Active) && enemy.distance <= bands && (enemy.open || enemy.helpless || enemy.posture == Phase::Recovery))
    }
    fn known_threshold(&self) -> i32 { i32::from(self.rules.known_confidence) }
    fn of_actor(&self, quantity: &Quantity) -> i32 {
        crate::expr::quantity(quantity, &ViewLens { view: self.view, other: None, rules: self.rules, pack: self.pack })
    }
}

impl Battle<'_> {
    fn perception_stat(&self,actor:usize)->i32 {
        let fighter=&self.st.actors[actor];let body=&self.pack.bodies[fighter.body.index()];
        let Some(vision)=self.pack.capacities.iter().position(|capacity|capacity=="vision") else {return self.stat(actor,self.pack.core.perception);};
        body.parts.iter().enumerate().filter(|(part,_)|crate::stats::local_capacity(self.pack,fighter,*part,CapacityId(vision as u8))>0).map(|(part,_)|self.source_stat(actor,Some(PartId(part as u8)),self.pack.core.perception)).max().unwrap_or(0)
    }

    /// How specifically `observer` can read a telegraph of `ability`: its perception,
    /// sharpened by how well it knows that technique's signature.
    fn reading(&self, observer: usize, ability: AbilityId) -> u8 {
        if !self.visual(observer) {return 0;}
        let pack = self.pack;
        let known = pack.core.signature.map_or(0, |key| i32::from(crate::knowledge::confidence(&self.st.actors[observer], key, Subject::Ability(ability))));
        let perception = self.perception_stat(observer) + pack.rules.signature_read * known / 255;
        (pack.rules.read_thresholds.iter().take_while(|threshold| perception >= **threshold).count() as u8).saturating_sub(u8::from(self.on_ground(observer,crate::tempo::Ground::Dim)))
    }

    /// The same, when it is `source` doing it: whoever has watched this one opponent do
    /// this very thing before reads it sooner each time, up to a point.
    fn reading_of(&self, observer: usize, source: ActorId, ability: AbilityId) -> u8 {
        if !self.visual(observer) {return 0;}
        let pack = self.pack;
        let seen = self.st.actors[observer].patterns.iter().find(|pattern| pattern.source == Subject::Actor(source) && pattern.ability == ability).map_or(0, |pattern| i32::from(pattern.seen));
        if seen == 0 || pack.rules.pattern_read == 0 { return self.reading(observer, ability); }
        let known = pack.core.signature.map_or(0, |key| i32::from(crate::knowledge::confidence(&self.st.actors[observer], key, Subject::Ability(ability))));
        let perception = self.perception_stat(observer) + pack.rules.signature_read * known / 255 + pack.rules.pattern_read * seen.min(pack.rules.pattern_cap);
        (pack.rules.read_thresholds.iter().take_while(|threshold| perception >= **threshold).count() as u8).saturating_sub(u8::from(self.on_ground(observer,crate::tempo::Ground::Dim)))
    }

    /// Whether `actor` has watched a standing opponent do something carrying `tag` often enough to expect it.
    pub(crate) fn expects(&self, actor: usize, tag: TagId) -> bool {
        let me = &self.st.actors[actor];
        let standing = |subject: Subject| self.st.actors.iter().any(|other| other.side != me.side && other.life == LifeState::Active && Subject::Actor(other.id) == subject);
        me.patterns.iter().filter(|pattern| standing(pattern.source)).max_by_key(|pattern| (pattern.seen, pattern.last, std::cmp::Reverse(pattern.ability)))
            .is_some_and(|pattern| u32::from(pattern.seen) >= self.pack.rules.pattern_habit && self.pack.abilities[pattern.ability.index()].tags.contains(&tag))
    }

    /// Another technique the observer is sure of the look of that shows this same cue at a
    /// point from which they could time it: `(technique, how specifically they read it,
    /// ticks it would then have left)`. The lowest id among several.
    fn lookalike(&self, observer: usize, source: ActorId, shown: AbilityId, cue: CueId) -> Option<(AbilityId, u8, u32)> {
        let pack = self.pack;
        let signature = pack.core.signature?;
        self.st.actors[observer].facts.iter().filter(|fact| fact.key == signature && fact.confidence >= pack.rules.known_confidence)
            .filter_map(|fact| match fact.subject { Subject::Ability(other) if other != shown => Some(other), _ => None })
            .filter_map(|other| {
                let def = &pack.abilities[other.index()];
                let tell = def.telegraph.iter().find(|tell| tell.cue == cue)?;
                let read = tell.specificity.min(self.reading_of(observer, source, other));
                (read >= 2).then(|| (other, read, def.startup.saturating_sub(tell.at)))
            }).min_by_key(|(other, _, _)| *other)
    }

    /// A telegraph cue becomes visible: every enemy able to watch records what it
    /// could make of it. This is a different event from the action's start.
    pub(crate) fn observe_cue(&mut self, actor: usize, clock: u8, index: usize) {
        let pack = self.pack;
        let Some(action) = self.st.actors[actor].clocks[usize::from(clock)].action else { return; };
        let telegraph = pack.abilities[action.ability.index()].telegraph[index];
        let (source, side) = (self.st.actors[actor].id, self.st.actors[actor].side);
        for observer in 0..self.st.actors.len() {
            if self.st.actors[observer].side == side || self.st.actors[observer].life != LifeState::Active || self.helpless(observer) { continue; }
            let mut specificity = telegraph.specificity.min(self.reading_of(observer, source, action.ability));
            let (mut taken_for, mut lands) = (action.ability, action.resolve_at);
            // A tell that cannot be timed for what it is, but is known from something else, is
            // taken for that: named and timed as the thing the watcher is sure of. Being
            // sure of the wrong technique is worse than knowing none.
            let mut mistaken = false;
            if specificity < 2 && let Some((other, read, remaining)) = self.lookalike(observer, source, action.ability, telegraph.cue) {
                (specificity, taken_for, lands, mistaken) = (read, other, self.st.now + remaining, true);
            }
            if specificity == 0 { continue; }
            let visible_clock = self.observed_source_clock(observer, actor, clock);
            let intent = ObservedIntent {
                source, detail: (visible_clock.is_some() && specificity >= 3 && !mistaken).then(|| self.observed_action_source(observer, actor, self.action_source(actor, clock, &action).observed())), clock: visible_clock, cue: telegraph.cue, specificity,
                ability: (specificity >= 3).then_some(taken_for),
                at_me: self.observed_threat_at_me(observer, taken_for, action.target, specificity),
                eta: (specificity >= 2).then_some(lands),
                timed: self.st.now,
                seen: self.st.now,
            };
            let fighter = &mut self.st.actors[observer];
            // One reading per source: a later, sharper cue replaces the vaguer one.
            match fighter.intents.iter_mut().find(|known| known.observed.source == source && known.clock == clock) {
                // A sharper reading replaces the vaguer one, but the blow was first seen when it was first seen.
                // The timing has been believed since it was first read as it is read now. A
                // watcher already set for a moment is not moved off it by more of the same mistake.
                Some(known) => { if intent.specificity >= known.observed.specificity {
                    let previous = known.observed;
                    let settled = mistaken && previous.eta.is_some();
                    known.observed = ObservedIntent { seen: previous.seen, eta: if settled { previous.eta } else { intent.eta }, timed: if settled || previous.eta == intent.eta { previous.timed } else { intent.timed }, ..intent };
                } }
                None => fighter.intents.push(TrackedIntent {clock, observed:intent}),
            }
            let observer_id = fighter.id;
            self.emit(crate::record::EventKind::ActionIntentObserved { observer: observer_id, source, cue: telegraph.cue, specificity, ability: intent.ability, eta: intent.eta, detail: intent.detail, started: action.event }, Some(action.event));
        }
    }

    /// A concealed source has no public clock identity, even when its cue is recognizable.
    pub(crate) fn observed_source_clock(&self, observer: usize, actor: usize, clock: u8) -> Option<u8> {
        let mut perceived = Perceived::default();
        self.perceive(observer, actor, &mut perceived);
        (perceived.visible && perceived.postures.iter().any(|(seen, _, _)| *seen == clock)).then_some(clock)
    }

    /// A visible source can be distinguished while armor still hides its anatomical mount.
    pub(crate) fn observed_action_source(&self, observer: usize, actor: usize, mut source: crate::record::ObservedActionSource) -> crate::record::ObservedActionSource {
        let mut perceived = Perceived::default();
        self.perceive(observer, actor, &mut perceived);
        source.part = source.part.filter(|part| perceived.visible && !perceived.concealed.contains(part));
        source
    }

    /// An ambiguous or spreading cue is a possible threat to the watcher. Exact absence
    /// requires a named single-target technique visibly directed at someone else.
    pub(crate) fn observed_threat_at_me(&self, observer: usize, ability: AbilityId, target: Option<u16>, specificity: u8) -> bool {
        if specificity < 3 || !self.visual(observer) || matches!(self.pack.abilities[ability.index()].shape, Selector::Allies | Selector::Enemies | Selector::Row(_) | Selector::Lane(_) | Selector::Cone(_) | Selector::Line | Selector::Chain(_) | Selector::Zone(_)) { return true; }
        let Some(target) = target else { return true; };
        if usize::from(target) == observer { return true; }
        let mut perceived = Perceived::default();
        self.perceive(observer, usize::from(target), &mut perceived);
        !perceived.visible
    }

    /// An action resolved or was cancelled: nobody is watching it come any more. Those
    /// who watched it through know its signature a little better.
    pub(crate) fn forget_intents(&mut self, source: ActorId, clock: u8) {
        let pack = self.pack;
        let ability = self.index_of(source).and_then(|actor| self.st.actors[actor].clocks.get(usize::from(clock)).and_then(|clock| clock.action.as_ref().map(|action| action.ability)));
        for observer in 0..self.st.actors.len() {
            let fighter = &mut self.st.actors[observer];
            let Some(at) = fighter.intents.iter().position(|intent| intent.observed.source == source && intent.clock == clock) else { continue; };
            fighter.intents.remove(at);
            // What this opponent was just watched doing joins the short list of its habits.
            if let Some(ability) = ability {
                let now = self.st.now;
                match fighter.patterns.iter_mut().find(|pattern| pattern.source == Subject::Actor(source) && pattern.ability == ability) {
                    Some(pattern) => { pattern.seen = pattern.seen.saturating_add(1); pattern.last = now; }
                    None => {
                        if fighter.patterns.len() >= crate::state::PATTERNS {
                            let stalest = (0..fighter.patterns.len()).min_by_key(|&index| (fighter.patterns[index].seen, fighter.patterns[index].last, index)).expect("the list is full, so not empty");
                            fighter.patterns.remove(stalest);
                        }
                        fighter.patterns.push(crate::state::Pattern { source: Subject::Actor(source), ability, seen: 1, last: now });
                    }
                }
            }
            if let (Some(key), Some(ability)) = (pack.core.signature, ability) && pack.rules.signature_gain > 0 {
                let subject = Subject::Ability(ability);
                let confidence = crate::knowledge::confidence(fighter, key, subject).saturating_add(pack.rules.signature_gain);
                let fact = KnowledgeFact { key, subject, value: 1, confidence, provenance: crate::setup::Provenance::Observed, last_confirmed: self.st.now.max(1) };
                let cause = self.st.root;
                self.learn(observer, fact, cause);
            }
        }
    }

    /// Enemies with a reaction subscribed to actions beginning get to answer this one.
    pub(crate) fn react_to_action(&mut self, actor: usize, _target: usize, ability: AbilityId, cause: EventId) {
        let pack = self.pack;
        let side = self.st.actors[actor].side;
        let tags = pack.abilities[ability.index()].tags.as_slice();
        for other in 0..self.st.actors.len() {
            if self.st.actors[other].side == side || self.st.actors[other].life != LifeState::Active { continue; }
            // Only what the reactor has actually read can set it off.
            if !self.st.actors[other].intents.iter().any(|intent| intent.observed.source == self.st.actors[actor].id) { continue; }
            self.fire(crate::pack::TriggerKind::ActionBegun, other, Some(actor), Some(tags), cause, 0);
        }
    }
}

#[cfg(test)]
mod physics_tests {
    use super::*;
    use crate::pack::{BattlePack,BodyPlanDef,PartDef,SpeciesDef};

    #[test]
    fn packed_injury_estimates_change_subjective_integrity_quantities() {
        let mut pack=BattlePack {tags:vec!["body".into()],bodies:vec![BodyPlanDef {parts:vec![PartDef {tags:vec![TagId(0)],..Default::default()}],..Default::default()}],species:vec![SpeciesDef::default()],..Default::default()};
        let mut view=CombatView::default();view.me.parts=vec![Condition::Wounded];
        let read=|pack:&BattlePack,view:&CombatView|crate::expr::quantity(&Quantity::PartIntegrityShare(TagId(0)),&ViewLens {view,other:None,rules:&pack.rules,pack});
        assert_eq!(read(&pack,&view),600);
        pack.battle_physics.wounded_integrity_estimate=700;
        assert_eq!(read(&pack,&view),700);
        view.me.parts[0]=Condition::Crippled;
        assert_eq!(read(&pack,&view),250);
        pack.battle_physics.crippled_integrity_estimate=300;
        assert_eq!(read(&pack,&view),300);
        view.me.parts[0]=Condition::Sound;
        assert_eq!(read(&pack,&view),1000);
    }
}

#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct AnatomicalChoice {pub targets:Vec<AnatomicalTarget>}

#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct AnatomicalTarget {pub actor:ActorId,pub parts:Vec<PartId>}

// Missing private facts permit an attempt; they never become an oracle in offers.
pub(crate) fn sensed_requirement(predicate:&crate::expr::Predicate,lens:&ViewLens<'_>)->Option<bool> {
    use crate::expr::{Predicate as P,Quantity as Q};
    let other=lens.other?;
    let known=|q:&Q|match q {Q::Const(_)|Q::OfActor(_)|Q::KnownConfidence(_)|Q::Threat|Q::Tide=>true,Q::Gauge(id)|Q::GaugeShare(id)=>other.visible&&*id==lens.pack.core.vitality,Q::Distance=>other.distance!=u8::MAX,Q::PartCondition(tag)|Q::PartIntegrityShare(tag)=>other.visible&&!other.concealed.iter().any(|part|lens.pack.bodies[lens.pack.species[other.species.index()].body.index()].parts[part.index()].tags.contains(tag)),_=>false};
    match predicate {
        P::True=>Some(true),
        P::Not(p)=>sensed_requirement(p,lens).map(|value|!value),
        P::And(parts)=>{let mut unknown=false;for p in parts {match sensed_requirement(p,lens) {Some(false)=>return Some(false),None=>unknown=true,_=>{}}}if unknown {None}else{Some(true)}},
        P::Or(parts)=>{let mut unknown=false;for p in parts {match sensed_requirement(p,lens) {Some(true)=>return Some(true),None=>unknown=true,_=>{}}}if unknown {None}else{Some(false)}},
        P::Cmp(a,_,b) if known(a)&&known(b)=>Some(crate::expr::holds(predicate,lens)),
        P::HasTag(tag)=>{
            if lens.pack.species[other.species.index()].tags.contains(tag) {Some(true)}
            else if lens.pack.core.downed.is_some_and(|id|lens.pack.statuses[id.index()].tags.contains(tag)) {other.life.map(|life|life==crate::setup::LifeState::Downed)}
            else if lens.pack.statuses.iter().any(|status|status.tags.contains(tag))||lens.pack.equipment.iter().any(|gear|gear.tags.contains(tag)) {None}
            else {Some(false)}
        },
        P::Known(_)|P::Believes(_,_)|P::Expects(_)=>Some(crate::expr::holds(predicate,lens)),
        P::Leads if other.visible=>Some(other.leader),
        P::Exposed(_) if other.visible=>Some(crate::expr::holds(predicate,lens)),
        _=>None,
    }
}

#[cfg(test)]
mod offer_bounds_tests {
    use super::*;
    #[test]
    fn factored_offers_exceed_u32_pairs_without_cartesian_storage_or_selection_truncation() {
        let targets=(0..=u16::MAX).map(|id|Some(ActorId(id))).collect();
        let sources=(0..65538u32).map(|instance|LegalSource {ability:AbilityId(0),source:crate::record::ActionSource {instance:AbilityInstanceId(instance),generation:SourceGeneration(0),clock:0,part:None,hands:0},group:0,anatomy:None}).collect();
        let choices=LegalChoices {groups:vec![LegalGroup {targets}],sources};
        assert_eq!(choices.len(),65538u64*65536);
        assert!(choices.len()>u64::from(u32::MAX));
        assert_eq!(choices.groups.len(),1);assert_eq!(choices.sources.len(),65538);
        let selected=choices.selected(AbilityInstanceId(65537),SourceGeneration(0),AbilityId(0),Some(ActorId(u16::MAX))).unwrap();
        assert_eq!(selected.instance,AbilityInstanceId(65537));assert_eq!(selected.target,Some(ActorId(u16::MAX)));
        assert_eq!(choices.iter().take(2).map(|choice|choice.target).collect::<Vec<_>>(),vec![Some(ActorId(0)),Some(ActorId(1))]);
        assert!(choices.selected(AbilityInstanceId(65537),SourceGeneration(1),AbilityId(0),Some(ActorId(u16::MAX))).is_none());
    }
}

#[cfg(test)]
mod canonical_offer_tests {
    use super::*;
    #[test]
    fn reordered_multi_target_input_keeps_one_exact_source_and_rejects_conflicting_metadata() {
        let source=crate::record::ActionSource {instance:AbilityInstanceId(9),generation:SourceGeneration(0),clock:1,part:Some(PartId(0)),hands:0};
        let make=|target|LegalIntent {instance:source.instance,generation:source.generation,source,ability:AbilityId(0),target:Some(ActorId(target))};
        let choices=LegalChoices::try_from(vec![make(4),make(2),make(4)]).unwrap();
        assert_eq!(choices.sources.len(),1);assert_eq!(choices.len(),2);
        assert!(choices.selected(source.instance,source.generation,AbilityId(0),Some(ActorId(2))).is_some());assert!(choices.selected(source.instance,source.generation,AbilityId(0),Some(ActorId(4))).is_some());
        let mut bad=make(2);bad.source.clock=2;assert!(LegalChoices::try_from(vec![make(4),bad]).is_err());
    }
}

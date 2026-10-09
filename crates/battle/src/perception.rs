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
    pub legal: Vec<LegalIntent>,
    /// Factored live anatomical choices; never truncates ability/actor legality.
    pub anatomy: Vec<AnatomicalChoice>,
}

/// The decider's own exact state.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SelfState {
    pub incoming_switch: Option<ActorId>,
    pub switch_enemy: Option<ActorId>,
    pub id: ActorId,
    pub side: SideId,
    pub species: SpeciesId,
    /// Which of the body's action clocks is deciding.
    pub clock: u8,
    pub doctrine: DoctrineId,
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
    /// Which of the source's action clocks the blow is on: a body that acts in two places
    /// at once is read in two places at once.
    pub clock: u8,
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
    pub ability: AbilityId,
    pub target: Option<ActorId>,
}

// Legal choices are complete; presentation may paginate without changing legality.

impl CombatView {
    /// Side commands keep full weight; delivered commands use this recipient's
    /// regard. Matching commands reinforce by strongest authority, never by count.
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
        own.species = me.species;
        own.clock = clock;
        own.doctrine = me.doctrine;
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
        own.statuses.extend(me.statuses.iter().map(|status| (status.status, status.stacks)));
        own.weapon_abilities.clear();
        for known in &me.abilities {if known.clock.is_none_or(|source|source==clock)&&known.via.is_some_and(|via| {let gear=&me.gear[usize::from(via)];gear.usable&&!pack.equipment[gear.def.index()].natural}) {own.weapon_abilities.push(known.ability);}}
        own.weapon_abilities.sort_unstable();own.weapon_abilities.dedup();
        own.tags.clear();
        own.tags.extend_from_slice(&pack.species[me.species.index()].tags);
        for status in &me.statuses { own.tags.extend_from_slice(&pack.statuses[status.status.index()].tags); }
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
        if self.visual(a) {view.intents.extend_from_slice(&me.intents);}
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
        view.legal.clear();
        self.legal(a, clock, &mut view.legal);
        view.anatomy.clear();
        for legal in &view.legal {if let Some(id)=legal.target && (pack.abilities[legal.ability.index()].aimable||pack.abilities[legal.ability.index()].restricted.is_some()) {
            if let Some(target)=self.index_of(id) {view.anatomy.push(AnatomicalChoice {ability:legal.ability,actor:id,parts:self.eligible_parts(a,target,legal.ability)});}
        }}
    }

    /// What `viewer` can see of `index`: bands, posture, visible gear and injuries.
    fn perceive(&self, viewer: usize, index: usize, out: &mut Perceived) {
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
        out.exposed.clear();
        for (part, state) in other.parts.iter().enumerate() {
            let id = PartId(part as u8);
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
        let flag = |test: fn(&crate::pack::StatusDef) -> bool| other.statuses.iter().any(|status| test(&pack.statuses[status.status.index()]));
        let pressed_by = other.engaged.iter().filter(|&&engager| self.st.actors[usize::from(engager)].side == me.side && usize::from(engager) != viewer).count();
        out.id = other.id;
        out.side = self.st.sides[usize::from(other.side)].id;
        out.species = other.species;
        out.life = Some(other.life);
        out.postures.clear();out.postures.extend(other.clocks.iter().enumerate().map(|(clock,state)|(clock as u8,state.part,state.phase)));
        out.visible=self.visual(viewer);
        out.posture=other.clocks.iter().find(|clock|clock.phase==Phase::Startup).or_else(||other.clocks.first()).map_or(Phase::Idle,|clock|clock.phase);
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
            out.health=0;out.life=None;out.posture=Phase::Idle;out.postures.clear();out.injuries.clear();out.exposed.clear();out.weapon=None;out.armor.clear();out.guarding=false;out.open=false;out.helpless=false;out.morale=MoraleState::Steady;out.leader=false;out.pressed_by=0;out.slot=0;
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
    /// How specifically `observer` can read a telegraph of `ability`: its perception,
    /// sharpened by how well it knows that technique's signature.
    fn reading(&self, observer: usize, ability: AbilityId) -> u8 {
        if !self.visual(observer) {return 0;}
        let pack = self.pack;
        let known = pack.core.signature.map_or(0, |key| i32::from(crate::knowledge::confidence(&self.st.actors[observer], key, Subject::Ability(ability))));
        let perception = self.stat(observer, pack.core.perception) + pack.rules.signature_read * known / 255;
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
        let perception = self.stat(observer, pack.core.perception) + pack.rules.signature_read * known / 255 + pack.rules.pattern_read * seen.min(pack.rules.pattern_cap);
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
        // A blow is coming at everyone it would land on as things stand, not only at whoever it was begun against.
        let mut swept = Vec::new();
        self.expand_targets(actor, action.ability, action.via, action.target.map(usize::from), &mut swept);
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
            let intent = ObservedIntent {
                source, clock, cue: telegraph.cue, specificity,
                ability: (specificity >= 3).then_some(taken_for),
                at_me: swept.contains(&observer) || action.target.is_some_and(|target| usize::from(target) == observer),
                eta: (specificity >= 2).then_some(lands),
                timed: self.st.now,
                seen: self.st.now,
            };
            let fighter = &mut self.st.actors[observer];
            // One reading per source: a later, sharper cue replaces the vaguer one.
            match fighter.intents.iter_mut().find(|known| known.source == source && known.clock == clock) {
                // A sharper reading replaces the vaguer one, but the blow was first seen when it was first seen.
                // The timing has been believed since it was first read as it is read now. A
                // watcher already set for a moment is not moved off it by more of the same mistake.
                Some(known) => { if intent.specificity >= known.specificity {
                    let settled = mistaken && known.eta.is_some();
                    *known = ObservedIntent { seen: known.seen, eta: if settled { known.eta } else { intent.eta }, timed: if settled || known.eta == intent.eta { known.timed } else { intent.timed }, ..intent };
                } }
                None => fighter.intents.push(intent),
            }
            let observer_id = fighter.id;
            self.emit(crate::record::EventKind::ActionIntentObserved { observer: observer_id, source, cue: telegraph.cue, specificity, ability: intent.ability, eta: intent.eta }, Some(action.event));
        }
    }

    /// An action resolved or was cancelled: nobody is watching it come any more. Those
    /// who watched it through know its signature a little better.
    pub(crate) fn forget_intents(&mut self, source: ActorId, clock: u8) {
        let pack = self.pack;
        let ability = self.index_of(source).and_then(|actor| self.st.actors[actor].clocks.get(usize::from(clock)).and_then(|clock| clock.action.as_ref().map(|action| action.ability)));
        for observer in 0..self.st.actors.len() {
            let fighter = &mut self.st.actors[observer];
            let Some(at) = fighter.intents.iter().position(|intent| intent.source == source && intent.clock == clock) else { continue; };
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
            if !self.st.actors[other].intents.iter().any(|intent| intent.source == self.st.actors[actor].id) { continue; }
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
pub struct AnatomicalChoice {pub ability:AbilityId,pub actor:ActorId,pub parts:Vec<PartId>}

//! Applying the closed effect vocabulary. Every ability, item, status tick, trigger
//! and script goes through `apply_effect`; nothing changes a combatant any other way.

use crate::engine::{Battle, Ctx, TRIGGER_DEPTH};
use crate::expr::{holds, quantity};
use crate::ids::*;
use crate::num::{RngTag, pm, stream};
use crate::pack::*;
use crate::record::{Condition, Degree, EventKind};
use crate::perception::{ObservedIntent,TrackedIntent};
use crate::setup::{KnowledgeFact, LifeState, Order, Provenance, SocialEvent, SocialKind, Subject};
use crate::stats::TruthLens;

impl Battle<'_> {
    pub(crate) fn apply_effects(&mut self, effects: &[Effect], ctx: Ctx, target: usize) {
        for (hit,effect) in effects.iter().enumerate() {if self.st.over {return;}self.apply_effect(effect, Ctx {counter:a2_base::rng::stream_key(ctx.counter,0x686974,hit as u64,0),..ctx}, target);}
    }

    pub(crate) fn apply_effect(&mut self, effect: &Effect, ctx: Ctx, target: usize) {
        let pack = self.pack;
        let pick = |who: &Who| match who { Who::Target => target, Who::Actor => ctx.actor };
        let present = |battle: &Self, index: usize| matches!(battle.st.actors[index].life, LifeState::Active | LifeState::Downed);
        match effect {
            Effect::Strain {amount,who}|Effect::Ease {amount,who}=>{
                let subject=pick(who);if !present(self,subject) {return;}
                {
                    let stress=pack.core.stress.expect("strain and ease require a core stress binding");
                    let amount=if matches!(effect,Effect::Ease {..}) {
                        let share=if self.company_peers(ctx.actor,subject)&&self.standard(ctx.actor,crate::guild::Standard::OneVoice)&&self.standard(subject,crate::guild::Standard::OneVoice) {1000+self.pack.rules.tempo_bond_share} else if ctx.ability.is_some_and(|ability|pack.abilities[ability.index()].intents.contains(&IntentKind::Speech)) {self.bond_scale(subject,self.st.actors[ctx.actor].id)} else {1000};
                        -pm(pm(*amount,ctx.quality),share)
                    } else {*amount};
                    self.change_gauge(subject,stress,amount,ctx.cause,true);
                }
            }
            Effect::Switch=>self.switch(ctx,target),
            Effect::Cover {ticks}=>self.cover(ctx,target,*ticks),
            Effect::Damage(spec) => {
                if !present(self, target) { return; }
                let struck = self.strike(spec, ctx, target);
                let next=Ctx {cause:struck.event,contact:struck.part,..ctx};
                if struck.degree!=Degree::Miss && struck.contact {self.apply_effects(&spec.on_contact,next,struck.target);}
                if struck.guarded {self.apply_effects(&spec.on_guard,next,struck.target);}
                let local=struck.part.is_some_and(|part|spec.local_tags.iter().all(|tag|pack.bodies[self.st.actors[struck.target].body.index()].parts[part.index()].tags.contains(tag))&&spec.local_tissues.iter().all(|tag|pack.bodies[self.st.actors[struck.target].body.index()].parts[part.index()].tissues.contains(tag)));
                if struck.degree>=Degree::Hit && (struck.delivered>0||struck.transfer>0) && (spec.local_tags.is_empty()&&spec.local_tissues.is_empty()||local) {self.apply_effects(&spec.on_hit,next,struck.target);}
                if struck.degree==Degree::Miss && !spec.on_miss.is_empty() {
                    if ctx.depth < crate::engine::TRIGGER_DEPTH {
                        let miss_ctx=Ctx {cause:struck.event,contact:ctx.source_part.or(ctx.part),part:ctx.source_part.or(ctx.part),depth:ctx.depth+1,..ctx};
                        self.apply_effects(&spec.on_miss,miss_ctx,ctx.actor);
                    }
                }
                let _=struck.vitality;
            }
            Effect::Gauge { gauge, amount, share, who } => {
                let subject = pick(who);
                if !present(self, subject) { return; }
                let value = quantity(amount, &TruthLens { battle: self, who: subject, actor: ctx.actor });
                let value = if *share { pm(self.st.actors[subject].gauges[gauge.index()].max, value) } else { value };
                // A better-made remedy restores more; what an action costs or drains is not the thing's to change.
                let value = if value > 0 { pm(value, ctx.quality) } else { value };
                // Restoring vitality never raises the fallen: that takes stabilization.
                if *gauge == pack.core.vitality && value > 0 && self.st.actors[subject].life != LifeState::Active { return; }
                if value<0&&(*gauge==pack.core.vitality||Some(*gauge)==pack.core.blood) {
                    let owned=ctx.ability.is_some()||ctx.owner.is_some()||ctx.actor!=subject;
                    self.st.actors[subject].last_attacker=owned.then_some(ctx.actor).filter(|actor|*actor!=subject).map(|actor|actor as u16);
                    self.st.actors[subject].last_origin=owned.then_some(ctx.actor).and_then(|actor|self.st.actors[actor].damage_origin);
                }
                let gained = self.change_gauge(subject, *gauge, value, ctx.cause, true);
                if *gauge == pack.core.vitality && gained > 0 { self.mended(ctx.actor, subject, gained); }
                if Some(*gauge)==pack.core.morale {
                    if ctx.ability.is_some_and(|ability|pack.abilities[ability.index()].intents.contains(&IntentKind::Work)) {
                        let direction=match self.st.actors[subject].side {0=>1,1=>-1,_=>0};
                        self.move_tide(gained.signum()*direction*pack.rules.tempo_tide_step,self.st.actors[subject].id,ctx.cause);
                    }
                    if ctx.ability.is_some_and(|ability|pack.abilities[ability.index()].intents.contains(&IntentKind::Speech)) {self.voiced_nerve(ctx.actor,subject,gained,ctx.cause);}
                    else if self.st.actors[ctx.actor].side==self.st.actors[subject].side {self.note_lift(gained,self.st.actors[ctx.actor].id,self.st.actors[subject].id,ctx.cause);}
                }
            }
            Effect::Treat { class, who } => {
                let subject = pick(who);
                if !present(self, subject) { return; }
                let (by, id) = (self.st.actors[ctx.actor].id, self.st.actors[subject].id);
                let mut tended = false;
                for index in 0..self.st.actors[subject].wounds.len() {
                    let wound = self.st.actors[subject].wounds[index];
                    let def=&pack.wounds[wound.wound.index()];
                    let Some(dimension)=def.treat_tags.iter().position(|tag|tag==class) else {continue;};
                    if wound.treated||wound.care&(1u64<<dimension)!=0||self.st.actors[subject].parts[wound.part.index()].condition==Condition::Gone {continue;}
                    let state=&mut self.st.actors[subject].wounds[index];state.care|=1u64<<dimension;
                    state.treated=state.care.count_ones() as usize==def.treat_tags.len();
                    tended = true;
                    self.emit(EventKind::Treated { actor: id, by, part: Some(wound.part), wound: Some(wound.wound) }, Some(ctx.cause));
                    break;
                }
                if pack.bodies[self.st.actors[subject].body.index()].stump_treat == Some(*class) {
                    let stumps: Vec<usize> = crate::stats::open_stumps(pack, &self.st.actors[subject]).collect();
                    for part in stumps.into_iter().take(1) {
                        self.st.actors[subject].parts[part].bound = true;
                        tended = true;
                        self.emit(EventKind::Treated { actor: id, by, part: Some(PartId(part as u8)), wound: None }, Some(ctx.cause));
                    }
                }
                while let Some(index) = self.st.actors[subject].statuses.iter().position(|status| !status.held && pack.statuses[status.status.index()].treat_tags.contains(class)) {
                    self.remove_status(subject, index, ctx.cause);
                    tended = true;
                }
                if tended && subject != ctx.actor { self.st.actors[ctx.actor].tended += 1; }
            }
            Effect::ApplyStatus { status, ticks, stacks, who,scope } => {
                let subject = pick(who);
                let scope=match scope {StatusScope::Body=>crate::state::ControlScope::Body,StatusScope::Contact=>{let Some(part)=ctx.contact else {return;};if subject!=target {return;}crate::state::ControlScope::Part(part)}};
                self.apply_status(subject, crate::statuses::Applying { owner:ctx.owner,scope,status: *status, ticks: pm(*ticks as i32, ctx.quality).max(0) as u32, stacks: (*stacks).max(1), by: Some(ctx.actor), held: false, carried: false }, ctx.cause);
            }
            Effect::RemoveStatus { tag, who } => {
                let subject = pick(who);
                while let Some(index) = self.st.actors[subject].statuses.iter().position(|status| !status.held && pack.statuses[status.status.index()].tags.contains(tag)) {
                    self.remove_status(subject, index, ctx.cause);
                }
            }
            Effect::Wound { wound, part } => {
                if !present(self, target) { return; }
                let body = &pack.bodies[self.st.actors[target].body.index()];
                let Some(part) = ctx.contact.or(ctx.part).map(|contact|contact.index()).filter(|&index|body.parts[index].tags.contains(part)).or_else(||if ctx.contact.or(ctx.part).is_none() {(0..body.parts.len()).find(|&index|body.parts[index].tags.contains(part)&&self.st.actors[target].parts[index].condition!=Condition::Gone)} else {None}) else {return;};
                let def = &pack.wounds[wound.index()];
                if self.st.actors[target].parts[part].condition==Condition::Gone || self.st.actors[target].parts[part].prosthetic.is_some() || !def.tissues.iter().all(|tag|body.parts[part].tissues.contains(tag))||!def.part_tags.iter().all(|tag|body.parts[part].tags.contains(tag)) {return;}
                let injury=self.allocate_injury(target);let origin=self.st.actors[ctx.actor].damage_origin;
                self.st.actors[target].wounds.push(crate::state::WoundState {id:injury,origin,origin_event:Some(ctx.cause),cause:Some(ctx.cause),care:0,by:Some(ctx.actor as u16), part: PartId(part as u8), wound: *wound, severity: def.severity, treated: false, bled: 0 });
                self.st.actors[target].dirty = true;
                let id = self.st.actors[target].id;
                let event = self.emit(EventKind::WoundCreated { target: id, part: PartId(part as u8), kind: *wound, severity: def.severity }, Some(ctx.cause));
                if def.destroys {self.set_condition(target,part,Condition::Gone,Some(ctx.actor),event,ctx.depth);}
                else if def.cripples { self.set_condition(target, part, Condition::Crippled, Some(ctx.actor), event, ctx.depth); }
            }
            Effect::Sever { part } => {
                if !present(self, target) { return; }
                let body = &pack.bodies[self.st.actors[target].body.index()];
                if let Some(part) = ctx.contact.or(ctx.part).map(|part|part.index()).filter(|&index|body.parts[index].tags.contains(part)&&self.st.actors[target].parts[index].condition!=Condition::Gone).or_else(||if ctx.contact.or(ctx.part).is_none() {(0..body.parts.len()).find(|&index|body.parts[index].tags.contains(part)&&self.st.actors[target].parts[index].condition!=Condition::Gone)} else {None}) {
                    if !body.parts[part].severable {return;}
                    self.st.actors[target].parts[part].detached=true;
                    self.set_condition(target, part, Condition::Gone, Some(ctx.actor), ctx.cause, ctx.depth);
                }
            }
            Effect::ShiftTime { ticks, who } => { let subject = pick(who); if self.st.actors[subject].life == LifeState::Active { self.shift_time(subject, *ticks); } }
            Effect::Move { dir, bands, careful } => {
                // The mover is the actor; `target` is who it moves toward or away from.
                let from = self.st.actors[ctx.actor].band;
                let step = match dir {
                    MoveDir::Toward => (i16::from(self.st.actors[target].band) - i16::from(from)).signum(),
                    MoveDir::Away => if target == ctx.actor { self.away(ctx.actor) } else { let toward = (i16::from(self.st.actors[target].band) - i16::from(from)).signum(); if toward == 0 { self.away(ctx.actor) } else { -toward } },
                };
                let limit = if *dir == MoveDir::Toward { i16::from(from.abs_diff(self.st.actors[target].band)) } else { i16::from(*bands) };
                let to = (i16::from(from) + step * i16::from(*bands).min(limit)).clamp(0, i16::from(self.st.bands) - 1) as u8;
                self.relocate(ctx.actor, to, if *careful { crate::space::Travel::Careful } else { crate::space::Travel::Free }, ctx.cause, ctx.depth);
            }
            Effect::Push { bands } | Effect::Pull { bands } => {
                if !present(self, target) || target == ctx.actor { return; }
                let (from, origin) = (self.st.actors[target].band, self.st.actors[ctx.actor].band);
                let outward: i16 = if from > origin { 1 } else if from < origin { -1 } else { -self.away(ctx.actor) };
                let step = if matches!(effect, Effect::Push { .. }) { outward } else { -outward };
                let mut to = from;
                for _ in 0..*bands {
                    let next = i16::from(to) + step;
                    // Forced movement stops at the edge of the field and never drags past the puller.
                    if next < 0 || next >= i16::from(self.st.bands) || (matches!(effect, Effect::Pull { .. }) && to == origin) { break; }
                    to = next as u8;
                }
                self.relocate(target, to, crate::space::Travel::Forced, ctx.cause, ctx.depth);
            }
            Effect::Summon { species, count } => {
                let def = &pack.species[species.index()];
                let (side, placement) = { let me = &self.st.actors[ctx.actor]; (self.st.sides[usize::from(me.side)].id, crate::setup::Placement { band: me.band, slot: me.slot, zone: None }) };
                let by = self.st.actors[ctx.actor].id;
                for _ in 0..*count {
                    let Some(next)=self.st.actors.last().map_or(Some(0),|last|last.id.0.checked_add(1)) else {self.finish_battle(true);return;};
                    let id = ActorId(next);
                    let setup = crate::setup::CombatantSetup {initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
                        id, side, species: *species, body: def.body, attributes: Vec::new(), build: Default::default(), equipment: Vec::new(), consumables: Vec::new(), qualities: Vec::new(),
                        injuries: Vec::new(), start_shares: Vec::new(), start_gauges: Vec::new(), start_statuses: Vec::new(), order_scope:crate::setup::OrderScope::Side, orders: Vec::new(), company: None, bonds: Vec::new(), nerve: None, knowledge: Vec::new(), doctrine: def.doctrine, placement, leader: false, retreat_below: 0, potion_below: 0,
                    };
                    self.enter(&setup);
                    self.emit(EventKind::Summoned { actor: id, by: Some(by) }, Some(ctx.cause));
                }
            }
            Effect::Reveal { fact, value } => {
                // The target learns something true about the actor's kind, having been shown it.
                if !present(self, target) { return; }
                let subject = Subject::Species(self.st.actors[ctx.actor].species);
                self.learn(target, KnowledgeFact { key: *fact, subject, value: *value, confidence: u8::MAX, provenance: Provenance::Observed, last_confirmed: self.st.now.max(1) }, ctx.cause);
            }
            Effect::Trigger { ability } => {
                if ctx.depth >= TRIGGER_DEPTH { let id = self.st.actors[ctx.actor].id; self.emit(EventKind::TriggerCapped { actor: id }, Some(ctx.cause)); return; }
                let next = Ctx { ability: Some(*ability), depth: ctx.depth + 1, counter: self.bump(ctx.actor), ..ctx };
                self.apply_effects(&pack.abilities[ability.index()].effects, next, target);
            }
            Effect::If { when, then, otherwise } => {
                let branch = if holds(when, &TruthLens { battle: self, who: target, actor: ctx.actor }) { then } else { otherwise };
                self.apply_effects(branch, ctx, target);
            }
            Effect::Repeat { times, effects } => {
                for round in 0..*times {
                    // Each repetition is its own blow with its own draws.
                    let ctx = Ctx { counter: ctx.counter ^ ((u64::from(round) + 1) << 24), ..ctx };
                    self.apply_effects(effects, ctx, target);
                }
            }
            Effect::Leave(how) => self.leave(ctx, *how),
            Effect::Stabilize => {
                if self.st.actors[target].life != LifeState::Downed || self.st.actors[target].stable { return; }
                let status=pack.core.stabilized.expect("stabilization requires its authored status");
                assert!(pack.statuses[status.index()].duration>0,"stabilization requires a finite safety window");
                self.st.actors[target].stable = true;
                let (id, by) = (self.st.actors[target].id, self.st.actors[ctx.actor].id);
                let event = self.emit(EventKind::Stabilized { actor: id, by }, Some(ctx.cause));
                self.apply_status(target, crate::statuses::Applying::new(status, Some(ctx.actor)), event);
                if target != ctx.actor {
                    self.st.actors[ctx.actor].rescues += 1;
                    self.st.actors[ctx.actor].tended += 1;
                    self.st.social.push(SocialEvent { kind: SocialKind::AllyRescued, subject: by, object: Some(id), cause: event });
                }
            }
            Effect::Protect { status, ticks } => {
                if target == ctx.actor || !present(self, target) { return; }
                self.st.actors[ctx.actor].protecting = Some((target as u16, self.st.now + *ticks));
                self.apply_status(ctx.actor, crate::statuses::Applying { ticks: *ticks, ..crate::statuses::Applying::new(*status, Some(ctx.actor)) }, ctx.cause);
            }
            Effect::Rearm => {
                let Some((gear, hand)) = self.recoverable(ctx.actor) else { return; };
                let held = crate::contracts::holding_slot(pack, &pack.bodies[self.st.actors[ctx.actor].body.index()], hand);
                let fighter = &mut self.st.actors[ctx.actor];
                fighter.gear[gear].lost = false;
                fighter.gear[gear].dropped_at=None;
                fighter.gear[gear].part = Some(PartId(hand as u8));
                if let Some(slot) = held { fighter.gear[gear].slot = slot; }
                fighter.mods_dirty = true;
                let (id, equipment) = (fighter.id, fighter.gear[gear].def);
                self.emit(EventKind::ItemRecovered { actor: id, equipment, part: PartId(hand as u8) }, Some(ctx.cause));
            }
            Effect::Rouse { vitality } => {
                if self.st.actors[target].life != LifeState::Downed || !self.st.actors[target].stable { return; }
                let fighter = &mut self.st.actors[target];
                fighter.life = LifeState::Active;
                self.visual_audience=None;
                fighter.downed_for = 0;
                let gauge = &mut fighter.gauges[pack.core.vitality.index()];
                let (from, to) = (gauge.cur, pm(*vitality, ctx.quality).clamp(1, gauge.max.max(1)));
                gauge.cur = to;
                let id = fighter.id;
                self.mended(ctx.actor, target, to - from);
                if target != ctx.actor { self.st.actors[ctx.actor].tended += 1; }
                self.st.recount = true;
                let event = self.emit(EventKind::GaugeChanged { actor: id, gauge: pack.core.vitality, from, to }, Some(ctx.cause));
                for status in [pack.core.downed, pack.core.stabilized].into_iter().flatten() {
                    if let Some(index) = self.st.actors[target].statuses.iter().position(|held| held.status == status) { self.remove_status(target, index, event); }
                }
                self.st.actors[target].stable = false;
                // Back on the timeline: a moment to find their feet, then a decision.
                let at = self.st.now + pack.rules.opening_ticks;
                for clock in 0..self.st.actors[target].clocks.len() { self.reset_clock(target, clock as u8, at); }
            }
            Effect::Zone { state, present } => {
                let band = self.st.actors[target].band;
                self.set_zone_state(band, *state, *present, ctx.cause);
            }
            Effect::Visor {open}=>{if let Some(via)=ctx.via {self.st.actors[ctx.actor].gear[usize::from(via)].visor_open=*open;}},
            Effect::Draw {equipment}=>{self.draw_equipment(ctx.actor,*equipment,ctx.cause);}
            Effect::Swap => {
                let fighter=&self.st.actors[ctx.actor];let body=&pack.bodies[fighter.body.index()];
                let stowed=fighter.gear.iter().find(|gear|!gear.lost&&!pack.equipment[gear.def.index()].natural&&matches!(pack.equipment[gear.def.index()].kind,EquipKind::Weapon(_))&&gear.part.is_none_or(|part|pack.core.grip.is_none_or(|grip|!body.parts[part.index()].capacities.iter().any(|(capacity,_)|*capacity==grip)))).map(|gear|gear.def);
                if let Some(equipment)=stowed {self.draw_equipment(ctx.actor,equipment,ctx.cause);}
            }
            Effect::Tempo => {
                // A credit is handed to someone else: nobody buys their own next moment with this one.
                if !pack.rules.tempo_credits || target == ctx.actor || self.st.actors[target].life != LifeState::Active { return; }
                let (id, by) = (self.st.actors[target].id, self.st.actors[ctx.actor].id);
                self.emit(EventKind::TempoGranted { actor: id, by }, Some(ctx.cause));
                // A credit is an early decision: recovery already under way is cut short.
                self.shift_time(target, -i32::MAX);
            }
            Effect::Warn => self.warn(ctx, target),
            Effect::ReportDefeat {share}=>{self.report_defeats(ctx.actor,*share,ctx.cause);},
            Effect::Tell { share } => {
                if target == ctx.actor || self.st.actors[target].life != LifeState::Active || self.helpless(target) { return; }
                let side = self.st.actors[ctx.actor].side;
                // What can be said in a breath is what bears on whoever is still in front of them.
                let about = |subject: Subject| self.st.actors.iter().any(|enemy| enemy.side != side && enemy.life == LifeState::Active && match subject {
                    Subject::Species(species) => enemy.species == species,
                    Subject::Actor(id) => enemy.id == id,
                    Subject::Ability(ability) => enemy.abilities.iter().any(|known| known.ability == ability),
                    Subject::None => false,
                });
                let sure = pack.rules.known_confidence;
                let said: Vec<KnowledgeFact> = self.st.actors[ctx.actor].facts.iter().filter(|fact| fact.confidence >= sure && about(fact.subject)).copied().collect();
                let share=*share;
                for fact in said {
                    let confidence = u8::try_from(pm(i32::from(fact.confidence), share).clamp(0, 255)).expect("clamped to a byte");
                    self.learn(target, KnowledgeFact { confidence, provenance: Provenance::Briefed, last_confirmed: 0, ..fact }, ctx.cause);
                }
            }
            Effect::Order { part } => {
                if !self.st.actors[ctx.actor].leader { return; }
                let order = match part { Some(tag) => Order::FocusPart(*tag), None => Order::FocusTarget(self.st.actors[target].id) };
                if self.st.actors[ctx.actor].order_scope==crate::setup::OrderScope::Recipients {
                    // Delivered company commands retain their frozen recipients and
                    // authority when the caller changes the instruction in battle.
                    let by=self.st.actors[ctx.actor].id;
                    for recipient in &mut self.st.actors {for command in &mut recipient.orders {if command.by==by {command.order=order;}}}
                    return;
                }
                let orders = &mut self.st.sides[usize::from(self.st.actors[ctx.actor].side)].orders;
                orders.retain(|held| std::mem::discriminant(held) != std::mem::discriminant(&order));
                orders.push(order);
            }
        }
    }

    /// Hands `listener` the speaker's reading of each blow in flight where it is the
    /// sharper one. Whether the blow is coming at the listener is theirs to see once they
    /// know to look, exactly as when they read a cue themselves.
    fn warn(&mut self, ctx: Ctx, listener: usize) {
        if listener == ctx.actor || self.st.actors[listener].life != LifeState::Active || self.helpless(listener) { return; }
        let now = self.st.now;
        for tracked in self.st.actors[ctx.actor].intents.clone() {
            let told = tracked.observed;
            let Some(source) = self.index_of(told.source) else { continue; };
            // Nobody is warned about their own side, or of a blow that has already landed.
            if self.st.actors[source].side == self.st.actors[listener].side { continue; }
            let Some(action) = self.st.actors[source].clocks.get(usize::from(tracked.clock)).and_then(|clock| clock.action) else { continue; };
            let clock = self.observed_source_clock(listener, source, tracked.clock);
            let reading = ObservedIntent { clock, detail: if clock.is_some() { told.detail.map(|detail| self.observed_action_source(listener, source, detail)) } else { None }, at_me: told.ability.is_none_or(|ability| self.observed_threat_at_me(listener, ability, action.target, told.specificity)), seen: now, ..told };
            let fighter = &mut self.st.actors[listener];
            match fighter.intents.iter_mut().find(|known| known.observed.source == told.source && known.clock == tracked.clock) {
                Some(known) if known.observed.specificity >= reading.specificity => continue,
                Some(known) => known.observed = ObservedIntent { seen: known.observed.seen, ..reading },
                None => fighter.intents.push(TrackedIntent {clock:tracked.clock, observed:reading}),
            }
            let observer = fighter.id;
            self.emit(EventKind::ActionIntentObserved { observer, source: told.source, cue: told.cue, specificity: told.specificity, ability: told.ability, eta: told.eta, detail: reading.detail, started: action.event }, Some(ctx.cause));
        }
    }

    /// Flight and surrender. Flight gives every engaged enemy its reaction and a chance
    /// to run the fugitive down, so breaking away is harder the more enemies hold on.
    fn leave(&mut self, ctx: Ctx, how: Leave) {
        let pack = self.pack;
        let actor = ctx.actor;
        if self.st.actors[actor].life != LifeState::Active { return; }
        let id = self.st.actors[actor].id;
        match how {
            Leave::Surrender => {
                // Yielding only works if everyone still fighting on the other side takes prisoners.
                let side = self.st.actors[actor].side;
                let refuser = self.st.actors.iter().find(|other| other.side != side && other.life == LifeState::Active && !pack.doctrines[other.doctrine.index()].mercy).map(|other| other.id);
                match refuser {
                    Some(by) => { self.emit(EventKind::SurrenderRefused { actor: id, by }, Some(ctx.cause)); }
                    None => self.depart(actor, Leave::Surrender, ctx.cause),
                }
            }
            Leave::Flee => {
                let tags = pack.species[self.st.actors[actor].species.index()].tags.as_slice();
                let mut draws = stream(self.st.seed, RngTag::MarginPerturbation, u64::from(id.0), u64::from(ctx.counter));
                let spread = u32::try_from(pack.rules.margin_spread.max(0)).expect("spread is not negative") + 1;
                for engager in self.st.actors[actor].engaged.clone() {
                    let engager = usize::from(engager);
                    self.fire(TriggerKind::LeavesReach, engager, Some(actor), Some(tags), ctx.cause, ctx.depth);
                    if self.st.actors[actor].life != LifeState::Active || self.helpless(actor) { return; }
                    let pursues = self.st.actors[engager].life == LifeState::Active && !self.helpless(engager) && !self.has_flag(engager, |def| def.no_act || def.no_move);
                    if !pursues { continue; }
                    let perturbation = draws.range(0, spread) as i32 - draws.range(0, spread) as i32;
                    // Speed advantage contributes alongside ground and the authored escape edge.
                    let fleet = |who: usize| pack.core.fleet.map_or(self.rate(who) as i32, |stat| self.st.actors[who].stats[stat.index()]);
                    let margin = crate::num::pm(fleet(actor)-fleet(engager),i32::from(pack.battle_physics.flee_fleet_weight)) + pack.rules.flee_edge + perturbation - if self.on_ground(actor,crate::tempo::Ground::Broken) {pack.rules.tempo_broken_flee} else {0};
                    if margin < 0 {
                        let by = self.st.actors[engager].id;
                        self.emit(EventKind::Caught { actor: id, by }, Some(ctx.cause));
                        return;
                    }
                }
                self.depart(actor, Leave::Flee, ctx.cause);
            }
        }
    }

    /// Records something a combatant found out during the fight.
    pub(crate) fn learn(&mut self, actor: usize, fact: KnowledgeFact, cause: EventId) {
        let (pack, sure) = (self.pack, self.pack.rules.known_confidence);
        let about = |known: &&KnowledgeFact| known.key == fact.key && known.subject == fact.subject;
        let held = self.st.actors[actor].facts.iter().find(about).copied();
        crate::knowledge::remember(pack, &mut self.st.actors[actor], fact);
        // Memory may have kept what it had: only what is now actually held, and held surely, was learned.
        if fact.confidence < sure || self.st.actors[actor].facts.iter().find(about) != Some(&fact) { return; }
        if held.is_some_and(|held| held.value == fact.value && held.confidence >= sure) { return; }
        let firsthand = fact.provenance == Provenance::Observed;
        let mut overturned = held.filter(|held| firsthand && held.value != fact.value && held.provenance != Provenance::Observed).map(|held| held.key);
        if firsthand {
            // Being sure of one thing by sight discards what was only said and cannot also be true.
            let opposed = |known: &KnowledgeFact| known.provenance != Provenance::Observed && known.subject == fact.subject && known.value == fact.value
                && (pack.facts[known.key.index()].contradicts == Some(fact.key) || pack.facts[fact.key.index()].contradicts == Some(known.key));
            let facts = &mut self.st.actors[actor].facts;
            if let Some(key) = facts.iter().find(|known| opposed(known)).map(|known| known.key) { overturned = overturned.or(Some(key)); facts.retain(|known| !opposed(known)); }
        }
        let id = self.st.actors[actor].id;
        self.emit(EventKind::FactLearned { actor: id, fact: fact.key, subject: fact.subject, value: fact.value, overturned }, Some(cause));
    }
}

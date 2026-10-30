//! The hit pipeline: one fixed sequence every damaging effect goes through. Each stage
//! is recorded so a log can say why a blow failed or what it cost.

use crate::engine::{Battle, Ctx};
use crate::expr::Moment;
use crate::ids::*;
use crate::num::{RngTag, pm, stream};
use crate::pack::*;
use crate::record::{Condition, Degree, Detail, EventKind};
use crate::setup::{LifeState, SocialEvent, SocialKind};
use crate::state::Phase;

/// What a strike did, for effects that follow from it.
pub(crate) struct Struck {
    pub degree: Degree,
    pub part: Option<PartId>,
    pub vitality: i32,
    pub transfer: i32,
    pub force: i32,
    pub guarded: bool,
    pub contact:bool,
    pub surface:crate::record::ContactSurface,
    /// Damage that reached the body.
    pub delivered: i32,
    pub target: usize,
    pub event: EventId,
}

impl Battle<'_> {
    /// Share of its evasion a combatant keeps given what it is committed to, permille.
    fn posture(&self, actor: usize) -> i32 {
        let rules = &self.pack.rules;
        self.st.actors[actor].clocks.iter().map(|clock| match clock.phase {
            Phase::Startup => rules.evasion_startup,
            Phase::Recovery => rules.evasion_recovery,
            Phase::Idle | Phase::Active => 1000,
        }).min().unwrap_or(1000)
    }

    /// Resolves one damaging effect from `ctx.actor` against `target`.
    pub(crate) fn strike(&mut self,spec:&DamageSpec,ctx:Ctx,target:usize)->Struck {
        let redirected=if spec.unavoidable {target} else {self.interceptor(ctx.actor,target).unwrap_or(target)};
        let mut before=[0i32;64];for (index,part) in self.st.actors[redirected].parts.iter().enumerate() {before[index]=part.damage;}
        let struck=self.strike_inner(spec,ctx,target);
        let structural=struck.part.map_or(0,|part|self.st.actors[struck.target].parts[part.index()].damage.saturating_sub(before[part.index()]));
        let gear=ctx.offense.and_then(|offense|offense.gear).or_else(||ctx.via.map(|via|self.st.actors[ctx.actor].gear[usize::from(via)]));
        self.st.impacts.push(crate::record::ImpactRecord {
            cause:struck.event,attacker:self.st.actors[ctx.actor].id,ability:ctx.ability,source:ctx.source_part.or_else(||gear.and_then(|gear|gear.part)),equipment:gear.map(|gear|gear.def),
            intended:self.st.actors[target].id,intended_part:ctx.part,target:self.st.actors[struck.target].id,part:struck.part,surface:struck.surface,
            degree:struck.degree,force:struck.force,penetration:struck.delivered,transfer:struck.transfer,structural:structural.max(0),vitality:struck.vitality,guarded:struck.guarded,
        });
        struck
    }
    pub(crate) fn strike_inner(&mut self, spec: &DamageSpec, ctx: Ctx, target: usize) -> Struck {
        let pack = self.pack;
        let rules = &pack.rules;
        let attacker = ctx.actor;
        let mut target = target;
        let intended = target;
        let mut guarded=false;
        let mut surface=crate::record::ContactSurface::None;
        let attacker_id = self.st.actors[attacker].id;

        // Interception: a protector with the timing, reach and footing steps into the blow.
        if !spec.unavoidable && let Some(protector) = self.interceptor(attacker, target) {
            let (protector_id, protected_id) = (self.st.actors[protector].id, self.st.actors[target].id);
            self.emit(EventKind::Intercepted { protector: protector_id, protected: protected_id, attacker: attacker_id }, Some(ctx.cause));
            target = protector;
        }
        let target_id = self.st.actors[target].id;
        let gear=ctx.offense.and_then(|offense|offense.gear).or_else(||ctx.via.map(|via|self.st.actors[attacker].gear[usize::from(via)]));
        let weapon = gear.and_then(|gear| match &pack.equipment[gear.def.index()].kind { EquipKind::Weapon(weapon) => Some(weapon), EquipKind::Armor(_) => None });
        let channel = spec.channel.or(weapon.map(|weapon| weapon.channel)).unwrap_or(ChannelId(0));
        let channel_def = &pack.channels[channel.index()];
        let base = match spec.power { Power::Weapon => weapon.zip(ctx.via).map_or(0, |(weapon, gear)| pm(weapon.power, ctx.offense.map_or_else(||self.gear_worth(attacker,usize::from(gear)),|offense|offense.worth))), Power::Fixed(power) => pm(power, ctx.quality) };
        let power_stat=ctx.offense.map_or_else(||pack.core.power.map_or(1000,|stat|self.source_stat(attacker,ctx.source_part,Some(stat))),|offense|offense.power);
        // What the attacker has made of this technique, and the defender of the one they are holding.
        let (tuned_power, tuned_accuracy) = if spec.unavoidable { (0, 0) } else { ctx.offense.map_or_else(||(self.tuned_source(attacker,ctx.ability,ctx.via,Tuned::Power),self.tuned_source(attacker,ctx.ability,ctx.via,Tuned::Accuracy)),|offense|(offense.tuned_power,offense.tuned_accuracy)) };
        let held = if spec.unavoidable { None } else { self.holding(target) };
        let mut power = pm(pm(base, spec.scale + tuned_power), if spec.unavoidable { 1000 } else { power_stat }).max(0);
        if !spec.unavoidable { power=pm(power,ctx.offense.map_or(pack.species[self.st.actors[attacker].species.index()].damage_scale,|offense|offense.damage_scale)); }

        // Stage: the margin ladder.
        let helpless = self.helpless(target) || self.surprised(target);
        let mut degree = Degree::Hit;
        let mut margin = 0;
        let event;
        let mut part = None;
        if spec.unavoidable {
            event = ctx.cause;
        } else {
            let open = self.has_flag(target, |def| def.open);
            let aim = if ctx.aim.is_some() { rules.aim_penalty } else { 0 };
            let missile = ctx.ability.is_some_and(|ability| pack.abilities[ability.index()].tags.iter().any(|tag| pack.tags[tag.index()].as_str() == "ranged") && matches!(pack.abilities[ability.index()].delivery, crate::pack::Delivery::Projectile { .. }));
            let engaged_penalty = if missile && self.distance(attacker, target) == 0 { rules.ranged_engaged_penalty } else { 0 };
            let dim_penalty = if missile && self.on_ground(target, crate::tempo::Ground::Dim) { rules.missile_dim_penalty } else { 0 };
            let attack = ctx.offense.map_or_else(||self.source_stat(attacker,ctx.source_part, pack.core.accuracy),|offense|offense.accuracy) + spec.accuracy + tuned_accuracy - aim - engaged_penalty - dim_penalty;
            let posture = if helpless { 0 } else { self.posture(target) };
            let slip = self.tuned(target, held, Tuned::Evasion);
            // Having timed the blow is worth a step out of its way; having timed it for
            // something else is being set for a blow that is not this one.
            let timed = if self.read_of == Some(ctx.cause) { self.reads.iter().find(|(watcher, _)| usize::from(*watcher) == target).map(|(_, right)| *right) } else { None };
            let read = match timed { Some(true) => rules.read_evasion, Some(false) => -rules.misread_evasion, None => 0 };
            let defense = pm((self.stat(target, pack.core.evasion) + read + slip).max(0), posture);
            if read != 0 { self.detail(ctx.cause, Detail::Reading { watcher: target_id, shift: read }); }
            // Two draws make the perturbation triangular: small, bounded, and it only
            // matters when the scores are already close.
            let mut draws = stream(self.st.seed, RngTag::MarginPerturbation, u64::from(attacker_id.0), u64::from(ctx.counter));
            let spread = u32::try_from(rules.margin_spread.max(0)).expect("spread is not negative") + 1;
            let perturbation = draws.range(0, spread) as i32 - draws.range(0, spread) as i32;
            margin = attack - defense + perturbation;
            let precise_at = rules.crit_margin - if open || helpless { rules.open_crit_shift } else { 0 };
            degree = if margin >= precise_at { Degree::Precise } else if margin >= 0 || helpless { Degree::Hit } else if margin >= -rules.graze_band { Degree::Graze } else { Degree::Miss };
            let located = if degree == Degree::Miss { None } else { self.locate(attacker, target, if intended!=target {Ctx {part:None,aim:None,ability:None,..ctx}} else {ctx}) };
            if degree!=Degree::Miss&&located.is_none() {degree=Degree::Miss;}
            part = located.map(|(part, _, _)| part);
            event = self.emit(EventKind::AttackResolved { attacker: attacker_id, target: target_id, ability: ctx.ability.unwrap_or(pack.core.wait), location: part.map(|part| PartId(part as u8)), margin, degree }, Some(ctx.cause));
            if let Some((part, roll, total)) = located { self.detail(event, Detail::Location { roll, total, part: PartId(part as u8), aimed: ctx.aim }); }
            if self.tracing() {
                for what in [Tuned::Power, Tuned::Accuracy] { self.note_tuned_source(attacker, ctx.ability,ctx.via, what, event); }
                self.note_tuned(target, held, Tuned::Evasion, event);
                if let Some(accuracy) = pack.core.accuracy {
                    // A released payload retains its measured accuracy. Current
                    // modifiers cannot provide the previous release's breakdown.
                    let (value,parts)=ctx.offense.map_or_else(||self.explain_source_stat(attacker,ctx.source_part,accuracy),|offense|(offense.accuracy,Vec::new()));
                    self.detail(event, Detail::Stat { actor: attacker_id, stat: accuracy, value, parts });
                }
                if let Some(evasion) = pack.core.evasion { let parts = self.explain_stat(target, evasion); let value = self.st.actors[target].stats[evasion.index()]; self.detail(event, Detail::Stat { actor: target_id, stat: evasion, value, parts }); }
                self.detail(event, Detail::Margin { attack, defense, posture, aim, perturbation, stream: (RngTag::MarginPerturbation as u8, attacker_id.0, ctx.counter), margin, graze_band: rules.graze_band, precise_at, helpless });
            }
            let now = self.st.now + 1;
            if degree == Degree::Miss {
                if self.on_ground(attacker,crate::tempo::Ground::Soft)&&ctx.ability.is_some_and(|ability|pack.abilities[ability.index()].startup>pack.rules.opening_ticks)&&let Some(staggered)=pack.core.staggered {self.apply_status(attacker,crate::statuses::Applying::new(staggered,Some(attacker)),event);}
                self.st.actors[attacker].moments[Moment::Missed as usize] = now;
                if let Some(momentum) = pack.core.momentum { self.change_gauge(attacker, momentum, -rules.momentum_loss, event, false); }
                return Struck { degree, delivered: 0, target, event,part:None,vitality:0,transfer:0,force:power,guarded,contact:guarded,surface };
            }
            if degree == Degree::Graze { power = pm(power, rules.graze_damage); }
            // Every blow that lands or is stopped takes something off the weapon that struck it.
            if ctx.ability.is_none_or(|ability|!matches!(pack.abilities[ability.index()].delivery,crate::pack::Delivery::Projectile {..}))&&rules.weapon_wear > 0 && let Some(index) = ctx.via.map(usize::from) {
                let gear = self.st.actors[attacker].gear[index];
                if !pack.equipment[gear.def.index()].natural && gear.integrity > 0 {
                    let left = (gear.integrity - rules.weapon_wear).max(0);
                    self.st.actors[attacker].gear[index].integrity = left;
                    if left == 0 { self.emit(EventKind::WeaponWorn { actor: attacker_id, equipment: gear.def }, Some(event)); }
                }
            }
            if self.st.actors[target].side == self.st.actors[attacker].side && target != attacker {
                self.st.social.push(SocialEvent { kind: SocialKind::FriendlyFire, subject: attacker_id, object: Some(target_id), cause: event });
            }
        }
        let force = power;
        let mut delivered = power;

        // Stage: guard. A held block soaks force for stamina; a parry is all or nothing.
        if !spec.unavoidable && !helpless && let Some((status, defend)) = self.guard_of(target) {
            let blocking=(0..self.st.actors[target].gear.len()).filter(|&index| self.st.actors[target].gear[index].usable).filter_map(|index| match &pack.equipment[self.st.actors[target].gear[index].def.index()].kind { EquipKind::Weapon(weapon) => Some((pm(weapon.block, self.gear_worth(target, index)),std::cmp::Reverse(index))), EquipKind::Armor(_) => None }).max();
            let block=blocking.map_or(0,|piece|piece.0);
            let guard = self.stat(target, pack.core.guard) + if self.on_ground(target,crate::tempo::Ground::High(self.st.actors[target].side)) {pack.rules.tempo_high_guard} else {0} + defend.bonus + self.tuned(target, held, Tuned::Guard);
            let attack = ctx.offense.map_or_else(||self.source_stat(attacker,ctx.source_part, pack.core.accuracy),|offense|offense.accuracy) + spec.accuracy + tuned_accuracy;
            let toll = (1000 + self.tuned(target, held, Tuned::Toll)).max(0);
            let (stopped, absorbed) = match defend.kind {
                // A guard score of 100 delivers the blocking piece's full value.
                GuardKind::Block => (true, delivered.min(pm(block, guard.max(0) * 10))),
                GuardKind::Parry => { let stopped = guard + margin_slack(margin) >= attack; (stopped, if stopped { delivered } else { 0 }) }
            };
            let stamina = pm(pm(absorbed, defend.stamina), toll);
            let poise = if stopped { pm(pm(absorbed, defend.poise), toll) } else { 0 };
            guarded=absorbed>0;
            if guarded&&let Some((_,std::cmp::Reverse(piece)))=blocking {surface=crate::record::ContactSurface::Guard(self.st.actors[target].gear[piece].def);}
            if guarded&&spec.guard_damage>0&&let Some((_,std::cmp::Reverse(piece)))=blocking {
                let equipment=self.st.actors[target].gear[piece].def;
                let damage=spec.guard_damage.min(self.st.actors[target].gear[piece].integrity.max(0));
                self.st.actors[target].gear[piece].integrity-=damage;
                let broken=self.st.actors[target].gear[piece].integrity==0;
                if broken {self.st.actors[target].gear[piece].lost=true;self.st.actors[target].gear[piece].dropped_at=Some(self.st.actors[target].band);self.st.actors[target].mods_dirty=true;}
                self.emit(EventKind::ArmorDamaged {actor:target_id,piece:self.st.actors[target].gear[piece].slot,equipment,amount:damage,broken},Some(event));
            }
            delivered -= absorbed;
            let guard_event = self.emit(EventKind::GuardResolved { defender: target_id, attacker: attacker_id, kind: defend.kind, held: stopped, absorbed }, Some(event));
            if stopped&&delivered==0&&absorbed>=rules.tempo_telling_deed {self.emit(EventKind::Deed {actor:target_id,target:attacker_id,kind:crate::tempo::Deed::TurnedAside},Some(guard_event));}
            for what in [Tuned::Guard, Tuned::Toll] { self.note_tuned(target, held, what, guard_event); }
            self.detail(guard_event, Detail::Guard { kind: defend.kind, guard, attack, absorbed, stamina, poise });
            if stopped {
                self.st.actors[target].moments[Moment::Guarded as usize] = self.st.now + 1;
                if let Some(gauge) = pack.core.stamina { self.change_gauge(target, gauge, -stamina, guard_event, false); }
                if let Some(momentum) = pack.core.momentum { self.change_gauge(target, momentum, rules.momentum_gain, guard_event, false); }
                if defend.kind == GuardKind::Parry {
                    // A parried attacker is left off balance.
                    self.shake(attacker, pm(force, channel_def.poise), Some(target), guard_event);
                    self.fire(TriggerKind::Parried, target, Some(attacker), None, guard_event, ctx.depth);
                } else {
                    self.shake(target, poise, Some(attacker), guard_event);
                    // Blocking with nothing left in the arms drops the guard.
                    if pack.core.stamina.is_some_and(|gauge| self.st.actors[target].gauges[gauge.index()].present && self.st.actors[target].gauges[gauge.index()].cur == 0)
                        && let Some(index) = self.st.actors[target].statuses.iter().position(|state| state.status == status) { self.remove_status(target, index, guard_event); }
                }
            }
            if delivered <= 0 { return Struck { degree, delivered: 0, target, event,part:None,vitality:0,transfer:0,force:power,guarded,contact:guarded,surface }; }
        }

        // Stage: barrier, a transient pool in front of the body.
        if let Some(barrier) = pack.core.barrier && self.st.actors[target].gauges[barrier.index()].present {
            let absorbed = -self.change_gauge(target, barrier, -(delivered), event, false);
            if absorbed > 0 {
                delivered-=absorbed;
                self.detail(event, Detail::Barrier { absorbed });
            }
        }

        if delivered<=0 {surface=crate::record::ContactSurface::Barrier;return Struck {degree,delivered:0,target,event,part:None,vitality:0,transfer:0,force,guarded,contact:false,surface};}
        // Stage: armor, piece by piece from the outside in.
        let mut transfer = 0;
        // What arrived at the armor, and how much of it the body's own hide or shell stopped.
        let (mut arrived, mut shrugged) = (0, 0);
        if let Some(part) = part {
            let penetration = (weapon.map_or(0, |weapon| weapon.penetration) + spec.penetration).clamp(0, 1000);
            let tags=crate::stats::protection_tags(&pack.bodies[self.st.actors[target].body.index()],part);
            // Every eligible layer participates, outermost first with stable instance ties.
            let mut pieces = Vec::new();
            for (index, gear) in self.st.actors[target].gear.iter().enumerate() {
                if gear.lost || gear.integrity <= 0 || !crate::stats::mount_covers(pack,&self.st.actors[target],gear,part) { continue; }
                if let EquipKind::Armor(armor) = &pack.equipment[gear.def.index()].kind && armor.covers.iter().any(|(tag, _)| tags.contains(tag)) { pieces.push((armor.layer,index)); }
            }
            let pieces = &mut pieces[..];
            pieces.sort_by_key(|&(layer, index)| (std::cmp::Reverse(layer), index));
            arrived = delivered;
            let mut rolls = stream(self.st.seed, RngTag::Coverage, u64::from(attacker_id.0), u64::from(ctx.counter));
            for &mut (_, index) in pieces {
                if delivered <= 0 { break; }
                let gear = self.st.actors[target].gear[index];
                let def = &pack.equipment[gear.def.index()];
                let EquipKind::Armor(armor) = &def.kind else { continue; };
                let coverage = armor.covers.iter().filter(|(tag, _)| tags.contains(tag)).map(|(_, coverage)| *coverage).max().unwrap_or(0);
                // A precise blow looks for the gaps.
                let coverage = if degree == Degree::Precise { pm(coverage, rules.crit_coverage) } else { coverage };
                let roll = rolls.range(0, 1000);
                let covered = (roll as i32) < coverage;
                let mut record = Detail::Armor { equipment: gear.def, coverage, roll, covered, protection: 0, absorbed: 0, through: delivered, ablated: 0 };
                if covered {
                    surface=crate::record::ContactSurface::Armor(gear.def);
                    let rating = armor.protection.iter().find(|(protected, _)| *protected == channel).map_or(0, |(_, rating)| *rating);
                    // Wear reduces only the condition-sensitive share of the rating.
                    let floor = i32::from(pack.battle_physics.armor_worn_protection_floor);
                    let condition = floor + pm(crate::num::share(gear.integrity, def.integrity), 1000 - floor);
                    let protection = pm(pm(pm(rating, gear.quality), 1000 - penetration), condition);
                    let absorbed = delivered.min(protection);
                    if def.natural { shrugged += absorbed; }
                    let ablated = pm(absorbed, channel_def.ablation).min(gear.integrity);
                    delivered -= absorbed;
                    transfer += pm(absorbed, channel_def.transfer);
                    self.st.actors[target].gear[index].integrity -= ablated;
                    record = Detail::Armor { equipment: gear.def, coverage, roll, covered, protection, absorbed, through: delivered, ablated };
                    if ablated > 0 {
                        let broken = self.st.actors[target].gear[index].integrity == 0;
                        if broken { self.st.actors[target].mods_dirty = true; }
                        self.emit(EventKind::ArmorDamaged { actor: target_id, piece: gear.slot, equipment: gear.def, amount: ablated, broken }, Some(event));
                    }
                }
                self.detail(event, record);
            }
        }

        // A blow a body's own hide or shell stopped teaches whoever watched it land.
        if let (Some(_), Some(key)) = (part, pack.core.resists) && pack.rules.resist_gain > 0 && arrived > 0 && shrugged * 1000 >= arrived * pack.rules.resist_share {
            let subject = crate::setup::Subject::Species(self.st.actors[target].species);
            let side = self.st.actors[attacker].side;
            for watcher in 0..self.st.actors.len() {
                if self.st.actors[watcher].side != side || self.st.actors[watcher].life != LifeState::Active { continue; }
                let known = self.st.actors[watcher].facts.iter().find(|fact| fact.key == key && fact.subject == subject && fact.value == i32::from(channel.0)).map_or(0, |fact| fact.confidence);
                let fact = crate::setup::KnowledgeFact { key, subject, value: i32::from(channel.0), confidence: known.saturating_add(pack.rules.resist_gain), provenance: crate::setup::Provenance::Observed, last_confirmed: self.st.now.max(1) };
                self.learn(watcher, fact, event);
            }
        }

        // Stage: the body.
        let already_down = self.st.actors[target].life == LifeState::Downed;
        if delivered>0 {surface=crate::record::ContactSurface::Body;}
        let reached = self.wound(target, part, delivered, transfer, channel, degree, Some(attacker), event, ctx, force);
        // Stage: poise, momentum, and what the blow interrupts.
        self.shake(target, pm(force, channel_def.poise), Some(attacker), event);
        if reached > 0 {
            if spec.unavoidable { /* periodic harm carries no momentum */ } else {
                let now = self.st.now + 1;
                self.st.actors[attacker].moments[Moment::HitDealt as usize] = now;
                self.st.actors[target].moments[Moment::HitTaken as usize] = now;
                if let Some(momentum) = pack.core.momentum {
                    self.change_gauge(attacker, momentum, rules.momentum_gain, event, false);
                    self.change_gauge(target, momentum, -rules.momentum_loss, event, false);
                }
            }
            self.interrupt(target, Some(attacker), false, event);
            if already_down && self.st.actors[target].life == LifeState::Downed && !spec.unavoidable && degree >= Degree::Hit {
                // A blow landed on someone who cannot defend themself finishes them.
                self.die(target, event);
            }
        }
        if reached > 0 || force > 0 { let band = self.st.actors[target].band; self.zone_reactions(band, channel, Ctx { cause: event, ..ctx }); }
        // Triggers nest: retaliation answering retaliation is cut off, and recorded, at the depth cap.
        if !spec.unavoidable && ctx.depth <= crate::engine::TRIGGER_DEPTH {
            self.fire(TriggerKind::HitTaken, target, Some(attacker), None, event, ctx.depth);
            self.fire(TriggerKind::HitDealt, attacker, Some(target), None, event, ctx.depth);
        }
        Struck { degree, delivered: delivered.max(0), target, event,part:part.map(|part|PartId(part as u8)),vitality:reached,transfer,force,guarded,contact:!matches!(surface,crate::record::ContactSurface::None|crate::record::ContactSurface::Barrier),surface }
    }

    /// The guard layer a combatant is holding, if any: the earliest-applied wins.
    fn guard_of(&self, actor: usize) -> Option<(StatusId, Defend)> {
        self.st.actors[actor].statuses.iter().find_map(|status| self.pack.statuses[status.status.index()].defend.map(|defend| (status.status, defend)))
    }

    /// Who steps in front of a blow aimed at `target`, if anyone can.
    fn interceptor(&self, attacker: usize, target: usize) -> Option<usize> {
        let side = self.st.actors[target].side;
        (0..self.st.actors.len()).find(|&index| {
            let other = &self.st.actors[index];
            index != target && index != attacker && other.side == side
                && other.protecting.is_some_and(|(ward, until)| usize::from(ward) == target && until > self.st.now)
                && other.band == self.st.actors[target].band && (self.can_react(index)||other.covering&&other.life==crate::setup::LifeState::Active&&!self.helpless(index)&&!self.surprised(index))
        })
    }

    /// Hit location: a weighted draw over the parts still attached. A called shot
    /// multiplies the weight of the aimed parts; it never changes what a hit there does.
    fn locate(&self, attacker: usize, target: usize, ctx: Ctx) -> Option<(usize, u32, u32)> {
        let pack = self.pack;
        let body = &pack.bodies[self.st.actors[target].body.index()];
        let eligible=|part:usize| {
            if self.st.actors[target].parts[part].condition==Condition::Gone {return false;}
            if let Some(ability)=ctx.ability {
                let def=&pack.abilities[ability.index()];
                if def.restricted.is_some_and(|tag|!body.parts[part].tags.contains(&tag)) {return false;}
                if ctx.offense.map_or_else(||!self.part_in_reach(attacker,target,ability,ctx.via,PartId(part as u8)),|offense|!self.helpless(target)&&offense.reach==0&&body.parts[part].height>offense.height) {return false;}
                if def.height.is_some_and(|height|if self.helpless(target) {height!=0}else{body.parts[part].height!=height}) {return false;}
                if (def.restricted.is_some()||ctx.part.is_some()||ctx.aim.is_some())&&self.st.actors[target].gear.iter().any(|gear|!gear.lost&&gear.integrity>0&&!gear.visor_open&&crate::stats::mount_covers(pack,&self.st.actors[target],gear,part)&&matches!(&pack.equipment[gear.def.index()].kind,EquipKind::Armor(armor) if armor.occludes.iter().any(|tag|body.parts[part].tags.contains(tag)))) {return false;}
            }
            true
        };
        if let Some(part)=ctx.part {return (part.index()<body.parts.len()&&eligible(part.index())).then_some((part.index(),0,1));}
        let weight = |part: usize| -> u32 {
            if !eligible(part) {return 0;}
            let base = u32::from(body.parts[part].weight);
            match ctx.aim { Some(aim) if body.parts[part].tags.contains(&aim) => base * u32::try_from(pack.rules.aim_focus.max(0)).expect("focus is not negative") / 1000, _ => base }
        };
        let total: u32 = (0..body.parts.len()).map(weight).sum();
        if total == 0 { return None; }
        let attacker_id = self.st.actors[attacker].id;
        let roll = stream(self.st.seed, RngTag::Aim, u64::from(attacker_id.0), u64::from(ctx.counter)).range(0, total);
        let mut cumulative = 0;
        let part = (0..body.parts.len()).find(|&part| { cumulative += weight(part); roll < cumulative }).expect("the roll is below the total weight");
        Some((part, roll, total))
    }

    /// Drains poise. Emptied poise staggers: an opening, and an interruption.
    pub(crate) fn shake(&mut self, actor: usize, amount: i32, by: Option<usize>, cause: EventId) {
        let pack = self.pack;
        let Some(poise) = pack.core.poise else { return; };
        if amount <= 0 || !self.st.actors[actor].gauges[poise.index()].present || self.st.actors[actor].life != LifeState::Active { return; }
        self.change_gauge(actor, poise, -amount, cause, false);
        if self.st.actors[actor].gauges[poise.index()].cur == 0 && let Some(staggered) = pack.core.staggered
            && !self.st.actors[actor].statuses.iter().any(|status| status.status == staggered) {
            self.apply_status(actor, crate::statuses::Applying::new(staggered, by), cause);
        }
    }
}

/// How much a parry forgives: a margin that was already a miss or graze is easier to turn.
fn margin_slack(margin: i32) -> i32 { if margin < 0 { -margin } else { 0 } }

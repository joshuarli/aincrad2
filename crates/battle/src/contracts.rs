//! Shared live-anatomy legality and survival, used at selection and commitment.
use crate::{engine::Battle,ids::*,record::Condition,decide::LegalityReason};
/// The slot a weapon is held in when it is taken into `hand`: the main- or off-hand slot that
/// hand has. A weapon moved to a hand keeps no slot of the hand it left, or the fight's end
/// would carry out equipment that no later fight accepts.
pub(crate) fn holding_slot(pack:&crate::pack::BattlePack,body:&crate::pack::BodyPlanDef,hand:usize)->Option<EquipSlot> {
    body.parts[hand].slots.iter().copied().find(|slot|matches!(pack.slots[slot.index()].as_str(),"main-hand"|"off-hand"))
}
impl Battle<'_> {
    pub(crate) fn draw_equipment(&mut self,actor:usize,equipment:EquipmentId,cause:EventId)->bool {
        let fighter=&self.st.actors[actor];let pack=self.pack;let body=&pack.bodies[fighter.body.index()];
        let mut matches=fighter.gear.iter().enumerate().filter(|(_,gear)|gear.def==equipment&&!gear.lost);
        let Some((index,_))=matches.next() else {return false;};if matches.next().is_some() {return false;}
        let crate::pack::EquipKind::Weapon(weapon)=&pack.equipment[equipment.index()].kind else {return false;};
        let Some(grip)=pack.core.grip else {return false;};
        let occupied=fighter.gear.iter().enumerate().filter(|(other,gear)|*other!=index&&!gear.lost&&!matches!(pack.equipment[gear.def.index()].kind,crate::pack::EquipKind::Weapon(_))).fold(0u64,|bits,(_,gear)|bits|gear.grips);
        let hands:Vec<_>=(0..body.parts.len()).filter(|&part|occupied&(1u64<<part)==0&&crate::stats::effective(pack,body,&fighter.parts,part)<Condition::Crippled&&crate::stats::local_capacity(pack,fighter,part,grip)>0).collect();
        if hands.len()<usize::from(weapon.hands.max(1)) {return false;}
        let stowed=body.parts.iter().position(|part|part.slots.iter().any(|slot|pack.slots[slot.index()]=="belt")).map(|part|PartId(part as u8));
        let primary=hands.iter().copied().find(|part|body.parts[*part].slots.iter().any(|slot|pack.slots[slot.index()]=="main-hand")).unwrap_or(hands[0]);
        let holding_slot=holding_slot(pack,body,primary);
        let stow_slot=stowed.and_then(|part|body.parts[part.index()].slots.iter().copied().find(|slot|pack.slots[slot.index()]=="belt"));
        let mut dropped=Vec::new();
        let fighter=&mut self.st.actors[actor];
        for (other,gear) in fighter.gear.iter_mut().enumerate() {
            if other!=index&&!gear.lost&&!pack.equipment[gear.def.index()].natural&&matches!(pack.equipment[gear.def.index()].kind,crate::pack::EquipKind::Weapon(_))&&gear.part.is_some_and(|part|hands.contains(&part.index())) {gear.part=stowed;if let Some(slot)=stow_slot {gear.slot=slot;} else {gear.lost=true;gear.dropped_at=Some(fighter.band);dropped.push((gear.def,gear.slot));}}
        }
        fighter.gear[index].part=Some(PartId(primary as u8));if let Some(slot)=holding_slot {fighter.gear[index].slot=slot;}fighter.mods_dirty=true;
        let id=fighter.id;
        for (equipment,slot) in dropped {self.emit(crate::record::EventKind::ItemDropped {actor:id,equipment,slot},Some(cause));}
        self.emit(crate::record::EventKind::WeaponDrawn {actor:id,equipment,part:PartId(primary as u8)},Some(cause));self.refresh(actor);true
    }
    pub(crate) fn part_reason_via(&self,actor:usize,target:usize,ability:AbilityId,via:Option<u8>,part:PartId)->Option<LegalityReason> {
        let fighter=&self.st.actors[target];let body=&self.pack.bodies[fighter.body.index()];
        let Some(def)=body.parts.get(part.index()) else {return Some(LegalityReason::PartAbsent);};
        if fighter.parts[part.index()].condition==Condition::Gone {return Some(LegalityReason::PartLost);}
        if !self.part_in_reach(actor,target,ability,via,part) {return Some(LegalityReason::PartUnreachable);}
        let action=&self.pack.abilities[ability.index()];
        if action.restricted.is_some_and(|tag|!def.tags.contains(&tag)) {return Some(LegalityReason::BadAim);}
        if fighter.gear.iter().any(|gear|!gear.lost&&gear.integrity>0&&!gear.visor_open&&crate::stats::mount_covers(self.pack,fighter,gear,part.index())&&matches!(&self.pack.equipment[gear.def.index()].kind,crate::pack::EquipKind::Armor(armor) if armor.occludes.iter().any(|tag|def.tags.contains(tag)))) {return Some(LegalityReason::PartProtected);}
        let prone=self.has_flag(target,|status|status.helpless)||fighter.life==crate::setup::LifeState::Downed;
        if action.height.is_some_and(|height|if prone {height!=0} else {def.height!=height}) {return Some(LegalityReason::PartUnreachable);}
        None
    }
    pub(crate) fn part_in_reach(&self,actor:usize,target:usize,ability:AbilityId,via:Option<u8>,part:PartId)->bool {
        if self.has_flag(target,|status|status.helpless)||self.st.actors[target].life==crate::setup::LifeState::Downed {return true;}
        let actor_height=self.pack.bodies[self.st.actors[actor].body.index()].parts.iter().map(|part|part.height).max().unwrap_or(0);
        let def=&self.pack.abilities[ability.index()];
        let ranged=def.reach.unwrap_or_else(||self.reach(actor,ability,via))>0;
        ranged||self.pack.bodies[self.st.actors[target].body.index()].parts[part.index()].height<=actor_height
    }
    pub(crate) fn eligible_parts(&self,actor:usize,target:usize,instance:AbilityInstanceId)->Vec<PartId> {
        let known=&self.st.actors[actor].abilities[instance.index()];self.eligible_parts_via(actor,target,known.ability,known.via)
    }
    pub(crate) fn eligible_parts_via(&self,actor:usize,target:usize,ability:AbilityId,via:Option<u8>)->Vec<PartId> {
        (0..self.st.actors[target].parts.len()).map(|part|PartId(part as u8)).filter(|&part|self.part_reason_via(actor,target,ability,via,part).is_none()).collect()
    }
    pub(crate) fn sensed_part_reason(&self,actor:usize,instance:AbilityInstanceId,target:&crate::perception::Perceived,part:PartId)->Option<LegalityReason> {
        if !target.visible {return Some(LegalityReason::PartHidden);}
        let body=&self.pack.bodies[self.pack.species[target.species.index()].body.index()];
        let Some(def)=body.parts.get(part.index()) else {return Some(LegalityReason::PartAbsent);};
        if target.concealed.contains(&part) {return Some(LegalityReason::PartProtected);}
        if target.injuries.contains(&(part,Condition::Gone)) {return Some(LegalityReason::PartLost);}
        let known=&self.st.actors[actor].abilities[instance.index()];let action=&self.pack.abilities[known.ability.index()];
        if action.restricted.is_some_and(|tag|!def.tags.contains(&tag)) {return Some(LegalityReason::BadAim);}
        let height=self.pack.bodies[self.st.actors[actor].body.index()].parts.iter().map(|part|part.height).max().unwrap_or(0);
        if !target.helpless&&(self.reach(actor,known.ability,known.via)==0&&def.height>height||action.height.is_some_and(|height|def.height!=height))||target.helpless&&action.height.is_some_and(|height|height!=0) {return Some(LegalityReason::PartUnreachable);}
        None
    }
    pub(crate) fn sensed_targetable(&self,actor:usize,instance:AbilityInstanceId,target:&crate::perception::Perceived,view:&crate::perception::CombatView)->bool {
        use crate::pack::{TargetKind,Effect};
        let me=&self.st.actors[actor];let known=&me.abilities[instance.index()];let def=&self.pack.abilities[known.ability.index()];
        if target.life.is_some_and(|life|!matches!(life,crate::setup::LifeState::Active|crate::setup::LifeState::Downed)) {return false;}
        let confused=self.st.now<me.nerve_berserk_until||me.statuses.iter().any(|status|status.scope==crate::state::ControlScope::Body&&self.pack.statuses[status.status.index()].bias.contains(&crate::pack::Bias::Confuse));
        let side=self.st.sides[usize::from(me.side)].id;
        if target.id==me.id||match def.target {TargetKind::Enemy=>target.side==side&&!confused,TargetKind::Ally=>target.side!=side,_=>true} {return false;}
        if target.distance!=u8::MAX&&target.distance>self.reach(actor,known.ability,known.via) {return false;}
        if target.visible&&self.reach(actor,known.ability,known.via)==0&&!target.engaged_with_me {
            let body=&self.pack.bodies[self.pack.species[target.species.index()].body.index()];
            let narrow=self.pack.core.ground[crate::tempo::Ground::Narrow.index()].is_some_and(|state|view.environment.iter().any(|zone|zone.state==Some(state)&&zone.from<=target.band&&target.band<=zone.to));
            let capacity=if narrow {body.engage.max(1).min(self.pack.battle_physics.narrow_melee_capacity)} else {body.engage.max(1)};
            if target.pressed_by>=capacity {return false;}
        }
        if target.visible&&def.restricted.is_some()&&!self.pack.bodies[self.pack.species[target.species.index()].body.index()].parts.iter().enumerate().any(|(part,_)|self.sensed_part_reason(actor,instance,target,PartId(part as u8)).is_none()) {return false;}
        if target.visible&&def.effects.iter().any(|effect|matches!(effect,Effect::Cover {..}))&&target.life!=Some(crate::setup::LifeState::Downed) {return false;}
        // Whom one is already covering is one's own commitment, known without sensing anything.
        // Offering the same ward again until the cover lapses would let a protector renew it
        // forever and never strike, so a lone defender beside a fallen friend stalls the fight.
        if def.effects.iter().any(|effect|matches!(effect,Effect::Cover {..}))&&me.protecting.is_some_and(|(ward,until)|self.st.actors[usize::from(ward)].id==target.id&&until>self.st.now) {return false;}
        if target.visible&&def.effects.iter().any(|effect|matches!(effect,Effect::Switch))&&(target.life!=Some(crate::setup::LifeState::Active)||target.helpless) {return false;}
        crate::perception::sensed_requirement(&def.target_requires,&crate::perception::ViewLens {view,other:Some(target),rules:&self.pack.rules,pack:self.pack})!=Some(false)
    }

    pub(crate) fn record_phase(&mut self,actor:usize,doctrine:DoctrineId,cause:EventId) {
        let id=self.st.actors[actor].id;
        if self.st.phases.iter().any(|phase|phase.actor==id&&phase.doctrine==doctrine) {return;}
        let observers=self.st.actors.iter().enumerate().filter(|(who,fighter)|fighter.life==crate::setup::LifeState::Active&&self.visual(*who)&&!self.surprised(*who)).map(|(_,fighter)|fighter.id).collect();
        let event=self.emit(crate::record::EventKind::PhaseEntered {actor:id,doctrine},Some(cause));
        self.st.phases.push(crate::setup::PhaseRecord {actor:id,doctrine,cause:event,observers});
    }
    pub(crate) fn detects(&self,viewer:usize,target:usize)->bool {
        if self.visual(viewer)||self.st.actors[viewer].engaged.binary_search(&(target as u16)).is_ok() {return true;}
        let distance=self.distance(viewer,target);
        let has=|name:&str|self.pack.capacities.iter().position(|capacity|capacity==name).is_some_and(|index|self.st.actors[viewer].capacities[index]>0);
        self.hears(viewer,target)||has("scent")&&distance<=2||has("tremorsense")&&distance==0&&self.st.actors[target].life==crate::setup::LifeState::Active
    }
    pub(crate) fn hears(&self,viewer:usize,speaker:usize)->bool {
        self.distance(viewer,speaker)<=1&&self.st.actors[speaker].life==crate::setup::LifeState::Active&&self.pack.capacities.iter().position(|capacity|capacity=="hearing").is_some_and(|capacity|self.st.actors[viewer].capacities[capacity]>0)
    }
    pub(crate) fn visual(&self, actor:usize)->bool {
        !self.st.actors[actor].statuses.iter().any(|status|status.scope==crate::state::ControlScope::Body&&self.pack.statuses[status.status.index()].name=="blinded")&&self.pack.capacities.iter().position(|capacity|capacity=="vision").is_none_or(|vision|self.st.actors[actor].capacities[vision]>0)
    }
    pub(crate) fn survival_lost(&self, actor:usize)->bool {
        let fighter=&self.st.actors[actor];let body=&self.pack.bodies[fighter.body.index()];
        body.parts.iter().enumerate().any(|(part,def)| {
            if let Some(group)=def.survival {return !body.parts.iter().enumerate().any(|(part,def)|def.survival==Some(group)&&fighter.parts[part].condition!=Condition::Gone);}
            self.pack.core.tag_vital.is_some_and(|vital|def.tags.contains(&vital))&&fighter.parts[part].condition==Condition::Gone
        })
    }
}

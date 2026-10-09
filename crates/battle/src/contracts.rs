//! Shared live-anatomy legality and survival, used at selection and commitment.
use crate::{engine::Battle,ids::*,record::Condition,decide::LegalityReason};
impl Battle<'_> {
    pub(crate) fn draw_equipment(&mut self,actor:usize,equipment:EquipmentId,cause:EventId)->bool {
        let fighter=&self.st.actors[actor];let pack=self.pack;let body=&pack.bodies[fighter.body.index()];
        let Some(index)=fighter.gear.iter().position(|gear|gear.def==equipment&&!gear.lost) else {return false;};
        let crate::pack::EquipKind::Weapon(weapon)=&pack.equipment[equipment.index()].kind else {return false;};
        let Some(grip)=pack.core.grip else {return false;};
        let hands:Vec<_>=(0..body.parts.len()).filter(|&part|crate::stats::effective(pack,body,&fighter.parts,part)<Condition::Crippled&&crate::stats::local_capacity(pack,fighter,part,grip)>0).collect();
        if hands.len()<usize::from(weapon.hands) {return false;}
        let stowed=body.parts.iter().position(|part|part.slots.iter().any(|slot|pack.slots[slot.index()]=="belt")).map(|part|PartId(part as u8));
        let primary=hands.iter().copied().find(|part|body.parts[*part].slots.iter().any(|slot|pack.slots[slot.index()]=="main-hand")).unwrap_or(hands[0]);
        let holding_slot=body.parts[primary].slots.iter().copied().find(|slot|matches!(pack.slots[slot.index()].as_str(),"main-hand"|"off-hand"));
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
    pub(crate) fn part_reason(&self, actor:usize,target:usize,ability:AbilityId,part:PartId)->Option<LegalityReason> {
        let fighter=&self.st.actors[target];let body=&self.pack.bodies[fighter.body.index()];
        let Some(def)=body.parts.get(part.index()) else {return Some(LegalityReason::PartAbsent);};
        if fighter.parts[part.index()].condition==Condition::Gone {return Some(LegalityReason::PartLost);}
        if !self.part_in_reach(actor,target,ability,part) {return Some(LegalityReason::PartUnreachable);}
        let action=&self.pack.abilities[ability.index()];
        if action.restricted.is_some_and(|tag|!def.tags.contains(&tag)) {return Some(LegalityReason::BadAim);}
        if !self.visual(actor) {return Some(LegalityReason::PartHidden);}
        if fighter.gear.iter().any(|gear|!gear.lost&&gear.integrity>0&&!gear.visor_open&&crate::stats::mount_covers(self.pack,fighter,gear,part.index())&&matches!(&self.pack.equipment[gear.def.index()].kind,crate::pack::EquipKind::Armor(armor) if armor.occludes.iter().any(|tag|def.tags.contains(tag)))) {return Some(LegalityReason::PartProtected);}
        let prone=self.has_flag(target,|status|status.helpless)||fighter.life==crate::setup::LifeState::Downed;
        if action.height.is_some_and(|height|if prone {height!=0} else {def.height!=height}) {return Some(LegalityReason::PartUnreachable);}
        None
    }
    pub(crate) fn part_in_reach(&self,actor:usize,target:usize,ability:AbilityId,part:PartId)->bool {
        if self.has_flag(target,|status|status.helpless)||self.st.actors[target].life==crate::setup::LifeState::Downed {return true;}
        let actor_height=self.pack.bodies[self.st.actors[actor].body.index()].parts.iter().map(|part|part.height).max().unwrap_or(0);
        let def=&self.pack.abilities[ability.index()];
        let ranged=def.reach.unwrap_or_else(||self.st.actors[actor].abilities.iter().filter(|known|known.ability==ability).filter_map(|known|known.via).filter(|via|self.st.actors[actor].gear[usize::from(*via)].usable).map(|via|self.reach(actor,ability,Some(via))).max().unwrap_or(0))>0;
        ranged||self.pack.bodies[self.st.actors[target].body.index()].parts[part.index()].height<=actor_height
    }
    pub(crate) fn eligible_parts(&self, actor:usize,target:usize,ability:AbilityId)->Vec<PartId> {
        (0..self.st.actors[target].parts.len()).map(|part|PartId(part as u8)).filter(|&part|self.part_reason(actor,target,ability,part).is_none()).collect()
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
        has("hearing")&&distance<=1&&self.st.actors[target].life==crate::setup::LifeState::Active||has("scent")&&distance<=2||has("tremorsense")&&distance==0&&self.st.actors[target].life==crate::setup::LifeState::Active
    }
    pub(crate) fn visual(&self, actor:usize)->bool {
        !self.st.actors[actor].statuses.iter().any(|status|self.pack.statuses[status.status.index()].name=="blinded")&&self.pack.capacities.iter().position(|capacity|capacity=="vision").is_none_or(|vision|self.st.actors[actor].capacities[vision]>0)
    }
    pub(crate) fn survival_lost(&self, actor:usize)->bool {
        let fighter=&self.st.actors[actor];let body=&self.pack.bodies[fighter.body.index()];
        body.parts.iter().enumerate().any(|(part,def)| {
            if let Some(group)=def.survival {return !body.parts.iter().enumerate().any(|(part,def)|def.survival==Some(group)&&fighter.parts[part].condition!=Condition::Gone);}
            self.pack.core.tag_vital.is_some_and(|vital|def.tags.contains(&vital))&&fighter.parts[part].condition==Condition::Gone
        })
    }
}

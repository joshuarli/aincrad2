//! A person's armor occupies a fixed set of independently replaceable slots.
use crate::{ArmorSlot, ids::ItemId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ArmorLoadout {
    pub head: Option<ItemId>,
    pub torso: Option<ItemId>,
    pub arms: Option<ItemId>,
    pub legs: Option<ItemId>,
    pub shield: Option<ItemId>,
}

impl ArmorLoadout {
    pub fn get(&self,slot:ArmorSlot)->Option<ItemId> {
        match slot {ArmorSlot::Head=>self.head,ArmorSlot::Torso=>self.torso,ArmorSlot::Arms=>self.arms,ArmorSlot::Legs=>self.legs,ArmorSlot::Shield=>self.shield}
    }
    pub fn set(&mut self,slot:ArmorSlot,item:Option<ItemId>) {
        *match slot {ArmorSlot::Head=>&mut self.head,ArmorSlot::Torso=>&mut self.torso,ArmorSlot::Arms=>&mut self.arms,ArmorSlot::Legs=>&mut self.legs,ArmorSlot::Shield=>&mut self.shield}=item;
    }
    pub fn iter(&self)->impl Iterator<Item=&ItemId> {
        [&self.head,&self.torso,&self.arms,&self.legs,&self.shield].into_iter().filter_map(Option::as_ref)
    }
    pub fn slots(&self)->impl Iterator<Item=(ArmorSlot,ItemId)>+'_ {
        ArmorSlot::ALL.iter().filter_map(|&slot|self.get(slot).map(|item|(slot,item)))
    }
    pub fn contains(&self,item:ItemId)->bool {self.iter().any(|&held|held==item)}
    pub fn remove(&mut self,item:ItemId) {
        for &slot in ArmorSlot::ALL {if self.get(slot)==Some(item) {self.set(slot,None);}}
    }
}

crate::holds_ids!(ArmorLoadout { head, torso, arms, legs, shield });

use std::fmt::Write;
use a2_base::ids::{ItemId,PlayerId};
use super::super::sheets::{Ctx,Ref};

impl Ctx<'_> {
    pub(super) fn person_equipment(&self,id:PlayerId,title:&str)->String {
        let player=&self.saved.world.players[id.index()];
        let mut body=String::new();
        // Only what is wielded or worn: a weapon, armor and any made part. Whatever else a
        // player owns is not equipment until it is put on.
        let worn:Vec<(&str,ItemId)>=player.weapon.map(|item|("Weapon",item)).into_iter().chain(player.armor.map(|item|("Armor",item)))
            .chain(player.fighting.injuries.iter().filter_map(|injury|injury.prosthetic).map(|item|("Made part",item))).collect();
        if !worn.is_empty() {
            write!(body,"<h3>{title}</h3><ul class=\"gearlist\">").expect("string write");
            for (slot,item) in worn {write!(body,"<li><span class=\"slot\">{slot}</span><span>{}</span></li>",self.mention(Ref::Gear(item))).expect("string write");}
            body.push_str("</ul>");
        }
        body
    }
}

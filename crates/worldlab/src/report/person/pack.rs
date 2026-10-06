use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::super::sheets::{Ctx,Ref};

impl Ctx<'_> {
    pub(super) fn person_pack(&self,id:PlayerId,title:&str)->String {
        let player=&self.saved.world.players[id.index()];
        let mut body=String::new();
        let shelf:Vec<_>=player.larder.pantry.iter().filter(|held|self.saved.content.remedy(held.kind).is_some()).collect();
        if !player.inventory.is_empty()||!shelf.is_empty() {
            let places=a2_sim::life::apothecary::pack_places(&self.saved.content,player);
            write!(body,"<h3>{title}{}</h3><ul class=\"gearlist\">",if places==u32::MAX {String::new()} else {format!(" ({} of {} places)",a2_sim::life::apothecary::pack_used(&self.saved.content,player),places)}).expect("string write");
            for (item,quantity) in &player.inventory {write!(body,"<li><span>{}</span><span class=\"slot\">×{quantity}</span></li>",self.mention(Ref::Kind(*item))).expect("string write");}
            for held in shelf {write!(body,"<li><span>{}</span><span class=\"slot\">grade {} ×{}</span></li>",self.mention(Ref::Kind(held.kind)),held.grade,held.qty).expect("string write");}
            body.push_str("</ul>");
        }
        body
    }
}

use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::super::sheets::{Ctx,Ref};

impl Ctx<'_> {
    pub(super) fn person_belt(&self,id:PlayerId,title:&str)->String {
        let player=&self.saved.world.players[id.index()];
        let mut body=String::new();
        // The belt first: it is the part of the pack a fight can reach.
        if !player.apothecary.belt.is_empty() {
            write!(body,"<h3>{title}</h3><ul class=\"gearlist\">").expect("string write");
            for (item,grade) in &player.apothecary.belt {write!(body,"<li><span>{}</span><span class=\"slot\">grade {grade}</span></li>",self.mention(Ref::Kind(*item))).expect("string write");}
            body.push_str("</ul>");
        }
        body
    }
}

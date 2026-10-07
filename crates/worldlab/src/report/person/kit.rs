use a2_base::ids::PlayerId;
use minijinja::{context,Value};
use super::super::assets::html;
use super::super::sheets::{Ctx,Ref};

impl Ctx<'_> {
    /// Everything a person has on them as one drawing: what is wielded and worn about a
    /// figure, the belt at its waist, and the pack beside it.
    pub(super) fn person_kit(&self,id:PlayerId,title:&str)->String {
        let player=&self.saved.world.players[id.index()];let content=&self.saved.content;
        let thing=|target:Ref,note:String|context! {name=>html(self.mention(target)),note};
        let piece=|item|thing(Ref::Gear(item),String::new());
        // The belt is the part of the pack a fight can reach.
        let belt:Vec<Value>=player.apothecary.belt.iter().map(|(kind,grade)|thing(Ref::Kind(*kind),format!("grade {grade}"))).collect();
        let pack:Vec<Value>=player.inventory.iter().map(|(kind,quantity)|thing(Ref::Kind(*kind),format!("×{quantity}")))
            .chain(player.larder.pantry.iter().filter(|held|content.remedy(held.kind).is_some()).map(|held|thing(Ref::Kind(held.kind),format!("grade {} ×{}",held.grade,held.qty)))).collect();
        // A pack that says nothing of places bounds nobody, and so has no count to give.
        let places=a2_sim::life::apothecary::pack_places(content,player);
        // Someone with nothing on them at all has no drawing.
        if player.weapon.is_none()&&player.armor.is_none()&&belt.is_empty()&&pack.is_empty() {return String::new();}
        self.assets.render("kit.html",context! {
            title,
            weapon=>player.weapon.map(piece),armor=>player.armor.map(piece),
            made=>player.fighting.injuries.iter().filter_map(|injury|injury.prosthetic).map(piece).collect::<Vec<_>>(),
            belt,pack,
            places=>(places!=u32::MAX).then_some(places),used=>a2_sim::life::apothecary::pack_used(content,player),
        })
    }
}

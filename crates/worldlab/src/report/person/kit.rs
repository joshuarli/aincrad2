use a2_base::ids::PlayerId;
use minijinja::{context,Value};
use super::super::assets::html;
use super::super::sheets::{Ctx,Ref};

impl Ctx<'_> {
    /// Everything a person has on them as one drawing: what is wielded and worn about a
    /// figure, the belt at its waist, and the pack beside it.
    pub(in super::super) fn person_kit(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];let content=&self.saved.content;
        let thing=|target:Ref,note:String|context! {name=>html(self.mention(target)),note};
        let piece=|item|thing(Ref::Gear(item),String::new());
        // The belt is the part of the pack a fight can reach.
        let belt:Vec<Value>=player.apothecary.belt.iter().map(|(kind,grade)|thing(Ref::Graded(*kind,*grade),String::new())).collect();
        let pack:Vec<Value>=player.inventory.iter().map(|(kind,quantity)|thing(Ref::Kind(*kind),format!("×{quantity}")))
            .chain(player.larder.pantry.iter().filter(|held|content.remedy(held.kind).is_some()).map(|held|thing(Ref::Graded(held.kind,held.grade),format!("×{}",held.qty)))).collect();
        // A pack that says nothing of places bounds nobody, and so has no count to give.
        let places=a2_sim::life::apothecary::pack_places(content,player);
        let armor:Vec<Value>=a2_base::ArmorSlot::ALL.iter().map(|&slot|context! {
            label=>super::super::proper_name(slot.name()),item=>player.armor.get(slot).map(|item|{
                let held=&self.saved.world.items[item.index()];let def=&content.items[held.kind.index()];
                thing(Ref::Gear(item),self.say_plain("kit-durability-defense",&[("{durability}",(held.durability).to_string()),("{durability2}",(def.durability).to_string()),("{defense}",(def.defense).to_string())]))
            }),
        }).collect();
        self.assets.render("kit.html",context! {
            weapon=>player.weapon.map(piece),armor,
            made=>player.fighting.injuries.iter().filter_map(|injury|injury.prosthetic).map(piece).collect::<Vec<_>>(),
            belt,pack,
            places=>(places!=u32::MAX).then_some(places),used=>a2_sim::life::apothecary::pack_used(content,player),
        })
    }
}

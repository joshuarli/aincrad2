use a2_base::ids::PlayerId;
use minijinja::{context,Value};
use super::super::assets::html;
use super::super::codex::Word;
use super::super::grouped;
use super::super::sheets::{Ctx,Ref};

impl Ctx<'_> {
    /// What a person has: their purse, what is wielded and worn, the belt at the waist where a fight can reach it, and the
    /// pack. A thing is its picture beside its name; the script draws the picture a mention's entry names. What is not
    /// held is not mentioned.
    pub(in super::super) fn person_kit(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];let content=&self.saved.content;
        let thing=|target:Ref,note:String|context! {name=>html(self.mention(target)),note};
        let piece=|item|thing(Ref::Gear(item),String::new());
        let equipped:Vec<Value>=player.weapon.into_iter().map(piece)
            .chain(a2_base::ArmorSlot::ALL.iter().filter_map(|&slot|player.armor.get(slot)).map(piece))
            .chain(player.fighting.injuries.iter().filter_map(|injury|injury.prosthetic).map(piece)).collect();
        let belt:Vec<Value>=player.apothecary.belt.iter().map(|(kind,grade)|thing(Ref::Graded(*kind,*grade),String::new())).collect();
        let pack:Vec<Value>=player.inventory.iter().map(|(kind,quantity)|thing(Ref::Kind(*kind),format!("×{quantity}")))
            .chain(player.larder.pantry.iter().filter(|held|content.remedy(held.kind).is_some()).map(|held|thing(Ref::Graded(held.kind,held.grade),format!("×{}",held.qty)))).collect();
        // A pack that says nothing of places bounds nobody, and so has no count to give.
        let places=a2_sim::life::apothecary::pack_places(content,player);
        let used=a2_sim::life::apothecary::pack_used(content,player);
        let held=match (places!=u32::MAX,used>places) {(false,_)=>String::new(),(true,true)=>format!("carrying {used}, over the {places} places it holds"),(true,false)=>format!("{used} of {places} places")};
        let purse=format!("{} {}",grouped(u64::from(player.wallet)),self.mention(Word::Col));
        self.assets.render("kit.html",context! {
            purse_label=>if player.is_alive() {"Purse"} else {"Purse at death"},purse=>html(purse),pack_held=>if pack.is_empty() {String::new()} else {held},equipped,belt,pack,
        })
    }
}

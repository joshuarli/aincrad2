//! Lots: counts of something made or caught that the world goes on following, so that a
//! serving eaten, a draught used or a fish cooked can be said to be of one making or one
//! catch. A pantry keeps things by kind and grade and no more; a lot is the count of one
//! kind and grade that came of one event, and each person keeps how many of it they hold.
//! Nothing here is read by any rule or shown to anyone deciding: it is kept for the telling.

use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_content::runtime::ChronicleName;
use a2_content::{IngredientNeed, RecipeDef};
use a2_protocol::Graded;
use serde::{Deserialize, Serialize};
use crate::state::ChronicleEvent;
use crate::World;

/// A count of one kind and grade that came of one making or one catch. `origin` is the
/// event that tells of it (a `made`, or the catch of a fish), and `of` the lot its main
/// ingredient was taken from, where that was followed too.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Lot { pub kind:ItemKindId, pub grade:u8, pub count:u16, pub origin:EventId, pub of:Option<LotId> }
/// How many of a lot someone holds in their pantry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LotHeld { pub lot:LotId, pub qty:u16 }

/// What a making is told with: how far the maker's craft reached in it, the grade of its
/// main ingredient, and the lot that ingredient was taken from. Each is absent where the
/// making had none: what stood as a batch is as good as the batch, and not every recipe
/// has an ingredient.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Figures { pub reach:Option<u16>, pub main:Option<u8>, pub of:Option<LotId> }

/// The most lots one person is kept as holding at once. One more is held as what a
/// pantry holds anyway: so many of a kind and grade, of nobody's making in particular.
pub const MAX_LOTS_HELD:usize=12;
/// The most a lot can count and the most lots a world follows: what fits beside each
/// other in the one number an event about a lot carries.
pub const MAX_LOT_COUNT:u16=(1<<11)-1;
const LOT_BITS:u32=20;

/// The chronicle value of a making: the recipe, how far the maker's craft reached when
/// it was made, and the grade of the main ingredient. The last two are absent for what
/// stood as a batch, whose grade is the batch's, and where a recipe has no ingredient.
pub fn made_value(recipe:RecipeId,reach:Option<u16>,main:Option<u8>)->i32 {
    let reach=reach.map_or(0,|reach|i32::from(reach)+1);
    assert!(reach<1<<10&&main.is_none_or(|main|(1..=5).contains(&main)),"a craft reaches no further than 1000 and a grade is 1 to 5");
    i32::from(recipe.0)|reach<<16|i32::from(main.unwrap_or(0))<<26
}
/// The recipe, the reach and the main ingredient's grade a value written by [`made_value`] names.
pub fn made_of_value(value:i32)->(RecipeId,Option<u16>,Option<u8>) {
    let (reach,main)=((value>>16)&0x3ff,(value>>26)&0x7);
    (RecipeId(u16::try_from(value&0xffff).expect("masked to a recipe")),(reach>0).then(||u16::try_from(reach-1).expect("masked to a reach")),(main>0).then(||u8::try_from(main).expect("masked to a grade")))
}
/// The chronicle value of something happening to `qty` of a lot.
pub fn lot_value(lot:LotId,qty:u16)->i32 {
    assert!(lot.0<1<<LOT_BITS&&qty<=MAX_LOT_COUNT,"a followed lot and its count fit an event's value");
    i32::try_from(lot.0).expect("checked to fit")|i32::from(qty)<<LOT_BITS
}
/// The lot and the count a value written by [`lot_value`] names.
pub fn lot_of_value(value:i32)->(LotId,u16) {
    (LotId(u32::try_from(value&((1<<LOT_BITS)-1)).expect("masked to a lot")),u16::try_from(value>>LOT_BITS).expect("a lot's value holds a count"))
}

/// Fills in what a chronicle template says of a making and of a lot: `{made}` is the one
/// thing the event is about, or what its recipe makes, and `{lot}` how many of whose what.
pub fn lot_words(world:&World,event:&ChronicleEvent,text:&mut String) {
    let content=&world.content;
    if text.contains("{made}") {
        let made=match event.item {
            Some(item)=>content.items[world.items[item.index()].kind.index()].name.clone(),
            None=>content.made_name(&content.recipes[made_of_value(event.value).0.index()]),
        };
        *text=text.replace("{made}",&made);
    }
    if text.contains("{lot}") {
        let (id,qty)=lot_of_value(event.value);
        let lot=world.lots[id.index()];
        let origin=&world.chronicle[lot.origin.index()];
        let whose=origin.actors.first().map_or("nobody",|maker|content.names[world.players[maker.index()].name.index()].as_str());
        // What was drawn from a vintage goes by the vintage's name wherever it goes.
        let vintage=if world.content.runtime.chronicle(ChronicleName::VintageLaid)==Some(origin.kind) {format!(", of {}",crate::life::making::vintage_words(origin))} else {String::new()};
        *text=text.replace("{lot}",&format!("{qty} of {whose}'s {}{vintage}",content.items[lot.kind.index()].name));
    }
}

impl World {
    /// Whether a count of a kind is followed: only a kind that is rare or better, at any grade.
    pub(crate) fn kind_is_followed(&self,kind:ItemKindId)->bool {self.content.items[kind.index()].rarity.is_followed()}
    /// Tells of a making the world goes on following, where the pack tells of makings:
    /// `item` for a thing that is one of a kind, nothing for a count. `customer` is whoever
    /// it was made for, when that was not its maker.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn note_made(&mut self,maker:PlayerId,customer:Option<PlayerId>,location:LocationId,item:Option<ItemId>,commission:Option<CommitmentId>,recipe:RecipeId,figures:Figures)->Option<EventId> {
        self.content.runtime.chronicle(ChronicleName::Made)?;
        let mut actors=vec![maker];actors.extend(customer.filter(|customer|*customer!=maker));
        Some(self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::Made {maker:receipt_actors.next().expect("receipt requires maker"),customer:receipt_actors.next(),piece:(item),order:(commission),recipe_reach_and_ingredient_grade:made_value(recipe,figures.reach,figures.main)};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location))
    }
    /// A count of something has just been made into its maker's pantry. Where it is worth
    /// following, its making is told and the count is followed from here on.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn made_count(&mut self,maker:PlayerId,customer:Option<PlayerId>,location:LocationId,commission:Option<CommitmentId>,recipe:RecipeId,made:Graded,figures:Figures) {
        if !self.kind_is_followed(made.kind) {return;}
        if let Some(origin)=self.note_made(maker,customer,location,None,commission,recipe,figures) {self.follow_lot(maker,made.kind,made.grade,made.qty,origin,figures.of);}
    }
    /// The lot a making's main ingredient will be taken from, when it is of one: the
    /// oldest that what the recipe's first line takes from the pantry cuts into. Asked
    /// before anything is taken.
    pub(crate) fn main_lot(&self,id:PlayerId,recipe:&RecipeDef,taken:&[Graded])->Option<LotId> {
        let &(need,_)=recipe.ingredients.first()?;
        let fits=|kind:ItemKindId|match need {IngredientNeed::Item(asked)=>kind==asked,IngredientNeed::AnyOf(group)=>self.content.food_group(kind)==Some(group)};
        taken.iter().filter(|held|fits(held.kind)).flat_map(|held|self.lots_cut(id,held.kind,held.grade,held.qty)).map(|cut|cut.lot).min()
    }
    /// Begins following `count` of a kind and grade that `holder` has just put in their
    /// pantry, as what `origin` tells of. Past the bounds on lots it is left unfollowed.
    pub(crate) fn follow_lot(&mut self,holder:PlayerId,kind:ItemKindId,grade:u8,count:u16,origin:EventId,of:Option<LotId>) {
        if !self.kind_is_followed(kind) {return;}
        self.start_lot(holder,kind,grade,count,origin,of);
    }
    /// Begins following what was drawn from a vintage, whatever its kind: what was laid
    /// down to age is told by its name wherever it goes, to whoever drinks or sells it.
    pub(crate) fn follow_vintage(&mut self,holder:PlayerId,kind:ItemKindId,grade:u8,count:u16,origin:EventId) {self.start_lot(holder,kind,grade,count,origin,None);}
    fn start_lot(&mut self,holder:PlayerId,kind:ItemKindId,grade:u8,count:u16,origin:EventId,of:Option<LotId>) {
        if count==0||count>MAX_LOT_COUNT||self.lots.len()>=1<<LOT_BITS {return;}
        let lot=LotId(u32::try_from(self.lots.len()).expect("checked to fit"));
        self.lots.push(Lot {kind,grade,count,origin,of});
        self.hold_lot(holder,LotHeld {lot,qty:count});
    }
    /// Follows the fish someone has just landed and kept, as the catch `origin` tells of.
    pub(crate) fn follow_catch(&mut self,holder:PlayerId,fish:ItemKindId,grade:u8,origin:EventId) {self.follow_lot(holder,fish,grade,1,origin,None);}
    fn hold_lot(&mut self,id:PlayerId,held:LotHeld) {
        let lots=&mut self.players[id.index()].larder.lots;
        match lots.binary_search_by_key(&held.lot,|known|known.lot) {
            Ok(at)=>lots[at].qty=lots[at].qty.checked_add(held.qty).expect("a lot holds no more than it counted"),
            Err(_) if lots.len()>=MAX_LOTS_HELD=>{},
            Err(at)=>lots.insert(at,held),
        }
    }
    /// How many of a kind and grade someone's pantry holds, and how many of those are of lots.
    fn held_and_followed(&self,id:PlayerId,kind:ItemKindId,grade:u8)->(u16,u16) {
        let larder=&self.players[id.index()].larder;
        let held=larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
        let followed=larder.lots.iter().filter(|known|{let lot=&self.lots[known.lot.index()];(lot.kind,lot.grade)==(kind,grade)}).map(|known|known.qty).sum();
        (held,followed)
    }
    /// What taking `qty` of a kind and grade out of someone's pantry will take out of the
    /// lots they hold: what is of no lot goes first, and then the oldest lot. Asked before
    /// the taking, by whoever has something to tell of it.
    pub(crate) fn lots_cut(&self,id:PlayerId,kind:ItemKindId,grade:u8,qty:u16)->Vec<LotHeld> {
        let lots=&self.players[id.index()].larder.lots;
        if lots.is_empty() {return Vec::new();}
        let (held,followed)=self.held_and_followed(id,kind,grade);
        let mut over=followed.saturating_sub(held.saturating_sub(qty));
        let mut cut=Vec::new();
        for known in lots {
            let lot=&self.lots[known.lot.index()];
            if over==0 {break;}
            if (lot.kind,lot.grade)!=(kind,grade) {continue;}
            let taken=known.qty.min(over);
            cut.push(LotHeld {lot:known.lot,qty:taken});over-=taken;
        }
        cut
    }
    /// Keeps the lots someone holds of a kind and grade to what their pantry still holds
    /// of it, by the order [`World::lots_cut`] says. Every taking from a pantry ends here.
    pub(crate) fn trim_lots(&mut self,id:PlayerId,kind:ItemKindId,grade:u8) {
        if self.players[id.index()].larder.lots.is_empty() {return;}
        let cut=self.lots_cut(id,kind,grade,0);
        let lots=&mut self.players[id.index()].larder.lots;
        for gone in cut {
            let at=lots.binary_search_by_key(&gone.lot,|known|known.lot).expect("what is cut was held");
            lots[at].qty-=gone.qty;
        }
        lots.retain(|known|known.qty>0);
    }
    /// What `cut` took from `from`'s lots is `to`'s now, and is told where the pack tells of it.
    pub(crate) fn pass_lots(&mut self,from:PlayerId,to:PlayerId,cut:&[LotHeld],under:Option<CommitmentId>) {
        let location=self.players[to.index()].body.location;
        for &held in cut {
            self.hold_lot(to,held);
            if self.content.runtime.chronicle(ChronicleName::LotPassed).is_some() {self.record(Receipt::LotPassed {giver:from,recipient:to,transfer:(under),lot_and_quantity:lot_value(held.lot,held.qty)},location);}
        }
    }
    /// Someone ate, drank or used what `cut` took from the lots of whoever held it.
    pub(crate) fn note_lots_used(&mut self,id:PlayerId,cut:&[LotHeld]) {self.note_lots(ChronicleName::LotUsed,id,cut);}
    /// Someone sold a shop what `cut` took from their lots.
    pub(crate) fn note_lots_sold(&mut self,id:PlayerId,cut:&[LotHeld]) {self.note_lots(ChronicleName::LotSold,id,cut);}
    fn note_lots(&mut self,name:ChronicleName,id:PlayerId,cut:&[LotHeld]) {
        if self.content.runtime.chronicle(name).is_none() {return;}
        let location=self.players[id.index()].body.location;
        for held in cut {
            let lot_and_quantity=lot_value(held.lot,held.qty);
            let receipt=match name {ChronicleName::LotUsed=>Receipt::LotUsed {user:id,lot_and_quantity},ChronicleName::LotSold=>Receipt::LotSold {seller:id,lot_and_quantity},_=>unreachable!("lot disposition is use or sale")};
            self.record(receipt,location);
        }
    }
    pub(crate) fn validate_lots(&self)->Result<(),String> {self.validate_lots_with_len(self.chronicle.len())}
    pub(crate) fn validate_lots_with_len(&self,chronicle_len:usize)->Result<(),String> {
        if self.lots.iter().any(|lot|lot.kind.index()>=self.content.items.len()||!(1..=5).contains(&lot.grade)||lot.count==0||lot.origin.index()>=chronicle_len||lot.of.is_some_and(|of|of.index()>=self.lots.len())) {return Err("lots violated".into());}
        for player in &self.players {
            let lots=&player.larder.lots;
            if lots.len()>MAX_LOTS_HELD||lots.windows(2).any(|pair|pair[0].lot>=pair[1].lot)||lots.iter().any(|known|known.qty==0||known.lot.index()>=self.lots.len()) {return Err("lots held violated".into());}
            for held in &player.larder.pantry {
                let (_,followed)=self.held_and_followed(player.id,held.kind,held.grade);
                if followed>held.qty {return Err("lots held exceed the pantry".into());}
            }
            if lots.iter().any(|known|{let lot=&self.lots[known.lot.index()];!player.larder.pantry.iter().any(|held|(held.kind,held.grade)==(lot.kind,lot.grade))}) {return Err("a lot is held of nothing in the pantry".into());}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_content::ChronicleKindDef;
    use a2_base::SimTime;
    use crate::state::{CPhase, Commitment};
    use a2_protocol::Proposal;

    const KINDS:[&str;4]=["made","lot-passed","lot-used","lot-sold"];
    fn world()->World {
        let mut content=crate::tests::fixture();
        for name in KINDS {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        // Only a rare kind is followed, so the dish these lots are of is one.
        content.items[STEW.index()].rarity=a2_content::ItemRarity::Rare;
        content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.queue.clear();world.chronicle.clear();
        world
    }
    fn told(world:&World,name:&str)->Vec<(Vec<PlayerId>,(LotId,u16))> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).map(|event|(event.actors.clone(),lot_of_value(event.value))).collect()}
    const STEW:ItemKindId=ItemKindId(1);
    const TOWN:LocationId=LocationId(0);

    #[test]
    fn the_values_of_a_making_and_of_a_lot_read_back_what_was_written() {
        for (recipe,reach,main) in [(RecipeId(0),None,None),(RecipeId(65535),Some(1000),Some(5)),(RecipeId(7),Some(0),Some(1)),(RecipeId(300),Some(412),None)] {
            assert_eq!(made_of_value(made_value(recipe,reach,main)),(recipe,reach,main));
        }
        for (lot,qty) in [(LotId(0),1),(LotId((1<<LOT_BITS)-1),MAX_LOT_COUNT),(LotId(77),12)] {assert_eq!(lot_of_value(lot_value(lot,qty)),(lot,qty));}
    }

    #[test]
    fn a_lot_is_followed_from_its_maker_to_whoever_has_it_and_what_is_of_no_lot_goes_first() {
        let mut world=world();let (cook,guest)=(PlayerId(0),PlayerId(1));
        // Two servings a shop sold lie beside four of the cook's own.
        world.add_graded(cook,STEW,4,2, Some(crate::ledger::Source::Birth)).unwrap();
        let made=world.note_made(cook,None,TOWN,None,None,RecipeId(0),Figures {reach:Some(640),main:Some(3),of:None}).unwrap();
        world.add_graded(cook,STEW,4,4, Some(crate::ledger::Source::Birth)).unwrap();
        world.follow_lot(cook,STEW,4,4,made,None);
        assert_eq!((world.lots.len(),world.players[0].larder.lots.clone()),(1,vec![LotHeld {lot:LotId(0),qty:4}]));
        world.validate_invariants().unwrap();
        // The first two taken are the shop's, and nothing is told of them.
        assert!(world.lots_cut(cook,STEW,4,2).is_empty());
        world.take_graded(cook,STEW,4,2, Some(crate::ledger::Loss::Used)).unwrap();
        assert_eq!(world.players[0].larder.lots,[LotHeld {lot:LotId(0),qty:4}]);
        // The next is of the lot: whoever asks before the taking is told so.
        let cut=world.lots_cut(cook,STEW,4,1);
        assert_eq!(cut,[LotHeld {lot:LotId(0),qty:1}]);
        world.take_graded(cook,STEW,4,1, Some(crate::ledger::Loss::Used)).unwrap();world.note_lots_used(cook,&cut);
        assert_eq!(told(&world,"lot-used"),[(vec![cook],(LotId(0),1))]);
        // Two pass to a guest, who is then the one holding them.
        let cut=world.lots_cut(cook,STEW,4,2);
        let promise=CommitmentId(0);
        world.standing.commitments.push(Commitment {receipt:None,id:promise,created:SimTime::ZERO,created_by:cook,recipient:guest,
            proposal:Proposal::Meet {at:TOWN,window:a2_protocol::Window {start:SimTime::ZERO,end:SimTime(60)}},
            window:a2_protocol::Window {start:SimTime::ZERO,end:SimTime(60)},location:Some(TOWN),obligations:Vec::new(),phase:CPhase::Closed,via:None});
        world.take_graded(cook,STEW,4,2, Some(crate::ledger::Loss::Used)).unwrap();world.add_graded(guest,STEW,4,2, Some(crate::ledger::Source::Birth)).unwrap();world.pass_lots(cook,guest,&cut,Some(promise));
        assert_eq!((world.players[0].larder.lots.clone(),world.players[1].larder.lots.clone()),(vec![LotHeld {lot:LotId(0),qty:1}],vec![LotHeld {lot:LotId(0),qty:2}]));
        assert_eq!(told(&world,"lot-passed"),[(vec![cook,guest],(LotId(0),2))]);
        assert_eq!(world.chronicle.last().unwrap().commitment,Some(promise));
        // A taking nobody tells of still leaves no lot held of what is gone.
        world.take_graded(guest,STEW,4,2, Some(crate::ledger::Loss::Used)).unwrap();
        assert!(world.players[1].larder.lots.is_empty());
        let cut=world.lots_cut(cook,STEW,4,1);
        world.take_graded(cook,STEW,4,1, Some(crate::ledger::Loss::Used)).unwrap();world.note_lots_sold(cook,&cut);
        assert_eq!(told(&world,"lot-sold"),[(vec![cook],(LotId(0),1))]);
        assert!(world.players[0].larder.lots.is_empty());
        world.validate_invariants().unwrap();
        // The lot itself stays: what it was and what told of its making.
        assert_eq!(world.lots,crate::shared::Shared::from(vec![Lot {kind:STEW,grade:4,count:4,origin:made,of:None}]));
        assert_eq!(made_of_value(world.chronicle[made.index()].value),(RecipeId(0),Some(640),Some(3)));
    }

    #[test]
    fn the_oldest_lot_goes_first_and_a_lot_survives_a_snapshot() {
        let mut world=world();let cook=PlayerId(0);
        for _ in 0..2 {
            let made=world.note_made(cook,None,TOWN,None,None,RecipeId(0),Figures::default()).unwrap();
            world.add_graded(cook,STEW,5,3, Some(crate::ledger::Source::Birth)).unwrap();world.follow_lot(cook,STEW,5,3,made,None);
        }
        assert_eq!(world.lots_cut(cook,STEW,5,4),[LotHeld {lot:LotId(0),qty:3},LotHeld {lot:LotId(1),qty:1}]);
        world.take_graded(cook,STEW,5,4, Some(crate::ledger::Loss::Used)).unwrap();
        assert_eq!(world.players[0].larder.lots,[LotHeld {lot:LotId(1),qty:2}]);
        let content=(*world.content).clone();
        let restored=World::restore(&content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap();
        assert_eq!((restored.hash(),&restored.lots,&restored.players[0].larder.lots),(world.hash(),&world.lots,&world.players[0].larder.lots));
        // Lots held of more than the pantry holds are refused.
        world.players[0].larder.lots[0].qty=3;
        assert!(world.validate_invariants().unwrap_err().contains("lots"));
    }

    /// A town with a kitchen and a forge, a table laid in it, and a cook who knows how
    /// the house's chowder and a plain blade are made. Nobody decides anything.
    fn kitchen()->(World,crate::life::larder::fixture::Table,[RecipeId;2]) {
        use a2_content::{Made,SkillDef,Station};
        let mut content=crate::tests::fixture();
        let table=crate::life::larder::fixture::lay(&mut content);
        // Only a rare kind is followed, so the house's chowder is one.
        content.items[table.chowder.index()].rarity=a2_content::ItemRarity::Rare;
        crate::tests::workshop(&mut content,TOWN);
        for name in KINDS.into_iter().chain(["item-transferred","commitment-proposed","commitment-kept","fair-trade"]) {
            if !content.chronicle_kinds.iter().any(|kind|kind.name==name) {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        }
        for name in ["commitment-kept","fair-trade"] {if !content.rel_rules.iter().any(|rule|rule.name==name) {content.rel_rules.push(a2_content::RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});}}
        let cooking=SkillId(u16::try_from(content.skills.len()).unwrap());
        content.skills.push(SkillDef {id:cooking,name:"cooking".into()});
        let chowder=crate::tests::recipe(&mut content,cooking,Station::Kitchen,Made::Item(table.chowder));
        content.recipes[chowder.index()].servings=Some(4);content.recipes[chowder.index()].difficulty=300;
        let blade=crate::tests::recipe(&mut content,cooking,Station::Forge,Made::Item(ItemKindId(0)));
        content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.queue.clear();world.chronicle.clear();for player in &mut world.players {player.conditions.clear();player.larder.ate_today=false;}
        world.players[0].slots[1]=Some(cooking);world.players[0].proficiency.insert(cooking,a2_base::Permille::new(790));
        for recipe in [chowder,blade] {world.learn_recipe(PlayerId(0),recipe);}
        (world,table,[chowder,blade])
    }
    fn make(world:&mut World,id:PlayerId,recipe:RecipeId) {
        use a2_protocol::{Action,Turn};
        let report=world.apply(id,Turn {acts:Vec::new(),action:Action::Make {recipe,item:None,patient:None,commission:None}});
        assert_eq!(report.action_failure,None);
        let ends=world.players[id.index()].activity.as_ref().expect("the work began").ends;
        world.time=ends;world.complete_episode(id);world.queue.retain(|&(time,_),_|time>ends);
        world.validate_invariants().unwrap();
    }
    fn events<'a>(world:&'a World,name:&str)->Vec<&'a ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).collect()}

    #[test]
    fn a_dish_better_than_a_tavern_serves_is_told_at_its_making_followed_through_a_sale_and_told_when_it_is_eaten() {
        use a2_protocol::{Act,Action,Bundle,Good,Proposal,Turn,Window};
        let (mut world,table,[chowder,_])=kitchen();let (cook,guest)=(PlayerId(0),PlayerId(1));
        make(&mut world,cook,chowder);
        // 790 against a difficulty of 300 is three steps of 150 over: grade IV, above the house's III.
        let made=events(&world,"made");
        assert_eq!((made.len(),made[0].actors.clone(),made[0].location,made[0].item,made_of_value(made[0].value)),(1,vec![cook],TOWN,None,(chowder,Some(790),None)));
        let origin=made[0].id;
        assert_eq!(world.lots,crate::shared::Shared::from(vec![Lot {kind:table.chowder,grade:4,count:4,origin,of:None}]));
        assert_eq!(world.players[0].larder.lots,[LotHeld {lot:LotId(0),qty:4}]);
        // Two servings are sold, and the sale says which agreement it was by.
        let window=Window {start:world.time,end:a2_base::SimTime(world.time.0+60)};
        world.propose(cook,guest,Proposal::Exchange {give:Bundle {goods:vec![Good::Graded {kind:table.chowder,grade:4,qty:2}]},want:Bundle {goods:vec![Good::Col {amount:30}]},at:TOWN,window},None).unwrap();
        let message=world.standing.messages.last().unwrap().id;
        world.reply(guest,message,true).unwrap();world.settle_commitments(cook);
        let passed=events(&world,"lot-passed");
        assert_eq!((passed.len(),passed[0].actors.clone(),lot_of_value(passed[0].value),passed[0].commitment),(1,vec![cook,guest],(LotId(0),2),Some(world.standing.commitments.get(0).expect("commitment ID is valid").id)));
        assert_eq!((world.players[0].larder.lots.clone(),world.players[1].larder.lots.clone()),(vec![LotHeld {lot:LotId(0),qty:2}],vec![LotHeld {lot:LotId(0),qty:2}]));
        world.validate_invariants().unwrap();
        // The guest eats one: that it was of the cook's making is told, and one is left them.
        world.players[1].activity=None;
        let report=world.apply(guest,Turn {acts:vec![Act::Consume {kind:table.chowder,grade:4}],action:Action::Wait {minutes:30}});
        assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
        let used=events(&world,"lot-used");
        assert_eq!((used.len(),used[0].actors.clone(),lot_of_value(used[0].value)),(1,vec![guest],(LotId(0),1)));
        assert_eq!(world.players[1].larder.lots,[LotHeld {lot:LotId(0),qty:1}]);
        // A plain dish of the same kind from a shop is nobody's story.
        world.add_graded(guest,table.chowder,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        world.players[1].activity=None;
        world.apply(guest,Turn {acts:vec![Act::Consume {kind:table.chowder,grade:2}],action:Action::Wait {minutes:30}});
        assert_eq!(events(&world,"lot-used").len(),1);
        let mut told=String::from("{lot}|{made}");lot_words(&world,events(&world,"lot-used")[0],&mut told);
        assert!(told.starts_with(&format!("1 of {}'s ",world.content.names[world.players[0].name.index()])),"{told}");
    }

    #[test]
    fn a_thing_made_is_told_with_what_its_grade_came_of_and_a_change_of_hands_says_who_it_left_and_where_it_went() {
        use crate::state::ItemOwner;
        use crate::world::{TRANSFER_DESTROYED,TRANSFER_LEFT_LYING,TRANSFER_TO_SOMEONE};
        let (mut world,_,[_,blade])=kitchen();let (maker,other)=(PlayerId(0),PlayerId(1));
        world.add_graded(maker,ItemKindId(1),5,1, Some(crate::ledger::Source::Birth)).unwrap();
        make(&mut world,maker,blade);
        let made=events(&world,"made");
        let item=made[0].item.expect("a thing that is one of a kind is named by its making");
        assert_eq!((made.len(),made_of_value(made[0].value),world.items[item.index()].maker,world.items[item.index()].grade),(1,(blade,Some(790),None),Some(maker),5));
        assert!(world.lots.is_empty(),"a thing is followed as itself");
        world.transfer_item(item,ItemOwner::Player(other));
        world.transfer_item(item,ItemOwner::Location(TOWN));
        world.transfer_item(item,ItemOwner::Player(maker));
        world.transfer_item(item,ItemOwner::Destroyed);
        let moved:Vec<_>=events(&world,"item-transferred").into_iter().map(|event|(event.actors.clone(),event.value)).collect();
        assert_eq!(moved,[(vec![other,maker],TRANSFER_TO_SOMEONE),(vec![other],TRANSFER_LEFT_LYING),(vec![maker],TRANSFER_TO_SOMEONE),(vec![maker],TRANSFER_DESTROYED)]);
    }

    #[test]
    fn a_pack_that_tells_of_no_makings_follows_none() {
        let mut world=World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7);
        assert_eq!(world.note_made(PlayerId(0),None,TOWN,None,None,RecipeId(0),Figures::default()),None);
        assert!(world.chronicle.iter().all(|event|world.content.chronicle_kinds[event.kind.index()].name!="made"));
    }
}

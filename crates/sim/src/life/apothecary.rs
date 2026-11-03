//! The apothecary: what a person carries and is not wearing, the part of it a fight can
//! reach, and what a remedy does to whoever uses one.
//!
//! The pack is not a place things are put. It is one limit on everything a person holds
//! that is not worn: the stacks, what is carried at a grade, bulk, made parts and every
//! spare thing of its own, each counted in places as a home's store counts them. A pack
//! that is full takes nothing more up; it is never emptied for anyone, so what comes
//! back to its owner or is made by their own hands may leave it over-full.
use crate::tuning_trace::SkillLearningSource;

use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::fixed::mul_div;
use a2_base::Stock;
use a2_battle::ids::ItemRef;
use a2_battle::{Carryover, LifeState};
use a2_content::making::PLAIN;
use a2_content::runtime::{ChronicleName, FactName, SkillName};
use a2_content::stats::Stat;
use a2_content::{Content, ItemKind, RemedyKind, MAX_BELT, REMEDY_KINDS};
use a2_protocol::{BeltPlace, Failure, Good, Graded, PackStatus};
use serde::{Deserialize, Serialize};
use crate::state::{Belief, FactKey, Player, Source};
use crate::World;
pub use a2_model::reckon::{remedy_quality};

/// What a person's use of the shelf has come to, counted for the telling and never read
/// by any rule. `used` and `used_out` are the things used in fights and outside them,
/// by kind; `packed` how many of those used in fights came off a belt hung for that
/// trip before it began; `treated` the wounds bound and poisons ended in fights. `made`
/// and `bought` are remedies and tools by where they came from. `left` is what was left
/// where it fell or on a shelf for want of a place, `stowed` the times something was put
/// by at home, and `full_trips` the returns to a safe place with a pack that would hold
/// nothing more. `ran_out` and `saved` are the fights lost with the last of a remedy
/// gone and those lived through because of one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Shelf { pub used:[u16;REMEDY_KINDS], pub used_out:[u16;REMEDY_KINDS], pub packed:u16, pub treated:u16, pub made:u16, pub bought:u16, pub left:u16, pub stowed:u16, pub full_trips:u16, pub ran_out:u16, pub saved:u16,
    /// What tending other people has come to: the things set right on someone else in
    /// fights and outside them, the strength given back to others in fights, and the
    /// companions kept alive in them by someone who had made it their business.
    pub aided:u16, pub aided_out:u16, pub restored:u32, pub lives:u16 }

/// `belt` is what hangs where a fight can reach it, in the order it was hung: a kind of
/// item and a grade, no two the same kind of remedy. A place whose thing has since gone
/// reaches nothing. `trips` are
/// the times the person has left a safe place, and `packed_for` the trip the belt was
/// last hung for in one; a belt changed on the road is nobody's packing.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Apothecary { pub belt:Vec<(ItemKindId,u8)>, pub trips:u16, pub packed_for:u16, pub shelf:Shelf }
impl Apothecary {
    pub(crate) fn backing(&self)->u64 {
        let Apothecary {belt,trips:_,packed_for:_,shelf:_}=self;
        crate::memory::vec_backing(belt)
    }
}

/// The places a person's pack has: what anyone's has, more or fewer by their carry. A
/// pack that says nothing of packs bounds nobody.
pub fn pack_places(content:&Content,player:&Player)->u32 {
    let rules=&content.apothecary;
    if rules.pack_places==0 {return u32::MAX;}
    let places=i64::from(rules.pack_places)+i64::from(crate::conditions::player_stat(content,player,Stat::Carry,0))*i64::from(rules.pack_per_carry);
    u32::try_from(places.max(1)).expect("a pack fits")
}
/// The things of their own a person holds and is not wearing: everything but the weapon
/// in hand, the armor on their back and a made limb in place of a lost one.
fn spare_things(player:&Player)->u32 {
    let worn=|item:&ItemId|player.weapon==Some(*item)||player.armor.contains(*item)||player.fighting.injuries.iter().any(|injury|injury.prosthetic==Some(*item));
    u32::try_from(player.unique_items.iter().filter(|item|!worn(item)).count()).expect("things fit")
}
/// The places taken in a person's pack by everything they carry and do not wear.
pub fn pack_used(content:&Content,player:&Player)->u32 {
    let places=&content.household.places;
    spare_things(player)
        +player.inventory.iter().map(|(kind,qty)|content.item_places(*kind,u32::from(*qty))).sum::<u32>()
        +player.larder.pantry.iter().map(|held|content.item_places(held.kind,u32::from(held.qty))).sum::<u32>()
        +player.making.stocks.iter().map(|held|places.bulk(*held)).sum::<u32>()
        +player.making.parts.iter().map(|held|places.made(*held)).sum::<u32>()
}
/// `pack_used` of the person with nothing in their pack but the things they do not wear:
/// stacks, pantry and making stores empty, as if they had been set down.
pub fn things_used(content:&Content,player:&Player)->u32 {
    let (places,empty)=(&content.household.places,crate::life::Making::default());
    spare_things(player)+empty.stocks.iter().map(|held|places.bulk(*held)).sum::<u32>()+empty.parts.iter().map(|held|places.made(*held)).sum::<u32>()
        +crate::life::Larder::default().pantry.iter().map(|held|content.item_places(held.kind,u32::from(held.qty))).sum::<u32>()
}
pub fn pack_free(content:&Content,player:&Player)->u32 {pack_places(content,player).saturating_sub(pack_used(content,player))}
/// The places a good would add to what a person carries: nothing where it goes in
/// beside what they already have of it in a place not yet full.
pub fn places_added(content:&Content,player:&Player,good:&Good)->u32 {
    let places=&content.household.places;
    let more=|kind:ItemKindId,held:u32,qty:u32|content.item_places(kind,held+qty)-content.item_places(kind,held);
    match good {
        Good::Item {..}=>1,
        Good::Items {kind,qty}=>more(*kind,u32::from(player.inventory.get(kind).copied().unwrap_or(0)),u32::from(*qty)),
        Good::Graded {kind,grade,qty}=>more(*kind,player.larder.pantry.iter().find(|held|(held.kind,held.grade)==(*kind,*grade)).map_or(0,|held|u32::from(held.qty)),u32::from(*qty)),
        Good::Stock {stock,amount}=>{let held=player.making.stocks[stock.index()];places.bulk(held.saturating_add(*amount))-places.bulk(held)},
        Good::Parts {part,qty}=>{let held=player.making.parts[part.index()];places.made(held.saturating_add(*qty))-places.made(held)},
        Good::Col {..}|Good::Fact {..}=>0,
    }
}
/// Whether a person's pack has room for a good as it stands.
pub fn fits(content:&Content,player:&Player,good:&Good)->bool {
    content.apothecary.pack_places==0||places_added(content,player,good)<=pack_free(content,player)
}
/// Whether a person's pack has room for all of these goods at once.
pub fn fits_all<'a>(content:&Content,player:&Player,goods:impl IntoIterator<Item=&'a Good>)->bool {
    content.apothecary.pack_places==0||goods.into_iter().map(|good|places_added(content,player,good)).sum::<u32>()<=pack_free(content,player)
}
/// The units of a stock a person's pack still has room for: what is left of the place
/// their holding of it has begun, and a place's worth for every place still free.
pub fn bulk_room(content:&Content,player:&Player,stock:Stock)->u32 {
    if content.apothecary.pack_places==0 {return u32::MAX;}
    let per=u32::from(content.household.places.stock);
    if per==0 {return u32::MAX;}
    let held=u32::from(player.making.stocks[stock.index()]);
    (held.div_ceil(per)*per-held).saturating_add(pack_free(content,player).saturating_mul(per))
}
/// What the battle pack says of each world monster: whether anything it does in a fight
/// can leave poison on whoever it is done to.
pub(crate) fn poisoners(content:&Content,battle:&a2_battle::BattlePack,monsters:&[Option<a2_battle::SpeciesId>])->Vec<bool> {
    use a2_battle::pack::{Effect, EquipKind};
    let Some(poison)=battle.tags.iter().position(|tag|tag=="poison") else {return vec![false;content.monsters.len()];};
    fn puts_on(battle:&a2_battle::BattlePack,effects:&[Effect],poison:usize,depth:u8)->bool {
        effects.iter().any(|effect|match effect {
            Effect::ApplyStatus {status,..}=>battle.statuses[status.index()].tags.iter().any(|tag|tag.index()==poison),
            Effect::Damage(spec)=>puts_on(battle,&spec.on_hit,poison,depth),
            Effect::If {then,otherwise,..}=>puts_on(battle,then,poison,depth)||puts_on(battle,otherwise,poison,depth),
            Effect::Repeat {effects,..}=>puts_on(battle,effects,poison,depth),
            Effect::Trigger {ability} if depth<4=>puts_on(battle,&battle.abilities[ability.index()].effects,poison,depth+1),
            _=>false,
        })
    }
    monsters.iter().map(|species|species.is_some_and(|species|{
        let def=&battle.species[species.index()];
        let from_gear=def.equipment.iter().chain(&def.loadout).filter_map(|equipment|match &battle.equipment[equipment.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.family),EquipKind::Armor(_)=>None}).flat_map(|family|battle.families[family.index()].abilities.iter().copied());
        def.abilities.iter().copied().chain(from_gear).any(|ability|puts_on(battle,&battle.abilities[ability.index()].effects,poison,0))
    })).collect()
}

/// How one person came out of a fight, as the telling of what they used in it asks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Ending {pub fled:bool,pub won:bool,pub foes:u16}

impl World {
    pub fn pack_places(&self,id:PlayerId)->u32 {pack_places(&self.content,&self.players[id.index()])}
    pub fn pack_used(&self,id:PlayerId)->u32 {pack_used(&self.content,&self.players[id.index()])}
    /// Puts graded things with what someone carries if their pack has room for them.
    pub fn gain_graded(&mut self,id:PlayerId,kind:ItemKindId,grade:u8,qty:u16,source:Option<crate::ledger::Source>)->Result<(),Failure> {
        if !fits(&self.content,&self.players[id.index()],&Good::Graded {kind,grade,qty}) {return Err(Failure::NoRoom);}
        self.add_graded(id,kind,grade,qty, source)
    }
    /// Counts something left where it lay for want of a place, and tells of it when it
    /// was a thing worth telling of: a key.
    pub(crate) fn left_behind(&mut self,id:PlayerId,location:LocationId,kind:ItemKindId) {
        let shelf=&mut self.players[id.index()].apothecary.shelf;
        shelf.left=shelf.left.saturating_add(1);
        if self.content.items[kind.index()].kind==ItemKind::Key&&self.content.runtime.chronicle(ChronicleName::LeftBehind).is_some() {self.record(Receipt::LeftBehind {finder:id,left_kind:kind},location);}
    }
    /// How many of a belt place's thing a fight can reach: what is held of it, as far as one place goes.
    fn belt_reach(&self,player:&Player,kind:ItemKindId,grade:u8)->u16 {
        let held=player.larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
        // A kit of several dressings is one thing in a place, and what is left in it is what can be reached.
        let each=u32::from(self.content.medicine.uses(kind));
        if each>1 {return u16::try_from(self.uses_held(player,kind,grade).min(each)).expect("a kit's dressings fit");}
        // A pack that says nothing of places puts no bound on a belt's either.
        match self.content.per_place(kind) {0=>held,per=>held.min(per)}
    }
    /// What a person takes into a fight: each place of their belt as the battle item it
    /// is, how many of it can be reached, and how good it is.
    pub(crate) fn belt_carried(&self,id:PlayerId)->(Vec<(ItemRef,u16)>,Vec<(ItemRef,i32)>) {
        let player=&self.players[id.index()];
        let (mut carried,mut qualities)=(Vec::new(),Vec::new());
        for &(kind,grade) in &player.apothecary.belt {
            let Some(item)=self.links.consumables[kind.index()] else {continue;};
            let count=self.belt_reach(player,kind,grade);
            if count==0 {continue;}
            carried.push((item,count));
            let quality=i32::try_from(remedy_quality(&self.content,kind,grade)).expect("quality fits");
            if quality!=1000 {qualities.push((item,quality));}
        }
        (carried,qualities)
    }
    /// Hangs things on the belt in place of what hung there. Each is a remedy or a field
    /// tool the actor carries at that grade and that a fight has a use for, and no two are
    /// the same kind of thing. Hung in a safe place, it is their packing for the next trip.
    pub(crate) fn hang_belt(&mut self,id:PlayerId,places:&[BeltPlace])->Result<(),Failure> {
        let rules=&self.content.apothecary;
        if rules.belt_places==0 {return Err(Failure::NotAllowedHere);}
        if places.len()>usize::from(rules.belt_places).min(MAX_BELT) {return Err(Failure::NoRoom);}
        let player=&self.players[id.index()];
        let mut kinds=Vec::with_capacity(places.len());
        for place in places {
            let kind=self.content.items.get(place.kind.index()).and_then(|item|self.content.remedy_kind(item.id)).filter(|kind|kind.fought_with()).ok_or(Failure::InvalidParams)?;
            if kinds.contains(&kind) {return Err(Failure::InvalidParams);}
            if !player.larder.pantry.iter().any(|held|(held.kind,held.grade)==(place.kind,place.grade)) {return Err(Failure::MissingItems);}
            kinds.push(kind);
        }
        let safe=self.content.locations[player.body.location.index()].safe;
        let packed_for=if safe {player.apothecary.trips.checked_add(1).expect("trip identity exhausted")} else {player.apothecary.packed_for};
        let held=&mut self.players[id.index()].apothecary;
        held.belt=places.iter().map(|place|(place.kind,place.grade)).collect();
        held.packed_for=packed_for;
        Ok(())
    }
    /// How practised someone is at tending people: nothing unless the skill is in a slot,
    /// then one, and one more for each step of their proficiency, to five.
    pub fn aid_level(&self,id:PlayerId)->u8 {
        let rules=&self.content.apothecary;
        if rules.aid_step==0||!self.has_skill(id,SkillName::FirstAid) {return 0;}
        u8::try_from((1+u32::from(self.skill(id,SkillName::FirstAid))/u32::from(rules.aid_step)).min(5)).expect("at most five")
    }
    /// The minute a wound set now by `healer` will have mended: its authored days, and
    /// sooner for each level of the hand that set it.
    pub(crate) fn set_until(&self,healer:PlayerId,days:u32)->a2_base::SimTime {
        let sooner=1000+i64::from(self.aid_level(healer))*i64::from(self.content.apothecary.aid_mends);
        self.time.plus_minutes(u32::try_from(mul_div(i64::from(days)*1440,1000,sooner)).expect("no longer than its days"))
    }
    /// Counts what someone did for others in a fight, which is practice at it, and what
    /// it gave them back.
    pub(crate) fn count_aid(&mut self,id:PlayerId,share:&a2_battle::Contribution) {
        if share.tended==0&&share.mended<=0 {return;}
        let shelf=&mut self.players[id.index()].apothecary.shelf;
        shelf.aided=shelf.aided.saturating_add(share.tended);
        shelf.restored=shelf.restored.saturating_add(u32::try_from(share.mended.max(0)).expect("not negative"));
        let gain=self.content.apothecary.aid_gain.saturating_mul(share.tended);
        self.grow_skill(id,SkillName::FirstAid,gain,SkillLearningSource::CombatAid,None);
    }
    /// Someone who has made tending people their business kept a fallen companion alive.
    pub(crate) fn medic_saved(&mut self,medic:PlayerId,saved:PlayerId,location:LocationId) {
        if self.aid_level(medic)==0 {return;}
        let shelf=&mut self.players[medic.index()].apothecary.shelf;
        shelf.lives=shelf.lives.saturating_add(1);
        if self.content.runtime.chronicle(ChronicleName::MedicSaved).is_some() {self.record(Receipt::MedicSaved {medic,patient:saved},location);}
    }
    /// Uses one remedy outside a fight, on the actor or on someone standing where they
    /// are. What is only for a fight is refused, and so is a poultice with nothing to set:
    /// nothing is spent on what it does not treat. On someone else, a practised hand
    /// makes it do more.
    pub(crate) fn use_remedy(&mut self,by:PlayerId,kind:ItemKindId,grade:u8,on:Option<PlayerId>)->Result<(),Failure> {
        let id=on.unwrap_or(by);
        if id!=by {
            let other=self.players.get(id.index()).ok_or(Failure::TargetUnavailable)?;
            if !other.is_alive()||other.body.location!=self.players[by.index()].body.location {return Err(Failure::TargetUnavailable);}
        }
        let content=std::sync::Arc::clone(&self.content);
        let remedy=content.items.get(kind.index()).and_then(|item|content.remedy(item.id)).ok_or(Failure::InvalidParams)?;
        let poultice=remedy.kind==RemedyKind::Poultice;
        // A poultice draws an infection that has only begun, and sets a wound nobody has: it is not spent on someone with neither.
        let draws=poultice&&self.infection_stage(&self.players[id.index()]).is_some_and(|stage|stage<usize::from(content.medicine.poultice_cures));
        let sets=poultice&&self.players[id.index()].fighting.injuries.iter().any(|injury|injury.untended(&self.battle));
        if remedy.heals==0&&remedy.eases==0&&remedy.condition.is_none()&&!poultice {return Err(Failure::NotAllowedHere);}
        if poultice&&!sets&&!draws {return Err(Failure::InvalidParams);}
        let cut=self.lots_cut(by,kind,grade,1);
        let tuning_before=self.tuning_benefit_before(id);
        self.take_graded(by,kind,grade,1, Some(crate::ledger::Loss::Used))?;
        self.tallies.note(crate::instrumentation::Stage::ItemsUsed,None,Ok(()));
        self.note_lots_used(id,&cut);
        self.clear_belt(by);
        let care=if id==by {1000}else{1000+i64::from(self.aid_level(by))*i64::from(content.apothecary.aid_care)};
        let quality=mul_div(remedy_quality(&content,kind,grade),care,1000);
        let sick=content.apothecary.draught_sick.filter(|_|remedy.kind.sickens());
        let dulled=sick.is_some_and(|sick|self.players[id.index()].conditions.iter().any(|held|held.kind==sick));
        let share=if dulled {i64::from(content.apothecary.sick_share)}else{1000};
        let scaled=|amount:u16|u32::try_from(mul_div(mul_div(i64::from(amount),quality,1000),share,1000)).expect("a remedy's good fits");
        let before=self.players[id.index()].body.hp;
        let player=&mut self.players[id.index()];
        player.body.hp=player.body.hp.saturating_add(scaled(remedy.heals)).min(player.body.hp_max);
        self.ease_nerve_from(id,u16::try_from(scaled(remedy.eases)).unwrap_or(u16::MAX),self.cause_named("remedy"));
        if sets {
            let at=self.players[id.index()].fighting.injuries.iter().position(|injury|injury.untended(&self.battle)).expect("checked above");
            let days=u32::from(self.battle.wounds[usize::from(self.players[id.index()].fighting.injuries[at].wound.expect("an untended wound is a wound"))].heal_days);
            let set=self.set_until(by,days);
            let known=&mut self.players[id.index()].fighting.injuries[at];
            known.treated=true;known.mends=Some(known.mends.map_or(set,|mends|mends.min(set)));
        }
        if draws {self.poultice_draws(by,id);}
        if let Some(condition)=remedy.condition {self.apply_condition(id,condition,grade);}
        if let Some(sick)=sick {self.apply_condition(id,sick,1);}
        if remedy.kind==RemedyKind::SleepingDraught && let Some(habit)=content.apothecary.sleep_habit {self.use_habit(id,habit);}
        self.awaken_after_vitality_recovery(id,before);
        let shelf=&mut self.players[by.index()].apothecary.shelf;
        shelf.used_out[remedy.kind.index()]=shelf.used_out[remedy.kind.index()].saturating_add(1);
        if id!=by {shelf.aided_out=shelf.aided_out.saturating_add(1);}
        // Tending anyone, oneself included, is practice for whoever has given it a slot.
        if !matches!(remedy.kind,RemedyKind::QuickDraught|RemedyKind::SlowDraught|RemedyKind::SleepingDraught|RemedyKind::NerveDraught) {self.grow_skill(by,SkillName::FirstAid,content.apothecary.aid_gain,SkillLearningSource::Remedy,Some(0));}
        self.tuning_remedy_aid(by,id,tuning_before.as_ref(),sets||draws,remedy.condition);
        self.tuning_consumed(id,kind,grade,&cut,tuning_before);
        Ok(())
    }
    /// Buys a remedy or a field tool from a shop into what the buyer carries, plain as a
    /// shop's are. `None` for anything else.
    pub(crate) fn buy_remedy(&mut self,id:PlayerId,vendor:VendorId,item:ItemKindId,qty:u16)->Option<Result<(),Failure>> {
        if self.content.items.get(item.index())?.kind!=ItemKind::Consumable {return None;}
        Some(self.buy_shelf(id,vendor,item,qty))
    }
    fn buy_shelf(&mut self,id:PlayerId,vendor:VendorId,item:ItemKindId,qty:u16)->Result<(),Failure> {
        if qty==0 {return Err(Failure::InvalidParams);}
        let location=self.players[id.index()].body.location;
        let shop=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;
        if shop.location!=location {return Err(Failure::NotAtLocation);}
        let price=shop.stock.iter().find(|stock|stock.item==item).ok_or(Failure::MissingItems)?.price;
        let cost=self.vendor_charge(id,u32::from(price)).checked_mul(u32::from(qty)).filter(|cost|*cost<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        if self.players[id.index()].wallet<cost {return Err(Failure::InsufficientCol);}
        if let Err(failure)=self.gain_graded(id,item,PLAIN,qty, Some(crate::ledger::Source::Bought)) {
            if failure==Failure::NoRoom {let shelf=&mut self.players[id.index()].apothecary.shelf;shelf.left=shelf.left.saturating_add(1);}
            return Err(failure);
        }
        let player=&mut self.players[id.index()];
        player.wallet-=cost;
        player.apothecary.shelf.bought=player.apothecary.shelf.bought.saturating_add(qty);
        self.money_sinks+=u64::from(cost);self.ledger.money_sink(crate::ledger::MoneySink::Remedies,u64::from(cost));self.ledger.item_bought(item,u64::from(cost));
        self.record(Receipt::Buy {buyer:id,purchase:None,price:i32::try_from(cost).expect("price fits")},location);
        Ok(())
    }
    /// Counts remedies and field tools that came off someone's own still, loom or forge.
    pub(crate) fn count_remedies_made(&mut self,id:PlayerId,kind:ItemKindId,qty:u16) {
        if self.content.remedy(kind).is_none() {return;}
        let shelf=&mut self.players[id.index()].apothecary.shelf;
        shelf.made=shelf.made.saturating_add(qty);
    }
    /// A fight is over. What `id` used in it is gone from what they carry and counted,
    /// and what it did for them is told where it is worth telling: a life kept, a fight
    /// turned, the last of something gone when it was wanted.
    pub(crate) fn settle_belt(&mut self,id:PlayerId,location:LocationId,carry:&Carryover,ending:Ending) {
        let content=std::sync::Arc::clone(&self.content);
        let mut used:Vec<(ItemKindId,RemedyKind,bool)>=Vec::new();
        for &(item,spent) in &carry.consumed {
            let kind=ItemKindId(u16::try_from(self.links.consumables.iter().position(|known|*known==Some(item)).expect("what was used was carried in")).expect("item kinds fit"));
            let grade=self.players[id.index()].apothecary.belt.iter().find(|place|place.0==kind).expect("what was used hung on the belt").1;
            let reached=self.belt_reach(&self.players[id.index()],kind,grade);
            let cut=self.lots_cut(id,kind,grade,spent);
            let before=self.players[id.index()].larder.pantry.iter().filter(|held|held.kind==kind&&held.grade==grade).map(|held|u64::from(held.qty)).sum::<u64>();
            let Some(remedy)=content.remedy_kind(kind) else {continue;};
            // Ammunition is partly recovered after a won fight: half the spent shafts and stones are found again.
            let spend = if matches!(remedy, RemedyKind::Arrow | RemedyKind::SlingStone) && ending.won && carry.alive && !ending.fled {
                spent.saturating_sub(spent / 2)
            } else { spent };
            self.spend_use(id,kind,grade,spend).expect("what was used was held");
            let after=self.players[id.index()].larder.pantry.iter().filter(|held|held.kind==kind&&held.grade==grade).map(|held|u64::from(held.qty)).sum::<u64>();
            self.tallies.note_amount(crate::instrumentation::Stage::ItemsUsed,None,Ok(()),before.checked_sub(after).expect("using a remedy cannot add one"));
            self.note_lots_used(id,&cut);
            self.clear_belt(id);
            let player=&mut self.players[id.index()];
            player.episode_remedies=player.episode_remedies.checked_add(spent).expect("episode remedies fit");
            let held=&mut player.apothecary;
            held.shelf.used[remedy.index()]=held.shelf.used[remedy.index()].saturating_add(spent);
            if held.packed_for==held.trips&&held.trips>0 {held.shelf.packed=held.shelf.packed.saturating_add(spent);}
            // The engine lets a bandage on only what bleeds and an antidote down only the poisoned.
            if matches!(remedy,RemedyKind::Bandage|RemedyKind::Medkit|RemedyKind::Antidote) {held.shelf.treated=held.shelf.treated.saturating_add(spent);}
            used.push((kind,remedy,spent>=reached));
        }
        if used.is_empty() {return;}
        // A draught drunk in a fight is still in the belly when the fight is over, if it was then.
        if carry.alive && let Some(sick)=content.apothecary.draught_sick && let Some(status)=self.links.conditions[sick.index()] && carry.statuses.contains(&status) && used.iter().any(|(_,remedy,_)|remedy.sickens()) {
            self.apply_condition(id,sick,1);
        }
        let told=|name:ChronicleName|content.runtime.chronicle(name).is_some();
        let share=mul_div(i64::from(carry.vitality.max(0)),1000,i64::from(carry.vitality_max.max(1)));
        let mends=|remedy:RemedyKind|matches!(remedy,RemedyKind::Antidote|RemedyKind::Bandage|RemedyKind::Medkit|RemedyKind::QuickDraught|RemedyKind::SlowDraught);
        let lost=!carry.alive||ending.fled;
        if carry.alive&&!ending.fled&&share<i64::from(content.apothecary.saved_below)
            && let Some(&(kind,..))=used.iter().filter(|(_,remedy,_)|mends(*remedy)).min_by_key(|(kind,remedy,_)|(remedy.index()!=RemedyKind::Antidote.index(),remedy.index()!=RemedyKind::Bandage.index(),*kind)) {
            let shelf=&mut self.players[id.index()].apothecary.shelf;shelf.saved=shelf.saved.saturating_add(1);
            if told(ChronicleName::RemedySaved) {self.record(Receipt::RemedySaved {user:id,remedy_kind:kind},location);}
        } else if lost && let Some(&(kind,..))=used.iter().find(|(_,remedy,last)|*last&&mends(*remedy)) {
            let shelf=&mut self.players[id.index()].apothecary.shelf;shelf.ran_out=shelf.ran_out.saturating_add(1);
            if told(ChronicleName::RemedyRanOut) {self.record(Receipt::RemedyRanOut {user:id,remedy_kind:kind},location);}
        }
        // Smoke turned it if they escaped under it. Other thrown or coated tools
        // earn credit after a win against enough foes or with little vitality left.
        let turned=used.iter().find(|(_,remedy,_)|match remedy {
            RemedyKind::SmokePot=>carry.alive&&carry.status==LifeState::Fled,
            RemedyKind::Net|RemedyKind::FireFlask|RemedyKind::VenomPhial=>ending.won&&carry.alive&&(share<i64::from(content.world_physics.tool_turn_vitality_below)||ending.foes>=content.world_physics.tool_turn_min_foes),
            _=>false,
        });
        if let Some(&(kind,..))=turned&&told(ChronicleName::ToolTurnedFight) {self.record(Receipt::ToolTurnedFight {user:id,tool_kind:kind},location);}
    }
    /// Whoever of `party` lived through a fight with something that poisons knows now
    /// that the place holds such a thing.
    pub(crate) fn learn_venom(&mut self,party:&[PlayerId],location:LocationId,monster:MonsterId) {
        if !self.links.poisoners.get(monster.index()).copied().unwrap_or(false) {return;}
        let Some(kind)=self.content.runtime.fact(FactName::ZoneVenom) else {return;};
        for &id in party {
            if !self.players[id.index()].is_alive() {continue;}
            self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(location.0),b:0},value:1,confidence:a2_base::Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
        }
    }
    /// Whether anything met in a place poisons: the truth the word about it is held to.
    pub(crate) fn venom_truth(&self,location:u32)->Option<i32> {
        let place=self.content.locations.get(usize::try_from(location).ok()?)?;
        let table=place.encounter_table?;
        Some(i32::from(self.content.encounter_tables[table.index()].groups.iter().any(|group|self.links.poisoners.get(group.monster.index()).copied().unwrap_or(false))))
    }
    /// Someone has set out from a safe place for one that is not. Trip identities
    /// cannot wrap: a reused identity could credit an old belt to the new trip.
    pub(crate) fn departed(&mut self,id:PlayerId) {
        let held=&mut self.players[id.index()].apothecary;
        held.trips=held.trips.checked_add(1).expect("trip identity exhausted");
    }
    /// Pack capacity warnings carry only the carrier and place, with no attempted-item payload.
    pub(crate) fn record_pack_full(&mut self,id:PlayerId,location:LocationId)->EventId {
        self.record(Receipt::PackFull {carrier:id},location)
    }
    /// Someone has come back to a safe place. A pack that would hold nothing more is the
    /// end of a trip, counted each time and told the first.
    pub(crate) fn returned(&mut self,id:PlayerId,from:LocationId) {
        if self.content.apothecary.pack_places==0||pack_free(&self.content,&self.players[id.index()])>0 {return;}
        let shelf=&mut self.players[id.index()].apothecary.shelf;
        shelf.full_trips=shelf.full_trips.saturating_add(1);
        if shelf.full_trips==1&&self.content.runtime.chronicle(ChronicleName::PackFull).is_some() {self.record_pack_full(id,from);}
    }
    /// Everyone arrives with the population's kit, and with what of it a fight has a use
    /// for already on the belt.
    pub(crate) fn spawn_apothecary(&mut self,player:PlayerId) {
        let content=std::sync::Arc::clone(&self.content);
        for &(kind,count) in &content.population.kit {
            self.add_graded(player,kind,PLAIN,count, Some(crate::ledger::Source::Birth)).expect("a kit fits someone who carries nothing else");
            let belt=&mut self.players[player.index()].apothecary.belt;
            let fought=content.remedy_kind(kind).filter(|remedy|remedy.fought_with());
            if let Some(remedy)=fought&&belt.len()<usize::from(content.apothecary.belt_places).min(MAX_BELT)&&!belt.iter().any(|place|content.remedy_kind(place.0)==Some(remedy)) {belt.push((kind,PLAIN));}
        }
    }
    /// Takes down every belt place whose thing is all gone. A place may name something
    /// sold or put by since it was hung; it reaches nothing until this or the next hanging.
    fn clear_belt(&mut self,id:PlayerId) {
        let player=&mut self.players[id.index()];
        let pantry=&player.larder.pantry;
        player.apothecary.belt.retain(|place|pantry.iter().any(|held|(held.kind,held.grade)==*place));
    }
    pub(crate) fn observe_pack(&self,player:&Player)->PackStatus {
        let clamp=|places:u32|u16::try_from(places).unwrap_or(u16::MAX);
        PackStatus {places:clamp(pack_places(&self.content,player)),used:clamp(pack_used(&self.content,player)),belt_places:self.content.apothecary.belt_places,
            belt:player.apothecary.belt.iter().map(|&(kind,grade)|Graded {kind,grade,qty:self.belt_reach(player,kind,grade)}).collect(),
            packed:player.apothecary.packed_for==player.apothecary.trips.checked_add(1).expect("trip identity exhausted"),
            style:self.fighting_style(player.id).map(|style|u16::try_from(style).expect("styles fit"))}
    }
    pub(crate) fn validate_apothecary(&self)->Result<(),String> {
        for player in &self.players {
            let belt=&player.apothecary.belt;
            if belt.len()>MAX_BELT||(self.content.apothecary.belt_places>0&&belt.len()>usize::from(self.content.apothecary.belt_places)) {return Err("belt places violated".into());}
            for (at,&(kind,grade)) in belt.iter().enumerate() {
                let Some(remedy)=self.content.items.get(kind.index()).and_then(|item|self.content.remedy_kind(item.id)) else {return Err("belt holds what is not a remedy".into());};
                if !remedy.fought_with()||belt[..at].iter().any(|earlier|self.content.remedy_kind(earlier.0)==Some(remedy)) {return Err("belt kinds violated".into());}
                if !(1..=5).contains(&grade) {return Err("belt grades violated".into());}
            }
        }
        Ok(())
    }
}

/// Whether a person has a place for one more thing of its own.
pub fn thing_fits(content:&Content,player:&Player)->bool {player.unique_items.len()<16&&fits(content,player,&Good::Item {item:ItemId(0)})}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use a2_content::{ApothecaryDef, ConditionDef, FactKindDef, FactType, ItemKindDef, ItemRarity, PlacesDef, RemedyDef, VendorStockDef};
    use a2_protocol::{Act, Action, Turn};

    /// A small world with a shelf: a town that sells one of each thing, a field beside it,
    /// a pack of six places and a belt of four.
    pub(crate) struct Shelved {pub world:World,pub me:PlayerId,pub town:LocationId,pub field:LocationId,pub draught:ItemKindId,pub bandage:ItemKindId,pub slow:ItemKindId,pub antidote:ItemKindId,pub salve:ItemKindId,pub cordial:ItemKindId,pub sick:ConditionId,pub salved:ConditionId}
    pub(crate) fn shelf_content()->Content {
        let mut c=crate::tests::fixture();
        for name in ["draught-sick","salved"] {c.conditions.push(ConditionDef {id:ConditionId(u16::try_from(c.conditions.len()).unwrap()),name:name.into(),title:name.into(),slot:None,describe:String::new(),lasts_minutes:90,graded:name=="salved",modifiers:Vec::new(),in_a_fight:None,then:None});}
        c.items[1].heal=0;
        let shelf=[(RemedyKind::QuickDraught,1000,150,None),(RemedyKind::Bandage,1000,0,None),(RemedyKind::SlowDraught,1000,220,None),(RemedyKind::Antidote,1000,0,None),(RemedyKind::Salve,1000,0,Some(ConditionId(1))),(RemedyKind::Poultice,1000,0,None),(RemedyKind::QuickDraught,1500,150,None),(RemedyKind::SmokePot,1000,0,None)];
        for (at,(kind,potency,heals,condition)) in shelf.into_iter().enumerate() {
            let item=ItemKindId(u16::try_from(at+1).unwrap());
            if at>0 {c.items.push(ItemKindDef {id:item,name:format!("remedy-{at}"),kind:ItemKind::Consumable,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:50,sell_price:12,weapon_type:None, armor_slot:None});c.vendors[0].stock.push(VendorStockDef {item,price:50});}
            c.remedies.push(RemedyDef {item,kind,potency,heals,eases:0,condition});
        }
        c.household.places=PlacesDef {stack:10,stock:20,parts:5,remedy:3};
        c.apothecary=ApothecaryDef {pack_places:6,pack_per_carry:1,belt_places:4,draught_sick:Some(ConditionId(0)),sick_share:300,sleep_habit:None,per_grade:150,kit_places:2,kit_units:1,units_per_danger:1,far_minutes:90,loot_room:2,spend_share:1000,
            carries:vec![RemedyKind::QuickDraught,RemedyKind::Bandage,RemedyKind::SlowDraught,RemedyKind::SmokePot],against_venom:vec![RemedyKind::Antidote],drink_below:500,shelf_stock:4,saved_below:250,aid_node:None,aid_step:250,aid_care:100,aid_mends:100,aid_speed:100,aid_gain:15,aid_devotion:0};
        c.population.kit=vec![(ItemKindId(1),1)];
        c.tuning.assumption_confidence=500;
        for name in ["zone-danger","zone-venom"] {c.facts.push(FactKindDef {id:FactKindId(u16::try_from(c.facts.len()).unwrap()),name:name.into(),args:vec![FactType::Location],value:if name=="zone-venom" {FactType::Bool} else {FactType::Level},secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:Some(name.into()),track:false,floor:1,cap:64});}
        c
    }
    pub(crate) fn shelf_world()->Shelved {
        let world=World::new(&shelf_content(),&a2_battle::BattlePack::default(),7);
        let item=|at:u16|ItemKindId(at);
        Shelved {world,me:PlayerId(0),town:LocationId(0),field:LocationId(1),draught:item(1),bandage:item(2),slow:item(3),antidote:item(4),salve:item(5),cordial:item(7),sick:ConditionId(0),salved:ConditionId(1)}
    }
    fn act(world:&mut World,id:PlayerId,act:Act)->Result<(),Failure> {
        let report=world.apply(id,Turn {acts:vec![act],action:Action::Wait {minutes:1}});
        // The minute's wait is over before anything else is tried.
        if let Some(activity)=world.players[id.index()].activity.clone() {world.time=activity.ends;world.complete_episode(id);}
        report.act_failures.first().map_or(Ok(()),|(_,failure)|Err(failure.clone()))
    }
    fn place(kind:ItemKindId,grade:u8)->BeltPlace {BeltPlace {kind,grade}}

    #[test]
    fn everyone_arrives_with_the_kit_at_a_plain_grade_and_what_a_fight_can_use_of_it_on_the_belt() {
        let Shelved {world,me,draught,..}=shelf_world();
        let player=&world.players[me.index()];
        assert_eq!(player.larder.pantry,[Graded {kind:draught,grade:PLAIN,qty:1}]);
        assert_eq!(player.apothecary.belt,[(draught,PLAIN)]);
        assert!(player.inventory.is_empty(),"nothing of the shelf is kept loose");
        assert_eq!((pack_used(&world.content,player),pack_places(&world.content,player)),(1,6),"the weapon in hand takes no place");
        world.validate_invariants().unwrap();
        let seen=world.observe(me).me.pack;
        assert_eq!((seen.places,seen.used,seen.belt_places,seen.belt,seen.packed),(6,1,4,vec![Graded {kind:draught,grade:PLAIN,qty:1}],false));
    }

    #[test]
    fn a_belt_holds_what_is_carried_and_fought_with_one_kind_to_a_place() {
        let Shelved {mut world,me,draught,bandage,slow,antidote,salve,cordial,..}=shelf_world();
        world.queue.clear();
        for kind in [bandage,slow,antidote,salve,cordial] {world.add_graded(me,kind,3,2, Some(crate::ledger::Source::Birth)).unwrap();}
        assert_eq!(act(&mut world,me,Act::Belt {places:vec![place(bandage,2)]}),Err(Failure::MissingItems),"not at that grade");
        assert_eq!(act(&mut world,me,Act::Belt {places:vec![place(salve,3)]}),Err(Failure::InvalidParams),"a salve is not for a fight");
        assert_eq!(act(&mut world,me,Act::Belt {places:vec![place(draught,PLAIN),place(cordial,3)]}),Err(Failure::InvalidParams),"two quick draughts are one kind of thing");
        assert_eq!(act(&mut world,me,Act::Belt {places:vec![place(ItemKindId(0),1)]}),Err(Failure::InvalidParams),"a sword is not hung on a belt");
        assert_eq!(world.players[me.index()].apothecary.belt,[(draught,PLAIN)],"a refusal changes nothing");
        act(&mut world,me,Act::Belt {places:vec![place(cordial,3),place(bandage,3),place(slow,3),place(antidote,3)]}).unwrap();
        let held=&world.players[me.index()].apothecary;
        assert_eq!((held.belt.len(),held.packed_for,held.trips),(4,1,0),"hung in a town, it is the packing for the next trip");
        world.add_graded(me,ItemKindId(8),2,1, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(act(&mut world,me,Act::Belt {places:vec![place(cordial,3),place(bandage,3),place(slow,3),place(antidote,3),place(ItemKindId(8),2)]}),Err(Failure::NoRoom),"a belt has four places");
        // Three of a thing are in reach from one place, however many are carried.
        world.add_graded(me,bandage,3,5, Some(crate::ledger::Source::Birth)).unwrap();
        let seen=world.observe(me).me.pack.belt;
        assert_eq!(seen.iter().find(|held|held.kind==bandage).map(|held|held.qty),Some(3));
        assert_eq!(act(&mut world,me,Act::Belt {places:Vec::new()}),Ok(()));
        assert!(world.players[me.index()].apothecary.belt.is_empty());
        world.queue.clear();world.validate_invariants().unwrap();
    }

    #[test]
    fn tuning_trace_distinguishes_instant_care_and_delivered_healing() {
        let Shelved {mut world,me,salve,draught,..}=shelf_world();world.players[me.index()].body.hp=10;
        let content=std::sync::Arc::make_mut(&mut world.content);let aid=SkillId(u16::try_from(content.skills.len()).unwrap());content.skills.push(a2_content::SkillDef {id:aid,name:"first-aid".into()});content.resolve_runtime().unwrap();world.players[me.index()].slots[1]=Some(aid);
        world.add_graded(me,salve,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.enable_tuning_trace().unwrap();
        act(&mut world,me,Act::Use {kind:salve,grade:2,on:None}).unwrap();act(&mut world,me,Act::Use {kind:draught,grade:2,on:None}).unwrap();let events=world.take_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,crate::tuning_trace::TuningEvent::SkillGain {player,skill,source:SkillLearningSource::Remedy,practice_minutes:Some(0),..} if *player==me&&*skill==aid)));
        assert!(events.iter().any(|event|matches!(event,crate::tuning_trace::TuningEvent::Consumed {player,item,hp_change,..} if *player==me&&*item==draught&&*hp_change>0)));
    }
    #[test]
    fn a_remedy_does_more_the_better_it_was_made_and_a_second_draught_does_little() {
        let Shelved {mut world,me,draught,slow,cordial,salve,sick,salved,bandage,..}=shelf_world();
        world.queue.clear();
        let hurt=|world:&mut World|{world.players[me.index()].body.hp=10;world.players[me.index()].conditions.clear();};
        let gain=|world:&mut World,kind:ItemKindId,grade:u8|{let before=world.players[me.index()].body.hp;act(world,me,Act::Use {kind,grade,on:None}).unwrap();world.players[me.index()].body.hp-before};
        for (kind,grade) in [(draught,1),(draught,5),(cordial,2),(slow,2),(salve,4),(bandage,2)] {world.add_graded(me,kind,grade,2, Some(crate::ledger::Source::Birth)).unwrap();}
        world.players[me.index()].body.hp_max=1000;
        hurt(&mut world);assert_eq!(gain(&mut world,draught,2),150,"a plain one gives what is written");
        assert!(world.players[me.index()].conditions.iter().any(|held|held.kind==sick));
        assert_eq!(gain(&mut world,draught,1),38,"85% of it for a crude one, and three tenths of that on top of the last");
        hurt(&mut world);assert_eq!(gain(&mut world,draught,5),217,"145% for a masterwork");
        hurt(&mut world);assert_eq!(gain(&mut world,cordial,2),225,"half as much again for the named one");
        hurt(&mut world);assert_eq!(gain(&mut world,slow,2),220);
        assert!(!world.players[me.index()].conditions.iter().any(|held|held.kind==sick),"a slow draught leaves nothing behind");
        act(&mut world,me,Act::Use {kind:salve,grade:4,on:None}).unwrap();
        assert_eq!(world.players[me.index()].conditions.iter().find(|held|held.kind==salved).map(|held|held.grade),Some(4),"a salve is a condition at its grade");
        assert_eq!(act(&mut world,me,Act::Use {kind:bandage,grade:2,on:None}),Err(Failure::NotAllowedHere),"the fixture's bandage does nothing outside a fight");
        assert_eq!(act(&mut world,me,Act::Use {kind:draught,grade:3,on:None}),Err(Failure::MissingItems));
        let shelf=world.players[me.index()].apothecary.shelf;
        assert_eq!((shelf.used_out[RemedyKind::QuickDraught.index()],shelf.used_out[RemedyKind::SlowDraught.index()],shelf.used_out[RemedyKind::Salve.index()]),(4,1,1));
        assert!(world.players[me.index()].apothecary.belt.is_empty(),"the last plain draught is gone, and its place with it");
    }

    #[test]
    fn a_remedy_is_given_to_someone_who_is_there_and_a_practised_hand_makes_it_do_more() {
        let mut content=shelf_content();
        content.skills.push(a2_content::SkillDef {id:SkillId(3),name:"first-aid".into()});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.queue.clear();
        let (me,other,slow)=(PlayerId(0),PlayerId(1),ItemKindId(3));
        world.add_graded(me,slow,2,3, Some(crate::ledger::Source::Birth)).unwrap();
        world.players[other.index()].body.hp_max=1000;world.players[other.index()].body.hp=10;
        act(&mut world,me,Act::Use {kind:slow,grade:2,on:Some(other)}).unwrap();
        assert_eq!(world.players[other.index()].body.hp,230,"an untrained hand does what is written");
        assert_eq!(world.aid_level(me),0);
        world.players[me.index()].slots[1]=Some(SkillId(3));world.players[me.index()].proficiency.insert(SkillId(3),a2_base::Permille::new(500));
        assert_eq!(world.aid_level(me),3,"one level for the slot and one for each quarter of the way to mastery");
        world.players[other.index()].body.hp=10;
        act(&mut world,me,Act::Use {kind:slow,grade:2,on:Some(other)}).unwrap();
        assert_eq!(world.players[other.index()].body.hp,10+286,"three levels are three tenths more");
        world.players[other.index()].body.location=LocationId(1);
        assert_eq!(act(&mut world,me,Act::Use {kind:slow,grade:2,on:Some(other)}),Err(Failure::TargetUnavailable),"they are somewhere else");
        assert_eq!(world.players[me.index()].apothecary.shelf.aided_out,2);
        // A wound set by that hand mends three tenths sooner than its days.
        assert_eq!(world.set_until(me,13).0-world.time.0,13*1440*1000/1300);
        assert_eq!(world.set_until(other,13).0-world.time.0,13*1440);
    }

    #[test]
    fn a_full_pack_takes_nothing_more_up_from_a_shop() {
        let Shelved {mut world,me,bandage,slow,..}=shelf_world();
        world.queue.clear();world.players[me.index()].wallet=10_000;
        // Six places: the draught takes one, and three bandages take one more.
        act(&mut world,me,Act::Buy {vendor:VendorId(0),item:bandage,qty:3}).unwrap();
        assert_eq!(world.pack_used(me),2);
        act(&mut world,me,Act::Buy {vendor:VendorId(0),item:bandage,qty:1}).unwrap();
        assert_eq!(world.pack_used(me),3,"a fourth begins another place");
        world.add_stock(me,a2_base::Stock::Metal,41, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!((world.pack_used(me),world.bulk_room(me,a2_base::Stock::Metal),world.bulk_room(me,a2_base::Stock::Hide)),(6,19,0),"bulk is a place for every twenty units of one stock");
        assert_eq!(world.add_stock(me,a2_base::Stock::Hide,1, Some(crate::ledger::Source::Birth)),Err(Failure::NoRoom));
        world.add_stock(me,a2_base::Stock::Metal,19, Some(crate::ledger::Source::Birth)).unwrap();
        let wallet=world.players[me.index()].wallet;
        assert_eq!(act(&mut world,me,Act::Buy {vendor:VendorId(0),item:slow,qty:1}),Err(Failure::NoRoom));
        assert_eq!(act(&mut world,me,Act::Buy {vendor:VendorId(0),item:bandage,qty:2}),Ok(()),"what goes in beside what is held needs no new place");
        assert_eq!(world.players[me.index()].wallet,wallet-100);
        let shelf=world.players[me.index()].apothecary.shelf;
        assert_eq!((shelf.bought,shelf.left),(6,1),"what stayed on the shelf for want of a place is counted");
    }

    #[test]
    fn setting_out_and_coming_back_are_counted_and_a_belt_hung_on_the_road_is_nobodys_packing() {
        let Shelved {mut world,me,field,town,draught,..}=shelf_world();
        world.queue.clear();
        act(&mut world,me,Act::Belt {places:vec![place(draught,PLAIN)]}).unwrap();
        assert!(world.observe(me).me.pack.packed);
        world.queue.clear();
        assert!(world.apply(me,Turn {acts:Vec::new(),action:Action::Travel {to:field}}).action_failure.is_none());
        assert_eq!((world.players[me.index()].apothecary.trips,world.players[me.index()].apothecary.packed_for),(1,1));
        world.players[me.index()].activity=None;world.players[me.index()].body.location=field;world.queue.clear();
        assert!(!world.observe(me).me.pack.packed,"that packing was for the trip they are on");
        act(&mut world,me,Act::Belt {places:vec![place(draught,PLAIN)]}).unwrap();
        assert_eq!(world.players[me.index()].apothecary.packed_for,1,"hung in a field, it is not packing for anything");
        // Back with a pack that will hold nothing more: counted.
        world.add_stock(me,a2_base::Stock::Metal,100, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.pack_used(me),6);
        world.returned(me,field);
        assert_eq!((world.players[me.index()].apothecary.shelf.full_trips,world.players[me.index()].apothecary.trips),(1,1));
        let _=town;
    }

    #[test]
    fn a_place_poisons_if_something_met_there_does_and_grades_and_potency_multiply() {
        let Shelved {world,field,town,draught,cordial,..}=shelf_world();
        assert_eq!((world.venom_truth(u32::from(town.0)),world.venom_truth(u32::from(field.0)),world.venom_truth(99)),(None,None,None),"a place where nothing is met has nothing to say");
        let content=&world.content;
        assert_eq!([1,2,3,5].map(|grade|remedy_quality(content,draught,grade)),[850,1000,1150,1450]);
        assert_eq!((remedy_quality(content,cordial,2),remedy_quality(content,cordial,4)),(1500,1950));
    }
    #[test]
    fn packed_tactical_tool_thresholds_change_the_recorded_fight_credit() {
        let credited=|vitality_below:u16,min_foes:u16| {
            let mut content=shelf_content();let tool=ItemKindId(8);
            content.remedies.iter_mut().find(|remedy|remedy.item==tool).unwrap().kind=RemedyKind::Net;
            let name=ChronicleName::ToolTurnedFight.name();
            content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
            content.world_physics.tool_turn_vitality_below=vitality_below;content.world_physics.tool_turn_min_foes=min_foes;
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);let me=PlayerId(0);
            world.links.consumables[tool.index()]=Some(a2_battle::ItemRef(0));
            world.add_graded(me,tool,PLAIN,1,Some(crate::ledger::Source::Birth)).unwrap();
            world.players[me.index()].apothecary.belt=vec![(tool,PLAIN)];
            let carry=Carryover {lost_equipment:Vec::new(),stabilized_ticks:0,next_injury:0,equipment:Vec::new(),nerve_armed:0,nerve_reprieve_ticks:0,actor:a2_battle::ActorId(0),vitality:600,vitality_max:1000,vitality_start:1000,blood:0,gauges:Vec::new(),injuries:Vec::new(),integrity:Vec::new(),dropped:Vec::new(),broken:Vec::new(),consumed:vec![(a2_battle::ItemRef(0),1)],proficiency:Vec::new(),alive:true,status:LifeState::Active,statuses:Vec::new(),kills:0};
            world.settle_belt(me,LocationId(0),&carry,Ending {fled:false,won:true,foes:2});
            world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::ToolTurnedFight))
        };
        assert!(!credited(500,3));
        assert!(credited(700,3));
        assert!(credited(500,2));
    }

}

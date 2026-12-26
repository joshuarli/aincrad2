//! A home: where a person sleeps and lives, who with, and what becomes of it.
//!
//! The people of one dwelling are a household: its members, what each of them is behind
//! with, a store they hold in common with a record of who took what from whom, and an
//! address. Nothing a household keeps is about rooms or beds, so that any group that
//! holds things together can be kept the same way; what is particular to a home (its
//! rent, its comfort, its stations) is read from the dwelling and the pack's terms for it.

use crate::receipt::Receipt;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::{Lodging, SimTime};
use a2_base::time::{MINUTES_PER_DAY, T0_MINUTE_OF_DAY};
use a2_content::runtime::{FactName, RelRuleName, ScaleName};
use a2_content::stats::{Stat, StressCauseName};
use a2_base::Part;
use a2_content::{Bearing, Content, Dues, DwellingDef, DwellingFeature, Entry, ItemKind, Station, TenureDef};
use a2_protocol::{BedQuote, Bundle, DwellingQuote, EstateQuote, Failure, Good, HomeStatus, InnQuote, LocalHousing, Proposal, Window};
use serde::{Deserialize, Serialize};
use crate::state::{CPhase, Commitment, Duty, EventKind, FactKey, ItemOwner, OStatus, Player};
use crate::World;

/// One thing kept in a store, and who put it there.
pub use a2_protocol::Lot;
pub use a2_model::reckon::{MAX_STORE};
pub const MAX_TAKINGS:usize=16;
pub const MAX_SALE:usize=48;
/// The days a week's rent covers.
const WEEK:u32=7;

/// Where someone lay down the last time they rested.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Bed { #[default] Nowhere, Rough, Bunk, Room, Home }
impl Bed {
    const fn of(lodging:Lodging)->Bed {match lodging {Lodging::Rough=>Bed::Rough,Lodging::Bunk=>Bed::Bunk,Lodging::Room=>Bed::Room}}
    const fn lodging(self)->Option<Lodging> {match self {Bed::Rough=>Some(Lodging::Rough),Bed::Bunk=>Some(Lodging::Bunk),Bed::Room=>Some(Lodging::Room),Bed::Nowhere|Bed::Home=>None}}
}

/// Where a person lives and who what is theirs there goes to; the bed they last lay down
/// in, which a rest keeps from its start to its end; and what their sleeping has come to:
/// the nights spent rough, in a bunk, in an inn room and at home, the nights in a row
/// spent anywhere but the home they have, the last night they slept (a night runs from
/// one noon to the next and is known by the day it ends in), the col paid in rent and for
/// nights at an inn, and where they lived on the day the world counts addresses.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Home { pub dwelling:Option<DwellingId>, pub heir:Option<PlayerId>, pub bed:Bed, pub nights:[u16;4], pub away:u8, pub slept:Option<Night>, pub rent_paid:u32, pub inn_paid:u32, pub counted_at:Option<DwellingId> }
impl Home {
    pub(crate) fn backing(&self)->u64 {
        let Home {dwelling:_,heir:_,bed:_,nights:_,away:_,slept:_,rent_paid:_,inn_paid:_,counted_at:_}=self;
        0
    }
}
/// A night: one runs from noon to noon, and is known by the day it ends in. The first
/// is the night the world's first day ends in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Night(std::num::NonZeroU16);
/// The night a moment belongs to.
pub(crate) fn night_of(time:SimTime)->Night {
    let ends=time.day()+u32::from(time.minute_of_day()>=MINUTES_PER_DAY/2);
    Night(u16::try_from(ends+1).ok().and_then(std::num::NonZeroU16::new).expect("a world's nights fit"))
}
/// How long the night a moment belongs to still has to run, in minutes.
fn night_left(time:SimTime)->u32 {let noon=MINUTES_PER_DAY/2;let minute=time.minute_of_day();if minute<noon {noon-minute} else {MINUTES_PER_DAY-minute+noon}}
/// How many of the `minutes` up to `end` were in daylight, which lasts from `from` to
/// `to` of each day; none where a pack names no daylight.
fn daylight_in(end:SimTime,minutes:u32,(from,to):(u16,u16))->u32 {
    let end=u64::from(end.0)+u64::from(T0_MINUTE_OF_DAY);
    let start=end.saturating_sub(u64::from(minutes));
    let day=u64::from(MINUTES_PER_DAY);
    let lit:u64=(start/day..=end/day).map(|at|(end.min(at*day+u64::from(to))).saturating_sub(start.max(at*day+u64::from(from)))).sum();
    u32::try_from(lit).expect("no more than the minutes asked about")
}
/// A member who is behind: the weeks they have missed and what they owe for them.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Arrears { pub who:PlayerId, pub missed:u8, pub owed:u32 }
/// Something one member took from the store that another had put there.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Taking { pub who:PlayerId, pub of:PlayerId, pub day:u32, pub good:Good }
/// The first call on a bed that someone who died left to their heir.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Bequest { pub heir:PlayerId, pub of:PlayerId }
/// Something a cleared home held, on sale: whose it was and what one of it costs.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SaleLot { pub of:PlayerId, pub good:Good, pub price:u32 }
/// A household and the place it keeps.
///
/// `tenants` are its members, ascending, and `arrears` those of them who are behind,
/// ascending. `paid_through_day` is the last day the household's week of rent covers.
/// `store` is what they keep in common, in the order it was put there, and `takings` the
/// most recent things one member took that another had put there. `furnishings` stand in
/// the place. `bequests` are the heirs with first call on a bed until the paid week ends,
/// and `estate_of` is the last tenant, dead, whose home stands shut until then. `sale` is
/// what was cleared out of it and is on sale in its town through `sale_until_day`.
/// `stows_refused` and `storage_added` count, over the whole run and whoever lived
/// there, the times the store had no room for what someone brought and the furnishings
/// stood in the place to give it more.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct DwellingState {
    pub tenants:Vec<PlayerId>, pub paid_through_day:u32, pub furnishings:Vec<ItemId>,
    pub arrears:Vec<Arrears>, pub store:Vec<Lot>, pub takings:Vec<Taking>,
    pub bequests:Vec<Bequest>, pub estate_of:Option<PlayerId>, pub sale:Vec<SaleLot>, pub sale_until_day:u32,
    pub stows_refused:u32, pub storage_added:u16,
}
impl DwellingState {
    /// Whether a one-of-a-kind thing is in this place: standing in it, kept in it, or on sale from it.
    pub(crate) fn holds(&self,item:ItemId)->bool {
        let is=|good:&Good|matches!(good,Good::Item {item:held} if *held==item);
        self.furnishings.contains(&item)||self.store.iter().any(|lot|is(&lot.good))||self.sale.iter().any(|lot|is(&lot.good))
    }
}
/// What using a station costs someone and how it shifts the grade of what they make there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StationAccess { pub fee:u32, pub shift:i8 }

/// Every dwelling the pack has, empty.
pub(crate) fn dwellings(content:&Content)->Vec<DwellingState> {vec![DwellingState::default();content.dwellings.len()]}
fn forget_dwelling(beliefs:&mut Vec<crate::state::Belief>,dwellings:&[DwellingState],kind:FactKindId,index:usize) {
    if !dwellings[index].tenants.is_empty() {return;}
    let key=FactKey {kind,a:u32::try_from(index).expect("dwellings fit"),b:0};
    if let Ok(held)=beliefs.binary_search_by_key(&key,|belief|belief.key) {beliefs.remove(held);}
}
pub(crate) fn dwellings_backing(dwellings:&Vec<DwellingState>)->u64 {
    use crate::memory::vec_backing;
    vec_backing(dwellings)+dwellings.iter().map(|DwellingState {tenants,paid_through_day:_,furnishings,arrears,store,takings,bequests,estate_of:_,sale,sale_until_day:_,stows_refused:_,storage_added:_}|vec_backing(tenants)+vec_backing(furnishings)+vec_backing(arrears)+vec_backing(store)+vec_backing(takings)+vec_backing(bequests)+vec_backing(sale)).sum::<u64>()
}

/// The places one good takes where it is kept. Col and knowledge are kept nowhere.
pub fn places(content:&Content,good:&Good)->u32 {
    let rule=&content.household.places;
    match good {
        Good::Item {..}=>1,
        Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>content.item_places(*kind,u32::from(*qty)),
        Good::Stock {amount,..}=>rule.bulk(*amount),
        Good::Parts {qty,..}=>rule.made(*qty),
        Good::Col {..}|Good::Fact {..}=>0,
    }
}
/// The places goods take where they are kept, each counted as it stands: two lots of
/// one kind are two stacks.
pub fn places_of<'a>(content:&Content,goods:impl IntoIterator<Item=&'a Good>)->u32 {goods.into_iter().map(|good|places(content,good)).sum()}

/// Whether two goods are the same thing, however many of it each is.
fn same(a:&Good,b:&Good)->bool {
    match (a,b) {
        (Good::Items {kind:a,..},Good::Items {kind:b,..})=>a==b,
        (Good::Item {item:a},Good::Item {item:b})=>a==b,
        (Good::Stock {stock:a,..},Good::Stock {stock:b,..})=>a==b,
        (Good::Graded {kind:a,grade:at,..},Good::Graded {kind:b,grade:bt,..})=>a==b&&at==bt,
        (Good::Parts {part:a,..},Good::Parts {part:b,..})=>a==b,
        _=>false,
    }
}
/// How many of it a good is. Col and knowledge are not kept in a store and count as none.
fn count(good:&Good)->u32 {
    match good {Good::Items {qty,..}|Good::Graded {qty,..}=>u32::from(*qty),Good::Item {..}=>1,Good::Stock {amount,..}=>u32::from(*amount),Good::Parts {qty,..}=>u32::from(*qty),Good::Col {..}|Good::Fact {..}=>0}
}
/// The same good, `many` of it; nothing if that many cannot be held as one lot.
fn counted(good:&Good,many:u32)->Option<Good> {
    Some(match good {
        Good::Items {kind,..}=>Good::Items {kind:*kind,qty:u16::try_from(many).ok()?},
        Good::Graded {kind,grade,..}=>Good::Graded {kind:*kind,grade:*grade,qty:u16::try_from(many).ok()?},
        Good::Stock {stock,..}=>Good::Stock {stock:*stock,amount:u16::try_from(many).ok()?},
        Good::Parts {part,..}=>Good::Parts {part:*part,qty:u8::try_from(many).ok()?},
        Good::Item {item} if many==1=>Good::Item {item:*item},
        Good::Item {..}|Good::Col {..}|Good::Fact {..}=>return None,
    })
}
/// Puts a good in a store beside what the same person already keeps of it.
pub(crate) fn put(store:&mut Vec<Lot>,by:PlayerId,good:&Good)->Result<(),Failure> {
    if let Some(lot)=store.iter_mut().find(|lot|lot.by==by&&same(&lot.good,good)) {
        lot.good=counted(good,count(&lot.good)+count(good)).ok_or(Failure::InvalidParams)?;
        return Ok(());
    }
    if store.len()>=MAX_STORE {return Err(Failure::NoRoom);}
    store.push(Lot {by,good:good.clone()});
    Ok(())
}
/// Takes a good out of a store for `taker`: from what they put there themselves first,
/// then from the rest in the order it was put. Says how much came from whose lot.
pub(crate) fn draw(store:&mut Vec<Lot>,taker:PlayerId,good:&Good)->Result<Vec<(PlayerId,Good)>,Failure> {
    let mut wanted=count(good);
    if wanted==0 {return Err(Failure::InvalidParams);}
    let mut order:Vec<usize>=(0..store.len()).filter(|&at|same(&store[at].good,good)).collect();
    order.sort_by_key(|&at|(store[at].by!=taker,at));
    if order.iter().map(|&at|count(&store[at].good)).sum::<u32>()<wanted {return Err(Failure::MissingItems);}
    let mut drawn=Vec::new();
    for at in order {
        if wanted==0 {break;}
        let held=count(&store[at].good);let taken=held.min(wanted);wanted-=taken;
        drawn.push((store[at].by,counted(good,taken).expect("no more than the lot held")));
        // An emptied lot is marked by a count nothing can be stowed with and swept below.
        store[at].good=counted(&store[at].good,held-taken).filter(|_|held>taken).unwrap_or(Good::Col {amount:0});
    }
    store.retain(|lot|!matches!(lot.good,Good::Col {..}));
    Ok(drawn)
}

impl World {
    fn tenure(&self,def:&DwellingDef)->Option<&TenureDef> {self.content.household.tenure(def.rung)}
    pub(crate) fn dwelling_place(&self,dwelling:DwellingId)->LocationId {self.content.dwellings[dwelling.index()].location}
    /// One tenant's share of a week's rent when `count` people live in the place.
    fn share(&self,dwelling:DwellingId,count:usize)->u32 {
        let def=&self.content.dwellings[dwelling.index()];
        let rent=def.rent_weekly.unwrap_or(0);
        match self.tenure(def).map(|tenure|tenure.dues) {
            Some(Dues::Each)=>rent,
            Some(Dues::Shared)=>u32::try_from(mul_div(i64::from(rent)+i64::try_from(count.max(1)).expect("tenants fit")-1,1,i64::try_from(count.max(1)).expect("tenants fit"))).expect("a share is no more than the rent"),
            Some(Dues::Once)|None=>0,
        }
    }
    /// What someone joining a household pays for the days left of the week it has paid for.
    fn joining_due(&self,dwelling:DwellingId)->u32 {
        let state=&self.dwellings[dwelling.index()];
        let left=state.paid_through_day.saturating_sub(self.time.day()).saturating_add(1).clamp(1,WEEK);
        let share=self.share(dwelling,state.tenants.len()+1);
        u32::try_from(mul_div(i64::from(share)*i64::from(left)+i64::from(WEEK)-1,1,i64::from(WEEK))).expect("no more than a share")
    }
    /// What taking a bed of `dwelling` asks of `who` now, or why they cannot. An heir with
    /// a call on a bed takes it on the week already paid for. Whether `who` is where the
    /// place is, and whether they already have a home, is for whoever asks.
    fn entry_due(&self,who:PlayerId,dwelling:DwellingId)->Result<u32,Failure> {
        self.entry_due_beside(who,dwelling,self.guild_hall_owner(dwelling).is_some())
    }
    /// `entry_due` where it is already known whether a guild holds the dwelling as its hall.
    fn entry_due_beside(&self,who:PlayerId,dwelling:DwellingId,held_hall:bool)->Result<u32,Failure> {
        if held_hall {return Err(Failure::NotAllowedHere);}
        let def=self.content.dwellings.get(dwelling.index()).ok_or(Failure::TargetUnavailable)?;
        let state=&self.dwellings[dwelling.index()];
        let tenure=self.tenure(def).ok_or(Failure::NotAllowedHere)?;
        let kept=state.bequests.iter().filter(|bequest|bequest.heir!=who).count();
        if state.tenants.contains(&who) {return Err(Failure::InvalidParams);}
        if state.tenants.len()+kept>=usize::from(def.beds) {return Err(Failure::TargetUnavailable);}
        if state.bequests.iter().any(|bequest|bequest.heir==who) {return Ok(0);}
        // A dead tenant's home stands shut until the week they paid for is out.
        if state.estate_of.is_some() {return Err(Failure::TargetUnavailable);}
        if state.tenants.is_empty() {return match tenure.dues {Dues::Once=>def.price,Dues::Each|Dues::Shared=>def.rent_weekly}.ok_or(Failure::NotAllowedHere);}
        if tenure.entry==Entry::Invited {return Err(Failure::NotAllowedHere);}
        Ok(self.joining_due(dwelling))
    }
    /// The vendor a town's cleared homes are sold through: its first that is not a smith.
    fn general_vendor(&self,location:LocationId)->Option<VendorId> {
        let sells=|vendor:&&a2_content::VendorDef|vendor.location==location&&!vendor.smith&&!self.content.is_retired(vendor.id);
        match self.content.runtime.vendors_at(location,self.content.vendors.len()) {
            Some(ids)=>ids.iter().map(|id|&self.content.vendors[id.index()]).find(sells),
            None=>self.content.vendors.iter().find(sells),
        }.map(|vendor|vendor.id)
    }

    /// Who holds a named place, as it is told: the first of those who live there. Nobody
    /// holds a place that stands empty, and nothing is known of it.
    pub(crate) fn dwelling_holder(&self,dwelling:u32)->Option<i32> {
        let state=self.dwellings.get(usize::try_from(dwelling).ok()?)?;
        state.tenants.first().map(|holder|i32::try_from(holder.0).expect("player fits fact"))
    }
    /// The named places of a location that someone lives in, as what there is to know of
    /// who holds each.
    pub(crate) fn held_dwellings(&self,kind:FactKindId,location:LocationId)->impl Iterator<Item=FactKey>+'_ {
        self.content.dwellings.iter().filter(move |def|def.location==location&&!self.dwellings[def.id.index()].tenants.is_empty()).map(move |def|FactKey {kind,a:u32::from(def.id.0),b:0})
    }
    /// An empty place is plain to anyone standing in its town: what they believed of who
    /// holds it is forgotten.
    pub(crate) fn forget_empty_dwellings(&mut self,player:PlayerId,location:LocationId) {
        let Some(kind)=self.content.runtime.fact(FactName::DwellingHolder) else {return;};
        let beliefs=&mut self.players[player.index()].beliefs;
        match self.content.runtime.dwellings_at(location,self.content.dwellings.len()) {
            Some(standing)=>for &id in standing {forget_dwelling(beliefs,&self.dwellings,kind,id.index());},
            None=>for index in 0..self.content.dwellings.len() {
                if self.content.dwellings[index].location==location {forget_dwelling(beliefs,&self.dwellings,kind,index);}
            },
        }
    }

    // ── Stations and comfort ────────────────────────────────────────────────────────

    /// Whether someone can work at a station where they are, and on what terms. A
    /// station of their own home is free and a step better than a public one. A town
    /// lets its kitchen for a fee; nothing else in the world is a public station yet.
    pub fn station(&self,player:PlayerId,station:Station)->Option<StationAccess> {
        let person=&self.players[player.index()];let location=person.body.location;
        if let Some(access)=self.guild_station(player,station) {return Some(access);}
        if let Some(dwelling)=person.home.dwelling {
            let def=&self.content.dwellings[dwelling.index()];
            if def.location==location&&def.features.iter().any(|feature|feature.station()==Some(station)) {return Some(StationAccess {fee:0,shift:self.content.household.station_shift});}
        }
        let town=self.content.towns.iter().find(|town|town.location==location)?;
        (station==Station::Kitchen).then_some(StationAccess {fee:u32::from(town.kitchen_fee),shift:0})
    }
    /// How comfortable a dwelling is: its own comfort and that of everything standing in
    /// it, no more than its rung can be brought to.
    fn dwelling_comfort(&self,dwelling:DwellingId)->u8 {
        let def=&self.content.dwellings[dwelling.index()];
        let furnished:u32=self.dwellings[dwelling.index()].furnishings.iter().map(|item|self.content.furnishings.iter().find(|furnishing|furnishing.item==self.items[item.index()].kind).map_or(0,|furnishing|u32::from(furnishing.comfort))).sum();
        let cap=self.tenure(def).map_or(u8::MAX,|tenure|tenure.comfort_cap);
        u8::try_from((u32::from(def.comfort)+furnished).min(u32::from(cap))).expect("capped to fit")
    }
    /// The places a dwelling's store has: those of its rung and those of every chest and
    /// shelf standing in it, a better-made one adding more.
    pub fn store_places(&self,dwelling:DwellingId)->u32 {
        let def=&self.content.dwellings[dwelling.index()];
        let stood:u32=self.dwellings[dwelling.index()].furnishings.iter().map(|item|self.storing(*item)).sum();
        self.tenure(def).map_or(0,|tenure|u32::from(tenure.places))+stood
    }
    /// The places a furnishing adds to a store it stands in; none for one that keeps nothing.
    fn storing(&self,item:ItemId)->u32 {
        let held=&self.items[item.index()];
        let Some(furnishing)=self.content.furnishings.iter().find(|furnishing|furnishing.item==held.kind) else {return 0;};
        self.content.household.storing.iter().find(|storing|storing.kind==furnishing.kind).map_or(0,|storing|u32::from(storing.places)+u32::from(storing.per_grade)*u32::from(held.grade.saturating_sub(1)))
    }
    /// The places of a dwelling's store that are taken. Food in a place with a larder, and
    /// drink and casks in one with a cellar, take none until that is full.
    pub fn store_used(&self,dwelling:DwellingId)->u32 {
        let def=&self.content.dwellings[dwelling.index()];
        let rules=&self.content.household;
        let kept=|feature:DwellingFeature|if def.features.contains(&feature) {rules.keeps.iter().find(|keeps|keeps.feature==feature).map_or(0,|keeps|u32::from(keeps.places))} else {0};
        let (mut food,mut drink,mut other)=(0u32,0u32,0u32);
        for lot in &self.dwellings[dwelling.index()].store {
            let taken=places(&self.content,&lot.good);
            let kind=match &lot.good {Good::Items {kind,..}|Good::Graded {kind,..}=>Some(self.content.items[kind.index()].kind),_=>None};
            match (kind,&lot.good) {
                (Some(ItemKind::Ingredient|ItemKind::Food),_)=>food+=taken,
                (Some(ItemKind::Drink),_)|(_,Good::Parts {part:Part::Cask,..})=>drink+=taken,
                _=>other+=taken,
            }
        }
        other+food.saturating_sub(kept(DwellingFeature::Larder))+drink.saturating_sub(kept(DwellingFeature::Cellar))
    }
    /// How comfortable someone's home is, 0 for someone without one.
    pub fn home_comfort(&self,player:PlayerId)->u8 {self.players[player.index()].home.dwelling.map_or(0,|dwelling|self.dwelling_comfort(dwelling)).max(u8::try_from(self.guild_work_effect(player,a2_protocol::GuildWork::Dormitory).max(0)).expect("dormitory comfort fits"))}
    /// The comfort a person needs of a bed to sleep well in it.
    pub fn comfort_need(&self,player:PlayerId)->i32 {self.stat(player,Stat::ComfortNeed,i32::from(self.content.household.comfort_need))}
    /// The rung of the pack's scale of home comfort a place stands on, where the pack has one.
    fn comfort_band(&self,dwelling:DwellingId)->Option<(Option<i32>,Option<i32>)> {
        let scale=self.content.runtime.scale(ScaleName::HomeComfort)?;
        Some(self.content.scales[scale.index()].bounds(i32::from(self.dwelling_comfort(dwelling))*100))
    }

    // ── Where a person sleeps ───────────────────────────────────────────────────────

    /// The bed someone resting where they are would lie down in, and what it costs them
    /// now. Their own home is free. Otherwise it is the bed they have chosen, at the
    /// place's inn price by the bed's authored share of it. A bed at an inn is paid for
    /// by the night: what was paid covers the bed it was paid for until that night is
    /// over, however often they lie down in it. A pack that says nothing of beds has the
    /// one the inn always had.
    pub(crate) fn bed_for(&self,player:&Player)->(Bed,u32) {
        let location=player.body.location;
        if self.guild_work_effect(player.id,a2_protocol::GuildWork::Dormitory)>0 {return (Bed::Home,0);}
        if player.home.dwelling.is_some_and(|dwelling|self.dwelling_place(dwelling)==location) {return (Bed::Home,0);}
        let price=u32::from(self.content.locations[location.index()].inn_price);
        let covered=player.last_inn.is_some_and(|paid|night_of(paid)==night_of(self.time));
        if self.content.household.beds.is_empty() {return (Bed::Bunk,if covered {0} else {price});}
        if covered&&matches!(player.home.bed,Bed::Bunk|Bed::Room) {return (player.home.bed,0);}
        (Bed::of(player.policy.lodging),self.bed_fee(location,player.policy.lodging))
    }
    pub(crate) fn bed_fee(&self,location:LocationId,bed:Lodging)->u32 {
        let price=i64::from(self.content.locations[location.index()].inn_price);
        self.content.household.bed(bed).map_or(0,|def|u32::try_from(mul_div(price,i64::from(def.price),1000)).expect("a bed's price fits"))
    }
    /// What resting here would cost someone now and how long what they pay covers: until
    /// the night is over.
    pub(crate) fn lodging_quote(&self,player:&Player)->Option<InnQuote> {
        if !self.content.locations[player.body.location.index()].safe {return None;}
        Some(InnQuote {fee:self.bed_for(player).1,minutes:u16::try_from(night_left(self.time)).expect("a night fits")})
    }
    /// Puts everyone about to rest at `location` to bed, each in their own, and takes
    /// what the beds cost. Nobody is charged unless everyone can pay.
    pub(crate) fn take_beds(&mut self,members:&[PlayerId])->Result<(),Failure> {
        let beds:Vec<_>=members.iter().map(|member|self.bed_for(&self.players[member.index()])).collect();
        if members.iter().zip(&beds).any(|(member,(_,fee))|self.players[member.index()].wallet<*fee) {return Err(Failure::InsufficientCol);}
        for (member,(bed,fee)) in members.iter().zip(beds) {
            let fresh=!matches!(bed,Bed::Bunk|Bed::Room)||self.players[member.index()].home.bed!=bed||self.players[member.index()].last_inn.is_none_or(|paid|night_of(paid)!=night_of(self.time));
            let person=&mut self.players[member.index()];
            person.wallet-=fee;self.wallet_debits[member.index()]=self.wallet_debits[member.index()].checked_add(u64::from(fee)).expect("resolver debit counter exhausted");person.home.inn_paid=person.home.inn_paid.saturating_add(fee);person.home.bed=bed;
            if matches!(bed,Bed::Bunk|Bed::Room)&&fresh {person.last_inn=Some(self.time);}
            self.ledger.service(crate::ledger::Service::Beds,u64::from(fee));
            // A tavern with rooms is the town's inn: while its keeper is in the town to let
            // them, what its beds are paid goes to the keeper and not to the town.
            let location=self.players[member.index()].body.location;
            match self.room_keeper(location,*member).filter(|_|fee>0&&matches!(bed,Bed::Bunk|Bed::Room)) {
                Some(tavern)=>self.let_room(tavern,*member,fee),
                None=>{self.money_sinks+=u64::from(fee);self.ledger.money_sink(crate::ledger::MoneySink::Beds,u64::from(fee));},
            }
        }
        Ok(())
    }
    /// How much of what sleep restores someone gets in the bed they lay down in, permille.
    pub(crate) fn bed_rest(&self,player:PlayerId)->i64 {
        self.players[player.index()].home.bed.lodging().and_then(|bed|self.content.household.bed(bed)).map_or(1000,|def|i64::from(def.rest))
    }
    /// What a rest of `minutes` leaves on those who took it. A rest is a night's sleep
    /// when a night's worth of it was in the dark, and a person has one night in each
    /// noon to noon: it is counted once, and the bed and the sleeper's own need of comfort
    /// decide how they slept. A long rest by day is only a rest, and lying on after a
    /// night's sleep is the same night.
    pub(crate) fn slept(&mut self,members:&[PlayerId],minutes:u32) {
        let rules=&self.content.household;
        if rules.beds.is_empty()||minutes-daylight_in(self.time,minutes,self.content.leisure.daylight)<u32::from(rules.night_minutes) {return;}
        let (well,badly,short)=(rules.slept_well,rules.slept_badly,i32::from(rules.badly_short));
        let night=night_of(self.time);
        for &member in members {
            let person=&self.players[member.index()];
            if !person.is_alive()||self.depth_of(person.body.location)>0||person.home.slept==Some(night) {continue;}
            let bed=person.home.bed;
            let (place,comfort,leaves)=match bed {
                Bed::Nowhere=>continue,
                Bed::Home=>(3,i32::from(self.home_comfort(member)),None),
                Bed::Rough|Bed::Bunk|Bed::Room=>{let def=bed.lodging().and_then(|bed|self.content.household.bed(bed));(match bed {Bed::Rough=>0,Bed::Bunk=>1,_=>2},def.map_or(0,|def|i32::from(def.comfort)),def.and_then(|def|def.leaves))},
            };
            let need=self.comfort_need(member);
            let sound=self.sound_sleep(member);
            let poor_sleep=!sound&&(self.time.day()<person.nerve.course.poor_sleep_until||self.blocked_rest_minutes(member,minutes)>0);
            let home=&mut self.players[member.index()].home;
            home.slept=Some(night);
            home.nights[place]=home.nights[place].saturating_add(1);
            home.away=if bed==Bed::Home||home.dwelling.is_none() {0} else {home.away.saturating_add(1)};
            self.tuning_slept(member,matches!(bed,Bed::Bunk|Bed::Room|Bed::Home));
            let left=if sound {well} else if poor_sleep {badly} else {leaves.or(if comfort>=need {well} else if comfort+short<=need {badly} else {None})};
            if let Some(condition)=left {self.apply_condition(member,condition,1);}
            if bed==Bed::Rough&&!sound {self.strain(member,StressCauseName::SleptRough);} else if !poor_sleep {self.ease_nerve_from(member,u16::try_from(i64::from(comfort.max(0))*i64::from(self.content.nerve.comfort_eases)).expect("comfort ease fits"),self.cause_named("home"));}
        }
    }

    // ── What a person is shown ──────────────────────────────────────────────────────

    pub(crate) fn observe_home(&self,player:&Player)->Option<HomeStatus> {
        let dwelling=player.home.dwelling?;
        let state=&self.dwellings[dwelling.index()];
        let behind=state.arrears.iter().find(|arrears|arrears.who==player.id);
        Some(HomeStatus {dwelling,housemates:state.tenants.iter().copied().filter(|tenant|*tenant!=player.id).collect(),paid_through_day:state.paid_through_day,
            share:self.share(dwelling,state.tenants.len()),missed:behind.map_or(0,|arrears|arrears.missed),owed:behind.map_or(0,|arrears|arrears.owed),nights_away:player.home.away,
            comfort:self.dwelling_comfort(dwelling),furnishings:state.furnishings.clone(),store:state.store.clone(),
            places:u16::try_from(self.store_places(dwelling)).expect("a store's places fit"),places_used:u16::try_from(self.store_used(dwelling)).expect("no more than its places")})
    }
    /// The beds, the named places and the cleared homes' goods of the place someone is in.
    pub(crate) fn observe_housing(&self,player:&Player)->LocalHousing {
        let location=player.body.location;
        if !player.is_alive()||!self.content.locations[location.index()].safe {return LocalHousing::default();}
        let (lying,paying)=self.bed_for(player);
        let beds=self.content.household.beds.iter().map(|def|BedQuote {bed:def.bed,fee:if lying==Bed::of(def.bed) {paying} else {self.bed_fee(location,def.bed)},comfort:def.comfort}).collect();
        let vendor=self.general_vendor(location);
        let (mut dwellings,mut estate)=(Vec::new(),Vec::new());
        // The pack lists the homes of a place where it can say, in the order it holds them all.
        let listed=self.content.runtime.dwellings_at(location,self.content.dwellings.len());
        // The halls held here, gathered once: every home of the place is asked about.
        let halls:Vec<DwellingId>=if listed.is_some_and(|ids|ids.is_empty()) {Vec::new()} else {self.chartered_groups().flat_map(|group|&group.guild.halls).copied().filter(|hall|self.dwelling_place(*hall)==location).collect()};
        let all=listed.is_none().then(||self.content.dwellings.iter()).into_iter().flatten();
        for def in all.chain(listed.into_iter().flatten().map(|id|&self.content.dwellings[id.index()])).filter(|def|def.location==location) {
            let state=&self.dwellings[def.id.index()];
            let kept=state.bequests.iter().filter(|bequest|bequest.heir!=player.id).count();
            let held_hall=halls.contains(&def.id);
            let due=self.entry_due_beside(player.id,def.id,held_hall);
            let lives=state.tenants.contains(&player.id);
            dwellings.push(DwellingQuote {dwelling:def.id,tenants:state.tenants.clone(),vacant:if held_hall||state.estate_of.is_some() {0}else{u8::try_from(usize::from(def.beds).saturating_sub(state.tenants.len()+kept)).expect("no more than its beds")},
                open:due.is_ok(),due:due.unwrap_or(0),weekly:self.share(def.id,state.tenants.len()+usize::from(!lives)),
                left:if lives {Vec::new()} else {state.store.iter().filter(|lot|lot.by==player.id).map(|lot|lot.good.clone()).collect()}});
            let Some(vendor)=vendor else {continue;};
            estate.extend(state.sale.iter().filter_map(|lot|Some(match &lot.good {
                Good::Item {item}=>EstateQuote {vendor,kind:self.items[item.index()].kind,item:Some(*item),qty:1,price:lot.price},
                Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>EstateQuote {vendor,kind:*kind,item:None,qty:*qty,price:lot.price},
                _=>return None,
            })));
        }
        LocalHousing {beds,dwellings,estate}
    }

    // ── The days ────────────────────────────────────────────────────────────────────

    pub(crate) fn day_home(&mut self) {
        let today=self.time.day();
        for index in 0..self.dwellings.len() {
            let dwelling=DwellingId(u16::try_from(index).expect("dwellings fit"));
            if !self.dwellings[index].sale.is_empty()&&today>self.dwellings[index].sale_until_day {self.end_sale(dwelling);}
            if today>self.dwellings[index].paid_through_day {
                // The week a dead tenant paid for is out: nobody has a call on the place any more.
                self.dwellings[index].bequests.clear();
                if let Some(dead)=self.dwellings[index].estate_of.take() {self.clear_out(dwelling,dead,None,true);}
                self.collect_rent(dwelling);
            }
        }
        if self.week_begins() {self.week_together();}
        let census=u32::from(self.content.household.census_day);
        if census>0&&today==census {for person in &mut self.players {person.home.counted_at=person.home.dwelling.filter(|_|person.is_alive());}}
    }
    /// Takes each tenant's share of the week now beginning, with whatever they were
    /// behind. Someone who cannot pay all of it pays nothing and is a week further
    /// behind; behind by as many weeks as the pack allows, they are put out.
    fn collect_rent(&mut self,dwelling:DwellingId) {
        let state=&self.dwellings[dwelling.index()];
        let def=&self.content.dwellings[dwelling.index()];
        let Some(tenure)=self.tenure(def) else {return;};
        if state.tenants.is_empty()||tenure.dues==Dues::Once {return;}
        let (dues,limit,location)=(tenure.dues,self.content.household.evict_after,def.location);
        let tenants=state.tenants.clone();
        let share=self.share(dwelling,tenants.len());
        self.dwellings[dwelling.index()].paid_through_day=self.time.day()+WEEK-1;
        for &tenant in &tenants {
            let behind=self.dwellings[dwelling.index()].arrears.iter().find(|arrears|arrears.who==tenant).map_or((0,0),|arrears|(arrears.missed,arrears.owed));
            let owing=share.saturating_add(behind.1);
            if self.players[tenant.index()].wallet>=owing {
                self.pay_rent(tenant,owing);
                self.dwellings[dwelling.index()].arrears.retain(|arrears|arrears.who!=tenant);
                continue;
            }
            let missed=behind.0.saturating_add(1);
            let arrears=&mut self.dwellings[dwelling.index()].arrears;
            arrears.retain(|held|held.who!=tenant);
            let at=arrears.partition_point(|held|held.who<tenant);
            arrears.insert(at,Arrears {who:tenant,missed,owed:owing});
            // Grace is the tenant's own business; a share of one rent left unpaid is everyone's who shares it.
            let others:Vec<_>=if dues==Dues::Shared {self.dwellings[dwelling.index()].tenants.iter().copied().filter(|other|*other!=tenant).collect()} else {Vec::new()};
            let mut actors=vec![tenant];actors.extend(others.iter().copied());
            let event=if missed>=limit {self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::Evicted {tenant:receipt_actors.next().expect("receipt requires tenant"),housemates:receipt_actors.by_ref().collect(),dwelling};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location)} else {self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::RentMissed {tenant:receipt_actors.next().expect("receipt requires tenant"),housemates:receipt_actors.by_ref().collect(),dwelling};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location)};
            for other in others {self.relation_effect(other,tenant,RelRuleName::CommitmentBroken,event,None);}
            // A week's rent that could not be paid is a debt come due, and so is being put out for it.
            self.strain(tenant,StressCauseName::Debt);
            if missed>=limit {self.leave(tenant,dwelling,true);}
        }
    }
    fn pay_rent(&mut self,tenant:PlayerId,amount:u32) {
        let person=&mut self.players[tenant.index()];
        person.wallet=person.wallet.checked_sub(amount).expect("rent is taken from someone who has it");
        person.home.rent_paid=person.home.rent_paid.saturating_add(amount);
        self.money_sinks+=u64::from(amount);self.ledger.money_sink(crate::ledger::MoneySink::Rent,u64::from(amount));self.ledger.service(crate::ledger::Service::Rent,u64::from(amount));
    }
    /// What a week under one roof does between housemates: each warms to each, and
    /// whoever bears something that wears on another is thought the less of for it.
    fn week_together(&mut self) {
        let rules=&self.content.household;
        let (warm,grates)=(rules.warm.map(|rule|self.rule_name(rule)),rules.grates.iter().map(|grate|(self.rule_name(grate.rule),grate.by,grate.on)).collect::<Vec<_>>());
        if warm.is_none()&&grates.is_empty() {return;}
        // These rules keep no memory, so the event they would point a memory at is never read.
        let event=EventId(u32::try_from(self.chronicle.len()).expect("chronicle fits").saturating_sub(1));
        for index in 0..self.dwellings.len() {
            let tenants=self.dwellings[index].tenants.clone();
            for &one in &tenants {for &other in &tenants {
                if one==other {continue;}
                if let Some(warm)=warm {self.relation_effect(one,other,warm,event,None);}
                for &(rule,by,on) in &grates {if self.bears(other,by)&&self.bears(one,on) {self.relation_effect(one,other,rule,event,None);}}
            }}
        }
    }
    fn rule_name(&self,rule:RelRuleId)->RelRuleName {
        RelRuleName::ALL.iter().copied().find(|name|self.content.runtime.rel_rule(*name)==Some(rule)).expect("a household's relationship rule is one the world knows by name")
    }
    fn bears(&self,player:PlayerId,bearing:Bearing)->bool {
        let person=&self.players[player.index()];
        match bearing {
            Bearing::Anyone=>true,
            Bearing::Trait(held)=>person.sheet.traits.iter().any(|(kind,_)|*kind==held),
            Bearing::Habit(habit,level)=>self.habit_level(player,habit)>=level,
            Bearing::NoHabit(habit)=>self.habit_level(player,habit)==0,
        }
    }
    pub(crate) fn spawn_home(&mut self,_player:PlayerId) {}

    // ── Leaving, by choice or not ───────────────────────────────────────────────────

    /// Takes someone out of the household they live in. What they kept in the store and
    /// stood in the place goes with them as far as they can carry it, if they are there
    /// and owe nothing; what is `held` against a debt, or cannot be carried, or is a chest
    /// or shelf the store would not fit without, stays, and is sold if nobody lives there
    /// any more.
    pub(in crate::life) fn leave(&mut self,who:PlayerId,dwelling:DwellingId,held:bool) {
        let location=self.dwelling_place(dwelling);
        let state=&mut self.dwellings[dwelling.index()];
        state.tenants.retain(|tenant|*tenant!=who);state.arrears.retain(|arrears|arrears.who!=who);
        self.players[who.index()].home.dwelling=None;
        self.counter_home_lost(who);
        let here=self.players[who.index()].is_alive()&&self.players[who.index()].body.location==location;
        if here&&!held {
            let own:Vec<Good>=self.dwellings[dwelling.index()].store.iter().filter(|lot|lot.by==who).map(|lot|lot.good.clone()).collect();
            for good in own {if self.receive(who,&good).is_ok() {self.tuning_store_take(who,crate::tuning_trace::TraceStore::Home(dwelling),who,&good);self.dwellings[dwelling.index()].store.retain(|lot|!(lot.by==who&&same(&lot.good,&good)));}}
            let stood:Vec<ItemId>=self.dwellings[dwelling.index()].furnishings.iter().copied().filter(|item|self.items[item.index()].owners.last()==Some(&who)).collect();
            for item in stood {
                if self.players[who.index()].unique_items.len()>=16 {continue;}
                let at=self.dwellings[dwelling.index()].furnishings.iter().position(|held|*held==item).expect("it stands there");
                self.dwellings[dwelling.index()].furnishings.remove(at);
                // What the others keep needs somewhere to be kept: a chest it would not fit without stays.
                if self.store_used(dwelling)>self.store_places(dwelling) {self.dwellings[dwelling.index()].furnishings.insert(at,item);} else {self.transfer_item(item,ItemOwner::Player(who));}
            }
        }
        if self.dwellings[dwelling.index()].tenants.is_empty() {self.clear_out(dwelling,who,None,false);}
        else if held {self.clear_out(dwelling,who,Some(who),false);}
    }
    /// Sends what a place holds to be sold in its town, marked down: everything in it, or
    /// only what `only` put there. A sale of a dead tenant's home is `told`. Bulk and made
    /// parts are not things a vendor sells, and where no vendor will take the sale
    /// nothing is; those are gone.
    fn clear_out(&mut self,dwelling:DwellingId,of:PlayerId,only:Option<PlayerId>,told:bool) {
        let location=self.dwelling_place(dwelling);
        let rules=&self.content.household;
        let (markdown,days,vendor)=(i64::from(rules.estate_markdown),u32::from(rules.estate_days),self.general_vendor(location));
        let state=&mut self.dwellings[dwelling.index()];
        let mut going:Vec<(PlayerId,Good)>=Vec::new();
        state.store.retain(|lot|{let goes=only.is_none_or(|who|lot.by==who);if goes {going.push((lot.by,lot.good.clone()));}!goes});
        if only.is_none() {
            going.extend(state.furnishings.drain(..).map(|item|(of,Good::Item {item})));
            state.takings.clear();state.arrears.clear();state.bequests.clear();state.estate_of=None;state.paid_through_day=0;
        }
        let mut sold=0u32;
        for (by,good) in going {
            let kind=match &good {Good::Item {item}=>Some(self.items[item.index()].kind),Good::Items {kind,..}|Good::Graded {kind,..}=>Some(*kind),_=>None};
            let room=self.dwellings[dwelling.index()].sale.len()<MAX_SALE;
            match kind.filter(|_|vendor.is_some()&&room) {
                Some(kind)=>{
                    let def=&self.content.items[kind.index()];
                    let full=if def.buy_price>0 {i64::from(def.buy_price)} else {mul_div(i64::from(def.sell_price),i64::from(self.content.world_physics.fallback_retail_share),1000)};
                    let price=u32::try_from(mul_div(full,markdown,1000).max(1)).expect("a marked-down price fits");
                    // Whose it was is said of the one who died, whoever of the house had put it by.
                    self.tuning_store_move(crate::tuning_trace::TraceStore::Home(dwelling),by,Some((crate::tuning_trace::TraceStore::Estate(dwelling),if told {of}else{by})),&good);
                    self.dwellings[dwelling.index()].sale.push(SaleLot {of:if told {of} else {by},good,price});sold+=1;
                }
                None=>{self.tuning_store_move(crate::tuning_trace::TraceStore::Home(dwelling),by,None,&good);self.discard_good(&good,crate::ledger::Loss::Discarded);if let Good::Item {item}=good {self.items[item.index()].owner=ItemOwner::Destroyed;}},
            }
        }
        if sold>0 {
            let state=&mut self.dwellings[dwelling.index()];
            state.sale_until_day=state.sale_until_day.max(self.time.day()+days);
            if told {self.record(Receipt::EstateSale {deceased:of,dwelling},location);}
        }
    }
    fn end_sale(&mut self,dwelling:DwellingId) {
        let unsold=std::mem::take(&mut self.dwellings[dwelling.index()].sale);
        for lot in unsold {self.tuning_store_move(crate::tuning_trace::TraceStore::Estate(dwelling),lot.of,None,&lot.good);self.discard_good(&lot.good,crate::ledger::Loss::Discarded);if let Good::Item {item}=lot.good {self.items[item.index()].owner=ItemOwner::Destroyed;}}
        self.dwellings[dwelling.index()].sale_until_day=0;
    }
    /// What becomes of a home when someone who lived in it dies. A living heir is left
    /// what was theirs in it and the first call on their bed until the paid week is out.
    /// With no heir it stays with whoever else lives there. With nobody, the place stands
    /// shut until the paid week is out and is then cleared.
    pub(crate) fn death_home(&mut self,dead:PlayerId) {
        let Some(dwelling)=self.players[dead.index()].home.dwelling.take() else {return;};
        let location=self.dwelling_place(dwelling);
        let heir=self.players[dead.index()].home.heir.filter(|heir|self.players[heir.index()].is_alive());
        let today=self.time.day();
        let state=&mut self.dwellings[dwelling.index()];
        state.tenants.retain(|tenant|*tenant!=dead);state.arrears.retain(|arrears|arrears.who!=dead);
        let alone=state.tenants.is_empty();
        if let Some(heir)=heir {
            let theirs:Vec<Good>=state.store.iter().filter(|lot|lot.by==dead).map(|lot|lot.good.clone()).collect();
            state.store.retain(|lot|lot.by!=dead);
            // Beside what the heir already keeps there; a store too full to hold it apart keeps it as it was.
            for good in theirs {if put(&mut state.store,heir,&good).is_err() {state.store.push(Lot {by:dead,good});}}
            if !state.tenants.contains(&heir) {state.bequests.push(Bequest {heir,of:dead});}
            let stood:Vec<ItemId>=state.furnishings.iter().copied().filter(|item|self.items[item.index()].owners.last()==Some(&dead)).collect();
            for item in stood {let owners=&mut self.items[item.index()].owners;if owners.len()>=16 {owners.remove(0);}owners.push(heir);}
            self.record_with_causes(Receipt::HomeInherited {heir,deceased:dead,dwelling},location,Some(Vec::new()),self.death_reason(dead).into_iter().collect(),None);
        }
        let state=&mut self.dwellings[dwelling.index()];
        if alone {
            state.estate_of=Some(dead);
            // A place bought outright is paid for without end; it is held a week as any other.
            if state.paid_through_day<today||state.paid_through_day==u32::MAX {state.paid_through_day=today+WEEK-1;}
        }
    }

    // ── What a person holds, moved in and out of a store ────────────────────────────

    /// Gives someone a good out of nowhere, as far as they can hold it; otherwise nothing changes.
    pub(crate) fn receive(&mut self,id:PlayerId,good:&Good)->Result<(),Failure> {
        match good {
            Good::Items {kind,qty}=>{
                let inventory=&mut self.players[id.index()].inventory;
                if !inventory.contains_key(kind)&&i64::try_from(inventory.len()).expect("stacks fit")>=crate::state::MAX_STACK_KINDS {return Err(Failure::InvalidParams);}
                let total=inventory.get(kind).copied().unwrap_or(0).checked_add(*qty).ok_or(Failure::InvalidParams)?;
                inventory.insert(*kind,total);self.tuning_good_added(id,crate::tuning_trace::TraceGood::Items(*kind),*qty,None);
            },
            Good::Item {item}=>{if self.players[id.index()].unique_items.len()>=16 {return Err(Failure::InvalidParams);}self.transfer_item(*item,ItemOwner::Player(id));},
            Good::Stock {stock,amount}=>self.add_stock(id,*stock,*amount, None)?,
            Good::Graded {kind,grade,qty}=>self.add_graded(id,*kind,*grade,*qty, None)?,
            Good::Parts {part,qty}=>self.add_parts(id,*part,*qty, None)?,
            Good::Col {..}|Good::Fact {..}=>return Err(Failure::InvalidParams),
        }
        Ok(())
    }
    /// Takes a good from what someone holds; a one-of-a-kind thing is only checked to be
    /// theirs, and is moved by whoever asked once everything else is settled.
    pub(crate) fn give_up(&mut self,id:PlayerId,good:&Good)->Result<(),Failure> {
        match good {
            Good::Items {kind,qty}=>{if *qty==0||kind.index()>=self.content.items.len() {return Err(Failure::InvalidParams);}self.consume(id,*kind,*qty, None)},
            Good::Item {item}=>if self.items.get(item.index()).is_some_and(|held|held.owner==ItemOwner::Player(id)) {Ok(())} else {Err(Failure::MissingItems)},
            Good::Stock {stock,amount}=>{if *amount==0 {return Err(Failure::InvalidParams);}self.spend_stock(id,*stock,*amount, None)},
            Good::Graded {kind,grade,qty}=>self.take_graded(id,*kind,*grade,*qty, None),
            Good::Parts {part,qty}=>{if *qty==0 {return Err(Failure::InvalidParams);}self.take_parts(id,*part,*qty, None)},
            Good::Col {..}|Good::Fact {..}=>Err(Failure::InvalidParams),
        }
    }
    /// The home someone standing where they are may put things in.
    fn home_here(&self,id:PlayerId)->Result<DwellingId,Failure> {
        let person=&self.players[id.index()];
        let dwelling=person.home.dwelling.ok_or(Failure::TargetUnavailable)?;
        if self.dwelling_place(dwelling)!=person.body.location {return Err(Failure::NotAtLocation);}
        Ok(dwelling)
    }
    pub(crate) fn stow(&mut self,id:PlayerId,goods:&Bundle)->Result<(),Failure> {
        let dwelling=self.home_here(id)?;
        if goods.goods.is_empty() {return Err(Failure::InvalidParams);}
        self.refuse_cooked_in_store(goods)?;
        // What is put in a home's store is there for the household, an heir and whoever moves in next.
        if self.bundle_known_harmful(id,goods) {return Err(Failure::HarmfulFood);}
        let person=&self.players[id.index()];
        let before=(person.inventory.clone(),person.making.clone(),person.larder.clone(),self.dwellings[dwelling.index()].store.clone());let tuning_before=self.tuning_trace.clone();self.tuning_transfer_begin(id);
        let mut moved=Vec::new();
        let done=goods.goods.iter().try_for_each(|good|{
            if let Good::Item {item}=good {if moved.contains(item) {return Err(Failure::MissingItems);}moved.push(*item);}
            self.give_up(id,good)?;
            put(&mut self.dwellings[dwelling.index()].store,id,good)
        }).and_then(|()|if self.store_used(dwelling)>self.store_places(dwelling) {Err(Failure::NoRoom)} else {Ok(())});
        if let Err(failure)=done {
            let person=&mut self.players[id.index()];
            (person.inventory,person.making,person.larder,self.dwellings[dwelling.index()].store)=before;self.tuning_trace=tuning_before;
            if failure==Failure::NoRoom {let refused=&mut self.dwellings[dwelling.index()].stows_refused;*refused=refused.saturating_add(1);}
            return Err(failure);
        }
        for good in &goods.goods {self.tuning_store_put(id,crate::tuning_trace::TraceStore::Home(dwelling),good);}
        for item in moved {self.transfer_item(item,ItemOwner::Dwelling(dwelling));}
        let shelf=&mut self.players[id.index()].apothecary.shelf;shelf.stowed=shelf.stowed.saturating_add(1);
        Ok(())
    }
    /// Takes goods out of the store of the taker's home, or out of what a dead friend
    /// left them in a place they are standing in. A furnishing of their home is taken
    /// down the same way, unless the store would then hold more than it has places for.
    /// What another member had put there is written in the record.
    pub(crate) fn take_stowed(&mut self,id:PlayerId,goods:&Bundle)->Result<(),Failure> {
        let location=self.players[id.index()].body.location;
        let (dwelling,member)=match self.home_here(id) {
            Ok(dwelling)=>(dwelling,true),
            Err(failure)=>(self.content.dwellings.iter().map(|def|def.id).find(|dwelling|self.dwelling_place(*dwelling)==location&&self.dwellings[dwelling.index()].store.iter().any(|lot|lot.by==id)).ok_or(failure)?,false),
        };
        if goods.goods.is_empty() {return Err(Failure::InvalidParams);}
        let person=&self.players[id.index()];
        let before=(person.inventory.clone(),person.making.clone(),person.larder.clone(),self.dwellings[dwelling.index()].clone());let tuning_before=self.tuning_trace.clone();
        let unique=person.unique_items.len()+goods.goods.iter().filter(|good|matches!(good,Good::Item {..})).count();
        // What is taken out has to be carried: a pack with no room for all of it takes none of it.
        let carried=crate::life::apothecary::fits_all(&self.content,person,goods.goods.iter().filter(|good|!matches!(good,Good::Item {item} if self.dwellings[dwelling.index()].furnishings.contains(item))));
        let mut taken:Vec<(PlayerId,Good)>=Vec::new();
        let done=if unique>16 {Err(Failure::InvalidParams)} else if !carried {Err(Failure::NoRoom)} else {goods.goods.iter().try_for_each(|good|{
            let state=&mut self.dwellings[dwelling.index()];
            // Someone who does not live there has no hand in anything but what is theirs.
            if !member&&state.store.iter().filter(|lot|lot.by==id&&same(&lot.good,good)).map(|lot|count(&lot.good)).sum::<u32>()<count(good) {return Err(Failure::MissingItems);}
            if let Good::Item {item}=good && member && let Some(at)=state.furnishings.iter().position(|held|held==item) {
                state.furnishings.remove(at);
                taken.push((self.items[item.index()].owners.last().copied().unwrap_or(id),good.clone()));
                return Ok(());
            }
            let drawn=draw(&mut state.store,id,good)?;
            // A thing of a kind is handed over when everything else has been found to fit.
            if !matches!(good,Good::Item {..}) {self.receive(id,good)?;}
            taken.extend(drawn);
            Ok(())
        }).and_then(|()|if self.store_used(dwelling)>self.store_places(dwelling) {Err(Failure::NoRoom)} else {Ok(())})};
        if let Err(failure)=done {
            let person=&mut self.players[id.index()];
            (person.inventory,person.making,person.larder,self.dwellings[dwelling.index()])=before;self.tuning_trace=tuning_before;
            return Err(failure);
        }
        let day=self.time.day();
        for (of,good) in taken {
            self.tuning_store_take(id,crate::tuning_trace::TraceStore::Home(dwelling),of,&good);
            if let Good::Item {item}=&good {self.transfer_item(*item,ItemOwner::Player(id));}
            let state=&mut self.dwellings[dwelling.index()];
            if of!=id&&state.tenants.contains(&of) {
                if state.takings.len()>=MAX_TAKINGS {state.takings.remove(0);}
                state.takings.push(Taking {who:id,of,day,good});
            }
        }
        Ok(())
    }

    // ── The verbs of a home ─────────────────────────────────────────────────────────

    /// Takes a bed of a dwelling of the place the actor is in: a week's rent paid now for
    /// a place nobody holds (its price, for one that is bought), the rest of the
    /// household's week for a bed beside others.
    pub(crate) fn rent(&mut self,id:PlayerId,dwelling:DwellingId)->Result<(),Failure> {
        let def=self.content.dwellings.get(dwelling.index()).ok_or(Failure::TargetUnavailable)?;
        if def.location!=self.players[id.index()].body.location {return Err(Failure::NotAtLocation);}
        if self.players[id.index()].home.dwelling.is_some() {return Err(Failure::InvalidParams);}
        let due=self.entry_due(id,dwelling)?;
        if self.players[id.index()].wallet<due {return Err(Failure::InsufficientCol);}
        self.pay_rent(id,due);
        self.move_in(id,dwelling);
        Ok(())
    }
    /// Makes someone a member of the household of a dwelling, founding it if nobody is.
    fn move_in(&mut self,id:PlayerId,dwelling:DwellingId) {
        let def=&self.content.dwellings[dwelling.index()];
        let (location,once)=(def.location,self.tenure(def).is_some_and(|tenure|tenure.dues==Dues::Once));
        let today=self.time.day();
        let state=&mut self.dwellings[dwelling.index()];
        let heir=state.bequests.iter().any(|bequest|bequest.heir==id);
        state.bequests.retain(|bequest|bequest.heir!=id);
        let others=state.tenants.clone();
        if others.is_empty() {
            // An heir takes on the week the dead tenant paid for; anyone else begins one. A
            // place bought outright is paid for without end, whoever it has come to.
            if once {state.paid_through_day=u32::MAX;} else if !heir {state.paid_through_day=today+WEEK-1;}
            state.estate_of=None;
        }
        let at=state.tenants.partition_point(|tenant|*tenant<id);
        state.tenants.insert(at,id);
        let home=&mut self.players[id.index()].home;
        home.dwelling=Some(dwelling);home.away=0;
        if others.is_empty() {self.record(Receipt::HomeTaken {tenant:id,dwelling},location);}
        else {let evidence=self.companionship_evidence(id,others[0]);let mut actors=vec![id];actors.extend(others);self.record_weighed({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::HouseholdFormed {joiner:receipt_actors.next().expect("receipt requires joiner"),housemates:receipt_actors.by_ref().collect(),dwelling};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location,id,evidence,Vec::new());}
    }
    /// Gives up the home. Whoever took from the store what the others had put there, and
    /// leaves none of theirs behind, is told of as having emptied it.
    pub(crate) fn move_out(&mut self,id:PlayerId)->Result<(),Failure> {
        let dwelling=self.players[id.index()].home.dwelling.ok_or(Failure::TargetUnavailable)?;
        let location=self.dwelling_place(dwelling);
        let state=&self.dwellings[dwelling.index()];
        let owing=state.arrears.iter().any(|arrears|arrears.who==id);
        let others:Vec<PlayerId>=state.tenants.iter().copied().filter(|tenant|*tenant!=id).collect();
        let mut robbed:Vec<PlayerId>=state.takings.iter().filter(|taking|taking.who==id).map(|taking|taking.of).filter(|of|others.contains(of)&&!state.store.iter().any(|lot|lot.by==*of)).collect();
        robbed.sort();robbed.dedup();
        self.leave(id,dwelling,owing);
        self.dwellings[dwelling.index()].takings.retain(|taking|taking.who!=id);
        if !robbed.is_empty() {let mut actors=vec![id];actors.extend(robbed);self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::StoreEmptied {taker:receipt_actors.next().expect("receipt requires taker"),owners:receipt_actors.by_ref().collect(),dwelling};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);}
        if !others.is_empty() {let mut actors=vec![id];actors.extend(others);self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::HouseholdSplit {leaver:receipt_actors.next().expect("receipt requires leaver"),housemates:receipt_actors.by_ref().collect(),dwelling};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);}
        Ok(())
    }
    /// Stands a furnishing the actor holds in a free slot of their home.
    pub(crate) fn furnish(&mut self,id:PlayerId,item:ItemId)->Result<(),Failure> {
        let dwelling=self.home_here(id)?;
        let held=self.items.get(item.index()).filter(|held|held.owner==ItemOwner::Player(id)).ok_or(Failure::MissingItems)?;
        if self.content.items[held.kind.index()].kind!=ItemKind::Furnishing||!self.content.furnishings.iter().any(|furnishing|furnishing.item==held.kind) {return Err(Failure::InvalidParams);}
        let def=&self.content.dwellings[dwelling.index()];
        if self.dwellings[dwelling.index()].furnishings.len()>=usize::from(def.furnish_slots) {return Err(Failure::TargetUnavailable);}
        let location=def.location;
        let before=self.comfort_band(dwelling);
        self.transfer_item(item,ItemOwner::Dwelling(dwelling));
        self.dwellings[dwelling.index()].furnishings.push(item);
        let tenants=self.dwellings[dwelling.index()].tenants.clone();for tenant in tenants {self.tuning_item_used(tenant,item);}
        if self.storing(item)>0 {let added=&mut self.dwellings[dwelling.index()].storage_added;*added=added.saturating_add(1);}
        if before.is_some()&&self.comfort_band(dwelling)!=before {
            let mut actors=vec![id];actors.extend(self.dwellings[dwelling.index()].tenants.iter().copied().filter(|tenant|*tenant!=id));
            self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::HomeFurnished {furnisher:receipt_actors.next().expect("receipt requires furnisher"),housemates:receipt_actors.by_ref().collect(),furnishing:item,dwelling};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);
        }
        Ok(())
    }
    /// Says who what is the actor's goes to: a living friend, or nobody.
    pub(crate) fn name_heir(&mut self,id:PlayerId,heir:Option<PlayerId>)->Result<(),Failure> {
        if let Some(heir)=heir {
            let named=self.players.get(heir.index()).ok_or(Failure::TargetUnavailable)?;
            if heir==id {return Err(Failure::InvalidParams);}
            if !named.is_alive() {return Err(Failure::TargetUnavailable);}
            if !self.players[id.index()].relations.iter().any(|relation|relation.to==heir&&relation.friend) {return Err(Failure::InvalidParams);}
        }
        if self.players[id.index()].home.heir==heir {return Ok(());}
        self.players[id.index()].home.heir=heir;
        if let Some(heir)=heir {self.record(Receipt::HeirNamed {owner:id,heir,home:self.players[id.index()].home.dwelling},self.players[id.index()].body.location);}
        Ok(())
    }
    /// Asks someone to share the proposer's home. Accepted, it is theirs to move in for
    /// the rest of the household's week, which they owe from the moment they accept.
    pub(crate) fn propose_tenancy(&mut self,from:PlayerId,to:PlayerId,dwelling:DwellingId)->Result<(),Failure> {
        if self.players[from.index()].home.dwelling!=Some(dwelling) {return Err(Failure::InvalidParams);}
        let def=&self.content.dwellings[dwelling.index()];
        let state=&self.dwellings[dwelling.index()];
        if state.tenants.contains(&to) {return Err(Failure::InvalidParams);}
        if state.tenants.len()+state.bequests.len()>=usize::from(def.beds) {return Err(Failure::TargetUnavailable);}
        let proposal=Proposal::Tenancy {dwelling};
        if self.standing.commitments.live_records().any(|held|held.created_by==from&&held.recipient==to&&held.proposal==proposal&&matches!(held.phase,CPhase::Proposed|CPhase::Open)) {return Err(Failure::InvalidParams);}
        let window=Window {start:self.time,end:self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))};
        if window.end<=self.time {return Err(Failure::InvalidParams);}
        let id=CommitmentId(u32::try_from(self.standing.commitments.len()).expect("commitments fit"));
        let obligations=vec![crate::state::Obligation {who:to,duty:Duty::Pay(self.joining_due(dwelling)),status:OStatus::Pending}];
        
        self.standing.commitments.push(Commitment {receipt:None,id,created:self.time,created_by:from,recipient:to,proposal,window:window.clone(),location:None,obligations,phase:CPhase::Proposed,via:None});
        self.compact_commitment_refs(from);self.compact_commitment_refs(to);
        self.players[from.index()].standing.commitments.push(id);self.players[to.index()].standing.commitments.push(id);
        self.send_proposal_message(from,to,id);
        self.schedule(window.end,EventKind::CommitmentDeadline {id});
        self.record(Receipt::CommitmentProposed {proposer:from,recipient:to,promise:id,expected_answer:self.expected_answer(from,to,&self.standing.commitments.get(id.index()).expect("commitment ID is valid").proposal)},self.players[from.index()].body.location);
        Ok(())
    }
    /// Carries out an accepted invitation once the two are together: the one asked pays
    /// what they agreed to and moves in, leaving any home they had. If the bed is gone or
    /// the one who asked no longer lives there, nothing is owed. Someone who cannot pay
    /// yet is waited for until the invitation runs out.
    pub(crate) fn settle_tenancy(&mut self,id:CommitmentId,dwelling:DwellingId) {
        let commitment=&self.standing.commitments.get(id.index()).expect("commitment ID is valid");
        let (from,to)=(commitment.created_by,commitment.recipient);
        let Some(due)=commitment.obligations.iter().find_map(|obligation|match obligation.duty {Duty::Pay(due) if obligation.who==to&&obligation.status==OStatus::Pending=>Some(due),_=>None}) else {return;};
        let def=&self.content.dwellings[dwelling.index()];
        let state=&self.dwellings[dwelling.index()];
        let open=state.tenants.contains(&from)&&!state.tenants.contains(&to)&&state.tenants.len()+state.bequests.iter().filter(|bequest|bequest.heir!=to).count()<usize::from(def.beds);
        if !open {for index in 0..self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.len() {self.terminal_obligation(id,index,OStatus::Void);}return;}
        if self.players[to.index()].wallet<due {return;}
        if self.players[to.index()].home.dwelling.is_some() {self.move_out(to).expect("someone with a home can leave it");}
        self.pay_rent(to,due);
        self.move_in(to,dwelling);
        for index in 0..self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.len() {self.terminal_obligation(id,index,OStatus::Met);}
    }
    /// Buys from what a cleared home left on sale at this vendor, if any of it is of the
    /// kind asked for; `None` when the purchase is the vendor's own business.
    pub(crate) fn buy_estate(&mut self,id:PlayerId,vendor:VendorId,kind:ItemKindId,qty:u16)->Option<Result<(),Failure>> {
        let location=self.players[id.index()].body.location;
        if qty==0||self.general_vendor(location)!=Some(vendor) {return None;}
        let found:Vec<_>=self.estate_lots(location,kind).collect();
        if found.is_empty() {return None;}
        let purse=self.players[id.index()].wallet;
        let bought=self.buy_from_sale(id,location,&found,qty);
        if bought.is_ok() {let paid=purse-self.players[id.index()].wallet;self.ledger.money_sink(crate::ledger::bought_kind(self.content.items[kind.index()].kind),u64::from(paid));self.ledger.item_bought(kind,u64::from(paid));self.note_spent(id,self.content.items[kind.index()].kind,paid);}
        Some(bought)
    }
    fn estate_lots(&self,location:LocationId,kind:ItemKindId)->impl Iterator<Item=(DwellingId,usize)>+'_ {
        self.content.dwellings.iter().filter(move |def|def.location==location).flat_map(move |def|
            self.dwellings[def.id.index()].sale.iter().enumerate().filter_map(move |(at,lot)| {
                let matches=match &lot.good {
                    Good::Item {item}=>self.items[item.index()].kind==kind,
                    Good::Items {kind:held,..}|Good::Graded {kind:held,..}=>*held==kind,
                    _=>false,
                };
                matches.then_some((def.id,at))
            }))
    }
    fn buy_from_sale(&mut self,id:PlayerId,location:LocationId,found:&[(DwellingId,usize)],qty:u16)->Result<(),Failure> {
        // What is bought of each lot, cheapest first; a lot is taken whole before the next is opened.
        let mut order:Vec<(u32,DwellingId,usize)>=found.iter().map(|&(dwelling,at)|(self.dwellings[dwelling.index()].sale[at].price,dwelling,at)).collect();
        order.sort();
        let (mut wanted,mut cost,mut bought)=(u32::from(qty),0u64,Vec::new());
        for (price,dwelling,at) in order {
            if wanted==0 {break;}
            let lot=&self.dwellings[dwelling.index()].sale[at];
            let many=count(&lot.good).min(wanted);wanted-=many;
            cost+=u64::from(self.vendor_charge(id,price))*u64::from(many);
            bought.push((dwelling,at,lot.of,counted(&lot.good,many).expect("no more than the lot held"),count(&lot.good)-many));
        }
        if wanted>0 {return Err(Failure::MissingItems);}
        let cost=u32::try_from(cost).ok().filter(|cost|*cost<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        if self.players[id.index()].wallet<cost {return Err(Failure::InsufficientCol);}
        let person=&self.players[id.index()];
        let before=(person.inventory.clone(),person.larder.clone());let tuning_before=self.tuning_trace.clone();
        if person.unique_items.len()+bought.iter().filter(|(_,_,_,good,_)|matches!(good,Good::Item {..})).count()>16 {return Err(Failure::InvalidParams);}
        let fits=bought.iter().filter(|(_,_,_,good,_)|!matches!(good,Good::Item {..})).try_for_each(|(_,_,_,good,_)|self.receive(id,good));
        if let Err(failure)=fits {let person=&mut self.players[id.index()];(person.inventory,person.larder)=before;self.tuning_trace=tuning_before;return Err(failure);}
        self.players[id.index()].wallet-=cost;self.money_sinks+=u64::from(cost);
        let mut emptied:Vec<(DwellingId,usize)>=Vec::new();
        for (dwelling,at,of,good,left) in bought {
            let lot=&mut self.dwellings[dwelling.index()].sale[at];
            match counted(&lot.good,left).filter(|_|left>0) {Some(rest)=>lot.good=rest,None=>emptied.push((dwelling,at))}
            self.tuning_store_take(id,crate::tuning_trace::TraceStore::Estate(dwelling),of,&good);
            let item=if let Good::Item {item}=good {Some(item)} else {None};
            if let Some(item)=item {self.transfer_item(item,ItemOwner::Player(id));}
            self.record(Receipt::EstateBought {buyer:id,deceased:of,purchase:(item),price:i32::try_from(cost).expect("checked to fit")},location);
        }
        emptied.sort_by_key(|&(dwelling,at)|(dwelling,std::cmp::Reverse(at)));
        for (dwelling,at) in emptied {self.dwellings[dwelling.index()].sale.remove(at);}
        Ok(())
    }

    pub(crate) fn validate_home(&self)->Result<(),String> {
        if self.dwellings.len()!=self.content.dwellings.len() {return Err("dwelling state violated".into());}
        for player in &self.players {
            if player.home.dwelling.is_some_and(|dwelling|!self.dwellings.get(dwelling.index()).is_some_and(|state|state.tenants.contains(&player.id))) {return Err("home is not a dwelling its tenant lives in".into());}
            if player.home.heir.is_some_and(|heir|heir==player.id||heir.index()>=self.players.len()) {return Err("home heir violated".into());}
        }
        let known=|player:&PlayerId|player.index()<self.players.len();
        for (index,state) in self.dwellings.iter().enumerate() {
            let id=DwellingId(u16::try_from(index).expect("dwellings fit"));
            let def=&self.content.dwellings[index];
            if state.tenants.len()>usize::from(def.beds)||state.tenants.windows(2).any(|pair|pair[0]>=pair[1])||state.tenants.iter().any(|tenant|!self.players.get(tenant.index()).is_some_and(|player|player.is_alive()&&player.home.dwelling==Some(id))) {return Err("dwelling tenants violated".into());}
            if state.arrears.windows(2).any(|pair|pair[0].who>=pair[1].who)||state.arrears.iter().any(|arrears|!state.tenants.contains(&arrears.who)||arrears.missed==0) {return Err("dwelling arrears violated".into());}
            if state.furnishings.len()>usize::from(def.furnish_slots)||state.furnishings.iter().any(|item|!self.items.get(item.index()).is_some_and(|held|held.owner==ItemOwner::Dwelling(id))) {return Err("dwelling furnishings violated".into());}
            let sound=|good:&Good|match good {
                Good::Items {kind,qty}=>kind.index()<self.content.items.len()&&*qty>0,
                Good::Item {item}=>self.items.get(item.index()).is_some_and(|held|held.owner==ItemOwner::Dwelling(id)),
                Good::Stock {amount,..}=>*amount>0,
                Good::Graded {kind,grade,qty}=>kind.index()<self.content.items.len()&&(1..=5).contains(grade)&&*qty>0,
                Good::Parts {qty,..}=>*qty>0,
                Good::Col {..}|Good::Fact {..}=>false,
            };
            if state.store.len()>MAX_STORE||state.store.iter().any(|lot|!known(&lot.by)||!sound(&lot.good)) {return Err("dwelling store violated".into());}
            if self.store_used(id)>self.store_places(id) {return Err("dwelling store holds more than it has places for".into());}
            if state.takings.len()>MAX_TAKINGS||state.takings.iter().any(|taking|!known(&taking.who)||!known(&taking.of)) {return Err("dwelling takings violated".into());}
            if state.sale.len()>MAX_SALE||state.sale.iter().any(|lot|!known(&lot.of)||!sound(&lot.good)||matches!(lot.good,Good::Stock {..}|Good::Parts {..})) {return Err("dwelling sale violated".into());}
            if state.bequests.iter().any(|bequest|!known(&bequest.heir)||!known(&bequest.of))||state.estate_of.is_some_and(|dead|!known(&dead)||!state.tenants.is_empty()) {return Err("dwelling estate violated".into());}
            let mut kept:Vec<ItemId>=state.furnishings.iter().copied().chain(state.store.iter().filter_map(|lot|if let Good::Item {item}=lot.good {Some(item)} else {None})).chain(state.sale.iter().filter_map(|lot|if let Good::Item {item}=lot.good {Some(item)} else {None})).collect();
            let all=kept.len();kept.sort();kept.dedup();
            if kept.len()!=all {return Err("a thing is in a dwelling twice".into());}
        }
        Ok(())
    }
}

/// Counts kept for the metrics of a batch, read from the world as it stands.
pub struct HomeCounts {
    pub living:u32, pub housed:u32, pub sharing:u32, pub living_when_counted:u32, pub counted:u32, pub counted_sharing:u32, pub rent_paid:u64, pub inn_paid:u64, pub nights:[u64;4],
    /// Of the homes someone lives in: the places their stores have and those taken. Of
    /// every place: how many had a chest or shelf stood in them, and how often a store had
    /// no room for what was brought to it.
    pub places:u32, pub places_used:u32, pub stores_enlarged:u32, pub stows_refused:u32,
}
impl World {
    /// How the living are housed now, how they were on the day addresses are counted,
    /// and what everyone has paid for a roof and where they slept.
    pub fn home_counts(&self)->HomeCounts {
        let mut counts=HomeCounts {living:0,housed:0,sharing:0,living_when_counted:0,counted:0,counted_sharing:0,rent_paid:0,inn_paid:0,nights:[0;4],places:0,places_used:0,stores_enlarged:0,stows_refused:0};
        for (index,state) in self.dwellings.iter().enumerate() {
            let dwelling=DwellingId(u16::try_from(index).expect("dwellings fit"));
            if !state.tenants.is_empty() {counts.places+=self.store_places(dwelling);counts.places_used+=self.store_used(dwelling);}
            counts.stores_enlarged+=u32::from(state.storage_added>0);counts.stows_refused+=state.stows_refused;
        }
        let census=u32::from(self.content.household.census_day);
        let mut counted_in=vec![0u32;self.dwellings.len()];
        for player in &self.players {if let Some(dwelling)=player.home.counted_at {counted_in[dwelling.index()]+=1;}}
        for player in &self.players {
            counts.rent_paid+=u64::from(player.home.rent_paid);counts.inn_paid+=u64::from(player.home.inn_paid);
            for (total,nights) in counts.nights.iter_mut().zip(player.home.nights) {*total+=u64::from(nights);}
            if let Some(dwelling)=player.home.counted_at {counts.counted+=1;if counted_in[dwelling.index()]>1 {counts.counted_sharing+=1;}}
            if census>0&&self.time.day()>=census&&match player.life {crate::state::Life::Alive=>true,crate::state::Life::Dead {at,..}=>at.day()>=census} {counts.living_when_counted+=1;}
            if !player.is_alive() {continue;}
            counts.living+=1;
            if let Some(dwelling)=player.home.dwelling {counts.housed+=1;if self.dwellings[dwelling.index()].tenants.len()>1 {counts.sharing+=1;}}
        }
        counts
    }
}

#[cfg(test)]
mod tests;

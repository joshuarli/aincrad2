//! What a home would have a person do now: where they sleep, which door they take and
//! when they give it up, who they ask in, who it all goes to, and what they keep there.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::Lodging;
use a2_content::runtime::{FactName, SkillName, TraitName};
use a2_content::{Content, Dues, DwellingDef, DwellingFeature, Entry, ItemKind};
use a2_protocol::{Act, Action, Bundle, DwellingQuote, Good, HomeStatus, Proposal};
use super::Candidate;
use crate::agent::actions::uncommitted_col;
use crate::agent::{belief, trait_value, Deliberation};
use crate::view::AgentView;

/// How much each thing a home asks for matters beside the others it could ask for in
/// the same moment. The order is the whole of it: keeping a roof comes before bettering
/// one, and both before tidying up.
const LEAVE:i32=70;
const DOOR:i32=60;
const BEQUEST:i32=55;
const BED:i32=50;
const ARM:i32=45;
const FURNISH:i32=40;
const CHEST:i32=35;
const ASK_IN:i32=30;
const HEIR:i32=20;
const STOW:i32=10;

/// The craft that works at what a feature of a dwelling gives.
const fn craft_of(feature:DwellingFeature)->Option<SkillName> {
    match feature {
        DwellingFeature::Forge=>Some(SkillName::Smithing),
        DwellingFeature::Bench=>Some(SkillName::Carpentry),
        DwellingFeature::Loom|DwellingFeature::CuringRack=>Some(SkillName::Tailoring),
        DwellingFeature::Kitchen|DwellingFeature::Larder=>Some(SkillName::Cooking),
        DwellingFeature::Still|DwellingFeature::Cellar=>Some(SkillName::Mixing),
        DwellingFeature::Dock=>Some(SkillName::Fishing),
        DwellingFeature::Bath|DwellingFeature::Garden|DwellingFeature::Shopfront|DwellingFeature::View|DwellingFeature::Stable=>None,
    }
}

/// Where the person would lie down away from a home: out of doors when they cannot pay
/// for a bunk, a room of the inn when their purse covers the pack's count of nights in
/// one, a bunk otherwise. Away from any inn they keep the choice they had.
pub(in crate::agent) fn lodging(view:&AgentView<'_>,content:&Content)->Lodging {
    let beds=&view.here.life.housing.beds;
    let fee=|bed:Lodging|beds.iter().find(|quote|quote.bed==bed).map(|quote|quote.fee);
    let (Some(bunk),Some(room))=(fee(Lodging::Bunk),fee(Lodging::Room)) else {return view.me.policy.lodging;};
    if bunk>view.me.col {return Lodging::Rough;}
    let nights=i64::from(content.household.room_nights);
    if nights>0&&room>0&&i64::from(uncommitted_col(view))>=i64::from(room)*nights {Lodging::Room} else {Lodging::Bunk}
}

/// What an invitation to share a home is worth to the one asked. It is worth nothing to
/// someone who could not keep up their share, or who already lives somewhere no worse;
/// otherwise as much as company is to them.
pub(in crate::agent) fn tenancy_value(view:&AgentView<'_>,content:&Content,dwelling:DwellingId)->i32 {
    let refused=-i32::from(content.tuning.proposal_threshold)-1000;
    let Some(def)=content.dwellings.get(dwelling.index()) else {return refused;};
    let Some(tenure)=content.household.tenure(def.rung) else {return refused;};
    // What their share would be is plain where the place is; asked from afar, they reckon
    // that the one who asked lives there, so a shared rent is split two ways at least.
    let weekly=view.here.life.housing.dwellings.iter().find(|quote|quote.dwelling==dwelling).map_or_else(
        ||match tenure.dues {Dues::Each=>def.rent_weekly.unwrap_or(0),Dues::Shared=>def.rent_weekly.unwrap_or(0).div_ceil(2),Dues::Once=>0},|quote|quote.weekly);
    if i64::from(uncommitted_col(view))<i64::from(weekly)*i64::from(content.household.reserve_weeks) {return refused;}
    if let Some(home)=&view.me.home && (home.comfort>=def.comfort&&home.share<=weekly) {return refused;}
    trait_value(view,content,TraitName::Sociability)
}

/// Whether a kind of thing is a furnishing that adds places to the store of a home it stands in.
fn keeps_things(content:&Content,kind:ItemKindId)->bool {
    content.furnishings.iter().find(|furnishing|furnishing.item==kind).is_some_and(|furnishing|content.household.storing.iter().any(|storing|storing.kind==furnishing.kind&&storing.places>0))
}
/// Whether the person's home has no place left in its store and a slot free for something
/// that would give it more: they would stand a chest or a shelf there if they had one,
/// and anyone who makes such things has a buyer in them.
pub(in crate::agent) fn wants_storage(view:&AgentView<'_>,content:&Content)->bool {
    view.me.home.as_deref().is_some_and(|home|home.places_used>=home.places&&home.furnishings.len()<usize::from(content.dwellings[home.dwelling.index()].furnish_slots))
}

fn slotted(view:&AgentView<'_>,content:&Content,name:SkillName)->bool {content.runtime.skill(name).is_some_and(|skill|view.me.skills.iter().any(|held|held.skill==skill))}
fn friends(view:&AgentView<'_>)->Vec<PlayerId> {view.relationships.iter().filter(|relation|relation.friend).map(|relation|relation.player).collect()}
fn believed_dead(view:&AgentView<'_>,content:&Content,player:PlayerId)->bool {belief(view,content,FactName::PlayerAlive,player.0,0).is_some_and(|held|held.value==0)}

/// How well a place suits who the person is: a station for a craft they practise, a
/// room to themself if they are timid, a friend already under its roof.
fn suits(view:&AgentView<'_>,content:&Content,def:&DwellingDef,tenants:&[PlayerId],friends:&[PlayerId])->i32 {
    let trade=def.features.iter().filter(|feature|craft_of(**feature).is_some_and(|craft|slotted(view,content,craft))).count();
    let quiet=def.beds==1&&trait_value(view,content,TraitName::Boldness)<500;
    let company=tenants.iter().any(|tenant|friends.contains(tenant));
    i32::try_from(trade).expect("a dwelling has few features")*2+i32::from(quiet)+i32::from(company)
}

/// What the person reckons a week of a place would cost them once they lived there. An
/// empty place held for one rent between its tenants is reckoned as shared with the
/// friends standing here who have no place in this town, as far as it has beds for them:
/// whoever takes a house with friends about counts on asking them in.
fn reckoned_weekly(view:&AgentView<'_>,content:&Content,quote:&DwellingQuote,friends:&[PlayerId])->u32 {
    let def=&content.dwellings[quote.dwelling.index()];
    if !quote.tenants.is_empty()||friends.is_empty()||content.household.tenure(def.rung).is_none_or(|tenure|tenure.dues!=Dues::Shared) {return quote.weekly;}
    let housed=|who:PlayerId|view.here.life.housing.dwellings.iter().any(|other|other.tenants.contains(&who));
    let company=view.here.players.iter().filter(|seen|friends.contains(&seen.player)&&!housed(seen.player)).count().min(usize::from(def.beds).saturating_sub(1));
    quote.weekly.div_ceil(u32::try_from(company).expect("no more than its beds")+1)
}

/// The door the person would take of those open to them here: the one that suits them
/// best among those their purse covers the pack's weeks of, and the cheapest of those.
/// `than` is the home they have, which only something that suits them better, or as
/// well and more comfortably, is worth leaving.
fn door<'a>(view:&'a AgentView<'_>,content:&Content,spare:u32,than:Option<&HomeStatus>)->Option<&'a DwellingQuote> {
    let quotes=&view.here.life.housing.dwellings;
    if !quotes.iter().any(|quote|quote.open&&quote.due<=spare) {return None;}
    let weeks=i64::from(content.household.reserve_weeks);
    let friends=friends(view);
    let within=|quote:&&DwellingQuote|quote.open&&than.is_none_or(|home|home.dwelling!=quote.dwelling)&&i64::from(spare)>=i64::from(quote.due)+i64::from(reckoned_weekly(view,content,quote,&friends))*(weeks-i64::from(than.is_none())).max(0);
    if !quotes.iter().any(|quote|within(&quote)) {return None;}
    let held=than.map(|home|{let def=&content.dwellings[home.dwelling.index()];(suits(view,content,def,&home.housemates,&friends),home.comfort)});
    quotes.iter().filter(within).map(|quote|(quote,&content.dwellings[quote.dwelling.index()]))
        .map(|(quote,def)|(quote,suits(view,content,def,&quote.tenants,&friends),def.comfort))
        .filter(|(_,suit,comfort)|held.is_none_or(|(now,had)|*suit>now||*suit==now&&*comfort>had))
        .min_by_key(|(quote,suit,_)|(std::cmp::Reverse(*suit),quote.weekly,quote.dwelling)).map(|(quote,..)|quote)
}

pub(super) fn candidates(view:&Deliberation,content:&Content)->Vec<Candidate> {
    let rules=&content.household;
    if rules.tenures.is_empty()||!view.me.alive {return Vec::new();}
    let housing=&view.here.life.housing;
    let spare=uncommitted_col(view);
    let passing=|score:i32,acts:Vec<Act>|Candidate {score,acts,action:None};
    let mut offered=Vec::new();
    // What a dead friend left in a place the person does not live in is fetched when they are there.
    if let Some(left)=housing.dwellings.iter().find(|quote|!quote.left.is_empty()) {
        let room=16usize.saturating_sub(view.me.inventory.iter().filter(|entry|entry.item.is_some()).count());
        let goods:Vec<Good>=left.left.iter().filter(|good|matches!(good,Good::Item {..})).take(room).cloned().collect();
        if !goods.is_empty() {offered.push(passing(BEQUEST,vec![Act::Take {goods:Bundle {goods}}]));}
    }
    let Some(home)=view.me.home.as_deref() else {
        // A door is looked for in the town they last paid to sleep in, while that stay
        // still stands: where their nights are spent is where a home is worth having.
        let slept_here=view.here.inn.as_ref().is_some_and(|stay|stay.fee==0&&stay.minutes<content.tuning.inn_stay_minutes);
        if slept_here && let Some(quote)=door(view,content,spare,None) {offered.push(passing(DOOR,vec![Act::Rent {dwelling:quote.dwelling}]));}
        return offered;
    };
    let def=&content.dwellings[home.dwelling.index()];
    let at_home=def.location==view.me.location;
    // A home they have stopped coming back to is given up from wherever they are, for a
    // door where they are now if one fits.
    if rules.leave_after_nights>0&&home.nights_away>=rules.leave_after_nights {
        let mut acts=vec![Act::MoveOut];
        if let Some(quote)=door(view,content,spare,None) {acts.push(Act::Rent {dwelling:quote.dwelling});}
        offered.push(passing(LEAVE,acts));
        return offered;
    }
    if at_home {
        // Behind, the week of grace is for finding the col. On its last day, still unable
        // to catch up: go somewhere cheaper, or go, before being put out.
        if home.missed>0&&view.time.day>=home.paid_through_day&&u64::from(spare)<u64::from(home.share)+u64::from(home.owed) {
            let mut acts=vec![Act::MoveOut];
            if let Some(quote)=housing.dwellings.iter().filter(|quote|quote.open&&quote.dwelling!=home.dwelling&&quote.weekly<home.share&&quote.due<=spare).min_by_key(|quote|(quote.weekly,quote.dwelling)) {acts.push(Act::Rent {dwelling:quote.dwelling});}
            offered.push(passing(LEAVE,acts));
            return offered;
        }
        if let Some(quote)=door(view,content,spare,Some(home)) {offered.push(passing(DOOR,vec![Act::MoveOut,Act::Rent {dwelling:quote.dwelling}]));}
        let unique=||view.me.inventory.iter().filter(|entry|entry.item.is_some());
        let kind=|entry:&a2_protocol::InventoryEntry|content.items[entry.kind.index()].kind;
        // A weapon kept at home is fetched when the one carried is gone or broken.
        if view.me.weapon.as_ref().is_none_or(|weapon|weapon.durability==0)&&!unique().any(|entry|kind(&entry)==ItemKind::Weapon&&entry.durability>0)&&unique().count()<16
            && let Some(lot)=home.store.iter().find(|lot|lot.by==view.me.id&&matches!(lot.good,Good::Item {..})) {
            offered.push(passing(ARM,vec![Act::Take {goods:Bundle {goods:vec![lot.good.clone()]}}]));
        }
        // A furnishing they hold is stood in a free slot: one that keeps things first when
        // the store has no place left, and otherwise whatever they have.
        let full=wants_storage(view,content);
        if home.furnishings.len()<usize::from(def.furnish_slots) && let Some(entry)=unique().filter(|entry|kind(entry)==ItemKind::Furnishing).min_by_key(|entry|(!(full&&keeps_things(content,entry.kind)),entry.item)) {
            offered.push(passing(FURNISH,vec![Act::Furnish {item:entry.item.expect("a thing of a kind")}]));
        }
        // With no place left and nothing to stand, a chest or shelf from a cleared home is
        // bought if the purse still covers the weeks of rent a home is taken on.
        let reserve=u64::from(home.share)*u64::from(rules.reserve_weeks)+u64::from(home.owed);
        if full&&unique().count()<16&&!unique().any(|entry|keeps_things(content,entry.kind))
            && let Some(lot)=housing.estate.iter().filter(|lot|lot.item.is_some()&&keeps_things(content,lot.kind)&&u64::from(lot.price)+reserve<=u64::from(spare)).min_by_key(|lot|(lot.price,lot.item)) {
            offered.push(passing(CHEST,vec![Act::Buy {vendor:lot.vendor,item:lot.kind,qty:1}]));
        }
        // Gear that is not worn is left at home, but for one weapon to fall back on: once
        // the best of what they hold is what they wear, so that nothing about to be put on
        // is put away instead.
        let promised=|item:ItemId|view.commitments.iter().flat_map(|commitment|&commitment.offered_items).any(|offered|offered.item==item);
        let worn=|item:ItemId|view.me.weapon.as_ref().is_some_and(|weapon|weapon.item==item)||view.me.armor.as_ref().is_some_and(|armor|armor.item==item);
        let spares:Vec<_>=unique().filter(|entry|matches!(kind(entry),ItemKind::Weapon|ItemKind::Armor)).filter_map(|entry|entry.item.map(|item|(kind(&entry),item))).filter(|(_,item)|!worn(*item)&&!promised(*item)).collect();
        let kept=spares.iter().find(|(kind,_)|*kind==ItemKind::Weapon).map(|(_,item)|*item);
        let room=usize::from(home.places.saturating_sub(home.places_used)).min(crate::life::home::MAX_STORE.saturating_sub(home.store.len()));
        let goods:Vec<Good>=spares.iter().filter(|(_,item)|Some(*item)!=kept).map(|(_,item)|Good::Item {item:*item}).take(room).collect();
        let settled=||{let mut worn=Vec::new();crate::agent::actions::equip_owned(view,content,&mut worn);worn.is_empty()};
        if !goods.is_empty()&&settled() {offered.push(passing(STOW,vec![Act::Stow {goods:Bundle {goods}}]));}
        // A friend who is here and has no place in this town is asked in, where a bed is
        // free and the place is not open to all: on the day a week of rent begins, so that
        // someone who said no is not asked again before the next.
        let asked=|to:PlayerId|view.commitments.iter().any(|commitment|commitment.proposer==view.me.id&&commitment.recipient==to&&matches!(commitment.proposal,Proposal::Tenancy {..}));
        let housed=|who:PlayerId|housing.dwellings.iter().any(|quote|quote.tenants.contains(&who));
        let week_begins=home.paid_through_day.wrapping_sub(view.time.day)%7==6;
        if week_begins&&content.household.tenure(def.rung).is_some_and(|tenure|tenure.entry==Entry::Invited)&&housing.dwellings.iter().any(|quote|quote.dwelling==home.dwelling&&quote.vacant>0)&&!view.here.players.is_empty() {
            let friends=friends(view);
            if let Some(to)=view.here.players.iter().map(|seen|seen.player).find(|seen|friends.contains(seen)&&!housed(*seen)&&!asked(*seen)) {
                offered.push(passing(ASK_IN,vec![Act::Propose {to,proposal:Proposal::Tenancy {dwelling:home.dwelling},via:None}]));
            }
        }
        // Home is where the tired go to bed, long before they would pay an inn to.
        if view.me.party.is_none()&&view.me.raid.is_none()&&(view.me.fatigue>=rules.bedtime_fatigue||view.me.hp<view.me.hp_max&&view.me.fatigue>0&&rules.bedtime_fatigue==0) {
            let hours=u8::try_from(mul_div(i64::from(content.tuning.max_episode_minutes),1,60)).expect("rest hours fit").clamp(1,6);
            offered.push(Candidate {score:BED,acts:Vec::new(),action:Some(Action::Rest {hours})});
        }
    }
    // What is theirs goes to the friend they like best, if they like one well enough.
    if view.me.heir.is_none_or(|heir|believed_dead(view,content,heir)) {
        let best=view.relationships.iter().filter(|relation|relation.friend&&relation.affinity>=rules.heir_affinity&&!believed_dead(view,content,relation.player)).min_by_key(|relation|(std::cmp::Reverse(relation.affinity),relation.player)).map(|relation|relation.player);
        if best!=view.me.heir {offered.push(passing(HEIR,vec![Act::NameHeir {heir:best}]));}
    }
    offered
}

#[cfg(test)]
mod tests;

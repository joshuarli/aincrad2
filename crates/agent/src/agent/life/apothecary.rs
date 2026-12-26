//! What the shelf, the pack and the belt would have a person do now: what they use
//! outside a fight, what they hang on the belt before they leave a safe place and where
//! they get it, and what they leave behind to have room. All of it from what they hold,
//! what they believe of where they are going, and what the place they stand in sells.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::Stock;
use a2_content::making::PLAIN;
use a2_content::runtime::{FactName, SkillName};
use a2_content::{Content, ItemKind, Made, RecipeDef, RemedyKind, TraitAbout};
use a2_protocol::{Act, Action, BeltPlace, BoundStep, Bundle, Good, Graded, MAX_ACTS_PER_TURN};
use super::Candidate;
use crate::agent::actions::group_follower;
use crate::agent::craft::{can_follow, shortfall, station_here};
use crate::agent::routes::{hunting_zone, route, zone_danger};
use crate::agent::{belief, Deliberation};
use a2_model::stock::stock_spare;
use crate::view::AgentView;

/// What this person hangs on a belt, in the order they reach for it: what their way of
/// fighting carries, or what anyone does.
fn carry_list<'a>(view:&AgentView<'_>,content:&'a Content)->&'a [RemedyKind] {
    view.me.pack.style.and_then(|style|content.styles.get(usize::from(style))).map(|style|style.carries.as_slice()).filter(|carries|!carries.is_empty()).unwrap_or(&content.apothecary.carries)
}
/// How good a held stack is: its grade and what its item is to a plain one of its kind.
fn worth(content:&Content,held:&Graded)->i64 {a2_model::reckon::remedy_quality(content,held.kind,held.grade)}
/// The best stack held of a kind of remedy, and how many of that kind are held in all.
fn held_of(view:&AgentView<'_>,content:&Content,kind:RemedyKind)->(Option<Graded>,u32) {
    let of_kind=||view.me.larder.pantry.iter().filter(move |held|content.remedy_kind(held.kind)==Some(kind));
    (of_kind().max_by_key(|held|(worth(content,held),std::cmp::Reverse((held.kind,held.grade)))).cloned(),of_kind().map(|held|u32::from(held.qty)).sum())
}
/// The cheapest thing of a kind a shop here sells: who sells it, what it is and what one costs.
fn sold_here(view:&AgentView<'_>,content:&Content,kind:RemedyKind)->Option<(VendorId,ItemKindId,u32)> {
    view.here.vendors.iter().flat_map(|vendor|vendor.stock.iter().map(move |quote|(vendor.vendor,quote)))
        .filter(|(_,quote)|content.runtime.remedy_index(quote.kind).is_some_and(|index|content.remedies[index].kind==kind)).map(|(vendor,quote)|(quote.buy_price,quote.kind,vendor)).min().map(|(price,item,vendor)|(vendor,item,price))
}
/// The first thing of what they would carry that they hold none of: what they are short of.
pub(in crate::agent) fn wanted_remedy(view:&AgentView<'_>,content:&Content)->Option<ItemKindId> {
    let short=carry_list(view,content).iter().copied().find(|kind|held_of(view,content,*kind).1==0)?;
    content.remedies.iter().filter(|remedy|remedy.kind==short&&!content.is_retired(remedy.item)).min_by_key(|remedy|(remedy.potency!=1000,remedy.item)).map(|remedy|remedy.item)
}
fn holds(view:&AgentView<'_>,condition:Option<ConditionId>)->bool {condition.is_some_and(|condition|view.me.conditions.iter().any(|held|held.kind==condition))}
fn slotted(view:&AgentView<'_>,skill:SkillId)->bool {view.me.skills.iter().any(|held|held.skill==skill)}

fn surplus_ingredients<'a>(view:&'a AgentView<'_>,content:&Content)->Vec<&'a Graded> {
    let cooks=[SkillName::Cooking,SkillName::Mixing].into_iter().any(|name|content.runtime.skill(name).is_some_and(|skill|slotted(view,skill)));
    view.me.larder.pantry.iter().filter(|held|!cooks&&content.items[held.kind.index()].kind==ItemKind::Ingredient).collect()
}

// Storage accepts whole carried lots and has both a place limit and an entry limit.
// A home elsewhere supplies no room at the town the person stands in.
fn home_store_room(view:&AgentView<'_>,content:&Content,at:LocationId)->u32 {
    view.me.home.as_deref().filter(|home|content.dwellings[home.dwelling.index()].location==at).map_or(0,|home|
        u32::from(home.places.saturating_sub(home.places_used)).min(u32::try_from(a2_model::reckon::MAX_STORE.saturating_sub(home.store.len())).expect("a store fits")))
}

// Returning must make room for the trip to continue. Public markets and shops are
// considered only at known places with a usable subjective route; home storage
// uses the person's own remaining capacity and the same whole-lot order as packing.
// An instant hub route does not displace a usable destination already stood in.
fn unload_destination(view:&Deliberation,content:&Content)->Option<LocationId> {
    let spare=stock_spare(view,content);
    let raw=surplus_ingredients(view,content);
    let has_stock=spare.iter().any(|amount|*amount>0);
    if !has_stock&&raw.is_empty() {return None;}
    let per=u32::from(content.household.places.stock.max(1));
    view.known_locations(content).iter().map(|id|&content.locations[id.index()]).filter(|place|place.safe&&!content.is_retired(place.id))
        .filter(|place| {
            let room=home_store_room(view,content,place.id);
            let stows=room>0&&(spare.iter().find(|amount|**amount>0).is_some_and(|amount|amount.div_ceil(per)<=room)
                ||raw.first().is_some_and(|held|content.item_places(held.kind,u32::from(held.qty))<=room));
            let sells=match content.runtime.vendors_at(place.id,content.vendors.len()) {
                Some(ids)=>ids.iter().any(|id|!content.is_retired(*id)),
                None=>content.vendors.iter().any(|vendor|vendor.location==place.id&&!content.is_retired(vendor.id)),
            }
                &&(has_stock&&content.stock_market(place.id).is_some()||!raw.is_empty());
            stows||sells
        })
        .filter_map(|place|route(view,content,place.id).map(|(_,minutes)|(minutes,place.id!=view.me.location,place.id))).min().map(|(_,_,place)|place)
}
// A full pack at a place that can take what is surplus is emptied there, whatever the trip does next:
// the return that sent them here only helps if arriving does what it came for.
fn sheds_here(view:&Deliberation,content:&Content)->bool {
    view.me.pack.used>=view.me.pack.places&&!group_follower(view)&&view.me.raid.is_none()&&unload_destination(view,content)==Some(view.me.location)
}
fn share(amount:u32,permille:u16)->u32 {u32::try_from(mul_div(i64::from(amount),i64::from(permille),1000)).expect("a share fits")}

pub(super) fn candidates(view:&Deliberation,content:&Content)->Vec<Candidate> {
    let rules=&content.apothecary;
    if content.remedies.is_empty()||!view.me.alive {return Vec::new();}
    let safe=content.locations[view.me.location.index()].safe;
    let passing=|score:i32,act:Act|Candidate {score,acts:vec![act],action:None};
    let on_self=|held:&Graded|Act::Use {kind:held.kind,grade:held.grade,on:None};
    let condition_of=|held:&Graded|content.remedy(held.kind).and_then(|remedy|remedy.condition);
    let mut offered=Vec::new();
    // Away from a town and badly hurt, what is carried is drunk without waiting for a
    // fight: the slow one first, which costs nothing, and a quick one if the last has passed.
    if !safe&&mul_div(i64::from(view.me.hp),1000,i64::from(view.me.hp_max.max(1)))<i64::from(rules.drink_below) {
        let slow=held_of(view,content,RemedyKind::SlowDraught).0;
        let quick=held_of(view,content,RemedyKind::QuickDraught).0.filter(|_|!holds(view,rules.draught_sick));
        if let Some(held)=slow.or(quick) {offered.push(passing(content.agent_scoring.drink_remedy_priority,on_self(&held)));}
    }
    // A wound nobody has set, and a poultice for it.
    if view.me.injuries.iter().any(|injury|injury.needs_treatment&&!injury.treated&&!injury.permanent) && let Some(held)=held_of(view,content,RemedyKind::Poultice).0 {offered.push(passing(content.agent_scoring.set_wound_priority,on_self(&held)));}
    // Wounds that are mending mend sooner salved. Failing that they are dressed, where
    // another bandage can be had and one is left over for the belt.
    let mending=view.me.injuries.iter().any(|injury|!injury.permanent&&injury.mends.is_some());
    if mending {
        let spare=|kind:RemedyKind|kind!=RemedyKind::Bandage||safe&&held_of(view,content,kind).1>=u32::from(content.agent_scoring.spare_bandage_minimum);
        let tended=[RemedyKind::Salve,RemedyKind::Bandage].into_iter().filter(|kind|spare(*kind)).filter_map(|kind|held_of(view,content,kind).0).collect::<Vec<_>>();
        if !tended.iter().any(|held|holds(view,condition_of(held))) && let Some(held)=tended.iter().find(|held|condition_of(held).is_some()) {offered.push(passing(content.agent_scoring.salve_wound_priority,on_self(held)));}
    }
    // Nerve that has gone is steadied.
    if view.me.stress>=view.me.stress_shaken && let Some(held)=held_of(view,content,RemedyKind::NerveDraught).0 && !holds(view,condition_of(&held)) {offered.push(passing(content.agent_scoring.steady_nerve_priority,on_self(&held)));}
    // Tired enough for bed and carrying the day with them: a sleeping draught first.
    let bedtime=content.household.bedtime_fatigue.max(1);
    if safe&&view.me.fatigue>=bedtime&&u64::from(view.me.stress)*1000>=u64::from(view.me.stress_shaken)*u64::from(content.agent_scoring.sleeping_remedy_stress_share) && let Some(held)=held_of(view,content,RemedyKind::SleepingDraught).0
        && !view.me.conditions.iter().any(|known|content.conditions[known.kind.index()].slot==Some(a2_content::stats::ConditionSlot::Sleep)&&Some(known.kind)==condition_of(&held)) {
        offered.push(passing(content.agent_scoring.sleeping_remedy_priority,on_self(&held)));
    }
    // A full pack returns only where something can be shed. An incapable safe
    // stop can lie on that route, so the return continues there. At the destination
    // packing makes room before the held trip resumes; no useful return means that
    // what will not fit is left where it falls.
    if view.me.pack.used>=view.me.pack.places&&!group_follower(view)&&view.me.raid.is_none()
        && let Some((to,_))=unload_destination(view,content).filter(|town|*town!=view.me.location).and_then(|town|route(view,content,town)) {
        offered.push(Candidate {score:content.agent_scoring.unload_full_pack_priority,acts:Vec::new(),action:Some(Action::Travel {to})});
    }
    // Someone with a turn for tending people, or who goes out in company and holds to
    // the people they go with, gives a slot their trade does not ask for to First Aid.
    let company=view.me.party.as_ref().is_some_and(|party|!party.suspended&&party.members.len()>=2);
    let devoted=company&&rules.aid_devotion>0&&{
        let (leans,far)=content.temperament_level(a2_base::Permille::new(crate::agent::trait_value(view,content,a2_content::runtime::TraitName::Loyalty)));
        leans==a2_content::TemperamentEnd::High&&far>=rules.aid_devotion
    };
    if let Some(skill)=content.runtime.skill(SkillName::FirstAid) && !slotted(view,skill)
        && (devoted||view.me.sheet.traits().any(|(held,_)|content.traits[held.index()].about==TraitAbout::Skill(skill)))
        && view.mind.career.is_none_or(|career|content.careers[career.index()].slot.is_none())
        && !view.me.skills.iter().any(|held|held.slot==1) {
        offered.push(passing(content.agent_scoring.slot_remedy_skill_priority,Act::SetSkillSlot {slot:1,skill}));
    }
    if safe {
        // What a town sells for what ails them: salve for a mending wound, something to sleep on for a heavy day.
        let free=share(super::means(view,content).spare(),rules.spend_share);
        let room=view.me.pack.used<view.me.pack.places;
        let needs=[(mending,RemedyKind::Salve),(u64::from(view.me.stress)*1000>=u64::from(view.me.stress_shaken)*u64::from(content.agent_scoring.sleep_purchase_stress_share),RemedyKind::SleepingDraught)];
        for (needed,kind) in needs {
            if needed&&room&&held_of(view,content,kind).1==0 && let Some((vendor,item,price))=sold_here(view,content,kind).filter(|(_,_,price)|*price<=free) {
                let _=price;
                offered.push(passing(content.agent_scoring.buy_home_remedy_priority,Act::Buy {vendor,item,qty:1}));break;
            }
        }
        // Whoever can make something for the shelf, stands where it is made and holds what it
        // asks makes what they have fewest of, up to what a stall keeps.
        // There are hundreds of such recipes and hardly anyone can follow more than a few, so what they can follow
        // is gone over and the rest only counted.
        use crate::instrumentation::{Stage,Reason as R};
        let shelf=content.runtime.remedy_recipes();
        let mut followed:Vec<&RecipeDef>=Vec::new();
        for &craft in content.runtime.remedy_crafts() {
            if a2_model::craft::craft_proficiency(view,craft).is_some() {followed.extend(a2_model::craft::followed_recipes(view,content,craft));continue;}
            // Without the craft there is what somebody was shown and what anyone can cook.
            let taught=view.me.making.handed_down.iter().map(|handed|handed.recipe).chain(content.runtime.plain_fare_recipes().iter().copied());
            followed.extend(taught.filter_map(|id|content.recipes.get(id.index())).filter(|recipe|recipe.craft==craft));
        }
        followed.retain(|recipe|shelf.binary_search(&recipe.id).is_ok()&&can_follow(view,content,recipe));
        followed.sort_unstable_by_key(|recipe|recipe.id);followed.dedup_by_key(|recipe|recipe.id);
        view.note_amount(Stage::MakingRecipe,Err(R::UnknownRecipe),shelf.len()-followed.len());
        let brew=followed.into_iter().map(|recipe| {
            let Made::Item(kind)=recipe.makes else {panic!("resolved shelf recipe must make an item");};
            (recipe,kind)
        })
            .filter(|(recipe,_)|{
                view.note(Stage::MakingRecipe,None,Ok(()));
                let refusal=match station_here(view,recipe.station) {None=>Some(R::StationUnavailable),Some(fee) if fee>view.me.col=>Some(R::InsufficientCol),Some(_)=>None};
                view.note(Stage::MakingStationCandidate,None,refusal.map_or(Ok(()),Err));if refusal.is_some() {return false;}
                let short=shortfall(view,content,recipe);view.gate(Stage::MakingMaterials,None,short.total()==0,if short.fuel.iter().any(|amount|*amount>0) {R::MissingFuel}else{R::MissingKeys})
            })
            .map(|(recipe,kind)|(view.me.larder.pantry.iter().filter(|held|held.kind==kind).map(|held|u32::from(held.qty)).sum::<u32>(),recipe.id))
            .filter(|(held,_)|*held<u32::from(rules.shelf_stock)).min();
        if let Some((_,recipe))=brew&&view.me.party.is_none()&&view.me.raid.is_none()&&view.me.pack.used<view.me.pack.places {
            offered.push(Candidate {score:content.agent_scoring.brew_remedy_priority,acts:Vec::new(),action:Some(Action::Make {recipe,item:None,patient:None,commission:None})});
        }
    }
    offered
}

/// Where a trip that begins by going to `first` is headed, as far as the plan says: the
/// place it names that the person believes most dangerous.
fn destination(view:&Deliberation,content:&Content,first:LocationId)->LocationId {
    let later=view.mind.intention.iter().flat_map(|intention|intention.steps.iter().skip(usize::from(intention.step))).filter_map(|step|match step {
        BoundStep::Action(Action::Travel {to})|BoundStep::Repeat {action:Action::Travel {to},..}=>Some(*to),
        _=>None,
    });
    std::iter::once(first).chain(later).filter(|place|place.index()<content.locations.len()&&!content.locations[place.index()].safe)
        .max_by_key(|place|(zone_danger(view,content,*place).unwrap_or(0),std::cmp::Reverse(*place))).unwrap_or(first)
}

// A safe first hop can begin held wilderness travel or a return to the prior
// fieldwork site after a detour. Use the same prior travel step as the resumed
// work; unrelated safe travel and a later wilderness step do not ask for packing.
fn packing_destination(view:&Deliberation,content:&Content,first:LocationId)->Option<LocationId> {
    if !content.locations[first.index()].safe {return Some(destination(view,content,first));}
    let intention=view.mind.intention.as_ref()?;
    let target=match intention.steps.get(usize::from(intention.step))? {
        BoundStep::Action(Action::Travel {to})|BoundStep::Repeat {action:Action::Travel {to},..}=>Some(*to),
        BoundStep::Action(action)|BoundStep::Repeat {action,..}
            if matches!(action,Action::Hunt {..}|Action::Explore|Action::Forage {..}|Action::Fish {..}|Action::Stalk {..})=>
                intention.steps.iter().take(usize::from(intention.step)).rev().find_map(|step|match step {
                    BoundStep::Action(Action::Travel {to})=>Some(*to),_=>None,
                }),
        _=>return None,
    }?;
    if content.locations[target.index()].safe||route(view,content,target).is_none_or(|(hop,_)|hop!=first) {return None;}
    Some(destination(view,content,target))
}

/// Packing: before leaving a safe place, the acts that take from the home's store and
/// from the shops here what the trip asks for, hang it on the belt, and make room for
/// what will be brought back. `action` is what the turn is about to do. Someone who
/// follows another packs for where people of their strength hunt, since nobody has told
/// them more. Nothing is added that would not fit in the turn.
pub(in crate::agent) fn pack(view:&Deliberation,content:&Content,action:&Action,acts:&mut Vec<Act>) {
    let rules=&content.apothecary;
    if content.remedies.is_empty()||rules.belt_places==0||!view.me.alive {return;}
    let here=view.me.location;
    if !content.locations[here.index()].safe {return;}
    let leaving=match action {Action::Travel {to}=>packing_destination(view,content,*to),_=>None};
    let unload_only=leaving.is_none()&&sheds_here(view,content);
    let Some(to)=leaving.or_else(||if group_follower(view)&&!view.me.pack.packed {hunting_zone(view,content,false)}else{None}).or(unload_only.then_some(here)) else {return;};
    // How much: by how far the place is believed to be above them, whether anyone comes
    // along, and how far it is to go back for more.
    let margin=u32::try_from((zone_danger(view,content,to).unwrap_or(i32::from(view.me.level))-i32::from(view.me.level)).clamp(0,i32::from(rules.belt_places))).expect("clamped");
    let alone=view.me.raid.is_none()&&view.me.party.as_ref().is_none_or(|party|party.suspended||party.members.len()<2);
    let far=route(view,content,to).is_some_and(|(_,minutes)|minutes>u32::from(rules.far_minutes));
    let places=usize::try_from((u32::from(rules.kit_places)+margin+u32::from(alone)).min(u32::from(rules.belt_places))).expect("a belt fits");
    let venom=belief(view,content,FactName::ZoneVenom,u32::from(to.0),0).is_some_and(|held|held.value==1&&held.confidence.get()>=content.tuning.assumption_confidence);
    let mut list:Vec<RemedyKind>=Vec::new();
    for kind in rules.against_venom.iter().filter(|_|venom).chain(carry_list(view,content)) {
        // Fire burns everyone on the ground it lands on: nobody takes it into company.
        if !list.contains(kind)&&(alone||*kind!=RemedyKind::FireFlask) {list.push(*kind);}
    }
    // A missile weapon needs its ammunition first: arrows for a bow, stones for a sling.
    if let Some(weapon) = view.me.weapon.as_ref() {
        if let Some(weapon_type) = content.items.get(weapon.kind.index()).and_then(|item| item.weapon_type) {
            if let Some(name) = content.weapon_types.get(weapon_type.index()).map(|def| def.name.as_str()) {
                let ammo = if name.contains("bow") { Some(RemedyKind::Arrow) } else if name.contains("sling") { Some(RemedyKind::SlingStone) } else { None };
                if let Some(ammo) = ammo && !list.contains(&ammo) { list.insert(0, ammo); }
            }
        }
    }
    list.truncate(places);
    // Emptying a full pack is not a trip, so nothing is hung or bought for one.
    if unload_only {list.clear();}
    let home=view.me.home.as_deref().filter(|home|content.dwellings[home.dwelling.index()].location==here);
    let mut budget=share(super::discretionary_col(view,content,acts),rules.spend_share);
    let mut free=u32::from(view.me.pack.places.saturating_sub(view.me.pack.used));
    let mut taken=Vec::new();
    // For each thing of the list: how many are held, how many are wanted, and the place it would hang from.
    let mut plan:Vec<(RemedyKind,u32,u32,Option<(ItemKindId,u8)>)>=Vec::new();
    for &kind in &list {
        let per=content.remedies.iter().find(|remedy|remedy.kind==kind).map_or(1,|remedy|u32::from(content.per_place(remedy.item)));
        let wanted=(u32::from(rules.kit_units)+margin*u32::from(rules.units_per_danger)+u32::from(far)).min(per);
        let (best,mut have)=held_of(view,content,kind);
        let mut place=best.as_ref().map(|held|(held.kind,held.grade));
        // First what is kept at home, the best of it.
        if have<wanted && let Some(home)=home {
            let kept=home.store.iter().filter(|lot|lot.by==view.me.id).filter_map(|lot|match &lot.good {Good::Graded {kind:item,grade,qty} if content.remedy_kind(*item)==Some(kind)=>Some(Graded {kind:*item,grade:*grade,qty:*qty}),_=>None})
                .max_by_key(|held|(worth(content,held),std::cmp::Reverse((held.kind,held.grade))));
            if let Some(kept)=kept&&free>0 {
                let qty=u16::try_from(u32::from(kept.qty).min(wanted-have)).expect("no more than was kept");
                taken.push(Good::Graded {kind:kept.kind,grade:kept.grade,qty});
                have+=u32::from(qty);free-=1;
                if place.is_none_or(|held|worth(content,&Graded {kind:held.0,grade:held.1,qty:1})<worth(content,&kept)) {place=Some((kept.kind,kept.grade));}
            }
        }
        plan.push((kind,have,wanted,place));
    }
    // Then what the town sells, as far as what is to spare goes: one of everything on the
    // list before a second of anything, since a belt with one thing on it is one answer.
    let mut bought:Vec<(VendorId,ItemKindId,u32)>=Vec::new();
    for breadth in [true,false] {
        for (kind,have,wanted,place) in &mut plan {
            let short=if breadth {u32::from(*have==0)} else {wanted.saturating_sub(*have)};
            let Some((vendor,item,price))=sold_here(view,content,*kind).filter(|(_,_,price)|*price>0&&short>0) else {continue;};
            let qty=short.min(budget/price);
            if qty==0||!(free>0||place.is_some_and(|held|held==(item,PLAIN))) {continue;}
            match bought.iter_mut().find(|(_,known,_)|*known==item) {Some(entry)=>entry.2+=qty,None=>bought.push((vendor,item,qty))}
            budget-=qty*price;*have+=qty;
            if place.is_none() {*place=Some((item,PLAIN));free=free.saturating_sub(1);}
        }
    }
    let belt:Vec<BeltPlace>=plan.iter().filter_map(|(_,_,_,place)|place.map(|(kind,grade)|BeltPlace {kind,grade})).collect();
    let bought:Vec<Act>=bought.into_iter().map(|(vendor,item,qty)|Act::Buy {vendor,item,qty:u16::try_from(qty).expect("a few")}).collect();
    // Room for what will be brought back: what the trip has no use for is put by at home,
    // or sold where there is no home to keep it in.
    let mut shed=Vec::new();
    let mut sold=Vec::new();
    if free<u32::from(rules.loot_room) {
        let spare=stock_spare(view,content);
        let per=u32::from(content.household.places.stock.max(1));
        let wanted=u32::from(rules.loot_room);
        // Whoever does not cook has no use on the road for what a cook would.
        let stocks:Vec<(Stock,u16)>=Stock::ALL.iter().map(|stock|(*stock,u16::try_from(spare[stock.index()]).unwrap_or(u16::MAX))).filter(|(_,amount)|*amount>0).collect();
        let raw=surplus_ingredients(view,content);
        let (mut kept_stocks,mut kept_raw)=(0,0);
        if home.is_some() {
            let mut room=home_store_room(view,content,here);
            for &(stock,amount) in &stocks {
                let needs=u32::from(amount).div_ceil(per);
                if room<needs||free>=wanted {break;}
                shed.push(Good::Stock {stock,amount});room-=needs;free+=needs;kept_stocks+=1;
            }
            for held in &raw {
                let needs=content.item_places(held.kind,u32::from(held.qty));
                if room<needs||free>=wanted {break;}
                shed.push(Good::Graded {kind:held.kind,grade:held.grade,qty:held.qty});room-=needs;free+=needs;kept_raw+=1;
            }
        }
        // What a home has no room for, or there is no home to keep, is sold to whoever here buys it.
        if free<wanted && let Some(vendor)=view.here.vendors.iter().map(|vendor|vendor.vendor).min() {
            if view.here.life.market.is_some() {
                for &(stock,amount) in stocks.iter().skip(kept_stocks) {
                    if free>=wanted {break;}
                    sold.push(Act::SellStock {vendor,stock,amount});free+=u32::from(amount).div_ceil(per);
                }
            }
            let mut gone:Vec<ItemKindId>=Vec::new();
            for held in raw.iter().skip(kept_raw) {
                if free>=wanted {break;}
                // A kind partly put by is left alone: what is sold is all that is carried of it.
                if gone.contains(&held.kind)||shed.iter().any(|good|matches!(good,Good::Graded {kind,..} if *kind==held.kind)) {continue;}
                let of_kind=||view.me.larder.pantry.iter().filter(|other|other.kind==held.kind);
                let qty:u32=of_kind().map(|other|u32::from(other.qty)).sum();
                sold.push(Act::Sell {vendor,item:held.kind,qty:u16::try_from(qty).unwrap_or(u16::MAX)});
                free+=of_kind().map(|other|content.item_places(other.kind,u32::from(other.qty))).sum::<u32>();gone.push(held.kind);
            }
        }
    }
    let hung:Vec<(ItemKindId,u8)>=view.me.pack.belt.iter().map(|held|(held.kind,held.grade)).collect();
    let rehang=!belt.is_empty()&&(!view.me.pack.packed||hung!=belt.iter().map(|place|(place.kind,place.grade)).collect::<Vec<_>>());
    let needed=usize::from(!taken.is_empty())+bought.len()+usize::from(rehang)+usize::from(!shed.is_empty())+sold.len();
    if acts.len()+needed>MAX_ACTS_PER_TURN {return;}
    if !taken.is_empty() {acts.push(Act::Take {goods:Bundle {goods:taken}});}
    acts.extend(bought);
    if rehang {acts.push(Act::Belt {places:belt});}
    if !shed.is_empty() {acts.push(Act::Stow {goods:Bundle {goods:shed}});}
    acts.extend(sold);
}

#[cfg(test)]
mod tests;

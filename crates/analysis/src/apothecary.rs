//! What the shelf, the pack and the belt came to in a world, counted from what each
//! person's use of them left on their own record.

use std::collections::BTreeMap;
use a2_base::fixed::mul_div;
use a2_content::runtime::SkillName;
use a2_content::{Content, RemedyKind};
use a2_protocol::Good;
use a2_sim::life::apothecary::{pack_places, pack_used};
use a2_sim::World;

/// Writes `apothecary.*` and `pack.*`. Nothing is written for a pack with no shelf.
pub(crate) fn measure(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) {
    if content.remedies.is_empty() {return;}
    let sum=|of:&dyn Fn(&a2_sim::life::Shelf)->i64|world.players.iter().map(|player|of(&player.apothecary.shelf)).sum::<i64>();
    // Uses in fights and out of them, by kind, over everyone who ever lived.
    let (mut fought,mut kinds)=(0i64,0i64);
    for &kind in RemedyKind::ALL {
        let (used,out)=(sum(&|shelf|i64::from(shelf.used[kind.index()])),sum(&|shelf|i64::from(shelf.used_out[kind.index()])));
        if used>0 {values.insert(format!("apothecary.used.{}",kind.name()),used);kinds+=1;}
        if out>0 {values.insert(format!("apothecary.used_outside.{}",kind.name()),out);}
        fought+=used;
    }
    values.insert("apothecary.used_in_fights".into(),fought);
    values.insert("apothecary.kinds_used_in_fights".into(),kinds);
    if fought>0 {
        values.insert("apothecary.quick_draught_share_permille".into(),mul_div(sum(&|shelf|i64::from(shelf.used[RemedyKind::QuickDraught.index()])),1000,fought));
        values.insert("apothecary.from_packed_belt_permille".into(),mul_div(sum(&|shelf|i64::from(shelf.packed)),1000,fought));
    }
    // A bandage goes on only what bleeds and an antidote down only the poisoned, so each use is a treatment.
    values.insert("apothecary.treated_in_fights".into(),sum(&|shelf|i64::from(shelf.treated)));
    let (made,bought)=(sum(&|shelf|i64::from(shelf.made)),sum(&|shelf|i64::from(shelf.bought)));
    values.insert("apothecary.made".into(),made);values.insert("apothecary.bought".into(),bought);
    if made+bought>0 {values.insert("apothecary.made_share_permille".into(),mul_div(made,1000,made+bought));}
    values.insert("apothecary.lives_saved".into(),sum(&|shelf|i64::from(shelf.saved)));
    values.insert("apothecary.ran_out".into(),sum(&|shelf|i64::from(shelf.ran_out)));
    // The belts of the living: how many carry anything, how many different belts there are,
    // and how many of those are each carried by a tenth of the living.
    let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()).collect();
    let mut belts=BTreeMap::<Vec<RemedyKind>,i64>::new();
    for player in &living {
        let mut hung:Vec<RemedyKind>=player.apothecary.belt.iter().filter_map(|place|content.remedy_kind(place.0)).collect();
        hung.sort();
        if !hung.is_empty() {*belts.entry(hung).or_default()+=1;}
    }
    values.insert("apothecary.belts.carried".into(),belts.values().sum());
    // What hangs on the belts of the living and what they carry in all, by kind.
    for &kind in RemedyKind::ALL {
        let hung=living.iter().filter(|player|player.apothecary.belt.iter().any(|place|content.remedy_kind(place.0)==Some(kind))).count() as i64;
        let held:i64=living.iter().flat_map(|player|&player.larder.pantry).filter(|held|content.remedy_kind(held.kind)==Some(kind)).map(|held|i64::from(held.qty)).sum();
        if hung>0 {values.insert(format!("apothecary.belt.{}",kind.name()),hung);}
        if held>0 {values.insert(format!("apothecary.carried.{}",kind.name()),held);}
    }
    values.insert("apothecary.belts.distinct".into(),belts.len() as i64);
    values.insert("apothecary.belts.by_a_tenth".into(),belts.values().filter(|count|**count*10>=living.len() as i64).count() as i64);
    // First aid: who has given it a slot, what they did for others in fights, and whom they kept alive.
    let aid=content.runtime.skill(SkillName::FirstAid);
    values.insert("apothecary.first_aid.slotted".into(),world.players.iter().filter(|player|aid.is_some_and(|skill|player.slots.contains(&Some(skill)))).count() as i64);
    values.insert("apothecary.first_aid.treatments_in_fights".into(),world.players.iter().filter(|player|aid.is_some_and(|skill|player.slots.contains(&Some(skill)))).map(|player|i64::from(player.apothecary.shelf.aided)).sum());
    values.insert("apothecary.first_aid.lives_saved".into(),sum(&|shelf|i64::from(shelf.lives)));
    values.insert("apothecary.treatments_of_others_in_fights".into(),sum(&|shelf|i64::from(shelf.aided)));
    values.insert("apothecary.vitality_restored_to_others".into(),sum(&|shelf|i64::from(shelf.restored)));
    values.insert("apothecary.treatments_of_others_outside".into(),sum(&|shelf|i64::from(shelf.aided_out)));
    // The pack: how full the living carry it, who is at its limit, what was left for want of
    // a place, and what is kept at home beyond it.
    let bounded:Vec<(i64,i64)>=living.iter().map(|player|(i64::from(pack_used(content,player)),i64::from(pack_places(content,player)))).filter(|(_,places)|*places<i64::from(u32::MAX)).collect();
    if !bounded.is_empty() {
        values.insert("pack.used_mean_permille".into(),mul_div(bounded.iter().map(|(used,places)|mul_div(*used,1000,(*places).max(1))).sum::<i64>(),1,bounded.len() as i64));
        values.insert("pack.full".into(),bounded.iter().filter(|(used,places)|used>=places).count() as i64);
    }
    // What the living fill their packs with, in places: loose stacks, remedies and tools, food and
    // ingredients, bulk, and made parts. Spare things of their own are the rest.
    let places=&content.household.places;
    let (mut stacks,mut shelf,mut food,mut bulk,mut parts)=(0i64,0i64,0i64,0i64,0i64);
    for player in &living {
        stacks+=player.inventory.iter().map(|(kind,qty)|i64::from(content.item_places(*kind,u32::from(*qty)))).sum::<i64>();
        for held in &player.larder.pantry {*(if content.remedy(held.kind).is_some() {&mut shelf} else {&mut food})+=i64::from(content.item_places(held.kind,u32::from(held.qty)));}
        bulk+=player.making.stocks.iter().map(|held|i64::from(places.bulk(*held))).sum::<i64>();
        parts+=player.making.parts.iter().map(|held|i64::from(places.made(*held))).sum::<i64>();
    }
    for (name,taken) in [("stacks",stacks),("remedies",shelf),("food",food),("bulk",bulk),("parts",parts)] {values.insert(format!("pack.places.{name}"),taken);}
    values.insert("pack.places.all".into(),bounded.iter().map(|(used,_)|*used).sum());
    values.insert("pack.left_behind".into(),sum(&|shelf|i64::from(shelf.left)));
    values.insert("pack.full_trips".into(),sum(&|shelf|i64::from(shelf.full_trips)));
    values.insert("pack.people_ended_a_trip_full".into(),world.players.iter().filter(|player|player.apothecary.shelf.full_trips>0).count() as i64);
    values.insert("pack.stows".into(),sum(&|shelf|i64::from(shelf.stowed)));
    values.insert("pack.people_who_stowed".into(),world.players.iter().filter(|player|player.apothecary.shelf.stowed>0).count() as i64);
    values.insert("pack.trips".into(),world.players.iter().map(|player|i64::from(player.apothecary.trips)).sum());
    // Whoever has a home and keeps there, with what they carry, more than their pack holds.
    let kept=|player:&a2_sim::state::Player|player.home.dwelling.map_or(0,|dwelling|world.dwellings[dwelling.index()].store.iter().filter(|lot|lot.by==player.id).map(|lot|i64::from(a2_sim::life::places(content,&lot.good))).sum::<i64>());
    values.insert("pack.housed_keeping_more_than_a_pack".into(),living.iter().filter(|player|player.home.dwelling.is_some()&&kept(player)+i64::from(pack_used(content,player))>i64::from(pack_places(content,player))).count() as i64);
    values.insert("pack.store_places_held".into(),living.iter().map(|player|kept(player)).sum());
    values.insert("pack.remedies_in_stores".into(),world.dwellings.iter().flat_map(|state|&state.store).filter(|lot|matches!(&lot.good,Good::Graded {kind,..} if content.remedy(*kind).is_some())).count() as i64);
}

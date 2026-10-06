//! What medicine came to in a world: wounds dressed and by whom, what went bad and what
//! became of it, who bled out, what tending people paid, and what foraging turned up.
//! Counted from what each person's part in it left on their own record, and from the chronicle.

use std::collections::BTreeMap;
use a2_base::fixed::mul_div;
use a2_content::runtime::{CareerName, SkillName};
use a2_content::{Content, RemedyKind};
use a2_sim::World;

/// The words a quality of dressing is counted under, crude first.
const QUALITY:[&str;5]=["crude","rough","sound","good","fine"];

/// What a death that no fight ended is counted as having been caused by.
pub(crate) fn death_cause(content:&Content,value:i32)->Option<&'static str> {
    let noncombat=content.monsters.len().checked_add(content.bosses.len())?;
    match usize::try_from(value).ok()?.checked_sub(noncombat)? {
        0=>Some("trap"),1=>Some("bled-out"),2=>Some("infection"),3=>Some("unknown"),_=>None,
    }
}

/// Writes `medicine.*`. Nothing is written for a pack with no medicine.
pub(crate) fn measure(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) {
    if !content.medicine.on() {return;}
    let sum=|of:&dyn Fn(&a2_sim::life::Casebook)->i64|world.players.iter().map(|player|of(&player.medicine.tally)).sum::<i64>();
    // What the chronicle counted of each kind, read before anything here is written.
    let counted:BTreeMap<String,i64>=values.iter().filter(|(name,_)|name.starts_with("events.")).map(|(name,count)|(name.clone(),*count)).collect();
    let events=|name:&str|counted.get(&format!("events.{name}")).copied().unwrap_or(0);
    // Deaths, by what ended them.
    let (deaths,bled,infected)=(events("death"),events("bled-out"),events("died-of-infection"));
    values.insert("medicine.deaths.bled_out".into(),bled);
    values.insert("medicine.deaths.infection".into(),infected);
    if deaths>0 {
        values.insert("medicine.deaths.bled_out_share_permille".into(),mul_div(bled,1000,deaths));
        values.insert("medicine.deaths.infection_share_permille".into(),mul_div(infected,1000,deaths));
    }
    // Wounds dressed: by the wounded themselves, by someone else, and by a town's healer, at each quality.
    let (mut own,mut others)=(0i64,0i64);
    for (at,word) in QUALITY.iter().enumerate() {
        let (mine,theirs)=(sum(&|tally|i64::from(tally.dressed_own[at])),sum(&|tally|i64::from(tally.dressed_others[at])));
        values.insert(format!("medicine.dressed.own_hand.{word}"),mine);
        values.insert(format!("medicine.dressed.by_another.{word}"),theirs);
        own+=mine;others+=theirs;
    }
    let town=sum(&|tally|i64::from(tally.town_dressed));
    values.insert("medicine.dressed.own_hand".into(),own);
    values.insert("medicine.dressed.by_another".into(),others);
    values.insert("medicine.dressed.by_town_healer".into(),town);
    values.insert("medicine.dressed.in_fights".into(),sum(&|tally|i64::from(tally.fight_dressed)));
    // Those dressed by someone else: how many of them by a hand with first aid slotted when the world ended.
    let aid=content.runtime.skill(SkillName::FirstAid);
    let practised=|player:&&a2_sim::state::Player|aid.is_some_and(|skill|player.slots.contains(&Some(skill)));
    values.insert("medicine.dressed.by_another.with_first_aid".into(),world.players.iter().filter(practised).map(|player|player.medicine.tally.dressed_others.iter().map(|count|i64::from(*count)).sum::<i64>()).sum());
    // What went bad and what became of it.
    values.insert("medicine.infections".into(),sum(&|tally|i64::from(tally.infections)));
    values.insert("medicine.infections.worsened".into(),events("infection-worsened"));
    values.insert("medicine.infections.ended_by_a_hand".into(),sum(&|tally|i64::from(tally.cured)));
    values.insert("medicine.infections.ended".into(),events("infection-cured")+events("infection-cured-by"));
    values.insert("medicine.limbs.taken".into(),events("limb-taken")+events("limb-taken-by"));
    values.insert("medicine.limbs.lost_to_rot".into(),events("limb-lost-to-rot"));
    values.insert("medicine.bleeds.stopped".into(),events("bleeding-stopped")+events("bleeding-stopped-by"));
    values.insert("medicine.bleeds.stopped_by_another".into(),events("bleeding-stopped-by"));
    let living=||world.players.iter().filter(|player|player.is_alive());
    values.insert("medicine.living.open_wounds".into(),living().map(|player|player.fighting.injuries.iter().filter(|wound|wound.open(world.time)).count() as i64).sum());
    values.insert("medicine.living.infected".into(),living().filter(|player|world.infection_stage(player).is_some()).count() as i64);
    // The medkit: who took one out of town, and on how many of all the trips anyone made.
    let trips:i64=world.players.iter().map(|player|i64::from(player.apothecary.trips)).sum();
    let kit_trips=sum(&|tally|i64::from(tally.kit_trips));
    values.insert("medicine.medkit.people_who_carried_one_out".into(),world.players.iter().filter(|player|player.medicine.tally.kit_trips>0).count() as i64);
    values.insert("medicine.medkit.trips_with_one".into(),kit_trips);
    if trips>0 {values.insert("medicine.medkit.trips_share_permille".into(),mul_div(kit_trips,1000,trips));}
    values.insert("medicine.medkit.carried_by_the_living".into(),living().filter(|player|player.larder.pantry.iter().any(|held|content.remedy_kind(held.kind)==Some(RemedyKind::Medkit))).count() as i64);
    // Care for pay: practices, patients, and what a medic earned of it beside what a hunter was paid.
    values.insert("medicine.practices.opened".into(),events("practice-opened"));
    values.insert("medicine.practices.kept".into(),living().filter(|player|player.medicine.practice.is_some()).count() as i64);
    values.insert("medicine.patients.seen_by_medics".into(),sum(&|tally|i64::from(tally.patients)));
    values.insert("medicine.patients.seen_by_town_healers".into(),events("healer-visited"));
    values.insert("medicine.fees.to_medics".into(),sum(&|tally|i64::from(tally.fees)));
    values.insert("medicine.fees.to_town_healers".into(),sum(&|tally|i64::from(tally.paid_town)));
    let of_career=|name:CareerName|{let career=content.runtime.career(name);world.players.iter().filter(move |player|career.is_some()&&player.mind.career==career)};
    let medics=of_career(CareerName::Medic).count() as i64;
    values.insert("medicine.medics".into(),medics);
    values.insert("medicine.medics.living".into(),of_career(CareerName::Medic).filter(|player|player.is_alive()).count() as i64);
    // What shops paid someone for everything they sold, which is what a hunt brings in.
    let sold=|player:&a2_sim::state::Player|player.making.dealings.earned.iter().map(|col|i64::from(*col)).sum::<i64>();
    if medics>0 {
        values.insert("medicine.medics.fees_mean".into(),mul_div(of_career(CareerName::Medic).map(|player|i64::from(player.medicine.tally.fees)).sum(),1,medics));
        values.insert("medicine.medics.sold_to_shops_mean".into(),mul_div(of_career(CareerName::Medic).map(sold).sum(),1,medics));
        values.insert("medicine.medics.wallet_mean".into(),mul_div(of_career(CareerName::Medic).map(|player|i64::from(player.wallet)).sum(),1,medics));
    }
    let hunters=of_career(CareerName::Hunter).count() as i64;
    if hunters>0 {
        values.insert("medicine.hunters.sold_to_shops_mean".into(),mul_div(of_career(CareerName::Hunter).map(sold).sum(),1,hunters));
        values.insert("medicine.hunters.wallet_mean".into(),mul_div(of_career(CareerName::Hunter).map(|player|i64::from(player.wallet)).sum(),1,hunters));
    }
    // Foraging.
    let minutes=sum(&|tally|i64::from(tally.forage_minutes));
    values.insert("medicine.forage.hours".into(),mul_div(minutes,1,60));
    values.insert("medicine.forage.people".into(),world.players.iter().filter(|player|player.medicine.tally.forage_minutes>0).count() as i64);
    values.insert("medicine.forage.things_found".into(),sum(&|tally|i64::from(tally.foraged)));
    values.insert("medicine.forage.hidden_places_found".into(),sum(&|tally|i64::from(tally.forage_finds)));
    let foraging=content.runtime.skill(SkillName::Foraging);
    values.insert("medicine.forage.skill_slotted".into(),world.players.iter().filter(|player|foraging.is_some_and(|skill|player.slots.contains(&Some(skill)))).count() as i64);
}

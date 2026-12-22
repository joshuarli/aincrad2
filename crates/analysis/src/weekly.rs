//! Compact current-state samples. The caller owns cadence and persistence; no history is added to the world.
use a2_base::{SimTime,Stock,ids::{ItemKindId,LocationId,SkillId,VendorId}};
use a2_content::runtime::SkillName;
use a2_sim::World;
use serde::{Deserialize,Serialize};
use crate::statistics::percentile;

/// Quantiles use the same lower-rank integer definition as other analysis measures.
/// An empty population has no quantiles; zero remains a real observed value.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Quantiles {pub p10:u32,pub p50:u32,pub p90:u32}
fn quantiles(values:&[u32])->Option<Quantiles> {
    Some(Quantiles {p10:percentile(values,10)?,p50:percentile(values,50)?,p90:percentile(values,90)?})
}

/// Population means the living currently standing on this floor, including people away from their home.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Floor {pub floor:u8,pub alive:u32,pub levels:Option<Quantiles>,pub purses:Option<Quantiles>,pub housed:u32,pub fed:u32,pub hurt:u32,pub infected:u32,pub beliefs:u32}

/// Practitioners are living people with this skill slotted or with its career adopted.
/// Output is cumulative over all retained lives, including deceased producers and former practitioners.
/// Craft output counts finished works, fishing counts catches, and first aid counts wounds dressed.
/// These existing lifetime counters saturate at their simulation-defined limits.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Trade {pub skill:SkillId,pub practitioners:u32,pub output_total:u64}

/// The authored shelf price, before any buyer-specific bargaining. This is static within a pack.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct ShelfPrice {pub vendor:VendorId,pub item:ItemKindId,pub price:u32}

/// Authored service and shelf prices are static. Stock prices are this calendar week's runtime
/// market prices in Stock::ALL order, before any buyer-specific bargaining; no market means None.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Town {pub location:LocationId,pub authored_inn_price:u32,pub authored_kitchen_fee:u16,pub authored_bathhouse_fee:Option<u32>,pub authored_shelf_prices:Vec<ShelfPrice>,pub stock_prices:Option<[u32;5]>}

/// Ordered by ascending floor number, skill ID and town location ID. Size depends on the pack,
/// never the population or decision count; only the caller's number of saved samples grows.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Row {pub time:SimTime,pub floors:Vec<Floor>,pub trades:Vec<Trade>,pub towns:Vec<Town>}

pub fn project(world:&World)->Row {
    let content=&world.content;
    let mut floors:Vec<_>=content.floors.iter().map(|floor|{
        let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()&&floor.locations.contains(&player.body.location)).collect();
        let count=|predicate:&dyn Fn(&a2_sim::state::Player)->bool|u32::try_from(living.iter().filter(|player|predicate(player)).count()).expect("population fits");
        Floor {floor:floor.number,alive:u32::try_from(living.len()).expect("population fits"),
            levels:quantiles(&living.iter().map(|player|u32::from(player.body.level)).collect::<Vec<_>>()),
            purses:quantiles(&living.iter().map(|player|player.wallet).collect::<Vec<_>>()),
            housed:count(&|player|player.home.dwelling.is_some()),
            fed:count(&|player|content.fare.as_ref().is_some_and(|fare|player.conditions.iter().any(|held|held.kind==fare.fed&&held.until>world.time))),
            hurt:count(&|player|player.body.hp<player.body.hp_max||!player.fighting.injuries.is_empty()),
            infected:count(&|player|world.infection_stage(player).is_some()),
            beliefs:living.iter().map(|player|u32::try_from(player.beliefs.len()).expect("belief count fits")).sum()}
    }).collect();
    floors.sort_by_key(|floor|floor.floor);
    let mut trades:Vec<_>=a2_sim::life::crafting::CRAFTS.into_iter().chain([SkillName::Fishing,SkillName::FirstAid]).filter_map(|name|{
        let skill=content.runtime.skill(name)?;
        let practitioners=u32::try_from(world.players.iter().filter(|player|player.is_alive()&&(player.slots.contains(&Some(skill))||player.mind.career.is_some_and(|career|content.careers[career.index()].slot==Some(skill)))).count()).expect("population fits");
        let output_total=world.players.iter().map(|player|match name {
            SkillName::Fishing=>u64::from(player.larder.angling.caught),
            SkillName::FirstAid=>player.medicine.tally.dressed_own.iter().chain(&player.medicine.tally.dressed_others).map(|count|u64::from(*count)).sum(),
            _=>player.making.works.made[a2_sim::life::crafting::CRAFTS.iter().position(|craft|*craft==name).expect("a producing craft")].iter().map(|count|u64::from(*count)).sum(),
        }).sum();
        Some(Trade {skill,practitioners,output_total})
    }).collect();
    trades.sort_by_key(|trade|trade.skill);
    let mut towns:Vec<_>=content.towns.iter().map(|town|{
        let mut authored_shelf_prices:Vec<_>=content.vendors.iter().filter(|vendor|vendor.location==town.location).flat_map(|vendor|vendor.stock.iter().map(move |stock|ShelfPrice {vendor:vendor.id,item:stock.item,price:stock.price})).collect();
        authored_shelf_prices.sort_by_key(|price|(price.vendor,price.item));
        Town {location:town.location,authored_inn_price:content.locations[town.location.index()].inn_price,authored_kitchen_fee:town.kitchen_fee,authored_bathhouse_fee:town.bathhouse_fee,authored_shelf_prices,
            stock_prices:content.stock_market(town.location).map(|_|std::array::from_fn(|at|world.stock_price(town.location,Stock::ALL[at]).expect("authored market has each stock")))}
    }).collect();
    towns.sort_by_key(|town|town.location);
    Row {time:world.time,floors,trades,towns}
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{DwellingId,EventId};
    use a2_sim::state::{ActiveCondition,Life};
    fn world()->World {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=12;content.population.cast=false;
        let battle=a2_cardinal::battle::compile_battle_unlocked(&root).unwrap().0;
        crate::test_run::told_world(&content,&battle,1)
    }

    #[test]
    fn current_floor_samples_exclude_dead_estates_and_empty_floors_have_no_quantiles() {
        let mut world=world();let first=world.content.floors[0].clone();let second=world.content.floors[1].clone();let belief=world.players[0].beliefs[0].clone();
        for (at,player) in world.players.iter_mut().enumerate() {
            player.body.location=first.locations[0];player.body.level=u8::try_from(at+1).unwrap();player.wallet=u32::try_from(at*10).unwrap();player.home.dwelling=None;player.fighting.injuries.clear();player.body.hp=player.body.hp_max;player.conditions.clear();player.beliefs.clear();
        }
        world.players[10].body.location=second.locations[0];
        world.players[11].life=Life::Dead {at:SimTime::ZERO,event:EventId(0)};world.players[11].wallet=1_000_000;
        world.players[0].beliefs=vec![belief.clone()].into();world.players[1].beliefs=vec![belief.clone();3].into();world.players[11].beliefs=vec![belief;20].into();
        world.players[0].home.dwelling=Some(DwellingId(0));world.players[1].body.hp-=1;
        let fed=world.content.fare.as_ref().unwrap().fed;
        let infection=world.content.medicine.stages[0];
        world.players[0].conditions.push(ActiveCondition {kind:fed,grade:2,until:SimTime(100)});
        world.players[2].conditions.push(ActiveCondition {kind:infection,grade:1,until:SimTime(100)});
        world.players[3].conditions.push(ActiveCondition {kind:fed,grade:2,until:SimTime::ZERO});
        let row=project(&world);let floor=&row.floors[0];
        assert_eq!(floor.alive,10);assert_eq!(floor.levels,Some(Quantiles {p10:1,p50:5,p90:9}));assert_eq!(floor.purses,Some(Quantiles {p10:0,p50:40,p90:80}));
        assert_eq!((floor.housed,floor.fed,floor.hurt,floor.infected,floor.beliefs),(1,1,1,1,4));
        assert_eq!(row.floors[1].alive,1);assert_eq!(row.floors[2].levels,None);assert_eq!(row.floors[2].purses,None);
    }

    #[test]
    fn production_survives_death_and_career_changes_while_practitioners_use_actual_skills() {
        let mut world=world();let skill=world.content.runtime.skill(SkillName::Smithing).unwrap();let smith=world.content.careers.iter().find(|career|career.slot==Some(skill)).unwrap().id;
        for player in &mut world.players {player.slots=[None;3];player.mind.career=None;player.making.works.made=[[0;5];5];}
        world.players[0].slots[0]=Some(skill);world.players[0].mind.career=Some(smith);world.players[0].making.works.made[0][0]=3;
        world.players[1].mind.career=Some(smith);world.players[2].slots[1]=Some(skill);
        world.players[3].life=Life::Dead {at:SimTime::ZERO,event:EventId(0)};world.players[3].slots[0]=Some(skill);world.players[3].making.works.made[0][4]=7;
        let row=project(&world);let trade=row.trades.iter().find(|trade|trade.skill==skill).unwrap();
        assert_eq!((trade.practitioners,trade.output_total),(3,10));
        world.players[0].mind.career=None;world.players[0].slots=[None;3];world.players[0].body.location=world.content.floors[1].locations[0];
        let next=project(&world);let trade=next.trades.iter().find(|trade|trade.skill==skill).unwrap();assert_eq!((trade.practitioners,trade.output_total),(2,10));
    }

    #[test]
    fn arrival_food_is_state_and_prices_distinguish_authored_shelves_from_weekly_markets() {
        let mut world=world();let row=project(&world);assert_eq!(row.time,SimTime::ZERO);assert_eq!(row.floors[0].fed,12);
        for town in &row.towns {
            assert_eq!(town.authored_inn_price,world.content.locations[town.location.index()].inn_price);
            for shelf in &town.authored_shelf_prices {assert_eq!(shelf.price,world.content.vendors[shelf.vendor.index()].stock.iter().find(|stock|stock.item==shelf.item).unwrap().price);}
            if let Some(prices)=town.stock_prices {for (at,stock) in Stock::ALL.iter().enumerate() {assert_eq!(Some(prices[at]),world.stock_price(town.location,*stock));}}
        }
        world.time=SimTime(7*1440);let next=project(&world);
        for (before,after) in row.towns.iter().zip(&next.towns) {
            assert_eq!((before.location,before.authored_inn_price,before.authored_kitchen_fee,before.authored_bathhouse_fee),(after.location,after.authored_inn_price,after.authored_kitchen_fee,after.authored_bathhouse_fee));
            assert_eq!(before.authored_shelf_prices,after.authored_shelf_prices);
        }
        assert!(row.towns.iter().zip(&next.towns).any(|(before,after)|before.stock_prices!=after.stock_prices));
        let bytes=postcard::to_allocvec(&row).unwrap();assert_eq!(postcard::from_bytes::<Row>(&bytes).unwrap(),row);
        println!("weekly row: {} postcard bytes, {} floors, {} producing trades, {} towns, {} shelf prices",bytes.len(),row.floors.len(),row.trades.len(),row.towns.len(),row.towns.iter().map(|town|town.authored_shelf_prices.len()).sum::<usize>());
    }
}

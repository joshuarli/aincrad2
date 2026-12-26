use super::*;
use crate::life::larder::provisions::{held, kind, world, P, Q};
use a2_base::{Station, Weather};
use a2_content::runtime::SkillName;
use a2_protocol::{Action, Turn};

const DAY:u32=1440;

/// The first town's first allotment, where everyone begins.
fn allotment(world:&World,id:PlayerId)->PlotId {
    let here=world.players[id.index()].body.location;
    world.content.garden.plots.iter().filter(|plot|plot.location==here&&matches!(plot.holder,PlotHolder::Town {..})).map(|plot|plot.id).min().expect("an allotment in the first town")
}
fn seed(world:&mut World,id:PlayerId,name:&str,qty:u16)->ItemKindId {
    let seed=kind(&world.content,name);
    *world.players[id.index()].inventory.entry(seed).or_default()+=qty;
    world.ledger.item_source(seed,crate::ledger::Source::Bought,u64::from(qty));
    seed
}
/// Begins a piece of garden work and sees it through, or says why it could not be begun.
fn garden(world:&mut World,id:PlayerId,plot:PlotId,work:GardenWork)->Result<(),Failure> {
    world.players[id.index()].activity=None;world.players[id.index()].failures.clear();
    let report=world.apply(id,Turn {acts:Vec::new(),action:Action::Garden {plot,work}});
    if let Some(failure)=report.action_failure {return Err(failure);}
    let ends=world.players[id.index()].activity.as_ref().expect("the work began").ends;
    world.time=ends;
    world.sync_fame_fixture();
    world.complete_episode(id);
    world.queue.retain(|&(time,_),_|time>ends);
    match world.players[id.index()].failures.pop() {Some(failure)=>Err(failure),None=>Ok(())}
}
/// The day turns over the gardens under one weather.
fn day(world:&mut World,weather:Weather) {
    world.time=SimTime((world.time.day()+1)*DAY);
    world.weather=weather;
    world.day_garden();
}
fn crop(world:&World,plot:PlotId)->Option<Crop> {world.garden.plots[plot.index()].crop}
fn lost(world:&World,cause:CropLoss)->u32 {world.garden.tally.lost[cause as usize]}

#[test]
fn a_plot_is_sown_tended_and_brought_in_by_its_owner_and_nobody_else() {
    let mut world=world();
    let plot=allotment(&world,P);
    let leek=seed(&mut world,P,"Leek Seed",1);
    let rent=match world.content.garden.plots[plot.index()].holder {PlotHolder::Town {rent}=>u32::from(rent),PlotHolder::Dwelling(_)|PlotHolder::Commons=>unreachable!()};
    let wallet=world.players[P.index()].wallet;
    garden(&mut world,P,plot,GardenWork::Sow {seed:leek}).unwrap();
    let standing=crop(&world,plot).expect("the leeks stand");
    assert_eq!((standing.owner,world.players[P.index()].inventory.get(&leek).copied().unwrap_or(0),world.players[P.index()].wallet),(P,0,wallet-rent),"the seed is sown and a crop's rent paid");
    seed(&mut world,Q,"Leek Seed",1);
    assert_eq!(garden(&mut world,Q,plot,GardenWork::Sow {seed:leek}),Err(Failure::TargetUnavailable),"a plot holds one crop");
    assert_eq!(garden(&mut world,Q,plot,GardenWork::Tend),Err(Failure::TargetUnavailable),"nobody tends another's crop");
    assert_eq!(garden(&mut world,P,plot,GardenWork::Harvest),Err(Failure::NotAllowedHere),"nothing is brought in unripe");
    garden(&mut world,P,plot,GardenWork::Tend).unwrap();
    assert_eq!(world.garden.tally.tended,1);
    world.time=standing.ready;
    assert_eq!(garden(&mut world,Q,plot,GardenWork::Harvest),Err(Failure::TargetUnavailable),"nobody brings in another's crop");
    garden(&mut world,P,plot,GardenWork::Harvest).unwrap();
    let produce:u16=held(&world,P,"Kind Leek").iter().map(|(_,qty)|*qty).sum();
    assert!(produce>0&&crop(&world,plot).is_none(),"the leeks are in and the plot is free");
    assert_eq!(world.grown_of(P,kind(&world.content,"Kind Leek")),produce,"what was brought in is followed");
    assert_eq!(world.garden.tally.harvests,1);
    assert!(world.chronicle.iter().any(|event|world.content.chronicle_kinds[event.kind.index()].name=="crop-harvested"&&event.actors==[P]));
    world.validate_invariants().unwrap();
}

#[test]
fn common_ground_is_open_at_its_location_and_costs_no_rent() {
    let mut world=world();
    let plot=allotment(&world,P);
    std::sync::Arc::make_mut(&mut world.content).garden.plots[plot.index()].holder=PlotHolder::Commons;
    let seed=seed(&mut world,P,"Turnip Seed",1);
    let wallet=world.players[P.index()].wallet;
    garden(&mut world,P,plot,GardenWork::Sow {seed}).unwrap();
    assert_eq!(world.players[P.index()].wallet,wallet);
    assert!(crop(&world,plot).is_some());
    assert_eq!(world.observe_plots(&world.players[P.index()]).iter().find(|status|status.plot==plot).unwrap().rent,0);
    world.players[Q.index()].body.location=world.players[P.index()].body.location;
    assert_eq!(world.start_garden(Q,plot,GardenWork::Sow {seed}),Err(Failure::TargetUnavailable));
}

/// Which plots someone sees, asked of every plot there is.
fn seen_one_by_one(world:&World,id:PlayerId)->Vec<PlotId> {
    let player=&world.players[id.index()];
    world.content.garden.plots.iter().filter(|plot|crop(world,plot.id).is_some_and(|crop|crop.owner==id)||match plot.holder {
        PlotHolder::Town {..}|PlotHolder::Commons=>plot.location==player.body.location,PlotHolder::Dwelling(_)=>world.plot_usable(id,plot)
    }).map(|plot|plot.id).collect()
}
#[test]
fn the_plots_seen_are_those_here_at_home_and_wherever_a_crop_of_theirs_stands() {
    let mut world=world();
    let seen=|world:&World|{let seen:Vec<PlotId>=world.observe_plots(&world.players[P.index()]).iter().map(|plot|plot.plot).collect();assert_eq!(seen,seen_one_by_one(world,P));seen};
    let here=seen(&world);assert!(!here.is_empty());
    // A garden that goes with a home is seen from anywhere by whoever lives there, and by nobody else.
    let (garden,home)=world.content.garden.plots.iter().find_map(|plot|if let PlotHolder::Dwelling(home)=plot.holder {Some((plot.id,home))}else{None}).expect("a home with a garden");
    assert!(!here.contains(&garden));
    world.players[P.index()].home.dwelling=Some(home);
    let with_home=seen(&world);assert!(with_home.contains(&garden));
    // A crop is seen by its owner from afar, once, also where the plot is seen anyway.
    let far=world.content.garden.plots.iter().find(|plot|!with_home.contains(&plot.id)).expect("a plot elsewhere").id;
    for plot in [far,garden] {world.garden.plots[plot.index()].crop=Some(Crop {owner:P,crop:CropId(0),sown:world.time,ready:world.time,tended:world.time,care:0,dry:0});}
    assert_eq!(seen(&world).len(),with_home.len()+1);
    // Another pack is never answered from what the last one said.
    let content=std::sync::Arc::make_mut(&mut world.content);
    content.garden.plots[here[0].index()].holder=PlotHolder::Dwelling(home);world.players[P.index()].home.dwelling=None;
    assert!(!seen(&world).contains(&here[0]));
}

#[test]
fn nothing_is_sown_out_of_its_seasons_without_seed_or_rent_elsewhere_or_in_a_garden_not_ones_own() {
    let mut world=world();
    let plot=allotment(&world,P);
    // The run begins in winter: hops go in only in spring and summer.
    assert_eq!(world.content.season(world.time.day()),Some(a2_content::Season::Winter));
    let hops=seed(&mut world,P,"Hop Cuttings",1);
    assert_eq!(garden(&mut world,P,plot,GardenWork::Sow {seed:hops}),Err(Failure::NotAllowedHere));
    let turnip=kind(&world.content,"Turnip Seed");
    assert_eq!(garden(&mut world,P,plot,GardenWork::Sow {seed:turnip}),Err(Failure::MissingItems));
    seed(&mut world,P,"Turnip Seed",1);
    world.players[P.index()].wallet=0;
    assert_eq!(garden(&mut world,P,plot,GardenWork::Sow {seed:turnip}),Err(Failure::InsufficientCol));
    world.players[P.index()].wallet=500;
    let far=world.content.garden.plots.iter().find(|other|other.location!=world.players[P.index()].body.location).unwrap().id;
    assert_eq!(garden(&mut world,P,far,GardenWork::Sow {seed:turnip}),Err(Failure::NotAtLocation));
    let theirs=world.content.garden.plots.iter().find(|other|matches!(other.holder,PlotHolder::Dwelling(_))).unwrap().clone();
    world.players[P.index()].body.location=theirs.location;
    assert_eq!(garden(&mut world,P,theirs.id,GardenWork::Sow {seed:turnip}),Err(Failure::NotAllowedHere),"a dwelling's garden is its household's");
    let PlotHolder::Dwelling(home)=theirs.holder else {unreachable!()};
    world.players[P.index()].home.dwelling=Some(home);world.dwellings[home.index()].tenants.push(P);world.dwellings[home.index()].paid_through_day=30;
    garden(&mut world,P,theirs.id,GardenWork::Sow {seed:turnip}).unwrap();
    assert_eq!(world.players[P.index()].wallet,500,"a garden of one's own costs nothing to sow");
}

#[test]
fn the_day_reads_frost_dryness_neglect_and_the_loss_of_the_plot() {
    let mut world=world();
    let plots:Vec<PlotId>=world.content.garden.plots.iter().filter(|plot|plot.location==world.players[P.index()].body.location&&matches!(plot.holder,PlotHolder::Town {..})).map(|plot|plot.id).collect();
    assert!(plots.len()>=3);
    // Radishes are not hardy; leeks are.
    let (radish,leek)=(seed(&mut world,P,"Radish Seed",1),seed(&mut world,Q,"Leek Seed",1));
    garden(&mut world,P,plots[0],GardenWork::Sow {seed:radish}).unwrap();
    garden(&mut world,Q,plots[1],GardenWork::Sow {seed:leek}).unwrap();
    day(&mut world,Weather::Snow);
    assert_eq!((crop(&world,plots[0]).is_none(),crop(&world,plots[1]).is_some(),lost(&world,CropLoss::Frost)),(true,true,1),"frost kills what is not hardy");
    assert!(world.chronicle.iter().any(|event|world.content.chronicle_kinds[event.kind.index()].name=="crop-lost"&&event.actors==[P]&&event.second==Some(CropLoss::Frost as i32)));
    // Day after dry day untended, the leeks die of thirst; rain would have saved them.
    let thirst=world.content.garden.crops[crop(&world,plots[1]).unwrap().crop.index()].thirst;
    for _ in 0..=thirst+3 {if crop(&world,plots[1]).is_none() {break;} day(&mut world,Weather::Clear);}
    assert_eq!(lost(&world,CropLoss::Drought),1);
    // Left untended in mild weather a crop loses its care until it is lost.
    let turnip=seed(&mut world,P,"Turnip Seed",1);
    garden(&mut world,P,plots[2],GardenWork::Sow {seed:turnip}).unwrap();
    for _ in 0..20 {if crop(&world,plots[2]).is_none() {break;} day(&mut world,Weather::Overcast);}
    assert_eq!(lost(&world,CropLoss::Neglect),1);
    // Tended, it stands.
    seed(&mut world,P,"Turnip Seed",1);
    garden(&mut world,P,plots[2],GardenWork::Sow {seed:turnip}).unwrap();
    for _ in 0..12 {day(&mut world,Weather::Overcast);garden(&mut world,P,plots[2],GardenWork::Tend).unwrap();}
    assert!(crop(&world,plots[2]).is_some_and(|crop|crop.care==1000));
    world.validate_invariants().unwrap();
}

#[test]
fn a_crop_in_a_garden_its_owner_no_longer_holds_is_lost_and_one_left_at_death_goes_to_the_heir() {
    let mut world=world();
    let garden_plot=world.content.garden.plots.iter().find(|plot|matches!(plot.holder,PlotHolder::Dwelling(_))).unwrap().clone();
    let PlotHolder::Dwelling(home)=garden_plot.holder else {unreachable!()};
    for id in [P,Q] {world.players[id.index()].body.location=garden_plot.location;world.players[id.index()].home.dwelling=Some(home);world.dwellings[home.index()].tenants.push(id);}
    world.dwellings[home.index()].paid_through_day=60;
    let cabbage=seed(&mut world,P,"Cabbage Seed",1);
    garden(&mut world,P,garden_plot.id,GardenWork::Sow {seed:cabbage}).unwrap();
    world.players[P.index()].home.heir=Some(Q);
    world.death_garden(P);
    assert_eq!(crop(&world,garden_plot.id).map(|crop|crop.owner),Some(Q),"the heir, who lives there, keeps it");
    world.players[Q.index()].home.dwelling=None;
    day(&mut world,Weather::Overcast);
    assert_eq!((crop(&world,garden_plot.id),lost(&world,CropLoss::Lost)),(None,1),"moved out, the crop is not theirs to keep");
}

/// The shipped pack with every crop's stray certain to come up.
fn strays_certain()->World {
    let mut content=crate::tests::shipped_pack().clone();
    for crop in &mut content.garden.crops {if let Some(stray)=&mut crop.stray {stray.chance=1000;}}
    let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
    world.queue.clear();
    for player in &mut world.players {player.slots.fill(None);player.proficiency.clear();player.conditions.clear();}
    world
}

#[test]
fn a_stray_is_pulled_by_whoever_knows_it_and_brought_in_by_whoever_does_not() {
    let mut world=strays_certain();
    let plot=allotment(&world,P);
    let crocus=kind(&world.content,"Meadow Crocus");
    let harvest=|world:&mut World,id:PlayerId|{
        let leek=seed(world,id,"Leek Seed",1);
        garden(world,id,plot,GardenWork::Sow {seed:leek}).unwrap();
        world.time=crop(world,plot).unwrap().ready;
        garden(world,id,plot,GardenWork::Harvest).unwrap();
    };
    harvest(&mut world,P);
    assert!(!held(&world,P,"Meadow Crocus").is_empty(),"the unknowing gardener brings the crocus in with the leeks");
    assert_eq!(world.harm_belief(P,crocus).map(|belief|belief.value),Some(0),"and holds it to be leek");
    assert!(!world.knows_harm(P,crocus));
    // Someone who has been made ill by it knows it at a glance, and keeps it: there is a salve to be made of it.
    world.learn_harm(Q,crocus);
    harvest(&mut world,Q);
    assert_eq!(world.garden.tally.strays_spotted,1);
    assert!(!held(&world,Q,"Meadow Crocus").is_empty()&&world.knows_harm(Q,crocus),"kept for medicine, known for what it is");
}

#[test]
fn a_knowing_gardener_makes_medicine_of_a_poison_and_never_food() {
    let mut world=world();
    let content=world.content.clone();
    let still=content.locations.iter().find(|place|content.public_station(place.id,Station::Still).is_some()).expect("a town with a still").id;
    world.players[P.index()].body.location=still;
    let mixing=content.runtime.skill(SkillName::Mixing).unwrap();
    let cooking=content.runtime.skill(SkillName::Cooking).unwrap();
    world.players[P.index()].slots[0]=Some(mixing);world.players[P.index()].proficiency.insert(mixing,a2_base::Permille::new(900));
    world.players[P.index()].slots[1]=Some(cooking);world.players[P.index()].proficiency.insert(cooking,a2_base::Permille::new(900));
    let crocus=kind(&content,"Meadow Crocus");
    world.add_graded(P,crocus,2,2,Some(crate::ledger::Source::Found)).unwrap();
    world.add_graded(P,kind(&content,"Cooking Oil"),2,1,Some(crate::ledger::Source::Bought)).unwrap();
    world.learn_harm(P,crocus);
    let salve=content.recipes.iter().find(|recipe|recipe.name=="crocus-salve").unwrap().id;
    assert!(world.begin_make(P,salve,None,None,None).is_ok(),"a remedy of the crocus is made by someone who knows what it is");
    let broth=content.recipes.iter().find(|recipe|recipe.ingredients.iter().any(|(need,_)|*need==a2_content::IngredientNeed::Item(crocus))&&content.made_to_swallow(recipe.id)).expect("the crocus has a dish").id;
    assert_eq!(world.begin_make(P,broth,None,None,None),Err(Failure::HarmfulFood),"and nothing to eat is made of it");
}

#[test]
fn good_ground_care_and_a_gardeners_hand_make_a_better_harvest_and_give_seed_back() {
    let plain=|reach:u16|{
        let mut world=world();
        let plot=allotment(&world,P);
        if reach>0 {let skill=world.content.runtime.skill(SkillName::Gardening).unwrap();world.players[P.index()].slots[0]=Some(skill);world.players[P.index()].proficiency.insert(skill,a2_base::Permille::new(i32::from(reach)));}
        let turnip=seed(&mut world,P,"Turnip Seed",1);
        garden(&mut world,P,plot,GardenWork::Sow {seed:turnip}).unwrap();
        world.time=crop(&world,plot).unwrap().ready;
        garden(&mut world,P,plot,GardenWork::Harvest).unwrap();
        (held(&world,P,"Turnips"),world.players[P.index()].inventory.get(&turnip).copied().unwrap_or(0))
    };
    let (novice,_)=plain(0);let (master,seed_back)=plain(950);
    let count=|held:&[(u8,u16)]|held.iter().map(|(_,qty)|*qty).sum::<u16>();
    let grade=|held:&[(u8,u16)]|held.iter().map(|(grade,_)|*grade).max().unwrap();
    assert!(count(&master)>count(&novice)&&grade(&master)>grade(&novice),"a master brings in more and better: {master:?} against {novice:?}");
    assert!(seed_back>0,"and saves seed from it");
}

/// A small real world run for a fortnight: twice, the second time with every crop blighted
/// the first wet day it stands. Gardens empty, their gardeners and everyone else still eat:
/// plain fare from what the shops sell is there whatever the gardens do. Any difference
/// between two worlds moves one seed's fed share by tens per mille either way, so each pair
/// is run on three seeds and the fed share is read over all of them.
#[test]
fn a_failed_harvest_empties_the_plots_and_leaves_nobody_unfed() {
    let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
    let run=|blighted:bool,seed:u64|{
        let mut content=crate::tests::shipped_pack().clone();content.population.count=48;content.population.cast=false;
        if blighted {for crop in &mut content.garden.crops {crop.blight=1000;}content.garden.blight=vec![Weather::Clear,Weather::Overcast,Weather::Rain,Weather::Fog,Weather::Snow,Weather::Wind,Weather::Heat];}
        content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&battle,seed);
        let mut fed=0u32;let mut days=0u32;
        for day in 1..=14 {
            world.run_until(SimTime(day*DAY+12*60));
            let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()).collect();
            let fare=world.content.fare.as_ref().unwrap();
            fed+=u32::try_from(living.iter().filter(|player|!player.conditions.iter().any(|held|held.kind==fare.floor)).count()).unwrap();days+=u32::try_from(living.len()).unwrap();
        }
        world.validate_invariants().unwrap();
        (world.garden.tally.clone(),fed,days)
    };
    const SEEDS:[u64;3]=[5,6,7];
    // The six worlds are independent: each runs on its own thread, and they are read in the order they were begun.
    let worlds:Vec<_>=std::thread::scope(|scope|{
        let running:Vec<_>=[false,true].into_iter().flat_map(|blighted|SEEDS.map(|seed|(blighted,seed))).map(|(blighted,seed)|{let run=&run;scope.spawn(move||(blighted,seed,run(blighted,seed)))}).collect();
        running.into_iter().map(|world|world.join().unwrap()).collect()
    });
    for (blighted,seed,(tally,_,_)) in &worlds {
        assert!(tally.sown>0,"gardens are sown in every world: seed {seed}, blighted {blighted}: {tally:?}");
        if *blighted {
            assert_eq!(tally.harvests,0,"no crop survives the blight: seed {seed}");
            assert!(tally.lost[CropLoss::Blight as usize]>0,"seed {seed}");
        }
    }
    let share=|blighted:bool|{let (fed,days)=worlds.iter().filter(|world|world.0==blighted).fold((0,0),|(fed,days),(_,_,(_,f,d))|(fed+f,days+d));fed*1000/days};
    let (normal_fed,failed_fed)=(share(false),share(true));
    assert!(failed_fed+30>=normal_fed,"a failed harvest leaves people as fed as a good one, near enough: {failed_fed} against {normal_fed} per mille");
}

/// Everything kept from one look to the next is worked out anew in a copy of the world, which starts with nothing kept.
#[test]
fn a_world_that_has_been_looked_at_all_day_is_seen_as_a_fresh_copy_of_it_is() {
    let mut content=crate::tests::shipped_pack().clone();
    content.population.count=120;content.resolve_runtime().unwrap();
    let mut world=World::new(&content,crate::combat::tests::battle_pack(),7);
    let same=|world:&World,what:&str|{
        let fresh=world.clone();
        for person in &world.players {assert!(world.observe_projection(person.id,Default::default())==fresh.observe_projection(person.id,Default::default()),"{:?} after {what} at {:?}",person.id,world.time);}
    };
    let (mut sown,mut shopped)=(0,0);
    for at in 1..=8 {
        let had:Vec<u32>=world.players.iter().map(|person|person.wallet).collect();
        world.run_until(a2_base::SimTime(at*288));
        same(&world,"some hours of living");
        sown=sown.max(world.garden.plots.iter().filter(|plot|plot.crop.is_some()).count());
        shopped+=world.players.iter().zip(had).filter(|(person,had)|person.wallet<*had).count();
    }
    assert!(sown>0&&shopped>0,"sown {sown}, spent {shopped}");
    // What changes within the day, one thing after another, with everything already looked at.
    let (garden,home)=world.content.garden.plots.iter().find_map(|plot|if let PlotHolder::Dwelling(home)=plot.holder {Some((plot.id,home))}else{None}).expect("a home with a garden");
    let plot=|world:&World|world.observe_projection(P,Default::default()).me.making.plots.into_iter().find(|seen|seen.plot==garden);
    world.players[P.index()].home.dwelling=None;same(&world,"moving out");assert!(plot(&world).is_none());
    world.players[P.index()].home.dwelling=Some(home);same(&world,"moving in");assert!(plot(&world).is_some_and(|seen|seen.crop.is_none()));
    world.garden.plots[garden.index()].crop=Some(Crop {owner:P,crop:CropId(0),sown:world.time,ready:world.time,tended:world.time,care:0,dry:0});
    same(&world,"sowing");assert!(plot(&world).is_some_and(|seen|seen.crop.is_some()));
    world.garden.plots[garden.index()].crop.as_mut().expect("it was sown").care=300;
    same(&world,"tending");assert!(plot(&world).is_some_and(|seen|seen.crop.is_some_and(|crop|crop.care.get()==300)));
    world.garden.plots[garden.index()].crop=None;same(&world,"harvest");assert!(plot(&world).is_some_and(|seen|seen.crop.is_none()));
    // Shops close to the marked in a town, and one's own counter shows what is posted at it now.
    let town=world.content.vendors.iter().find(|vendor|world.content.locations[vendor.location.index()].kind==a2_content::LocationKind::Town).expect("a town with a shop").location;
    for id in [P,Q] {world.players[id.index()].activity=None;world.players[id.index()].body.location=town;}
    let shops=|world:&World|world.observe_projection(P,Default::default()).here.vendors;
    let open=shops(&world);same(&world,"coming to town");assert!(!open.is_empty());
    world.players[P.index()].renown.mark=a2_protocol::Mark::Orange;same(&world,"being marked");assert!(shops(&world).is_empty());
    world.players[P.index()].renown.mark=a2_protocol::Mark::Clear;same(&world,"being cleared");assert!(shops(&world)==open);
    let dish=kind(&world.content,"Black Bread");
    for price in [3,9] {
        world.players[Q.index()].counter=Some(crate::life::Counter {at:town,kind:a2_protocol::CounterKind::Stall,menu:vec![a2_protocol::MenuLine {kind:dish,price}],shift:0,opened:world.time.day(),tally:Default::default(),rumours:Vec::new()});
        same(&world,"posting a menu");
    }
    assert!(world.players[P.index()].is_alive());
    world.players[P.index()].body.hp=0;world.die(P,town,&[],&[],&[],crate::state::DeathCause::Unknown);
    same(&world,"a death");assert!(shops(&world).is_empty());
}

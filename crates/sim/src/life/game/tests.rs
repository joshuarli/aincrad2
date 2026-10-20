use super::*;
use std::sync::OnceLock;
use a2_content::Content;
use a2_protocol::Action;

fn packs()->&'static (Content,a2_battle::BattlePack) {
    static PACKS:OnceLock<(Content,a2_battle::BattlePack)>=OnceLock::new();
    PACKS.get_or_init(||{let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&path).unwrap(),a2_cardinal::battle::compile_battle(&path).unwrap())})
}
const ME:PlayerId=PlayerId(0);
/// Day 1 at eight in the morning, in winter.
const WINTER_MORNING:SimTime=SimTime(14*60);
/// Day 120 at eight in the morning, in spring.
const SPRING_MORNING:SimTime=SimTime(120*1440-10*60+8*60);
fn place(content:&Content,name:&str)->LocationId {content.locations.iter().find(|def|def.name==name).unwrap().id}
fn item(content:&Content,name:&str)->ItemKindId {content.items.iter().find(|def|def.name==name).unwrap().id}
fn game(content:&Content,name:&str)->GameId {content.game.iter().find(|def|def.name==name).unwrap().id}
/// A world in which nothing meets a stalker but the game, with the first person at `at` and
/// `proficiency` in stalking slotted, at `time`.
fn world(at:&str,proficiency:i32,time:SimTime,tune:impl FnOnce(&mut Content))->World {
    let (content,battle)=packs();
    let mut content=content.clone();content.stalking.encounters=0;tune(&mut content);
    let mut world=World::new(&content,battle,23);
    world.time=time;
    let stalking=world.content.runtime.skill(SkillName::Stalking).unwrap();
    let player=&mut world.players[ME.index()];
    player.body.location=place(&world.content,at);player.slots[1]=Some(stalking);player.proficiency.insert(stalking,Permille::new(proficiency));
    world
}
fn stalk(world:&mut World,hours:u32,episode:u32)->u16 {world.complete_stalk(ME,hours*60,EpisodeId(episode),&world.group_members(ME));world.players[ME.index()].larder.stalking.taken}

#[test]
fn game_is_stalked_only_in_a_field_that_has_it_and_for_whole_hours_up_to_six() {
    let mut world=world("Town of Beginnings",0,WINTER_MORNING,|_|{});
    assert_eq!(world.start_stalk(ME,2),Err(Failure::NotAllowedHere),"no game in a town");
    world.players[ME.index()].body.location=place(&world.content,"West Field");
    assert_eq!(world.start_stalk(ME,0),Err(Failure::InvalidParams));
    assert_eq!(world.start_stalk(ME,7),Err(Failure::InvalidParams));
    assert_eq!(world.start_stalk(ME,3),Ok(180));
}

#[test]
fn a_stalk_takes_game_that_is_dressed_for_meat_and_hide_and_the_place_holds_that_much_less() {
    let mut world=world("West Field",1000,WINTER_MORNING,|_|{});
    let content=Arc::clone(&world.content);
    let hare=game(&content,"Field Hare");let pheasant=game(&content,"Hedge Pheasant");
    let before=world.game[hare.index()].head+world.game[pheasant.index()].head;
    let taken=stalk(&mut world,6,1);
    assert!(taken>0,"a master takes something in six hours of a full field");
    let after=world.game[hare.index()].head+world.game[pheasant.index()].head;
    assert_eq!(u32::from(before-after),u32::from(taken),"every kill is one head fewer");
    let tally=world.players[ME.index()].larder.stalking;
    let meat:u16=world.players[ME.index()].larder.pantry.iter().filter(|held|held.kind==item(&content,"Field Hare")||held.kind==item(&content,"Game Bird")).map(|held|held.qty).sum();
    assert_eq!(meat,taken-tally.spoiled,"what was not spoiled is in the pantry");
    assert_eq!(world.players[ME.index()].making.stocks[Stock::Hide.index()],tally.hides);
    assert!(world.chronicle.iter().any(|event|world.content.chronicle_kinds[event.kind.index()].name=="stalk"),"the stalk is told");
    assert_eq!(world.work.stalking,u32::from(taken),"each kill was a bout on the engine");
    world.validate_game().unwrap();world.validate_work().unwrap();
}

#[test]
fn what_stalking_leaves_in_the_world_is_saved_and_restored_whole() {
    // At the world's first evening, when only the hares are about.
    let mut world=world("West Field",1000,SimTime::ZERO,|_|{});
    assert!(stalk(&mut world,6,1)>0);
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    assert_eq!(restored.game,world.game);assert_eq!(restored.work.stalking,world.work.stalking);
    assert_eq!(restored.hash(),world.hash());
}

#[test]
fn a_kill_botched_in_its_bout_spoils_the_meat_and_still_gives_its_hide() {
    let mut world=world("West Field",1000,WINTER_MORNING,|_|{});
    // No grade is good enough: every kill is botched.
    Arc::make_mut(&mut world.content).stalking.spoiled_below=6;
    let taken=stalk(&mut world,6,1);
    assert!(taken>0);
    let tally=world.players[ME.index()].larder.stalking;
    assert_eq!(tally.spoiled,taken,"under the grade every kill is spoiled");
    assert!(world.players[ME.index()].larder.pantry.iter().all(|held|!world.is_game_meat(held.kind)),"no meat kept");
    assert!(tally.hides>0&&world.players[ME.index()].making.stocks[Stock::Hide.index()]==tally.hides,"the hide is had all the same");
}

#[test]
fn a_master_takes_more_than_a_novice_and_a_novice_still_takes_something() {
    let master=stalk(&mut world("West Field",1000,WINTER_MORNING,|_|{}),6,1);
    let mut taken=0;for episode in 1..=6 {taken+=stalk(&mut world("West Field",0,WINTER_MORNING,|_|{}),6,episode);}
    assert!(taken>0,"someone who cannot stalk at all still comes on a hare now and then");
    assert!(u32::from(master)*6>u32::from(taken),"a master takes more: {master} against {taken} in six tries");
}

#[test]
fn a_deer_wants_a_bow_and_is_not_about_in_spring() {
    let content=packs().0.clone();let bow=item(&content,"Hunting Bow");
    let bare=stalk(&mut world("Horunka Forest",1000,WINTER_MORNING,|_|{}),6,1);
    assert_eq!(bare,0,"no deer is taken bare-handed");
    let mut armed=world("Horunka Forest",1000,WINTER_MORNING,|_|{});armed.players[ME.index()].inventory.insert(bow,1);
    assert!(stalk(&mut armed,6,1)>0,"with a bow it is");
    let mut spring=world("Horunka Forest",1000,SPRING_MORNING,|_|{});spring.players[ME.index()].inventory.insert(bow,1);
    assert!(spring.observe_game(&spring.players[ME.index()]).is_empty(),"the does keep to cover in spring");
    assert_eq!(stalk(&mut spring,6,1),0);
}

#[test]
fn a_hunted_out_place_counts_its_low_days_and_comes_back_to_what_it_holds() {
    let mut world=world("West Field",0,WINTER_MORNING,|_|{});
    let hare=game(&world.content,"Field Hare");let (stock,regrow)=(world.content.game[hare.index()].stock,world.content.game[hare.index()].regrow);
    world.game[hare.index()].head=0;
    let mut days=0;
    while world.game[hare.index()].head<stock {world.day_game();days+=1;assert!(days<=u32::from(stock),"regrowth reaches the stock");}
    assert_eq!(world.game[hare.index()].head,stock,"no more than the place holds");
    let state=world.game[hare.index()];
    assert_eq!(state.low_days,0,"a run ends when the place stands full again");
    // Below a quarter of fourteen at the turn: the turns at 0 and 3 head.
    assert_eq!(state.longest_low,2);
    assert_eq!(days,u32::from(stock.div_ceil(regrow)));
    // Out of season a game neither comes back nor counts its days as hunted out.
    let deer=game(&world.content,"Roe Deer");world.time=SPRING_MORNING;world.game[deer.index()].head=0;
    world.day_game();world.day_game();
    assert_eq!((world.game[deer.index()].head,world.game[deer.index()].low_days),(0,0));
    world.validate_game().unwrap();
}

#[test]
fn the_stalk_verb_runs_as_an_episode_through_apply() {
    let mut world=world("West Field",500,WINTER_MORNING,|_|{});
    let report=world.apply(ME,a2_protocol::Turn {acts:Vec::new(),action:Action::Stalk {hours:2}});
    assert_eq!(report.action_failure,None,"{report:?}");
    assert!(matches!(world.players[ME.index()].activity.as_ref().map(|activity|&activity.action),Some(Action::Stalk {hours:2})));
}

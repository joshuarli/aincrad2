use super::*;
use a2_content::*;
use a2_protocol::Action;
use crate::combat::tests::world_of;
use crate::expedition::tests::{act,outing_content,FIELD,TOWN};
use crate::expedition::{Ending,Logged,Mark,Why};

const P:PlayerId=PlayerId(0);
const Q:PlayerId=PlayerId(1);
const SEARCHING:SkillId=SkillId(1);
const FIRST_AID:SkillId=SkillId(2);
const DART:TrapId=TrapId(0);

/// The outing fixture with a dungeon in its field: the five kinds of trap as shipped, the
/// facts and chronicle kinds they need, and the shipped numbers. Nothing is set and
/// nothing hidden until a test says so.
fn dungeon_content(count:u16)->Content {
    let mut content=outing_content(count);
    content.skills.push(SkillDef {id:FIRST_AID,name:"first-aid".into()});
    content.dungeon=DungeonRules {notice_walking:300,notice_searching:700,rearm_minutes:4320,rest_heals:250,rest_eases:300,practice:0};
    let kind=|kind,disarm,harm,fatigue,wound:Option<(&str,&str)>,brings|TrapKindDef {kind,title:format!("{} trap",TrapKind::name(kind)),describe:String::new(),disarm,harm,fatigue,condition:None,wound:wound.map(|(part,wound)|(part.to_owned(),wound.to_owned())),brings};
    content.trap_kinds=vec![kind(TrapKind::Pit,0,180,120,Some(("left-leg","sprain")),0),kind(TrapKind::Dart,350,90,0,Some(("left-arm","puncture")),0),kind(TrapKind::Snare,200,20,300,None,0),kind(TrapKind::Alarm,450,0,0,None,1),kind(TrapKind::Gas,550,60,0,None,0)];
    for (name,args) in [("trap-set",FactType::Trap),("hidden-room",FactType::Room)] {
        content.facts.push(FactKindDef {id:FactKindId(u16::try_from(content.facts.len()).unwrap()),name:name.into(),args:vec![args],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:80,lie_allowed:true,truth:Some(name.into()),track:false,floor:0,cap:24});
    }
    for name in ["trap-spotted","trap-disarmed","trap-sprung","room-found","room-rested","chance-stranger","chance-collapse","chance-spring","chance-cache","chance-meeting","explore","conversation"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
    content.tuning.assumption_confidence=500;content.tuning.confidence_tell=700;content.tuning.hop_decay=900;content.tuning.explore_minutes=60;
    content
}
fn trap(content:&mut Content,kind:TrapKind,difficulty:u16)->TrapId {
    let id=TrapId(u16::try_from(content.traps.len()).unwrap());
    content.traps.push(TrapDef {id,name:format!("trap-{}",id.0),location:FIELD,kind,difficulty,describe:String::new()});id
}
fn room(content:&mut Content,difficulty:u16,holds:RoomHolds)->RoomId {
    let id=RoomId(u16::try_from(content.hidden_rooms.len()).unwrap());
    content.hidden_rooms.push(HiddenRoomDef {id,name:format!("room-{}",id.0),location:FIELD,difficulty,holds,describe:String::new()});id
}
/// A world of the content with everyone standing in the field, out on one expedition, nothing scheduled.
fn afield(content:&Content)->World {
    let mut world=world_of(content);world.queue.clear();
    let everyone:Vec<PlayerId>=world.players.iter().map(|player|player.id).collect();
    // Nobody has any searching until a test gives them some.
    for player in &mut world.players {player.body.location=FIELD;player.slots=[Some(SkillId(0)),None,None];player.proficiency.remove(&SEARCHING);}
    for &player in &everyone {world.begin_expedition(player,&[player],TOWN);}
    world
}
fn skilled(world:&mut World,id:PlayerId,skill:SkillId,reach:i32) {let player=&mut world.players[id.index()];player.slots[1]=Some(skill);player.proficiency.insert(skill,Permille::new(reach));}
fn told(world:&World,name:&str)->Vec<(Vec<PlayerId>,i32)> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).map(|event|(event.actors.clone(),event.value)).collect()}
/// Of four hundred different episodes of walking into, or searching, the field, how many end with the first trap sprung.
fn sprung_of_400(world:&World,searching:bool)->u32 {
    (0..400).map(|episode|{let mut trial=world.clone();trial.meet_traps(&[P],FIELD,EpisodeId(episode),searching);u32::from(trial.traps[0].sprung)}).sum()
}

#[test]
fn a_trap_is_noticed_by_a_trained_eye_and_sprung_on_a_careless_one_at_the_stated_odds() {
    let mut content=dungeon_content(1);trap(&mut content,TrapKind::Dart,400);
    let mut world=afield(&content);
    // No searching to speak of, walking through: 300 less 400 is no chance at all.
    assert_eq!(sprung_of_400(&world,false),400);
    // The same eye, searching the place: 700 less 400 is three in ten of seeing it.
    let careful=sprung_of_400(&world,true);
    assert!((250..=310).contains(&careful),"seven in ten sprung while searching untrained: {careful}");
    // A reach of 600: 900 less 400 walking is an even chance, and 1300 less 400 searching is nine in ten.
    skilled(&mut world,P,SEARCHING,600);
    let (walking,searching)=(sprung_of_400(&world,false),sprung_of_400(&world,true));
    assert!((170..=230).contains(&walking),"half sprung walking with a reach of 600: {walking}");
    assert!((20..=60).contains(&searching),"one in ten sprung searching with a reach of 600: {searching}");
    // Past the difficulty by a thousand it is never missed.
    skilled(&mut world,P,SEARCHING,1000);
    assert_eq!(sprung_of_400(&world,true),0);
}

#[test]
fn a_sprung_trap_does_what_its_kind_says_and_everyone_there_then_holds_where_it_is() {
    let mut content=dungeon_content(2);trap(&mut content,TrapKind::Dart,400);
    let mut world=afield(&content);
    let before=world.players[0].body.hp;let most=world.players[0].body.hp_max;
    world.meet_traps(&[P],FIELD,EpisodeId(0),false);
    // A dart: nine in a hundred of their most hit points, and a puncture in the arm that nobody has seen to.
    assert_eq!((world.traps[0].sprung,told(&world,"trap-sprung")),(1,vec![(vec![P],0)]));
    assert_eq!(before-world.players[0].body.hp,most*90/1000);
    let wound=world.players[0].fighting.injuries[0];
    let pack=&world.battle;
    let body=&pack.bodies[pack.species[world.bridge().player_species.index()].body.index()];
    assert_eq!((pack.wounds[usize::from(wound.wound.unwrap())].name.as_str(),body.parts[usize::from(wound.part)].name.as_str(),wound.treated,wound.since),("puncture","left-arm",false,world.time));
    assert!(world.holds_dungeon(P,FactName::TrapSet,DART.0)&&!world.holds_dungeon(Q,FactName::TrapSet,DART.0));
    // It is in the log of the outing it happened on, and is why that outing would turn back.
    let outing=world.expedition(world.players[0].expedition.unwrap()).unwrap();
    assert_eq!((outing.tally.sprung,outing.tally.harm,outing.ending),(1,most*90/1000,Ending::TurnedBack(Why::Trapped)));
    assert!(matches!(outing.detail.as_ref().unwrap().log[..],[crate::expedition::LogEntry {what:Logged::Event {mark:Mark::TrapSprung,..},..}]));
    world.validate_invariants().unwrap();
    // Having sprung it they know it is there: it is never sprung on them again, and nothing more is said of it.
    assert_eq!(sprung_of_400(&world,false),400,"each of four hundred walks starts from the one springing");
    assert_eq!(told(&world,"trap-spotted"),vec![]);
    // Told of it, the other walks round it too: where a trap is can be told like anything else held.
    assert!((0..40).any(|episode|{let mut trial=world.clone();trial.meet_traps(&[Q],FIELD,EpisodeId(episode),false);trial.traps[0].sprung==2}),"untold, the other springs it");
    let held=world.players[0].beliefs.iter().find(|belief|world.content.facts[belief.key.kind.index()].name=="trap-set").unwrap().clone();
    world.tell_fact(P,Q,held);
    assert!(world.holds_dungeon(Q,FactName::TrapSet,DART.0));
    assert!((0..400).all(|episode|{let mut trial=world.clone();trial.meet_traps(&[Q],FIELD,EpisodeId(episode),false);trial.traps[0].sprung==1}));
    assert_eq!(world.truth(&FactKey {kind:world.content.runtime.fact(FactName::TrapSet).unwrap(),a:0,b:0}),Some(1));
}

#[test]
fn a_trap_noticed_while_searching_is_made_safe_by_a_hand_that_can_and_stays_so_for_a_time() {
    let mut content=dungeon_content(2);trap(&mut content,TrapKind::Dart,0);trap(&mut content,TrapKind::Pit,0);
    let mut world=afield(&content);
    // Seen by anyone at this difficulty. A reach of 300 is short of the 350 a dart asks; a pit is made safe by nobody.
    skilled(&mut world,P,SEARCHING,300);
    world.meet_traps(&[P],FIELD,EpisodeId(0),true);
    assert_eq!((told(&world,"trap-spotted").len(),told(&world,"trap-disarmed").len(),world.traps[0].safe_until),(2,0,SimTime::ZERO));
    skilled(&mut world,P,SEARCHING,350);
    world.meet_traps(&[P],FIELD,EpisodeId(1),true);
    assert_eq!((told(&world,"trap-spotted").len(),told(&world,"trap-disarmed"),world.traps[0].safe_until,world.traps[1].safe_until),(2,vec![(vec![P],0)],SimTime(4320),SimTime::ZERO));
    // Walking, a trap that is seen is gone round and left as it is.
    let mut walked=world_of(&content);walked.queue.clear();skilled(&mut walked,P,SEARCHING,1000);
    walked.meet_traps(&[P],FIELD,EpisodeId(0),false);
    assert_eq!((told(&walked,"trap-spotted").len(),told(&walked,"trap-disarmed").len()),(2,0));
    // While it is safe nobody springs it, however careless; when the time is up it is set again.
    assert!((0..100).all(|episode|{let mut trial=world.clone();trial.meet_traps(&[Q],FIELD,EpisodeId(episode),false);trial.traps[0].sprung==0}));
    world.time=SimTime(4320);
    assert!((0..100).any(|episode|{let mut trial=world.clone();trial.meet_traps(&[Q],FIELD,EpisodeId(episode),false);trial.traps[0].sprung==1}));
}

#[test]
fn a_wound_from_a_trap_remembers_the_springing_and_a_lasting_one_cites_it() {
    let mut content=dungeon_content(1);trap(&mut content,TrapKind::Dart,400);
    let mut world=afield(&content);
    let sprung=world.record(Receipt::TrapSprung {victim:P,trap:DART},FIELD);
    world.time=world.time.plus_minutes(1);
    let (part,_)=world.links.trap_wounds[TrapKind::Dart as usize].expect("a dart leaves a wound");
    let lasting=world.battle.wounds.iter().position(|wound|wound.needs_treatment).expect("some wound needs treatment");
    world.trap_wound(P,FIELD,part,u8::try_from(lasting).unwrap(),sprung);
    assert_eq!(world.players[0].fighting.injuries.last().unwrap().dealt_in,Some(sprung));
    let injury=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="lasting-injury").expect("a wound that needs setting is a lasting injury");
    assert_eq!(injury.reasons.iter().map(|reason|reason.reference.clone()).collect::<Vec<_>>(),vec![ReasonRef::Event(sprung)]);
}

#[test]
fn a_trap_can_kill_and_the_death_is_laid_to_it() {
    let mut content=dungeon_content(2);trap(&mut content,TrapKind::Pit,2000);
    let mut world=afield(&content);
    world.players[0].body.hp=10;
    let outing=world.players[0].expedition.unwrap();
    world.meet_traps(&[P],FIELD,EpisodeId(0),false);
    let Life::Dead {event,..}=world.players[0].life else {panic!("a pit takes more than they had left")};
    let death=&world.chronicle[event.index()];
    assert_eq!(death.value,i32::try_from(world.content.monsters.len()+world.content.bosses.len()).unwrap());
    assert!(death.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::Event(cause) if world.content.chronicle_kinds[world.chronicle[cause.index()].kind.index()].name=="trap-sprung")));
    // Nobody is left out on it: it is over, and worth telling.
    let ended=world.expedition(outing).unwrap();
    assert_eq!((ended.ending,ended.lost.clone(),ended.tally.sprung),(Ending::WipedOut,vec![P],1));
    world.validate_invariants().unwrap();
}

#[test]
fn an_alarm_brings_the_places_creatures_and_the_fight_is_the_outings() {
    let mut content=dungeon_content(1);trap(&mut content,TrapKind::Alarm,2000);
    let mut world=afield(&content);
    let player=&mut world.players[0];player.body.level=6;player.body.hp_max=440;player.body.hp=440;
    world.meet_traps(&[P],FIELD,EpisodeId(0),false);
    assert_eq!((world.fight_count,world.players[0].body.hp<=440),(1,true));
    let outing=world.expedition(world.players[0].expedition.unwrap()).unwrap();
    let log=&outing.detail.as_ref().unwrap().log;
    assert!(matches!(log[0].what,Logged::Event {mark:Mark::TrapSprung,..})&&matches!(log[1].what,Logged::Fight {place:FIELD,..}),"{log:?}");
    assert_eq!(outing.tally.fights(),1);
}

#[test]
fn a_hidden_room_is_found_by_searching_holds_what_it_holds_and_is_a_fact() {
    let mut content=dungeon_content(2);
    let cache=room(&mut content,1200,RoomHolds::Cache {col:101,item:None});
    let mut world=afield(&content);
    // An untrained eye never finds it: 1000 less 1200 is nothing.
    assert!((0..200).all(|episode|{let mut trial=world.clone();trial.find_rooms(&[P],FIELD,EpisodeId(episode));trial.rooms[0].found.is_none()}));
    // A reach of 700 finds it half the time.
    skilled(&mut world,P,SEARCHING,700);
    let found=(0..400).filter(|episode|{let mut trial=world.clone();trial.find_rooms(&[P],FIELD,EpisodeId(*episode));trial.rooms[0].found.is_some()}).count();
    assert!((170..=230).contains(&found),"{found}");
    let episode=(0..400).find(|episode|{let mut trial=world.clone();trial.find_rooms(&[P],FIELD,EpisodeId(*episode));trial.rooms[0].found.is_some()}).unwrap();
    let wallet=world.players[0].wallet;
    world.find_rooms(&[P],FIELD,EpisodeId(episode));
    assert_eq!((told(&world,"room-found"),world.rooms[0].found.map(|found|found.by),world.rooms[0].emptied,world.players[0].wallet-wallet),(vec![(vec![P],0)],Some(Some(P)),true,101));
    assert!(world.holds_dungeon(P,FactName::HiddenRoom,cache.0));
    let outing=world.expedition(world.players[0].expedition.unwrap()).unwrap();
    assert_eq!((outing.tally.finds,outing.tally.col),(1,101));
    // Told where it is, the other walks straight to it, and finds what it held is gone.
    let held=world.players[0].beliefs.iter().find(|belief|world.content.facts[belief.key.kind.index()].name=="hidden-room").unwrap().clone();
    world.tell_fact(P,Q,held);
    let purse=world.players[1].wallet;
    world.find_rooms(&[Q],FIELD,EpisodeId(900));
    assert_eq!((told(&world,"room-found").len(),world.players[1].wallet,world.rooms[0].found.map(|found|found.by)),(1,purse,Some(Some(P))),"walking back to a room someone told them of is not finding it");
    world.validate_invariants().unwrap();
}

#[test]
fn a_room_to_rest_in_mends_each_time_and_a_lair_is_cleared_once() {
    let mut content=dungeon_content(1);
    room(&mut content,0,RoomHolds::Rest);room(&mut content,0,RoomHolds::Lair {monster:MonsterId(0),count:1});
    let mut world=afield(&content);
    let player=&mut world.players[0];player.body.level=6;player.body.hp_max=440;player.body.hp=100;player.body.fatigue=500;
    world.find_rooms(&[P],FIELD,EpisodeId(0));
    // A quarter of their hit points back and 300 off their fatigue, then the lair's boar.
    assert_eq!((told(&world,"room-rested").len(),world.players[0].body.fatigue,world.fight_count,world.rooms[1].emptied),(1,200,1,true));
    assert!(world.players[0].body.hp>100);
    world.players[0].body.hp=100;
    world.find_rooms(&[P],FIELD,EpisodeId(1));
    assert_eq!((told(&world,"room-found").len(),told(&world,"room-rested").len(),world.players[0].body.hp,world.fight_count),(2,2,210,1),"the rest is there again and the lair is empty");
}

#[test]
fn live_lair_pauses_room_search_and_finishes_work_once_after_restart() {
    let mut content=dungeon_content(1);content.tuning.max_episode_minutes=60;
    content.locations[FIELD.index()].encounters_per_hour=0;
    let lair=room(&mut content,0,RoomHolds::Lair {monster:MonsterId(0),count:1});
    let cache=room(&mut content,0,RoomHolds::Cache {col:500,item:None});
    let mut world=afield(&content);world.live_encounters=true;
    let player=&mut world.players[0];player.body.level=6;player.body.hp_max=440;player.body.hp=440;player.policy.retreat_below=Permille::ZERO;
    let report=world.apply(P,a2_protocol::Turn {acts:Vec::new(),action:Action::Explore});assert_eq!(report.action_failure,None);
    assert_eq!(world.advance_bounded(world.players[0].activity.as_ref().unwrap().ends,1),1);
    assert!(world.players[0].activity.is_some());assert!(world.live_episodes[0].finished_work.is_some());
    assert!(!world.rooms[lair.index()].emptied);assert!(!world.rooms[cache.index()].emptied,"rooms beyond the lair await its actual outcome");
    let content=world.content.clone();let pack=world.battle.clone();
    while let Some(next)=world.next_encounter_instant() {world.advance_encounters_through(next,1).unwrap();world=World::restore(&content,&pack,&world.snapshot()).unwrap();}
    assert!(world.rooms[lair.index()].emptied);assert!(world.rooms[cache.index()].emptied);
    let explores=told(&world,"explore").len();assert_eq!(explores,1);
    world.time=world.players[0].activity.as_ref().unwrap().ends;world.complete_episode(P);
    assert!(world.players[0].activity.is_none());assert!(world.live_episodes.is_empty());assert!(world.active_encounters.is_empty());
    assert_eq!(told(&world,"explore").len(),explores);
}

#[test]
fn chance_brings_one_thing_to_a_group_coming_in_and_what_depends_on_who_is_there() {
    let mut content=dungeon_content(3);
    content.chances=vec![ChanceDef {kind:ChanceKind::Stranger,describe:String::new(),amount:120},ChanceDef {kind:ChanceKind::Spring,describe:String::new(),amount:250},ChanceDef {kind:ChanceKind::Meeting,describe:String::new(),amount:0}];
    // A hurt party is certain here, and a spring after it: only the first happens.
    content.chance_places=vec![ChanceAt {location:FIELD,kind:ChanceKind::Stranger,odds:1000},ChanceAt {location:FIELD,kind:ChanceKind::Spring,odds:1000}];
    let mut world=afield(&content);
    let (purse,hp)=(world.players[0].wallet,world.players[0].body.hp);
    world.meet_chance(&[P],FIELD,EpisodeId(0));
    assert_eq!((told(&world,"chance-stranger"),told(&world,"chance-spring").len(),world.players[0].wallet,world.players[0].body.hp),(vec![(vec![P],0)],0,purse,hp),"nobody here can see to them: nothing is given and nothing got");
    // With someone who has given a slot to first aid, they are tended and thank the whole group.
    skilled(&mut world,Q,FIRST_AID,400);world.begin_expedition(P,&[P,Q],TOWN);
    world.meet_chance(&[P,Q],FIELD,EpisodeId(1));
    assert_eq!((told(&world,"chance-stranger")[1].clone(),world.players[0].wallet-purse,world.money_sources),((vec![Q,P],120),60,120));
    let outing=world.expedition(world.players[0].expedition.unwrap()).unwrap();
    assert_eq!((outing.tally.chance,outing.tally.col,outing.members.clone()),(1,120,vec![P,Q]));
    world.validate_invariants().unwrap();
    // A spring gives back a quarter of what a body holds.
    let mut content=content.clone();content.chance_places=vec![ChanceAt {location:FIELD,kind:ChanceKind::Spring,odds:1000}];
    let mut world=afield(&content);
    let most=world.players[0].body.hp_max;world.players[0].body.hp=10;
    world.meet_chance(&[P],FIELD,EpisodeId(0));
    assert_eq!(world.players[0].body.hp,10+most/4);
    // Odds of nothing are nothing.
    content.chance_places[0].odds=0;
    let mut world=afield(&content);
    for episode in 0..50 {world.meet_chance(&[P],FIELD,EpisodeId(episode));}
    assert_eq!(told(&world,"chance-spring"),vec![]);
}

#[test]
fn two_groups_met_in_the_dark_tell_each_other_what_they_hold_of_the_place() {
    let mut content=dungeon_content(3);
    let dart=trap(&mut content,TrapKind::Dart,400);let hidden=room(&mut content,1200,RoomHolds::Nothing);
    content.chances=vec![ChanceDef {kind:ChanceKind::Meeting,describe:String::new(),amount:0}];
    content.chance_places=vec![ChanceAt {location:FIELD,kind:ChanceKind::Meeting,odds:1000}];
    let mut world=afield(&content);
    world.learn_dungeon(P,FactName::TrapSet,dart.0);world.learn_dungeon(Q,FactName::HiddenRoom,hidden.0);
    // Nobody else there: nothing happens.
    world.players[1].body.location=TOWN;world.players[2].body.location=TOWN;
    world.meet_chance(&[P],FIELD,EpisodeId(0));
    assert_eq!(told(&world,"chance-meeting"),vec![]);
    world.players[1].body.location=FIELD;
    world.meet_chance(&[P],FIELD,EpisodeId(1));
    assert_eq!(told(&world,"chance-meeting"),vec![(vec![P,Q],2)]);
    assert!(world.holds_dungeon(Q,FactName::TrapSet,dart.0)&&world.holds_dungeon(P,FactName::HiddenRoom,hidden.0),"each now holds what the other held");
}

#[test]
fn walking_in_and_exploring_are_how_a_dungeon_is_met_through_the_ordinary_verbs() {
    let mut content=dungeon_content(1);
    trap(&mut content,TrapKind::Snare,2000);room(&mut content,0,RoomHolds::Rest);
    let mut world=world_of(&content);world.queue.clear();
    // Walking out to the field springs the snare nobody could have seen: fatigue, and a line in the outing's log.
    act(&mut world,P,Action::Travel {to:FIELD});
    let outing=world.players[0].expedition.unwrap();
    assert_eq!((world.traps[0].sprung,told(&world,"trap-sprung").len()),(1,1));
    assert!(world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="trap-sprung").all(|event|event.expedition==Some(outing)));
    assert!(world.players[0].body.fatigue>=300);
    // Exploring the place finds the room off it; walking through did not.
    assert_eq!(world.rooms[0].found,None);
    let player=&mut world.players[0];player.body.level=6;player.body.hp_max=440;player.body.hp=440;
    act(&mut world,P,Action::Explore);
    assert_eq!((told(&world,"room-found").len(),world.rooms[0].found.is_some()),(1,true));
    let kept=world.expedition(outing).unwrap();
    assert_eq!((kept.tally.sprung,kept.tally.finds),(1,1));
    world.validate_invariants().unwrap();
}

#[test]
fn bad_luck_does_not_hide_a_trap_the_person_already_knows_is_set() {
    let mut content=dungeon_content(1);content.renown.karma_limit=1000;trap(&mut content,TrapKind::Dart,400);
    let mut world=afield(&content);world.players[0].renown.karma=-1000;world.learn_dungeon(P,FactName::TrapSet,DART.0);
    assert_eq!(sprung_of_400(&world,false),0);
}

use super::*;
use a2_content::*;
use a2_protocol::{Action,Turn};
use crate::combat::tests::{fixture_content,world_of};
use crate::state::*;

pub(crate) const FIELD:LocationId=LocationId(0);
pub(crate) const TOWN:LocationId=LocationId(1);
const P:PlayerId=PlayerId(0);
const Q:PlayerId=PlayerId(1);
const BOAR:MonsterId=MonsterId(0);
const SENTINEL:MonsterId=MonsterId(1);

/// The combat fixture with a town a walk from its field, and room for the logs of
/// four outings, one that lost someone weighing most.
pub(crate) fn outing_content(count:u16)->Content {
    let mut content=fixture_content(count);
    content.locations.push(LocationDef {id:TOWN,name:"town".into(),kind:LocationKind::Town,safe:true,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
    content.edges.push(EdgeDef {id:EdgeId(0),from:TOWN,to:FIELD,minutes:20,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Always});
    content.population.start=TOWN;
    for name in ["travel","travel-arrived","party-hunt","near-death","party-left"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
    content.tuning.max_episode_minutes=360;
    content.expeditions=ExpeditionRules {kept:8,told:4,log_entries:64,weigh:ExpeditionWeights {death:40,raid:100,boss:50,fight:8,find:10,trap:4,chance:3,chest:2,depth:5}};
    content
}
/// Brings `who` to the end of an action they begin now, without anyone deciding anything in between.
pub(crate) fn act(world:&mut World,who:PlayerId,action:Action) {
    let report=world.apply(who,Turn {acts:Vec::new(),action});
    assert_eq!((report.act_failures.len(),report.action_failure),(0,None));
    let ends=world.players[who.index()].activity.as_ref().expect("the action began").ends;
    world.time=ends;world.complete_episode(who);world.queue.retain(|&(time,_),_|time>ends);
}
fn veteran(world:&mut World,id:PlayerId) {let player=&mut world.players[id.index()];player.body.level=6;player.body.hp_max=440;player.body.hp=440;}
fn kind<'a>(world:&'a World,event:&ChronicleEvent)->&'a str {&world.content.chronicle_kinds[event.kind.index()].name}
fn marks(expedition:&Expedition)->Vec<Option<Mark>> {expedition.detail.as_ref().unwrap().log.iter().map(|entry|match entry.what {Logged::Event {mark,..}=>Some(mark),Logged::Fight {..}=>None}).collect()}

#[test]
fn an_outing_is_exactly_one_expedition_with_its_entries_in_order() {
    let mut world=world_of(&outing_content(1));veteran(&mut world,P);
    assert_eq!(world.players[0].expedition,None);
    let report=world.apply(P,Turn {acts:Vec::new(),action:Action::Travel {to:FIELD}});assert_eq!(report.action_failure,None);
    // Out from the moment of setting off, and what they are doing says so.
    let id=ExpeditionId(0);
    assert_eq!((world.players[0].expedition,world.players[0].activity.as_ref().unwrap().expedition),(Some(id),Some(id)));
    world.time=SimTime(20);world.complete_episode(P);
    act(&mut world,P,Action::Hunt {hours:1});act(&mut world,P,Action::Hunt {hours:1});
    let open=world.expeditions[0].clone();
    assert!(open.open()&&open.detail.is_some()&&open.returned().next().is_none());
    world.validate_invariants().unwrap();
    assert!(open.detail.as_ref().unwrap().log.iter().any(|entry|matches!(entry.what,Logged::Event {..})));
    let mut sealed=world.clone();sealed.chronicle.seal(sealed.chronicle.len(), |_| false);
    let mut literal=sealed.clone();literal.chronicle.unseal();
    let a2_model::chronicle::UnsealedChronicleView::Reconstructed(view)=sealed.chronicle.unsealed_view() else {panic!("directly sealed")};
    let view=crate::world::ValidationChronicle::reconstructed(&sealed.chronicle,view);
    assert_eq!(literal.validate_expeditions(),Ok(()));
    assert_eq!(sealed.validate_expeditions_with_chronicle(&view),literal.validate_expeditions());
    assert_eq!(crate::world::BatchChronicle::new(&sealed).validate_invariants(),literal.validate_invariants());
    // Something found on it, so that it is worth keeping once it is over.
    world.expeditions[0].tally.finds=1;
    act(&mut world,P,Action::Travel {to:TOWN});
    assert_eq!((world.expeditions.len(),world.expedition_count),(1,1),"one outing, one expedition");
    let expedition=&world.expeditions[0];
    assert_eq!((expedition.started,expedition.ended,expedition.origin,expedition.deepest,expedition.depth),(SimTime(0),Some(world.time),TOWN,FIELD,0));
    assert_eq!((expedition.leader,expedition.company,&expedition.members[..],expedition.lost.len(),expedition.ending),(P,Band::Alone,&[P][..],0,Ending::Home));
    assert_eq!(expedition.returned().collect::<Vec<_>>(),vec![P]);
    assert_eq!((world.players[0].expedition,world.players[0].activity.as_ref().and_then(|activity|activity.expedition)),(None,None));
    // Eight boars in two hours of the field, each a fight won and none of them kept.
    assert_eq!((expedition.tally.won,expedition.tally.fights(),expedition.tally.kept,expedition.tally.reached),(8,8,0,1));
    assert_eq!(expedition.tally.col,40,"five col a boar");
    assert_eq!((expedition.significance,expedition.detail.is_some(),&world.told[..]),(10,true,&[id][..]));
    assert_eq!((world.outings.ended,world.outings.sizes,world.outings.fights,world.outings.col,world.outings.minutes),(1,[1,0,0,0],8,40,world.time.0));
    // While it was out its log was the whole of it, in order: the field stood in for the first time, then each fight.
    let log=&open.detail.as_ref().unwrap().log;
    assert_eq!(marks(&open),[vec![Some(Mark::Reached)],vec![None;8]].concat());
    assert!(log.windows(2).all(|pair|pair[0].time<=pair[1].time));
    assert_eq!(open.fights().collect::<Vec<_>>(),(0..8).map(FightId).collect::<Vec<_>>());
    assert!(matches!(log[1].what,Logged::Fight {place:FIELD,monster:BOAR,count:1,boss:None,result:FightResult::Won,col:5,..}));
    assert_eq!(open.detail.as_ref().unwrap().path,vec![(SimTime(20),FIELD)]);
    // Everything chronicled between setting off and coming home names it, the arrival home too.
    assert!(world.chronicle.iter().all(|event|event.expedition==Some(id)),"{:?}",world.chronicle.iter().filter(|event|event.expedition.is_none()).map(|event|kind(&world,event)).collect::<Vec<_>>());
    assert_eq!(world.expedition_of_event(EventId(0)).map(|found|found.id),Some(id));
    world.validate_invariants().unwrap();
    // Setting off again is another expedition. One that comes to nothing is counted when it is over, and that is all that is kept of it.
    act(&mut world,P,Action::Travel {to:FIELD});
    assert_eq!((world.expedition_count,world.players[0].expedition,world.expedition(ExpeditionId(1)).map(|out|out.open())),(2,Some(ExpeditionId(1)),Some(true)));
    let before=world.chronicle.len();
    act(&mut world,P,Action::Travel {to:TOWN});
    assert_eq!((world.expeditions.len(),world.expedition(ExpeditionId(1)).is_none(),world.outings.ended,world.outings.endings),(1,true,2,[2,0,0,0,0]));
    assert!(world.chronicle.range(before..).all(|event|event.expedition==Some(ExpeditionId(1))),"its events still say which outing they were of");
    world.validate_invariants().unwrap();
}

#[test]
fn a_kept_fight_and_every_event_of_an_outing_name_it_and_a_wipe_out_keeps_its_log() {
    let mut world=world_of(&outing_content(1));
    act(&mut world,P,Action::Travel {to:FIELD});
    // Three sentinels kill a novice: a fight worth keeping, on an outing nobody comes back from.
    // Each episode draws its own fight, so this is the first seeded one in which they do.
    let (fought,after)=(0..400).find_map(|episode|{let mut trial=world.clone();let fought=trial.combat(&[P],FIELD,SENTINEL,3,EpisodeId(episode),0,None);(!trial.players[0].is_alive()).then_some((fought,trial))}).expect("some seeded fight kills the novice");
    world=after;
    assert!(!fought.won&&!world.players[0].is_alive());
    let (fight,expedition)=(&world.fights[0],&world.expeditions[0]);
    assert_eq!((fight.expedition,world.expedition_of_fight(fight.id).map(|found|found.id)),(Some(expedition.id),Some(expedition.id)));
    assert!(!fight.events.is_empty()&&fight.events.iter().all(|event|world.chronicle[event.index()].expedition==Some(expedition.id)));
    assert_eq!((expedition.ended,expedition.ending,&expedition.lost[..],expedition.returned().count()),(Some(world.time),Ending::WipedOut,&[P][..],0));
    assert_eq!((expedition.tally.lost,expedition.tally.kept,expedition.significance,&world.told[..]),(1,1,48,&[expedition.id][..]));
    // The fight's line comes before the death it caused.
    let log=&expedition.detail.as_ref().expect("a death is worth telling").log;
    let at=log.iter().position(|entry|matches!(entry.what,Logged::Fight {fight:logged,result:FightResult::Defeated,..} if logged==fight.id)).expect("the fight is logged");
    let Life::Dead {event:death,..}=world.players[0].life else {panic!("dead")};
    assert!(log[at+1..].iter().any(|entry|entry.what==Logged::Event {mark:Mark::Death,event:death}));
    assert_eq!(world.players[0].expedition,None);
    world.validate_invariants().unwrap();
    // The record survives a save as it stands.
    let restored=World::restore(&outing_content(1),crate::combat::tests::battle_pack(),&world.snapshot()).unwrap();
    assert_eq!((restored.expeditions.clone(),restored.told.clone()),(world.expeditions.clone(),world.told.clone()));
}

#[test]
fn a_group_is_one_expedition_until_the_last_of_them_is_home_or_dead() {
    let mut world=world_of(&outing_content(3));
    for id in [P,Q] {veteran(&mut world,id);}
    world.parties.push(Party {id:PartyId(0),leader:P,members:vec![P,Q],pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
    for id in [P,Q] {world.players[id.index()].party=Some(PartyId(0));}
    act(&mut world,P,Action::Travel {to:FIELD});
    // The third sets out on their own, a little later: a second expedition.
    act(&mut world,PlayerId(2),Action::Travel {to:FIELD});
    assert_eq!(world.expeditions.iter().map(|expedition|(expedition.company,expedition.members.clone())).collect::<Vec<_>>(),vec![(Band::Party(PartyId(0)),vec![P,Q]),(Band::Alone,vec![PlayerId(2)])]);
    act(&mut world,P,Action::Hunt {hours:1});
    assert!(world.expeditions[0].tally.won>0&&world.expeditions[1].tally.fights()==0,"a fight belongs to the outing of those in it");
    // They part out there. One walks home; the outing is not over while the other is still out.
    world.apply(Q,Turn {acts:vec![a2_protocol::Act::LeaveParty],action:Action::Travel {to:TOWN}});
    let ends=world.players[Q.index()].activity.as_ref().expect("walking home").ends;world.time=ends;world.complete_episode(Q);world.queue.retain(|&(time,_),_|time>ends);
    assert_eq!((world.players[Q.index()].expedition,world.expeditions[0].ended,world.players[P.index()].expedition),(None,None,Some(ExpeditionId(0))));
    assert_eq!(world.expeditions[0].returned().count(),0,"nobody is back from an outing that is not over");
    world.validate_invariants().unwrap();
    world.expeditions[0].tally.finds=1;
    act(&mut world,P,Action::Travel {to:TOWN});
    let expedition=&world.expeditions[0];
    assert_eq!((expedition.ended,expedition.returned().collect::<Vec<_>>()),(Some(world.time),vec![P,Q]));
    assert!(world.expeditions[1].open());
    assert_eq!((world.outings.ended,world.outings.sizes),(1,[0,1,0,0]));
    world.validate_invariants().unwrap();
}

#[test]
fn a_fight_logs_to_an_outing_only_what_happened_to_its_members() {
    let mut world=world_of(&outing_content(2));
    for id in [P,Q] {veteran(&mut world,id);}
    act(&mut world,P,Action::Travel {to:FIELD});
    world.players[Q.index()].body.location=FIELD;
    let outings=[(ExpeditionId(0),0usize)];
    let about=|world:&mut World,leaver:PlayerId|world.record(crate::receipt::Receipt::PartyLeft {leaver,hunts:1,came_apart:0},FIELD);
    let theirs=about(&mut world,P);
    let not_theirs=about(&mut world,Q);
    assert_eq!(world.outing_of_event(&outings,theirs),Some(ExpeditionId(0)));
    assert_eq!(world.outing_of_event(&outings,not_theirs),None,"one who was not out on it has no line in its log");
}

#[test]
fn an_outing_that_weighs_nothing_is_only_counted_and_the_rest_are_kept_and_told_by_weight() {
    let mut content=outing_content(1);content.expeditions.kept=3;content.expeditions.told=2;
    let mut world=world_of(&content);world.queue.clear();
    let outing=|world:&mut World,finds:u8| {
        world.begin_expedition(P,&[P],TOWN);
        world.expeditions.last_mut().unwrap().tally.finds=finds;
        world.time=SimTime(world.time.0+10);world.expedition_home(P);
        world.validate_invariants().unwrap();
    };
    let held=|world:&World|world.expeditions.iter().map(|expedition|(expedition.id.0,expedition.significance,expedition.detail.is_some())).collect::<Vec<_>>();
    // Five outings that found one, three, nothing, two and one hidden things, with room for three records and two logs.
    for finds in [1,3,0] {outing(&mut world,finds);}
    assert_eq!((held(&world),world.outings.ended),(vec![(0,10,true),(1,30,true)],3),"the one that found nothing is counted and gone");
    for finds in [2,1] {outing(&mut world,finds);}
    assert_eq!(held(&world),vec![(1,30,true),(3,20,true),(4,10,false)],"the lightest record went, and of two as light the older");
    assert_eq!((world.told.to_vec(),world.outings.ended,world.outings.minutes,world.expedition_count),(vec![ExpeditionId(1),ExpeditionId(3)],5,50,5));
    // Among equals the older makes room.
    outing(&mut world,2);
    assert_eq!((held(&world),world.told.to_vec()),(vec![(1,30,true),(3,20,false),(5,20,true)],vec![ExpeditionId(1),ExpeditionId(5)]));
}

#[test]
fn a_log_holds_what_it_has_room_for_and_counts_the_rest() {
    let mut content=outing_content(1);content.expeditions.log_entries=3;
    let mut world=world_of(&content);veteran(&mut world,P);
    act(&mut world,P,Action::Travel {to:FIELD});act(&mut world,P,Action::Hunt {hours:1});
    let expedition=&world.expeditions[0];let detail=expedition.detail.as_ref().unwrap();
    assert_eq!((detail.log.len(),detail.unlogged,expedition.tally.won),(3,2,4));
    world.validate_invariants().unwrap();
}

#[test]
fn a_fight_run_from_is_a_flight_until_a_later_one_is_won() {
    let mut world=world_of(&outing_content(1));
    act(&mut world,P,Action::Travel {to:FIELD});
    // Hurt enough coming in that a pair of boars is reason to leave at once, and with no draught to change that.
    world.players[0].body.hp=50;world.players[0].policy.retreat_below=a2_base::Permille::new(300);world.players[0].inventory.clear();
    let fled=(0..400).find_map(|episode|{let mut trial=world.clone();let fought=trial.combat(&[P],FIELD,BOAR,2,EpisodeId(episode),0,None);(fought.broke_off&&trial.players[0].is_alive()).then_some(trial)}).expect("some seeded fight is run from");
    assert_eq!((fled.expeditions[0].ending,fled.expeditions[0].tally.fled+fled.expeditions[0].tally.stalled),(Ending::Fled,1));
    let mut home=fled.clone();act(&mut home,P,Action::Travel {to:TOWN});
    assert_eq!((home.outings.endings,home.expeditions.len()),([0,0,1,0,0],0),"driven off, and nothing else to tell of it");
    // A later fight won puts the flight behind them.
    let mut on=fled.clone();veteran(&mut on,P);on.players[0].policy.retreat_below=a2_base::Permille::new(100);
    assert!(on.combat(&[P],FIELD,BOAR,1,EpisodeId(900),0,None).won);
    assert_eq!(on.expeditions[0].ending,Ending::Home);
}

#[test]
fn a_raid_that_marches_is_an_expedition_found_by_its_raid_and_told_whole() {
    use crate::boss::tests::{raid,TRUE_PLAN};
    use crate::floors::tests::tower;
    let (room,below,lord)=(LocationId(0),LocationId(1),BossId(0));
    let mut world=tower(4);
    let mut content=(*world.content).clone();content.expeditions=outing_content(1).expeditions;content.resolve_runtime().unwrap();world.content=std::sync::Arc::new(content);
    for player in &mut world.players {player.body.location=below;}
    raid(&mut world,&TRUE_PLAN);
    act(&mut world,P,Action::Travel {to:room});
    let world=(0..200).find_map(|episode|{let mut trial=world.clone();trial.attempt_boss(P,EpisodeId(episode));trial.bosses[0].fallen.is_some().then_some(trial)}).expect("some seeded attempt brings the lord down");
    let expedition=world.expeditions_of_raid(RaidId(0)).next().expect("the raid marched");
    assert_eq!((expedition.company,expedition.leader,expedition.members.len(),expedition.ending,expedition.open()),(Band::Raid {raid:RaidId(0),boss:lord},P,4,Ending::BossFell(lord),true));
    let fight=world.fights.iter().find(|fight|fight.boss==Some(lord)).expect("a boss fight is kept");
    assert_eq!(fight.expedition,Some(expedition.id));
    // The attempt, the fight, and the fall, in that order; what the fall paid is in the fight's line and the tally.
    let log=&expedition.detail.as_ref().unwrap().log;
    let at=|wanted:&dyn Fn(&Logged)->bool|log.iter().position(|entry|wanted(&entry.what)).expect("logged");
    let (attempt,fought,fell)=(at(&|what|matches!(what,Logged::Event {mark:Mark::BossAttempt,..})),at(&|what|matches!(what,Logged::Fight {boss:Some(_),result:FightResult::Won,..})),at(&|what|matches!(what,Logged::Event {mark:Mark::BossFell,..})));
    assert!(attempt<fought&&fought<fell,"{log:?}");
    let Logged::Fight {xp,col,..}=log[fought].what else {unreachable!()};
    assert_eq!((col,expedition.tally.col),(700,700),"the lord's col, shared among those who stayed");
    assert!(xp>0&&expedition.tally.xp==xp);
    // The raid is dissolved by the fall; the expedition goes on until its people are home.
    assert!(!world.raids[0].active);
    let mut world=world;
    let living:Vec<PlayerId>=world.players.iter().filter(|player|player.is_alive()).map(|player|player.id).collect();
    for &member in &living {world.players[member.index()].activity=None;act(&mut world,member,Action::Travel {to:below});}
    let expedition=world.expeditions_of_raid(RaidId(0)).next().unwrap();
    assert_eq!((expedition.ended,expedition.ending,expedition.returned().collect::<Vec<_>>(),expedition.detail.is_some()),(Some(world.time),Ending::BossFell(lord),living,true));
    assert!(expedition.significance>=150,"a raid that brought a boss down is told");
    world.validate_invariants().unwrap();
}

fn adopting(method:MethodId)->crate::mind::Intention {
    crate::mind::Intention::from(Some(a2_protocol::IntentionStatus {goal:0,method,step:0,steps:a2_base::FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:a2_base::FixedVec::new(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:a2_base::FixedVec::new()}))
}

#[test]
fn an_outing_records_the_method_of_its_leaders_intention_and_nothing_when_there_is_none() {
    let mut world=world_of(&outing_content(2));
    let purpose=|world:&World|world.expeditions.last().expect("an outing is out").purpose;
    world.players[Q.index()].mind.intention=adopting(MethodId(3));
    world.begin_expedition(P,&[P],TOWN);
    let alone=purpose(&world);
    world.begin_expedition(Q,&[Q],TOWN);
    let planned=purpose(&world);
    // A follower's own plan does not stand for the group's: the leader's does.
    world.players[P.index()].mind.intention=adopting(MethodId(7));
    world.begin_expedition(Q,&[P,Q],TOWN);
    assert_eq!((alone,planned,purpose(&world)),(None,Some(MethodId(3)),Some(MethodId(3))));
}

/// The first outings of a small shipped world each carry the method that put their
/// leader on the road, and recording it moves nothing: a second run of the same seed
/// reaches the same bytes.
#[test]
fn the_first_outings_of_a_shipped_world_carry_the_method_that_started_them_and_the_world_reproduces() {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=16u16.max(u16::try_from(content.cast_present().count()).unwrap());content.resolve_runtime().unwrap();
    let battle=a2_cardinal::battle::compile_battle(&root).unwrap();
    let run=||{
        let mut world=World::new(&content,&battle,1);
        let mut seen=Vec::new();
        // One minute at a time, so that a leader's plan cannot have changed between setting out and being looked at.
        for minute in 1..=3*24*60 {
            let before=world.expedition_count;
            world.run_until(SimTime(minute));
            for id in before..world.expedition_count {
                let expedition=world.expedition(ExpeditionId(id)).expect("an outing that has just begun is out");
                let current=world.players[expedition.leader.index()].mind.intention.as_ref().map(|intention|intention.method);
                assert_eq!(expedition.purpose,current,"outing {id} led by {:?}",expedition.leader);
                seen.push(expedition.purpose);
            }
            if seen.len()>=6 {break;}
        }
        (world.hash(),seen)
    };
    let (hash,seen)=run();
    assert!(seen.len()>=3,"a few outings set out in three days, saw {}",seen.len());
    let method=seen.iter().flatten().next().copied().expect("some outing was started by a method");
    assert!(!content.methods[method.index()].says.is_empty(),"the method that started it has words");
    assert_eq!(run().0,hash);
}

#[test]
fn a_live_fight_result_follows_earlier_entries_since_its_admission() {
    let content=outing_content(1);let mut world=world_of(&content);world.queue.clear();
    world.begin_expedition(P,&[P],TOWN);let outings=world.outings_entering(&[P]);
    world.fight_count=3;
    let fought=|fight|Fought {fight:FightId(fight),place:FIELD,monster:BOAR,count:1,boss:None,result:FightResult::Won,harm:0,remedies:0,xp:0,col:0,kept:false};
    world.time=SimTime(1);world.expedition_fought(&[(ExpeditionId(0),0)],fought(0));
    world.time=SimTime(2);world.expedition_fought(&[(ExpeditionId(0),1)],fought(2));world.expedition_fought(&outings,fought(1));
    let detail=world.expeditions[0].detail.as_ref().unwrap();
    assert_eq!(detail.log.iter().map(|entry|entry.time).collect::<Vec<_>>(),vec![SimTime(1),SimTime(2),SimTime(2)]);
    assert_eq!(world.expeditions[0].fights().collect::<Vec<_>>(),vec![FightId(0),FightId(1),FightId(2)]);
    world.validate_expeditions().unwrap();
    let restored=World::restore(&content,crate::combat::tests::battle_pack(),&world.snapshot()).unwrap();
    assert_eq!(restored.expeditions,world.expeditions);
}

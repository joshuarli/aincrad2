use super::*;
use a2_protocol::BeliefSource;
use crate::news::News;
use crate::offers::{Sight,offers};

fn seen(view:&Observation,content:&Content,now:SimTime)->Vec<Offer> {offers(&Sight {view,content,now,underway:None,heed:Heed::Known,joining:false,name:&|id|id.0.to_string(),fact:&|fact|fact.kind.0.to_string(),tend:&|_,_|None})}

fn world(seed:u64)->World {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let content=a2_cardinal::compile(&root).unwrap();
    let battle=a2_cardinal::battle::compile_battle(&root).unwrap();
    World::new(&content,&battle,seed)
}
fn settle(play:&mut Play)->Progress {
    let mut whole=play.advance(1_000_000).unwrap();
    while whole.stop==Stop::Working {whole.extend(play.advance(1_000_000).unwrap());}
    whole
}
/// Takes the first offer whose key starts with `key` and plays it out.
fn take(play:&mut Play,key:&str)->Option<Progress> {
    let decision=play.decision().ok()?;
    let offer=decision.offers.iter().find(|offer|offer.key.starts_with(key)&&offer.blocked.is_none())?;
    play.take(decision.revision,&offer.key).unwrap();Some(settle(play))
}
/// Plays `choices` again in small pieces, saving and restoring between them.
fn replay(mut again:Play,choices:&[Choice])->(usize,Play) {
    let mut retold=0;
    for choice in choices.to_vec() {
        again.choose(choice.revision,choice.intent).unwrap();
        loop {
            let part=again.advance(700).unwrap();retold+=part.steps.len();
            again=Play::restore(&again.world().content,&again.world().battle,&again.save()).unwrap();
            if part.stop!=Stop::Working {break;}
        }
    }
    (retold,again)
}
#[test]
fn looking_changes_nothing_and_a_stale_choice_is_refused() {
    let mut play=Play::new(world(51),PlayerId(0)).unwrap();
    let before=play.digest();let decision=play.decision().unwrap();
    assert_eq!(decision,play.decision().unwrap());play.observe();assert_eq!(play.digest(),before);
    assert!(decision.offers.iter().any(|offer|offer.domain==Domain::Goals)&&decision.offers.iter().any(|offer|offer.key=="wait"));
    let mut keys:Vec<_>=decision.offers.iter().map(|offer|offer.key.as_str()).collect();keys.sort_unstable();let all=keys.len();keys.dedup();assert_eq!(keys.len(),all,"a key names one offer");
    play.take(decision.revision,"wait").unwrap();
    assert_eq!(play.take(decision.revision,"wait"),Err(Refusal::Busy));
    let progress=settle(&mut play);
    assert_eq!(progress.stop,Stop::Completed);assert_eq!(progress.to.0-progress.from.0,60);
    let held=play.digest();
    assert_eq!(play.take(decision.revision,"wait"),Err(Refusal::Stale {revision:decision.revision+1}));
    assert_eq!(play.take(decision.revision+1,"nothing"),Err(Refusal::UnknownOffer {key:"nothing".into()}));
    assert_eq!(play.digest(),held,"a refused choice leaves the world as it was");
}
#[test]
fn a_night_in_the_labyrinth_is_offered_as_a_camp() {
    let label=|kind:a2_content::LocationKind|{
        let mut world=world(51);
        world.players[0].body.location=world.content.locations.iter().find(|place|place.kind==kind).unwrap().id;
        Play::new(world,PlayerId(0)).unwrap().decision().unwrap().offers.into_iter().find(|offer|offer.key=="rest").map(|offer|offer.label)
    };
    assert_eq!(label(a2_content::LocationKind::Labyrinth).as_deref(),Some("camp here six hours"));
    assert_eq!(label(a2_content::LocationKind::Field),None,"nobody lies down in the open");
}
#[test]
fn news_is_what_reached_the_person_and_offers_the_raids_called_beside_them() {
    use crate::news::news;
    use a2_content::runtime::FactName;
    let play=Play::new(world(51),PlayerId(0)).unwrap();let content=&play.world().content;let mut view=play.observe();
    let order=content.runtime.boss_order();let caller=view.here.players.first().expect("someone stands by").player;let now=play.now();
    let starts=now.plus_minutes(120);let here=view.here.location;
    let mut told=|name,a:u32,b,value|{let mut belief=view.beliefs[0].clone();belief.fact=a2_protocol::FactRef {kind:content.runtime.fact(name).unwrap(),a,b};belief.value=value;belief.confidence=a2_base::Permille::new(800);belief.source=BeliefSource::Told {source:caller};view.beliefs.push(belief);};
    assert_eq!(play.news()[0],News::Front {fallen:None,standing:Some(order[0])},"nothing has reached them yet");
    told(FactName::BossFallen,u32::from(order[1].0),0,1);
    for (boss,at) in [(order[0],starts.0),(order[2],starts.0),(order[3],now.0)] {told(FactName::RaidMeeting,u32::from(boss.0),caller.0,i32::try_from(at).unwrap());}
    told(FactName::RaidMeetingLocation,u32::from(order[2].0),caller.0,i32::from(here.0));
    let heard=news(&view,content,now);
    assert!(matches!(&heard[0],News::Front {fallen:Some((boss,hearing)),standing:Some(next)} if *boss==order[1]&&*next==order[2]&&hearing.confidence==800&&hearing.source==(BeliefSource::Told {source:caller})),"{heard:?}");
    let raids:Vec<_>=heard.iter().filter_map(|news|if let News::Raid {boss,at,starts,..}=news {Some((*boss,*at,*starts))} else {None}).collect();
    assert_eq!(raids,[(order[2],Some(here),starts)],"a raid on a fallen boss and one already gathered are no news");
    let offered=seen(&view,content,now);
    let joins:Vec<_>=offered.iter().filter(|offer|offer.key.starts_with("join-raid:")).collect();
    assert_eq!(joins.len(),1);assert!(matches!(&joins[0].intent,Intent::Do {turn} if turn.acts==[Act::Propose {to:caller,proposal:Proposal::RaidSignup {boss:order[2]},via:None}]));
    view.here.players.clear();assert!(!seen(&view,content,now).iter().any(|offer|offer.key.starts_with("join-raid:")),"a caller out of reach cannot be asked");
}
#[test]
fn a_refused_turn_costs_no_time_and_says_why() {
    let mut play=Play::new(world(51),PlayerId(0)).unwrap();
    play.choose(0,Intent::Do {turn:Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(u16::MAX)}}}).unwrap();
    let progress=settle(&mut play);
    assert_eq!(progress.stop,Stop::Refused {failure:Failure::UnknownRoute});assert_eq!(progress.from,progress.to);
    assert!(play.decision().is_ok());
}
#[test]
fn an_expedition_plays_the_same_saved_batched_or_replayed() {
    // People who have fought before: what is tried is the outing, and two beginners often end theirs dead.
    let mut seasoned=world(51);let combat=seasoned.content.runtime.skill(a2_content::runtime::SkillName::Combat).unwrap();
    for player in &mut seasoned.players {player.proficiency.insert(combat,a2_base::Permille::new(400));}
    let start=Play::new(seasoned,PlayerId(0)).unwrap();let mut play=start.clone();let mut steps=Vec::new();
    let company=|play:&Play|play.observe().me.party.map_or(1,|party|party.members.len());
    for person in start.decision().unwrap().offers.iter().filter(|offer|offer.key.starts_with("invite:")) {
        let Some(asked)=take(&mut play,&person.key) else {continue;};steps.extend(asked.steps);
        steps.extend(take(&mut play,"wait").unwrap().steps);
        if company(&play)>1 {break;}
    }
    assert!(company(&play)>1,"someone agrees to come");
    let mut progress=take(&mut play,"hunt-at:").expect("known ground is offered");let mut stops=vec![progress.stop.clone()];
    while progress.stop!=Stop::Home {
        assert!(stops.len()<40&&play.ending().is_none(),"{stops:?}");
        steps.extend(progress.steps);
        assert!(matches!(play.decision().unwrap().underway,Some(Underway {aim:Aim::Expedition {..},..})),"{stops:?}");
        progress=take(&mut play,if stops.len()>12 {"turn-back"} else {"resume"}).expect("an interrupted expedition can go on or turn back");
        stops.push(progress.stop.clone());
    }
    steps.extend(progress.steps);
    assert!(play.world().content.locations[play.observe().here.location.index()].safe);
    assert!(steps.iter().filter_map(|step|step.outcome.as_ref()).any(|outcome|outcome.encounters_won>0&&outcome.xp>0));
    let decision=play.decision().unwrap();assert_eq!(decision.underway,None);assert!(!decision.offers.iter().any(|offer|offer.key=="resume"));
    assert_eq!(play.choose(decision.revision,Intent::Resume),Err(Refusal::NothingUnderway));
    let (retold,again)=replay(start,play.choices());
    assert_eq!((retold,again.digest()),(steps.len(),play.digest()));
}
#[test]
fn an_answer_goes_on_with_what_it_interrupted() {
    let mut play=Play::new(world(51),PlayerId(0)).unwrap();take(&mut play,"heed:anyone").unwrap();
    let goals:Vec<_>=play.world().content.goals.iter().map(|goal|goal.id).collect();
    for goal in goals.into_iter().cycle().take(60) {
        let revision=play.decision().unwrap().revision;play.choose(revision,Intent::Pursue {goal,hours:48,spend:0}).unwrap();
        let Stop::Proposal {message}=settle(&mut play).stop else {continue;};
        let decision=play.decision().unwrap();let until=decision.underway.as_ref().expect("the goal is kept").until;
        play.choose(decision.revision,Intent::Answer {message,accept:false}).unwrap();
        let progress=settle(&mut play);
        assert!(progress.steps.len()>1||progress.stop!=Stop::Completed,"{progress:?}");
        assert!(!play.observe().inbox.iter().any(|held|held.id==message));
        if let Some(underway)=play.decision().unwrap().underway {assert_eq!(underway.until,until,"an answer buys no more time");}
        return;
    }
    panic!("no one proposed anything");
}
#[test]
fn only_those_heeded_interrupt() {
    let play=Play::new(world(51),PlayerId(0)).unwrap();let mut view=play.observe();
    let from=view.here.players[0].player;
    let message=a2_protocol::InboxMessage {id:MessageId(9),from,content:MessageContent::Proposal(Proposal::Friend),time:play.now(),via:None,appeal:0};
    view.relationships.retain(|known|known.player!=from);
    assert_eq!([Heed::Anyone,Heed::Known,Heed::Nobody].map(|heed|asks(&view,heed,&message)),[true,false,false]);
    view.me.party=Some(a2_protocol::PartyStatus {id:PartyId(0),suspended:false,leader:from,members:vec![from,view.me.id],next_action:None});
    assert_eq!([Heed::Anyone,Heed::Known,Heed::Nobody].map(|heed|asks(&view,heed,&message)),[true,true,false]);
}
#[test]
fn someone_led_may_only_follow_wait_or_part() {
    let play=Play::new(world(51),PlayerId(0)).unwrap();let mut view=play.observe();let leader=view.here.players[0].player;
    view.me.party=Some(a2_protocol::PartyStatus {id:PartyId(0),suspended:false,leader,members:vec![leader,view.me.id],next_action:None});
    let offers=seen(&view,&play.world().content,play.now());
    for key in ["follow","leave-party","wait"] {assert!(offers.iter().any(|offer|offer.key==key&&offer.blocked.is_none()),"{key}");}
    for offer in offers.iter().filter(|offer|["travel:","hunt","search-at:","explore","rest","pursue:","treat:","forage"].iter().any(|key|offer.key.starts_with(key))) {assert!(offer.blocked.is_some(),"{}",offer.key);}
}
#[test]
fn what_the_person_cannot_know_changes_no_offer() {
    let play=Play::new(world(51),PlayerId(0)).unwrap();let held=(play.decision().unwrap(),play.news());
    let near:Vec<_>=play.observe().here.players.iter().map(|seen|seen.player).collect();
    let mut other=play.clone();let mut touched=0;
    for person in &mut other.world.players {if person.id!=PlayerId(0)&&!near.contains(&person.id) {person.body.hp=1;person.body.level=1;touched+=1;}}
    for boss in &mut other.world.bosses {boss.hp=1;}
    assert!(touched>0);assert_eq!((other.decision().unwrap(),other.news()),held);
}
#[test]
fn a_fight_met_while_foraging_waits_for_its_fighters_own_moves() {
    let mut play=Play::new(world(51),PlayerId(0)).unwrap();let mut moves=0;
    take(&mut play,"fights:by-hand").unwrap();take(&mut play,"travel:").unwrap();
    for _ in 0..40 {
        let Ok(decision)=play.decision() else {break;};
        if decision.why==Stop::Fight {moves+=1;assert!(decision.offers.iter().all(|offer|offer.key.starts_with("move:")));take(&mut play,"move:").unwrap();continue;}
        if moves>0 {break;}
        play.choose(decision.revision,Intent::Do {turn:Turn {acts:Vec::new(),action:Action::Forage {hours:4}}}).unwrap();settle(&mut play);
    }
    assert!(moves>0,"something is met while foraging");
}
#[test]
fn every_pursuit_ends_in_a_decision_within_its_bounds() {
    let first=Play::new(world(51),PlayerId(3)).unwrap();
    for definition in &first.world().content.goals.clone() {
        let mut play=first.clone();let col=play.observe().me.col;
        play.choose(0,Intent::Pursue {goal:definition.id,hours:24,spend:0}).unwrap();
        let progress=settle(&mut play);
        assert!(progress.steps.len()<500,"{}",definition.name);
        let mut still=std::collections::BTreeMap::<_,u32>::new();for step in &progress.steps {*still.entry(step.at).or_default()+=1;}
        assert!(still.values().all(|turns|*turns<=u32::from(MAX_IDLE_TURNS)+1),"{}: {still:?}",definition.name);
        assert!(play.ending().is_some()||play.decision().is_ok(),"{}: {:?}",definition.name,progress.stop);
        assert!(play.observe().me.col>=col.saturating_sub(100),"{}: spending nothing was asked: {progress:?}",definition.name);
    }
}
#[test]
fn a_player_gets_no_favours_and_death_ends_the_game() {
    let mut play=Play::new(world(51),PlayerId(0)).unwrap();
    play.world.players[0].body.hp=1;
    let mut ended=false;let mut last=play.clone();
    for _ in 0..40 {
        let decision=match play.decision() {Ok(decision)=>decision,Err(Refusal::Over {ending})=>{assert_eq!(ending,Ending::Died);ended=true;break;}Err(other)=>panic!("{other:?}")};
        play.world.players[0].body.hp=1;
        let key=["hunt","explore"].iter().find(|key|decision.offers.iter().any(|offer|offer.key==**key)).map_or_else(||decision.offers.iter().find(|offer|offer.key.starts_with("travel:")&&offer.danger!=Some(Danger::Safe)).map_or("wait".into(),|offer|offer.key.clone()),|key|(*key).to_owned());
        last=play.clone();play.take(decision.revision,&key).unwrap();settle(&mut play);
    }
    assert!(ended,"hunting at one hit point kills");
    let fatal=play.choices().last().unwrap().clone();assert_eq!(replay(last,&[fatal]).1.digest(),play.digest(),"the world stops at the death however the time is cut");
    assert_eq!(play.choose(play.state.revision,Intent::Do {turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:1}}}),Err(Refusal::Over {ending:Ending::Died}));
}
#[test]
fn a_pursuit_leaves_promises_crimes_and_partings_to_its_player() {
    let to=PlayerId(1);
    for act in [Act::Propose {to,proposal:Proposal::PartyInvite,via:None},Act::Equip {item:ItemId(0)},Act::Buy {vendor:VendorId(0),item:ItemKindId(0),qty:1}] {assert!(routine(&act),"{act:?}");}
    for act in [Act::LeaveParty,Act::AttackPlayer {target:to,situation:a2_protocol::AttackSituation::Evil},Act::Reply {message:MessageId(0),accept:true},Act::Propose {to,proposal:Proposal::Friend,via:None},Act::Propose {to,proposal:Proposal::Membership,via:None},Act::LeaveGroup {reason:a2_protocol::GroupLeaveReason::Cost}] {assert!(!routine(&act),"{act:?}");}
}
#[test]
fn a_save_that_is_not_a_whole_game_of_this_format_is_refused() {
    let play=Play::new(world(51),PlayerId(0)).unwrap();let (content,battle,saved)=(&play.world().content,&play.world().battle,play.save());
    let refused=|bytes:&[u8]|Play::restore(content,battle,bytes).err().expect("refused");
    assert!(refused(&saved[..6]).contains("truncated"));
    let mut other=saved.clone();other[0]=b'X';assert!(refused(&other).contains("not a saved game"));
    let mut later=saved.clone();later[4]=99;assert!(refused(&later).contains("format 99"));
    refused(&saved[..saved.len()/2]);
    let mut loose=play.clone();loose.world.players[0].controller=a2_sim::Controller::Heuristic;assert!(refused(&loose.save()).contains("does not control"));
    assert_eq!(Play::restore(content,battle,&saved).unwrap().digest(),play.digest());
}
#[test]
fn what_is_offered_freely_can_be_done() {
    let mut grown=world(51);grown.run_until(SimTime(0).plus_minutes(a2_base::time::MINUTES_PER_DAY*20));
    let leader=grown.groups.iter().filter(|group|group.dissolved.is_none()).max_by_key(|group|group.members.len()).and_then(|group|group.leader);
    // Few carry something the shop where they stand would buy, so one who does is looked for and not left to who is asked.
    let seller=(0..100).map(PlayerId).find(|id|Play::new(grown.clone(),*id).ok().and_then(|play|play.decision().ok()).is_some_and(|decision|decision.offers.iter().any(|offer|offer.blocked.is_none()&&offer.key.starts_with("sell:"))));
    let people=leader.into_iter().chain(seller).chain((0..100).step_by(9).map(PlayerId)).filter(|id|grown.players[id.index()].is_alive());
    let mut refused=std::collections::BTreeMap::<String,(u32,u32,std::collections::BTreeSet<String>)>::new();
    for id in people {
        let Ok(play)=Play::new(grown.clone(),id) else {continue;};let Ok(decision)=play.decision() else {continue;};
        let mut seen=std::collections::BTreeMap::<String,u32>::new();
        for offer in decision.offers.iter().filter(|offer|offer.blocked.is_none()) {
            let family=offer.key.split(':').next().unwrap().to_owned();let times=seen.entry(family.clone()).or_default();*times+=1;if *times>3 {continue;}
            let mut trial=play.clone();trial.take(decision.revision,&offer.key).unwrap();let progress=trial.advance(1).unwrap();
            let entry=refused.entry(family).or_default();entry.0+=1;
            let first=progress.steps.first().or(trial.state.open.as_ref());
            if let Some(step)=first {for failure in step.failure.iter().chain(step.act_failures.iter().map(|(_,failure)|failure)) {entry.1+=1;entry.2.insert(format!("{failure:?} {}",offer.label));}}
        }
    }
    // Whether another person is free, willing or has room is not the player's to know, and a goal plans by what it believes.
    let others=["accept","befriend","chance","confide","date","found-band","gift","invite","join-raid","pursue","recruit","seek-backing","spar","stand-for-leader","summon"];
    for (family,(tried,failed,why)) in &refused {assert!(*failed==0||others.contains(&family.as_str()),"{family} refused {failed} of {tried}: {why:?}");}
    for family in ["appoint","aim","dues","give-purse","skill","hunt-at","sell"] {assert!(refused.contains_key(family),"{family} is offered to someone: {:?}",refused.keys());}
}

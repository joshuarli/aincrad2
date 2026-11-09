//! A frontier's shortfalls from saved state, beside the gates that were actually evaluated.
use a2_base::{SimTime,ids::{BossId,CommitmentId,LocationId,PlayerId}};
use a2_content::runtime::{ChronicleName,GoalName};
use a2_protocol::{Action,Proposal};
use a2_sim::{World,instrumentation::{GateCounts,Stage},state::{CPhase,Duty,OStatus}};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Check {Alive,OnFloor,Level,Goal,Call,Signed,Arrival,Muster,Room,Attempt,Win}
impl Check {
    pub fn name(self)->&'static str {match self {Self::Alive=>"living people",Self::OnFloor=>"people on the floor",Self::Level=>"people at the requested level",Self::Goal=>"ready people with the clear-boss goal",Self::Call=>"raid calls",Self::Signed=>"signers on the last call",Self::Arrival=>"attendance met on the last call",Self::Muster=>"companies mustered",Self::Room=>"living people at the boss place now",Self::Attempt=>"boss attempts",Self::Win=>"boss wins"}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Step {pub check:Check,pub count:u64,pub needed:u64}
impl Step {pub fn short(&self)->bool {self.count<self.needed}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Signer {pub player:PlayerId,pub status:OStatus,pub alive:bool,pub location:LocationId,pub level:u8,pub on_floor:bool,pub busy:bool,pub raiding:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Call {pub id:CommitmentId,pub caller:PlayerId,pub created:SimTime,pub place:LocationId,pub start:SimTime,pub end:SimTime,pub phase:CPhase,pub signers:Vec<Signer>,pub mustered:Vec<PlayerId>,pub current_leader:Option<PlayerId>}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Frontier {pub boss:BossId,pub floor:u8,pub level:u16,pub size:u16,pub steps:Vec<Step>,pub last_call:Option<Call>,pub gates:Vec<(Stage,GateCounts)>,pub free_ready:u64,pub route_ready:u64,pub hurt_ready:u64,pub ready_elsewhere:Vec<(u8,u64)>}
impl Frontier {pub fn first_shortfall(&self)->Option<Check> {self.steps.iter().find(|step|step.short()).map(|step|step.check)}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Diagnosis {pub time:SimTime,pub frontier:Option<Frontier>}

/// Readiness describes the present population; it is not a reconstruction of why a
/// signer was rejected. The commitment retains that person's outcome, while gate
/// tallies retain reasons across evaluations without assigning them to individuals.
pub fn inspect(world:&World)->Diagnosis {
    let content=&world.content;
    let Some(boss)=content.runtime.boss_order().iter().copied().find(|boss|world.bosses[boss.index()].fallen.is_none()&&(content.floors.is_empty()||content.floors.iter().any(|floor|floor.locations.contains(&content.bosses[boss.index()].location)))) else {return Diagnosis {time:world.time,frontier:None};};
    let def=&content.bosses[boss.index()];let floor=content.runtime.floor_of(def.location);
    let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()).collect();
    let on_floor:Vec<_>=living.iter().copied().filter(|player|content.runtime.floor_of(player.body.location)==floor).collect();
    let ready:Vec<_>=on_floor.iter().copied().filter(|player|u16::from(player.body.level)>=def.raid_min_level).collect();
    let goal=content.runtime.goal(GoalName::ClearBoss);
    let wants=ready.iter().filter(|player|player.mind.goals.iter().any(|held|Some(held.kind)==goal)).count();
    let calls:Vec<_>=world.standing.commitments.iter().filter(|call|call.proposal==Proposal::RaidSignup {boss}).collect();
    let formed=content.runtime.chronicle(ChronicleName::RaidFormed);
    let last_call=calls.iter().max_by_key(|call|(call.created,call.id)).map(|call|{
        let mustering=world.chronicle.iter().filter(|event|Some(event.kind)==formed).enumerate().find(|(_,event)|event.commitment==Some(call.id));
        let mustered=mustering.map_or_else(Vec::new,|(_,event)|event.actors.clone());
        let current_leader=mustering.map(|(index,_)|world.raids.get(index).expect("a mustering retains its raid").leader);
        let signers=call.obligations.iter().filter(|duty|matches!(duty.duty,Duty::BePresent)).map(|duty|{
            let player=&world.players[duty.who.index()];
            Signer {player:duty.who,status:duty.status.clone(),alive:player.is_alive(),location:player.body.location,level:player.body.level,on_floor:content.runtime.floor_of(player.body.location)==floor,busy:player.activity.as_ref().is_some_and(|episode|!matches!(episode.action,Action::Wait {..}|Action::HangOut {..})),raiding:player.raid.is_some()}
        }).collect();
        Call {id:call.id,caller:call.created_by,created:call.created,place:call.location.expect("a raid call has a meeting place"),start:call.window.start,end:call.window.end,phase:call.phase.clone(),signers,mustered,current_leader}
    });
    let count=|value:usize|u64::try_from(value).expect("a saved population fits");
    let arrived=last_call.as_ref().map_or(0,|call|count(call.signers.iter().filter(|signer|signer.status==OStatus::Met).count()));
    let signed=last_call.as_ref().map_or(0,|call|count(call.signers.len()));
    let company=count(world.raids.iter().filter(|raid|raid.boss==boss).count());
    let room=count(living.iter().filter(|player|player.body.location==def.location).count());
    let needed=u64::from(def.raid_min_size);
    let steps=[(Check::Alive,count(living.len()),needed),(Check::OnFloor,count(on_floor.len()),needed),(Check::Level,count(ready.len()),needed),(Check::Goal,count(wants),1),
        (Check::Call,count(calls.len()),1),(Check::Signed,signed,needed),(Check::Arrival,arrived,needed),(Check::Muster,company,1),(Check::Room,room,needed),(Check::Attempt,u64::from(world.bosses[boss.index()].attempts),1),(Check::Win,0,1)]
        .into_iter().map(|(check,count,needed)|Step {check,count,needed}).collect();
    let free_ready=count(ready.iter().filter(|player|player.raid.is_none()&&player.activity.is_none()&&!player.standing.commitments.iter().any(|id|world.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.iter().any(|duty|duty.who==player.id&&duty.status==OStatus::Pending))).count());
    let route_ready=count(ready.iter().filter(|player|a2_sim::agent::travel_minutes(&world.observe(player.id),content,def.location).is_some()).count());
    let mut ready_elsewhere:Vec<(u8,u64)>=Vec::new();
    for player in living.iter().filter(|player|u16::from(player.body.level)>=def.raid_min_level) {
        let at=content.runtime.floor_of(player.body.location);if at==floor {continue;}
        match ready_elsewhere.binary_search_by_key(&at,|(held,_)|*held) {Ok(index)=>ready_elsewhere[index].1+=1,Err(index)=>ready_elsewhere.insert(index,(at,1))}
    }
    let hurt_ready=count(ready.iter().filter(|player|player.body.hp<player.body.hp_max||!player.fighting.injuries.is_empty()).count());
    let gates=Stage::ALL.into_iter().filter(|stage|stage.name().starts_with("boss-")).map(|stage|(stage,world.tallies.boss(boss,stage))).collect();
    Diagnosis {time:world.time,frontier:Some(Frontier {boss,floor,level:def.raid_min_level,size:def.raid_min_size,steps,last_call,gates,free_ready,route_ready,hurt_ready,ready_elsewhere})}
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille,ids::{EventId,RaidId}};
    use a2_content::{Content,runtime::{ChronicleName,GoalName}};
    use a2_protocol::{Act,Action,GoalOrigin,GoalStatus,Proposal,Turn,Window};
    use a2_sim::state::{BreakReason,ChronicleEvent,Commitment,Duty,Life,Obligation,Raid};

    fn fixture()->World {
        static PACK:std::sync::OnceLock<Content>=std::sync::OnceLock::new();
        let content=PACK.get_or_init(||{
            let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
            let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=3;content.population.cast=false;
            for boss in &mut content.bosses {boss.raid_min_level=8;boss.raid_min_size=2;}
            content.resolve_runtime().unwrap();content
        });
        let mut world=crate::test_run::told_world(content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();world.time=SimTime(100);
        for player in &mut world.players {player.body.level=8;player.mind.goals.clear();player.activity=None;player.raid=None;}
        let goal=content.runtime.goal(GoalName::ClearBoss).unwrap();
        world.players[0].mind.goals.push(GoalStatus {kind:goal,origin:GoalOrigin::Event(EventId(0)),target:0,priority:100,progress:Permille::ZERO,failures:0,abandonment:Vec::new(),created:SimTime::ZERO});
        world
    }
    fn frontier(world:&World)->BossId {world.content.runtime.boss_order().iter().copied().find(|boss|world.bosses[boss.index()].fallen.is_none()).unwrap()}
    fn call(world:&mut World) {
        let boss=frontier(world);let place=world.players[0].body.location;
        world.standing.commitments.push(Commitment {receipt:None,id:CommitmentId(0),created:SimTime(10),created_by:PlayerId(0),recipient:PlayerId(0),proposal:Proposal::RaidSignup {boss},window:Window {start:SimTime(20),end:SimTime(40)},location:Some(place),obligations:vec![Obligation {who:PlayerId(0),duty:Duty::BePresent,status:OStatus::Pending}],phase:CPhase::Open,via:None});
    }
    fn signed(world:&mut World) {call(world);world.standing.commitments.get_mut(0).expect("commitment remains mutable").obligations.push(Obligation {who:PlayerId(1),duty:Duty::BePresent,status:OStatus::Pending});}
    fn arrived(world:&mut World) {signed(world);for duty in &mut world.standing.commitments.get_mut(0).expect("commitment remains mutable").obligations {duty.status=OStatus::Met;}}
    fn muster(world:&mut World) {
        arrived(world);let boss=frontier(world);let people=vec![PlayerId(0),PlayerId(1)];
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(1),members:people.clone(),active:true,muster:None,loot_cursor:0,boss});
        world.chronicle.push(ChronicleEvent {id:EventId(0),time:SimTime(40),kind:world.content.runtime.chronicle(ChronicleName::RaidFormed).unwrap(),actors:people,location:world.players[0].body.location,reasons:Vec::new(),item:None,commitment:Some(CommitmentId(0)),value:2,expedition:None,fact:None,second:None});
    }
    fn shortfall(world:&World)->Check {inspect(world).frontier.unwrap().first_shortfall().unwrap()}

    #[test]
    fn each_population_precondition_names_its_first_shortfall() {
        let mut world=fixture();
        assert_eq!(shortfall(&world),Check::Call);
        world.players[0].mind.goals.clear();assert_eq!(shortfall(&world),Check::Goal);
        for player in &mut world.players {player.body.level=7;}assert_eq!(shortfall(&world),Check::Level);
        let other=world.content.floors[1].locations[0];for player in &mut world.players {player.body.location=other;}assert_eq!(shortfall(&world),Check::OnFloor);
        for player in &mut world.players {player.life=Life::Dead {at:SimTime(10),event:EventId(0)};}assert_eq!(shortfall(&world),Check::Alive);
    }
    #[test]
    fn each_recorded_raid_precondition_names_its_first_shortfall() {
        let mut world=fixture();call(&mut world);assert_eq!(shortfall(&world),Check::Signed);
        let mut world=fixture();signed(&mut world);assert_eq!(shortfall(&world),Check::Arrival);
        let mut world=fixture();arrived(&mut world);assert_eq!(shortfall(&world),Check::Muster);
        let mut world=fixture();muster(&mut world);assert_eq!(shortfall(&world),Check::Room);
        let boss=frontier(&world);let room=world.content.bosses[boss.index()].location;
        for player in world.players.iter_mut().take(2) {player.body.location=room;}
        assert_eq!(shortfall(&world),Check::Attempt);
        world.bosses[boss.index()].attempts=1;assert_eq!(shortfall(&world),Check::Win);
        assert_eq!(inspect(&world).frontier.unwrap().steps.len(),11,"every later stage is still shown");
    }
    #[test]
    fn the_frontier_follows_blocking_boss_order_including_field_bosses() {
        let mut world=fixture();let order=world.content.runtime.boss_order().to_vec();
        assert!(order.iter().any(|boss|world.content.bosses[boss.index()].field));
        for boss in order {
            assert_eq!(inspect(&world).frontier.unwrap().boss,boss);
            world.bosses[boss.index()].fallen=Some((SimTime(10),PlayerId(0)));
        }
        assert!(inspect(&world).frontier.is_none());
    }
    #[test]
    fn the_frontier_excludes_bosses_above_the_runs_highest_floor() {
        let world=fixture();let mut content=world.content.as_ref().clone();content.floors.truncate(1);
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let included:Vec<_>=world.content.bosses.iter().filter(|boss|world.content.floors[0].locations.contains(&boss.location)).map(|boss|boss.id).collect();
        for boss in included {world.bosses[boss.index()].fallen=Some((SimTime::ZERO,PlayerId(0)));}
        assert!(inspect(&world).frontier.is_none(),"uncleared authored bosses outside the run's floors are not its frontier");
    }
    #[test]
    fn the_last_call_keeps_recorded_outcomes_separate_from_current_readiness() {
        let mut world=fixture();muster(&mut world);
        world.standing.commitments.get_mut(0).expect("commitment remains mutable").obligations[0].status=OStatus::Broken(BreakReason::NoShow);
        world.standing.commitments.get_mut(0).expect("commitment remains mutable").obligations.push(Obligation {who:PlayerId(2),duty:Duty::BePresent,status:OStatus::Met});
        world.raids[0].members=vec![PlayerId(1),PlayerId(2)];world.chronicle[0].actors=world.raids[0].members.clone();
        world.players[0].body.location=world.content.floors[1].locations[0];
        world.players[1].body.level=1;
        let call=inspect(&world).frontier.unwrap().last_call.unwrap();
        assert_eq!(call.current_leader,Some(PlayerId(1)),"an absent caller can be replaced");
        assert_eq!(call.mustered,vec![PlayerId(1),PlayerId(2)]);
        assert_eq!(call.signers[0].status,OStatus::Broken(BreakReason::NoShow));assert!(!call.signers[0].on_floor);
        assert_eq!((call.signers[1].level,call.signers[1].status.clone()),(1,OStatus::Met),"the requested level is not an enforced muster gate");
        let first=world.standing.commitments.get(0).expect("commitment ID is valid").clone();
        world.standing.commitments.push(Commitment {receipt:None,id:CommitmentId(1),created:SimTime(50),created_by:PlayerId(2),recipient:PlayerId(2),proposal:first.proposal.clone(),window:Window {start:SimTime(90),end:SimTime(110)},location:first.location,obligations:vec![Obligation {who:PlayerId(2),duty:Duty::BePresent,status:OStatus::Withdrawn}],phase:CPhase::Closed,via:None});
        let call=inspect(&world).frontier.unwrap().last_call.unwrap();assert_eq!(call.id,CommitmentId(1));assert!(call.mustered.is_empty());assert_eq!(call.signers[0].status,OStatus::Withdrawn);
    }
    #[test]
    fn inspecting_a_recorded_call_keeps_its_real_tallies_and_does_not_advance_the_world() {
        let mut world=fixture();let boss=frontier(&world);world.players[0].body.level=1;
        let at=world.players[0].body.location;
        let report=world.apply(PlayerId(0),Turn {acts:vec![Act::AnnounceRaid {boss,at,window:Window {start:SimTime(120),end:SimTime(200)}}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty(),"the resolver permits this call despite the requested level");
        let before=world.snapshot();let diagnosis=inspect(&world);assert_eq!(world.snapshot(),before);
        let frontier=diagnosis.frontier.unwrap();
        assert_eq!(frontier.gates.iter().find(|(stage,_)|*stage==Stage::BossCalled).unwrap().1.passed,1);
        assert_eq!(frontier.last_call.unwrap().signers[0].level,1);
    }
}

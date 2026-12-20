//! Officers choose from their own trades, tastes and held guild terms.
use a2_content::{Content,runtime::TraitName};
use a2_protocol::{Act,GuildAim,GuildPower,GuildStandard,GuildWork,Proposal,Window,MAX_ACTS_PER_TURN};
use super::{Deliberation,trait_value,now,social::can_propose};

const WORKS:[GuildWork;16]=[GuildWork::Mess,GuildWork::Dormitory,GuildWork::Bathhouse,GuildWork::Infirmary,GuildWork::Forge,GuildWork::Workshop,GuildWork::Kitchen,GuildWork::StillRoom,GuildWork::Library,GuildWork::Yard,GuildWork::Vault,GuildWork::WarRoom,GuildWork::Memorial,GuildWork::TrophyHall,GuildWork::Cellar,GuildWork::SoupKitchen];
const STANDARDS:[GuildStandard;12]=[GuildStandard::ShieldWall,GuildStandard::SwitchDrill,GuildStandard::NoOneLeftBehind,GuildStandard::ScoutsEyes,GuildStandard::OneVoice,GuildStandard::Quartermaster,GuildStandard::IronDiscipline,GuildStandard::Fellowship,GuildStandard::Hunters,GuildStandard::LongRoad,GuildStandard::OpenHand,GuildStandard::BloodOath];

pub(super) fn acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    if acts.len()>=MAX_ACTS_PER_TURN {return;}
    let Some(group)=&view.me.group else {return;};let guild=&group.guild;
    if guild.level==0 {return;}
    let leader=group.leader==Some(view.me.id);
    let power=|power|guild.officers.iter().find(|officer|officer.power==power).map_or(leader,|officer|officer.person==view.me.id);
    let Some(level)=content.guilds.levels.get(usize::from(guild.level)) else {return;};
    if power(GuildPower::Steward)&&guild.works.len()<usize::from(level.works) {
        if let Some(&hall)=guild.halls.iter().find(|hall|content.dwellings[hall.index()].location==view.me.location) {
            // A soup kitchen feeds others from the hall's table and store, so it follows a mess.
            let mess=guild.works.iter().any(|held|held.kind==GuildWork::Mess);
            let best=WORKS.iter().copied().filter(|work|!guild.works.iter().any(|held|held.kind==*work)&&(*work!=GuildWork::SoupKitchen||mess)).filter(|work|content.guilds.works.get(*work as usize).is_some_and(|def|def.cost<=group.purse)).max_by_key(|work|(work_score(view,content,*work),std::cmp::Reverse(*work as usize)));
            if let Some(work)=best {acts.push(Act::BuildWork {work,hall});return;}
        }
    }
    if leader&&guild.standards.len()<usize::from(level.standards) {
        let best=STANDARDS.iter().copied().filter(|standard|!guild.standards.contains(standard)&&(*standard!=GuildStandard::BloodOath||guild.shelter)).filter(|standard|content.guilds.standards.get(*standard as usize).is_some_and(|def|def.cost<=group.purse&&guild.standards_changed.is_none_or(|at|now(view)>=at.plus_minutes(u32::from(def.cooldown_days)*a2_base::time::MINUTES_PER_DAY)))).max_by_key(|standard|(standard_score(view,content,*standard),std::cmp::Reverse(*standard as usize)));
        if let Some(standard)=best {acts.push(Act::ChooseStandard {standard,replace:None});return;}
    }
    if power(GuildPower::Marshal)&&guild.level>=2&&guild.squads.len()<8 {
        if let Some(party)=&view.me.party&&!party.suspended&&view.me.raid.is_none()&&party.members.len()>=2&&party.members.iter().all(|member|group.members.contains(member)&&!guild.squads.iter().any(|squad|squad.members.contains(member))) {
            acts.push(Act::FormSquad {captain:party.leader,members:party.members.clone()});return;
        }
    }
    if leader&&(guild.aim.is_none()||guild.aim.as_ref().is_some_and(|aim|matches!(aim,GuildAim::Boss(boss) if super::routes::believes_fallen(view,content,*boss)))) {
        let ambition=trait_value(view,content,TraitName::Ambition);let curiosity=trait_value(view,content,TraitName::Curiosity);let greed=trait_value(view,content,TraitName::Greed);let sociability=trait_value(view,content,TraitName::Sociability);
        let mut choices=Vec::new();
        if let Some(boss)=super::routes::standing_boss(view,content) {choices.push((ambition,GuildAim::Boss(boss.id)));}
        if let Some(at)=super::routes::frontier(view,content) {choices.push((curiosity,GuildAim::Chart(at)));}
        if let Some(fee)=guild.next_level_fee {choices.push((greed,GuildAim::Purse(fee)));}
        if group.members.len()<usize::from(level.members) {choices.push((sociability,GuildAim::Recruits(u8::try_from(usize::from(level.members)-group.members.len()).expect("guild capacity fits"))));}
        if let Some((_,aim))=choices.into_iter().max_by_key(|(score,aim)|(*score,std::cmp::Reverse(match aim {GuildAim::Boss(_)=>0,GuildAim::Chart(_)=>1,GuildAim::Purse(_)=>2,GuildAim::Recruits(_)=>3}))) {acts.push(Act::SetAim {aim:Some(aim)});return;}
    }
    if power(GuildPower::Marshal)||guild.squads.iter().any(|squad|squad.captain==view.me.id) {
        let Some(at)=guild.aim.as_ref().and_then(|aim|match aim {GuildAim::Boss(boss) if !super::routes::believes_fallen(view,content,*boss)&&super::routes::knows_location(view,content,content.bosses[boss.index()].location)=>Some(content.bosses[boss.index()].location),GuildAim::Chart(at)=>Some(*at),_=>None}) else {return;};
        if at==view.me.location {return;}
        let window=Window {start:now(view),end:now(view).plus_minutes(u32::from(content.tuning.max_episode_minutes))};
        let proposal=Proposal::GuildOrder {at,window:window.clone()};
        let to=view.here.players.iter().filter(|seen|seen.player!=view.me.id&&group.members.contains(&seen.player)).filter(|seen|power(GuildPower::Marshal)||guild.squads.iter().any(|squad|squad.captain==view.me.id&&squad.members.contains(&seen.player))).filter(|seen|can_propose(view,content,seen.player,&proposal)).filter_map(|seen|view.relationships.with(seen.player).map(|edge|(seen.player,edge.respect))).max_by_key(|(player,respect)|(*respect,std::cmp::Reverse(*player))).map(|(player,_)|player);
        if let Some(to)=to {acts.push(Act::GuildOrder {to,at,window});}
    }
}

fn work_score(view:&Deliberation,content:&Content,work:GuildWork)->i32 {
    // Feeding those in want is the open-handed steward's choice: the less grasping, the sooner.
    if work==GuildWork::SoupKitchen {return 1000-trait_value(view,content,TraitName::Greed);}
    let trait_kind=match work {GuildWork::Forge|GuildWork::Workshop|GuildWork::Vault=>TraitName::Greed,GuildWork::Library|GuildWork::WarRoom=>TraitName::Curiosity,GuildWork::Yard|GuildWork::TrophyHall=>TraitName::Ambition,GuildWork::Infirmary|GuildWork::Memorial=>TraitName::Loyalty,_=>TraitName::Sociability};
    let craft=content.guilds.works[work as usize].station.map_or(0,|station|view.me.skills.iter().filter(|held|content.recipes.iter().any(|recipe|recipe.craft==held.skill&&recipe.station==station)).map(|held|i32::from(held.proficiency.get())).max().unwrap_or(0));
    trait_value(view,content,trait_kind)+craft
}
fn standard_score(view:&Deliberation,content:&Content,standard:GuildStandard)->i32 {
    let trait_kind=match standard {GuildStandard::ShieldWall|GuildStandard::NoOneLeftBehind|GuildStandard::SwitchDrill=>TraitName::Loyalty,GuildStandard::ScoutsEyes|GuildStandard::LongRoad=>TraitName::Curiosity,GuildStandard::OneVoice|GuildStandard::IronDiscipline=>TraitName::Ambition,GuildStandard::Quartermaster=>TraitName::Greed,GuildStandard::Hunters|GuildStandard::BloodOath=>TraitName::Boldness,GuildStandard::Fellowship|GuildStandard::OpenHand=>TraitName::Sociability};
    trait_value(view,content,trait_kind)
}

#[cfg(test)] mod tests {
    use super::*;
    use super::super::fixtures::{pack,view,subjective};
    use a2_base::{ids::*,Permille};

    fn boss_aim_coordinator(rank:a2_protocol::GuildRank)->(Content,a2_protocol::Observation,FactKindId) {
        use a2_protocol::*;
        let mut content=pack();let mut actor=view();let peer=PlayerId(1);
        content.guilds.levels=(0..4).map(|_|a2_content::guilds::GuildLevel {members:20,..Default::default()}).collect();
        for (id,location) in [(BossId(0),LocationId(1)),(BossId(1),LocationId(2))] {
            content.bosses.push(a2_content::BossDef {id,name:format!("boss-{}",id.0),location,phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:100,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:1});
        }
        let fallen=FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(a2_content::FactKindDef {id:fallen,name:"boss-fallen".into(),args:vec![a2_content::FactType::Boss],value:a2_content::FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,floor:0,cap:16,price:0,lie_allowed:false,truth:None,track:false});
        let ambition=TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(a2_content::TraitDef::axis(ambition,"ambition"));
        actor.mind.traits.push(TraitStatus {kind:ambition,value:Permille::ONE});
        let leader=if rank==GuildRank::Leader {actor.me.id}else{peer};
        let officers=if rank==GuildRank::Officer {vec![GuildOfficer {person:actor.me.id,power:GuildPower::Marshal}]}else{Vec::new()};
        let squads=if rank==GuildRank::Captain {vec![GuildSquad {captain:actor.me.id,members:vec![actor.me.id,peer]}]}else{Vec::new()};
        actor.me.group=Some(GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(leader),members:vec![actor.me.id,peer],purse:0,dues:1,owed:0,loot:a2_base::GroupLoot::ByTurn,address:actor.me.location,loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:3,capacity:20,prestige:40000,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers,halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads,combat_commands:Vec::new(),aim:Some(GuildAim::Boss(BossId(0))),probation_days:0,open_admission:true,shelter:false,red:false,rank,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}});
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:Some(GuildRank::Member),spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:Some(GroupId(0)),hurt:Default::default(),player:peer,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:peer,affinity:200,trust:200,respect:500,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        (content,actor,fallen)
    }

    #[test] fn a_leader_reselects_a_boss_aim_after_their_own_confident_fall_claim() {
        use a2_protocol::*;
        let (mut content,mut actor,fallen)=boss_aim_coordinator(GuildRank::Leader);
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::new(i32::from(content.tuning.assumption_confidence)),evidence:Default::default(),fact:FactRef {kind:fallen,a:0,b:0},value:1,confidence:Permille::new(i32::from(content.tuning.assumption_confidence)),..super::super::fixtures::zone_belief(0,0)});
        let held=subjective(&actor,&mut content);
        assert_eq!(super::super::routes::standing_boss(&held,&content).unwrap().id,BossId(1));
        let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::SetAim {aim:Some(GuildAim::Boss(BossId(1)))}]);
    }

    #[test] fn marshals_and_captains_do_not_muster_members_to_a_boss_they_know_fallen() {
        use a2_protocol::*;
        for (rank,known) in [(GuildRank::Officer,0),(GuildRank::Officer,1),(GuildRank::Captain,0),(GuildRank::Captain,1)] {
            let (mut content,mut actor,fallen)=boss_aim_coordinator(rank);
            actor.beliefs.push(BeliefStatus {retained_confidence:Permille::new(i32::from(content.tuning.assumption_confidence)),evidence:Default::default(),fact:FactRef {kind:fallen,a:known,b:0},value:1,confidence:Permille::new(i32::from(content.tuning.assumption_confidence)),..super::super::fixtures::zone_belief(0,0)});
            let held=subjective(&actor,&mut content);let mut chosen=Vec::new();
            acts(&Deliberation::new(&held,&content),&content,&mut chosen);
            assert!(chosen.is_empty(),"the fall of boss {known} gives {rank:?} no new muster against the first");
        }
    }

    #[test] fn boss_aims_keep_mustering_when_the_holder_does_not_know_that_boss_fallen() {
        use a2_protocol::*;
        for rank in [GuildRank::Leader,GuildRank::Officer,GuildRank::Captain] {
            for claim in [None,Some((BossId(0),1,false)),Some((BossId(0),0,true)),Some((BossId(1),1,false))] {
                let (mut content,mut actor,fallen)=boss_aim_coordinator(rank);
                if let Some((boss,value,confident))=claim {
                    let threshold=i32::from(content.tuning.assumption_confidence);
                    actor.beliefs.push(BeliefStatus {retained_confidence:Permille::new(if confident {threshold}else{threshold-1}),evidence:Default::default(),fact:FactRef {kind:fallen,a:u32::from(boss.0),b:0},value,confidence:Permille::new(if confident {threshold}else{threshold-1}),..super::super::fixtures::zone_belief(0,0)});
                }
                let held=subjective(&actor,&mut content);let start=now(&held);
                let window=Window {start,end:start.plus_minutes(u32::from(content.tuning.max_episode_minutes))};
                let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
                assert_eq!(chosen,vec![Act::GuildOrder {to:PlayerId(1),at:LocationId(1),window}],"{rank:?} claim {claim:?} does not establish this boss's fall");
            }
        }
    }

    /// A marshal orders members to a place they hold on their map or by belief. A boss's room
    /// that the content names but the marshal has no way to know is not a destination they have.
    #[test] fn a_marshal_does_not_muster_members_to_a_boss_room_they_do_not_know() {
        use a2_protocol::*;
        for rank in [GuildRank::Officer,GuildRank::Captain] {
            let (mut content,mut actor,_)=boss_aim_coordinator(rank);
            actor.here.routes.clear();
            let held=subjective(&actor,&mut content);
            let room=content.bosses[0].location;
            assert!(!super::super::routes::knows_location(&Deliberation::new(&held,&content),&content,room),"the fixture's marshal does not know the room");
            let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
            assert!(!chosen.iter().any(|act|matches!(act,Act::GuildOrder {at,..} if *at==room)),"{rank:?} ordered members to a room they do not know: {chosen:?}");
        }
    }

    #[test] fn a_known_boss_fall_does_not_retarget_chart_purse_or_recruit_aims() {
        use a2_protocol::*;
        for rank in [GuildRank::Leader,GuildRank::Officer,GuildRank::Captain] {
            for aim in [GuildAim::Chart(LocationId(2)),GuildAim::Purse(500),GuildAim::Recruits(3)] {
                let (mut content,mut actor,fallen)=boss_aim_coordinator(rank);
                actor.me.group.as_mut().unwrap().guild.aim=Some(aim.clone());
                actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind:fallen,a:0,b:0},value:1,confidence:Permille::ONE,..super::super::fixtures::zone_belief(0,0)});
                let held=subjective(&actor,&mut content);let start=now(&held);
                let window=Window {start,end:start.plus_minutes(u32::from(content.tuning.max_episode_minutes))};
                let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
                let expected=if matches!(aim,GuildAim::Chart(_)) {vec![Act::GuildOrder {to:PlayerId(1),at:LocationId(2),window}]}else{Vec::new()};
                assert_eq!(chosen,expected,"{rank:?} retains the existing {aim:?} purpose");
            }
        }
    }

    #[test] fn reconsidering_a_known_fallen_boss_preserves_the_planned_act_prefix_and_budget() {
        use a2_protocol::*;
        for occupied in [MAX_ACTS_PER_TURN-1,MAX_ACTS_PER_TURN] {
            let (mut content,mut actor,fallen)=boss_aim_coordinator(GuildRank::Leader);
            actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind:fallen,a:0,b:0},value:1,confidence:Permille::ONE,..super::super::fixtures::zone_belief(0,0)});
            let prefix=vec![Act::SetPolicy {policy:actor.me.policy.clone()};occupied];
            let mut chosen=prefix.clone();let held=subjective(&actor,&mut content);
            acts(&Deliberation::new(&held,&content),&content,&mut chosen);
            let mut expected=prefix;if occupied<MAX_ACTS_PER_TURN {expected.push(Act::SetAim {aim:Some(GuildAim::Boss(BossId(1)))});}
            assert_eq!(chosen,expected);
        }
    }

    #[test] fn a_follower_marshal_forms_the_existing_consented_partys_squad() {
        use a2_protocol::*;
        let mut content=pack();let mut actor=view();let captain=PlayerId(1);
        content.guilds.levels=(0..6).map(|_|a2_content::guilds::GuildLevel {members:20,..Default::default()}).collect();
        actor.me.party=Some(PartyStatus {id:PartyId(0),suspended:false,leader:captain,members:vec![actor.me.id,captain],next_action:None});
        actor.me.group=Some(GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(captain),members:vec![actor.me.id,captain],purse:0,dues:1,owed:0,loot:a2_base::GroupLoot::ByTurn,address:LocationId(0),loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:2,capacity:20,prestige:24000,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:vec![GuildOfficer {person:actor.me.id,power:GuildPower::Marshal}],halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Officer,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}});
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert_eq!(chosen,vec![Act::FormSquad {captain,members:vec![actor.me.id,captain]}]);
        actor.me.group.as_mut().unwrap().guild.officers[0].power=GuildPower::Steward;
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert!(!chosen.iter().any(|act|matches!(act,Act::FormSquad {..})));
        actor.me.group.as_mut().unwrap().guild.officers[0].power=GuildPower::Marshal;
        actor.me.party.as_mut().unwrap().suspended=true;
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert!(!chosen.iter().any(|act|matches!(act,Act::FormSquad {..})));
    }
    #[test] fn officers_do_not_muster_present_members_to_their_current_charting_location() {
        use a2_protocol::*;
        let mut content=pack();let mut actor=view();let peer=PlayerId(1);
        content.guilds.levels=(0..6).map(|_|a2_content::guilds::GuildLevel {members:30,..Default::default()}).collect();
        actor.me.group=Some(GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(peer),members:vec![actor.me.id,peer],purse:0,dues:1,owed:0,loot:a2_base::GroupLoot::ByTurn,address:actor.me.location,loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:3,capacity:30,prestige:40000,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:vec![GuildOfficer {person:actor.me.id,power:GuildPower::Marshal}],halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:Some(GuildAim::Chart(actor.me.location)),probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Officer,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}});
        actor.here.players.push(PerceivedPlayer {mark:Default::default(),rank:Some(GuildRank::Leader),spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:Some(GroupId(0)),hurt:Default::default(),player:peer,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:peer,affinity:200,trust:200,respect:500,familiarity:Permille::ONE,friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        let start=now(&subjective(&actor,&mut content));
        let window=Window {start,end:start.plus_minutes(u32::from(content.tuning.max_episode_minutes))};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:peer,proposal:Proposal::GuildOrder {at:actor.me.location,window:window.clone()},state:CommitmentState::Kept,offered_items:Vec::new(),location:Some(actor.me.location),window:Some(window.clone()),obligations:vec![ObligationStatus {player:peer,duty:ObligationDuty::Attend,state:ObligationState::Kept}]});
        for captain in [false,true] {
            if captain {let guild=&mut actor.me.group.as_mut().unwrap().guild;guild.officers.clear();guild.rank=GuildRank::Captain;guild.squads.push(GuildSquad {captain:actor.me.id,members:vec![actor.me.id,peer]});}
            let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
            assert!(!chosen.iter().any(|act|matches!(act,Act::GuildOrder {..})),"members already present have kept the immediate muster");
            actor.me.group.as_mut().unwrap().guild.aim=Some(GuildAim::Chart(LocationId(1)));
            let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
            assert_eq!(chosen,vec![Act::GuildOrder {to:peer,at:LocationId(1),window:window.clone()}]);
            actor.me.group.as_mut().unwrap().guild.aim=Some(GuildAim::Chart(actor.me.location));
        }
    }
    #[test] fn standards_reflect_the_leaders_own_loyalty_and_boldness() {
        let mut content=pack();let mut actor=view();
        let loyalty=TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(a2_content::TraitDef::axis(loyalty,"loyalty"));
        actor.mind.traits.push(a2_protocol::TraitStatus {kind:loyalty,value:Permille::ONE});
        let held=subjective(&actor,&mut content);let deliberation=Deliberation::new(&held,&content);
        assert!(standard_score(&deliberation,&content,GuildStandard::ShieldWall)>standard_score(&deliberation,&content,GuildStandard::Hunters));
    }
    #[test] fn a_station_serving_an_equipped_trade_beats_an_unused_station() {
        let mut content=pack();let mut actor=view();
        content.guilds.works=(0..15).map(|_|a2_content::guilds::GuildWorkDef::default()).collect();
        content.guilds.works[GuildWork::Forge as usize].station=Some(a2_base::Station::Forge);
        content.guilds.works[GuildWork::Workshop as usize].station=Some(a2_base::Station::Bench);
        content.items.push(a2_content::ItemKindDef {id:ItemKindId(0),name:"forged blade".into(),kind:a2_content::ItemKind::Weapon,rarity:a2_content::ItemRarity::Common,attack:20,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:100,sell_price:25,weapon_type:None,armor_slot:None});
        super::super::fixtures::recipe(&mut content,a2_content::Made::Item(ItemKindId(0)),0);
        actor.me.skills.push(a2_protocol::SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::new(600)});
        let held=subjective(&actor,&mut content);let deliberation=Deliberation::new(&held,&content);
        assert!(work_score(&deliberation,&content,GuildWork::Forge)>work_score(&deliberation,&content,GuildWork::Workshop));
    }
    #[test] fn a_steward_who_is_not_grasping_puts_a_soup_kitchen_before_a_dormitory_and_a_grasping_one_after() {
        let mut content=pack();
        content.guilds.works=(0..16).map(|_|a2_content::guilds::GuildWorkDef::default()).collect();
        let greed=content.traits.iter().find(|held|held.name=="greed").expect("the pack weighs greed").id;
        for (value,first) in [(200,true),(800,false)] {
            let mut actor=view();
            actor.mind.traits.push(a2_protocol::TraitStatus {kind:greed,value:Permille::new(value)});
            let held=subjective(&actor,&mut content);let deliberation=Deliberation::new(&held,&content);
            // The dormitory is weighed by sociability, which the actor holds at the middle.
            assert_eq!(work_score(&deliberation,&content,GuildWork::SoupKitchen)>work_score(&deliberation,&content,GuildWork::Dormitory),first);
        }
    }
}

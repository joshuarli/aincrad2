//! Decisions about a company use only the member's own terms and held relationships.
use a2_content::Content;
use a2_protocol::{Act,GroupLeaveReason,Proposal,MAX_ACTS_PER_TURN};
use super::{Deliberation,social::can_propose};
pub(super) fn acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    if content.bands.names.is_empty()||acts.len()>=MAX_ACTS_PER_TURN {return;}
    super::guild_politics::acts(view,content,acts);
    if acts.iter().any(|act|matches!(act,Act::LeaveGroup {..}|Act::GuildSchism {..})){return;}
    super::guild_admin::acts(view,content,acts);
    super::guild_works::acts(view,content,acts);
    if acts.len()>=MAX_ACTS_PER_TURN {return;}
    if let Some(group)=&view.me.group {
        if view.me.location==group.address&&!group.loot_due.is_empty() {
            acts.push(Act::GroupStow {goods:a2_protocol::Bundle {goods:group.loot_due.iter().map(|item|a2_protocol::Good::Item {item:*item}).collect()}});return;
        }
        let leader_affinity=group.leader.and_then(|leader|view.relationships.with(leader)).map(|edge|edge.affinity);
        let reason=if group.owed>0&&view.me.col.saturating_sub(content.bands.reserve_col)<group.owed {Some(GroupLeaveReason::Cost)}else if group.leader!=Some(view.me.id)&&leader_affinity.is_some_and(|affinity|affinity<content.bands.leave_affinity) {Some(GroupLeaveReason::Leader)}else{None};
        if let Some(reason)=reason {acts.push(Act::LeaveGroup {reason});return;}
        let recruiter=group.guild.officers.iter().find(|office|office.power==a2_protocol::GuildPower::Recruiter).map_or(group.leader==Some(view.me.id),|office|office.person==view.me.id);
        if !recruiter||group.guild.level>0&&!group.guild.open_admission {return;}
    }
    // One offer at a time leaves room for replies and avoids a batch founding several bands.
    if view.commitments.iter().any(|promise|matches!(promise.proposal,Proposal::Membership)&&promise.state==a2_protocol::CommitmentState::Proposed)
        ||acts.iter().any(|act|matches!(act,Act::Reply {accept:true,..})) {return;}
    let candidate=view.here.players.iter().filter(|_|view.me.group.as_ref().is_none_or(|group|group.members.len()<usize::from(group.guild.capacity)))
        .filter(|seen|seen.group.is_none()||view.me.group.as_ref().is_some_and(|group|group.guild.level>0&&seen.group!=Some(group.group)))
        .filter(|seen|view.me.group.as_ref().is_none_or(|group|!group.members.contains(&seen.player)))
        .filter_map(|seen|view.relationships.with(seen.player).map(|edge|(seen.player,edge)))
        .filter(|(id,edge)|edge.affinity>=content.bands.invitation_affinity&&edge.trust>=0&&can_propose(view,content,*id,&Proposal::Membership))
        .max_by(|a,b|{
            let key=|id:a2_base::ids::PlayerId,affinity:i16,trust:i16|(i32::from(affinity)+super::social::name_standing(view,content,id)+super::social::expectation(view,content,id,a2_protocol::ProposalClass::Social),trust);
            key(a.0,a.1.affinity,a.1.trust).cmp(&key(b.0,b.1.affinity,b.1.trust)).then_with(||b.0.cmp(&a.0))
        }).map(|(id,_)|id);
    if let Some(to)=candidate {acts.push(Act::FoundBand {to});}
    else if let Some(group)=&view.me.group
        &&view.me.raid.is_none()&&view.me.party.as_ref().is_none_or(|party|party.leader==view.me.id&&party.members.len()<6) {
        let to=view.here.players.iter().filter(|seen|group.members.contains(&seen.player)&&super::routes::party_invite_available(view,seen.player))
            .filter(|seen|super::routes::willing_to_party_view(view,seen.player)&&can_propose(view,content,seen.player,&Proposal::PartyInvite)).map(|seen|seen.player).min();
        if let Some(to)=to {acts.push(Act::Propose {to,proposal:Proposal::PartyInvite,via:None});}
    }
}
#[cfg(test)] mod tests {
    use super::*;
    use super::super::fixtures::{pack,view,subjective};
    use a2_base::ids::PlayerId;
    fn recruiting_group()->a2_protocol::GroupStatus {
        use a2_protocol::*;
        use a2_base::ids::*;
        GroupStatus {group:GroupId(0),name:"Company".into(),leader:Some(PlayerId(1)),members:vec![PlayerId(0),PlayerId(1)],purse:0,dues:1,owed:0,loot:a2_base::GroupLoot::ByTurn,address:LocationId(0),loot_due:Vec::new(),store:Vec::new(),guild:GuildStatus {level:1,capacity:12,prestige:12000,registration_shortfall:0,registration_members:5,registration_fee:600,rule:GuildRule::Founder,officers:vec![GuildOfficer {person:PlayerId(0),power:GuildPower::Recruiter}],halls:Vec::new(),works:Vec::new(),standards:Vec::new(),standards_changed:None,squads:Vec::new(),combat_commands:Vec::new(),aim:None,probation_days:0,open_admission:true,shelter:false,red:false,rank:GuildRank::Officer,attack_order:None,knowledge_day:u32::MAX,standing:GuildStanding::default(),backing:None,grievances:Vec::new(),meeting:None,stances:Vec::new(),pool_count:0,missed_fees:0,next_level_fee:None,next_level_mark:None}}
    }
    #[test] fn a_delegated_recruiter_invites_and_the_former_authority_stops_inviting() {
        use a2_base::Permille;
        use a2_protocol::*;
        let mut content=pack();let mut actor=view();let candidate=PlayerId(2);
        content.bands=a2_content::BandRules {names:vec!["Company".into()],epithets:Vec::new(),loot:a2_base::GroupLoot::ByTurn,dues:1,store_places:120,invitation_affinity:100,leave_affinity:-350,reserve_col:60};
        actor.me.group=Some(recruiting_group());
        actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:None,hurt:Default::default(),player:candidate,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:candidate,affinity:200,trust:300,respect:0,familiarity:Permille::new(500),friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert!(chosen.contains(&Act::FoundBand {to:candidate}));
        let guild=actor.me.group.as_mut().unwrap();guild.leader=Some(actor.me.id);guild.guild.rank=GuildRank::Leader;guild.guild.officers[0].person=PlayerId(1);
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert!(!chosen.iter().any(|act|matches!(act,Act::FoundBand {..})));
        actor.me.group.as_mut().unwrap().guild.officers.clear();
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert!(chosen.contains(&Act::FoundBand {to:candidate}));
        actor.me.group.as_mut().unwrap().guild.open_admission=false;
        let held=subjective(&actor,&mut content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut chosen);
        assert!(!chosen.iter().any(|act|matches!(act,Act::FoundBand {..})));
    }
    #[test] fn poaching_requires_a_registered_recruiter_and_a_different_company_with_room() {
        use a2_base::{ids::GroupId,Permille};
        use a2_protocol::*;
        let mut content=pack();let mut actor=view();let candidate=PlayerId(2);
        content.bands=a2_content::BandRules {names:vec!["Company".into()],epithets:Vec::new(),loot:a2_base::GroupLoot::ByTurn,dues:1,store_places:120,invitation_affinity:100,leave_affinity:-350,reserve_col:60};
        actor.me.group=Some(recruiting_group());
        actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:Some(GuildRank::Member),spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:Some(GroupId(1)),hurt:Default::default(),player:candidate,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:candidate,affinity:200,trust:300,respect:0,familiarity:Permille::new(500),friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        let chosen=|actor:&Observation,content:&mut Content| {let held=subjective(actor,content);let mut chosen=Vec::new();acts(&Deliberation::new(&held,content),content,&mut chosen);chosen};
        assert!(chosen(&actor,&mut content).contains(&Act::FoundBand {to:candidate}),"registered recruiters can offer a consenting transfer");
        actor.me.group.as_mut().unwrap().guild.level=0;
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::FoundBand {..})),"bands cannot poach");
        actor.me.group.as_mut().unwrap().guild.level=1;
        actor.here.players[0].group=Some(GroupId(0));
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::FoundBand {..})),"a visible badge prevents inviting an existing fellow");
        actor.here.players[0].group=Some(GroupId(1));
        actor.me.group.as_mut().unwrap().guild.capacity=2;
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::FoundBand {..})),"a full guild cannot offer a transfer");
        actor.me.group.as_mut().unwrap().guild.capacity=12;
        actor.me.group.as_mut().unwrap().guild.officers[0].person=PlayerId(1);
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::FoundBand {..})),"only the actual recruiter can offer");
        actor.me.group=None;
        assert!(!chosen(&actor,&mut content).iter().any(|act|matches!(act,Act::FoundBand {..})),"founding a band cannot displace membership");
    }
    #[test] fn a_held_deed_changes_which_friend_is_invited() {
        use a2_base::{ids::*,Permille,SimTime};
        use a2_content::{FactKindDef,FactType,DeedDef,DeedWitness,DeedUnit};
        use a2_protocol::{BeliefStatus,BeliefSource,FactRef};
        let mut content=pack();let mut actor=view();
        content.bands=a2_content::BandRules {names:vec!["Company".into()],epithets:Vec::new(),loot:a2_base::GroupLoot::ByTurn,dues:1,store_places:120,invitation_affinity:100,leave_affinity:-350,reserve_col:60};
        content.renown.proposal_weight=1000;
        let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());
        content.facts.push(FactKindDef {id:kind,name:"deed".into(),args:vec![FactType::Player,FactType::Deed],value:FactType::Yield,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:24});
        content.deeds.push(DeedDef {id:DeedKindId(0),name:"saved-life".into(),describe:"Saved a life.".into(),witness:DeedWitness::AllPresent,unit:DeedUnit::Event,every:1,weight:900,regard:900,news:Permille::ONE,decay_per_day:0});
        content.resolve_runtime().unwrap();
        for id in [PlayerId(1),PlayerId(2)] {
            actor.here.players.push(a2_protocol::PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:None,hurt:Default::default(),player:id,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
            actor.relationships.push(a2_protocol::RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:id,affinity:200,trust:300,respect:0,familiarity:Permille::new(500),friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        }
        let held=subjective(&actor,&mut content);let mut selected=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut selected);
        assert_eq!(selected,vec![Act::FoundBand {to:PlayerId(1)}]);
        actor.beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:FactRef {kind,a:2,b:0},value:1,confidence:Permille::ONE,source:BeliefSource::Told {source:PlayerId(1)},learned:SimTime::ZERO,last_confirmed:SimTime::ZERO,hops:1});
        actor.beliefs.sort_by_key(|belief|(belief.fact.kind,belief.fact.a,belief.fact.b));
        let held=subjective(&actor,&mut content);let mut selected=Vec::new();acts(&Deliberation::new(&held,&content),&content,&mut selected);
        assert_eq!(selected,vec![Act::FoundBand {to:PlayerId(2)}]);
    }
    #[test] fn invitations_use_held_ties_and_skip_people_already_in_a_company() {
        let mut content=pack();let mut actor=view();
        content.bands=a2_content::BandRules {names:vec!["Company".into()],epithets:Vec::new(),loot:a2_base::GroupLoot::ByTurn,dues:1,store_places:120,invitation_affinity:100,leave_affinity:-350,reserve_col:60};
        for id in [PlayerId(1),PlayerId(2)] {
            actor.here.players.push(a2_protocol::PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,asked_turnback:false,nerve_band:0,group:None,hurt:Default::default(),player:id,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
            actor.relationships.push(a2_protocol::RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:id,affinity:200,trust:300,respect:0,familiarity:a2_base::Permille::new(500),friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
        }
        actor.here.players[0].group=Some(a2_base::ids::GroupId(0));
        let view=subjective(&actor,&mut content);let mut selected=Vec::new();acts(&Deliberation::new(&view,&content),&content,&mut selected);
        assert_eq!(selected,vec![Act::FoundBand {to:PlayerId(2)}]);
    }
}
#[cfg(test)] mod membership_tests {
    use super::*;
    use super::super::fixtures::{pack,view,subjective};
    #[test] fn standing_membership_has_no_attendance_deadline() {
        let mut content=pack();let mut actor=view();let group=a2_base::ids::GroupId(0);let promise=a2_base::ids::CommitmentId(0);
        actor.commitments.push(a2_protocol::CommitmentStatus {id:promise,proposer:actor.me.id,recipient:a2_base::ids::PlayerId(1),proposal:Proposal::Membership,state:a2_protocol::CommitmentState::Active,offered_items:Vec::new(),location:Some(actor.me.location),window:Some(a2_protocol::Window {start:a2_base::SimTime::ZERO,end:a2_base::SimTime(u32::MAX)}),obligations:vec![a2_protocol::ObligationStatus {player:actor.me.id,duty:a2_protocol::ObligationDuty::Membership {group},state:a2_protocol::ObligationState::Pending}]});
        let projection=subjective(&actor,&mut content);let held=Deliberation::new(&projection,&content);
        assert_eq!(super::super::actions::attend(&held,&content,promise),None);
        assert!(!super::super::social::obligation_score(&held,&content,&actor.commitments[0],0).due);
    }
}

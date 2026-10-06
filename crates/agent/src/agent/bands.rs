//! Decisions about a company use only the member's own terms and held relationships.
use a2_content::Content;
use a2_protocol::{Act,GroupLeaveReason,Proposal,MAX_ACTS_PER_TURN};
use super::{Deliberation,social::can_propose};
pub(super) fn acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    if content.bands.names.is_empty()||acts.len()>=MAX_ACTS_PER_TURN {return;}
    if let Some(group)=&view.me.group {
        if view.me.location==group.address&&!group.loot_due.is_empty() {
            acts.push(Act::GroupStow {goods:a2_protocol::Bundle {goods:group.loot_due.iter().map(|item|a2_protocol::Good::Item {item:*item}).collect()}});return;
        }
        let leader_affinity=group.leader.and_then(|leader|view.relationships.with(leader)).map(|edge|edge.affinity);
        let reason=if group.owed>0&&view.me.col.saturating_sub(content.bands.reserve_col)<group.owed {Some(GroupLeaveReason::Cost)}else if group.leader!=Some(view.me.id)&&leader_affinity.is_some_and(|affinity|affinity<content.bands.leave_affinity) {Some(GroupLeaveReason::Leader)}else{None};
        if let Some(reason)=reason {acts.push(Act::LeaveGroup {reason});return;}
        if group.leader!=Some(view.me.id) {return;}
    }
    // One offer at a time leaves room for replies and avoids a batch founding several bands.
    if view.commitments.iter().any(|promise|matches!(promise.proposal,Proposal::Membership)&&promise.state==a2_protocol::CommitmentState::Proposed)
        ||acts.iter().any(|act|matches!(act,Act::Reply {accept:true,..})) {return;}
    let candidate=view.here.players.iter().filter(|_|view.me.group.as_ref().is_none_or(|group|group.members.len()<6)).filter(|seen|seen.group.is_none()).filter(|seen|view.me.group.as_ref().is_none_or(|group|!group.members.contains(&seen.player)))
        .filter_map(|seen|view.relationships.with(seen.player).map(|edge|(seen.player,edge)))
        .filter(|(id,edge)|edge.affinity>=content.bands.invitation_affinity&&edge.trust>=0&&can_propose(view,content,*id,&Proposal::Membership))
        .max_by(|a,b|(a.1.affinity,a.1.trust).cmp(&(b.1.affinity,b.1.trust)).then_with(||b.0.cmp(&a.0))).map(|(id,_)|id);
    if let Some(to)=candidate {acts.push(Act::FoundBand {to});}
    else if let Some(group)=&view.me.group
        &&view.me.raid.is_none()&&view.me.party.as_ref().is_none_or(|party|party.leader==view.me.id&&party.members.len()<6) {
        let to=view.here.players.iter().filter(|seen|group.members.contains(&seen.player)&&seen.party.is_none()&&seen.raid.is_none())
            .filter(|seen|super::routes::willing_to_party_view(view,seen.player)&&can_propose(view,content,seen.player,&Proposal::PartyInvite)).map(|seen|seen.player).min();
        if let Some(to)=to {acts.push(Act::Propose {to,proposal:Proposal::PartyInvite,via:None});}
    }
}
#[cfg(test)] mod tests {
    use super::*;
    use super::super::fixtures::{pack,view,subjective};
    use a2_base::ids::PlayerId;
    #[test] fn invitations_use_held_ties_and_skip_people_already_in_a_company() {
        let mut content=pack();let mut actor=view();
        content.bands=a2_content::BandRules {names:vec!["Company".into()],loot:a2_base::GroupLoot::ByTurn,dues:1,store_places:120,invitation_affinity:100,leave_affinity:-350,reserve_col:60};
        for id in [PlayerId(1),PlayerId(2)] {
            actor.here.players.push(a2_protocol::PerceivedPlayer {group:None,hurt:Default::default(),player:id,level:3,weapon:None,party:None,raid:None,missing_parts:Vec::new()});
            actor.relationships.push(a2_protocol::RelationshipStatus {player:id,affinity:200,trust:300,respect:0,familiarity:a2_base::Permille::new(500),friend:true,seen:None,dead:false,occupation:None,memories:Vec::new()});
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

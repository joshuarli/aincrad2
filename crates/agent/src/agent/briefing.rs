//! The briefing of a raid. A raid that has formed is told what its boss's phases are like by
//! those who hold it: the leader tells the raiders at the muster place, and a raider tells
//! the leader what they hold. Each is an ordinary telling to one person who is there, so
//! whoever is not there has not heard it and goes in with only what they hold.
use a2_content::Content;
use a2_content::runtime::{CommitmentName,FactName};
use a2_base::ids::*;
use a2_protocol::{Act,Assertion,BeliefSource,FactRef,Proposal,RaidStatus,MAX_ACTS_PER_TURN};
use super::{Deliberation,belief_status,fact_kind,now};
use super::presumption::presumes_viewer_fact;

pub(super) fn acts(view:&Deliberation,content:&Content,acts:&mut Vec<Act>) {
    // The earlier muster pooled everyone's patterns itself; withheld, no one is briefed at all.
    if content.tuning.pooled_muster_briefing!=0||content.tuning.withhold_muster_briefing!=0 {return;}
    let Some(raid)=view.me.raid.as_ref() else {return;};
    if !at_muster_place(view,content,raid) {return;}
    let held=patterns(view,content,raid,None);
    if raid.leader==view.me.id {
        use crate::instrumentation::{Stage,Reason};
        if held.is_empty() {view.note(Stage::MusterBriefing,Some(raid.boss),Err(Reason::NoUsefulFact));return;}
        for (to,facts) in briefed_raiders(view,content,raid,&held) {
            if acts.len()>=MAX_ACTS_PER_TURN {return;}
            view.note(Stage::MusterBriefing,Some(raid.boss),Ok(()));
            acts.push(tell(to,&facts));
        }
    } else if view.here.players.iter().any(|seen|seen.player==raid.leader) {
        // What the leader told this person is the leader's own; the rest may be news to them.
        let own=not_presumed(view,content,raid.leader,patterns(view,content,raid,Some(raid.leader)));
        if !own.is_empty()&&acts.len()<MAX_ACTS_PER_TURN {acts.push(tell(raid.leader,&own));}
    }
}

/// Whom the leader tells, and what: every signed raider who is here, which is everyone of the raid
/// the leader can see, told the patterns the leader does not presume they hold already at the value
/// the leader holds. A raider with nothing left to be told is left out. The leader's choice of
/// hearers is made here and only here.
fn briefed_raiders(view:&Deliberation,content:&Content,raid:&RaidStatus,held:&[Assertion])->Vec<(PlayerId,Vec<Assertion>)> {
    let mut hearers:Vec<PlayerId>=view.here.players.iter().map(|seen|seen.player)
        .filter(|player|*player!=view.me.id&&raid.members.contains(player)).collect();
    hearers.sort();hearers.dedup();
    hearers.into_iter().map(|to|(to,not_presumed(view,content,to,held.to_vec()))).filter(|(_,facts)|!facts.is_empty()).collect()
}

/// What of `facts` the viewer does not take `to` to hold already, at the value the viewer holds it at.
fn not_presumed(view:&Deliberation,content:&Content,to:PlayerId,facts:Vec<Assertion>)->Vec<Assertion> {
    facts.into_iter().filter(|assertion|!presumes_viewer_fact(view,content,to,&assertion.fact)).collect()
}

/// The raid has formed and its leader and raiders are where it was called and within the
/// window it was called for: the place the muster is held. Leaving it ends the briefing,
/// so a raider who comes to the leader elsewhere, or later, is not briefed.
fn at_muster_place(view:&Deliberation,content:&Content,raid:&RaidStatus)->bool {
    let Some(kind)=content.runtime.commitment(CommitmentName::RaidSignUp) else {return false;};
    let grace=u32::from(content.commitment_kinds[kind].grace_minutes);
    let now=now(view);
    view.commitments.iter().any(|call|matches!(call.proposal,Proposal::RaidSignup {boss} if boss==raid.boss)
        &&call.location==Some(view.me.location)
        &&call.window.as_ref().is_some_and(|window|now>=window.start.plus_minutes(grace).min(window.end)&&now<=window.end))
}

/// The boss-pattern beliefs this person holds of the raid's boss, one per phase, except those
/// they were told by `except`.
fn patterns(view:&Deliberation,content:&Content,raid:&RaidStatus,except:Option<PlayerId>)->Vec<Assertion> {
    let Some(kind)=fact_kind(content,FactName::BossPattern) else {return Vec::new();};
    (1..=content.bosses[raid.boss.index()].phases.len()).filter_map(|phase|{
        let b=u32::try_from(phase).ok()?;
        let held=belief_status(view,content,FactName::BossPattern,u32::from(raid.boss.0),b)?;
        if matches!(held.source,BeliefSource::Told {source} if Some(source)==except) {return None;}
        Some(Assertion {cite_source:true,fact:FactRef {kind,a:u32::from(raid.boss.0),b},value:None})
    }).collect()
}

fn tell(to:PlayerId,facts:&[Assertion])->Act {
    Act::Tell {to,facts:facts.to_vec(),incidents:Vec::new(),via:None}
}

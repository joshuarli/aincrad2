//! What a retained work contest came to, read from its actual engine events.
use a2_battle::{Recorder,record::EventKind};
use a2_sim::bridge::work::Record;

/// The worker's side of one contest: how many of the challenge's signs were answered in time,
/// and what each missed one left behind.
pub struct Reading {
    pub signs:u8,
    pub answered:u8,
    /// One line for each mishap the worker ended with: the phase that went wrong and what it left.
    pub slips:Vec<String>,
}

pub fn reading(pack:&a2_battle::BattlePack,record:&Record)->Reading {
    let profile=&pack.work[record.profile.index()];
    let outcome=record.replay(pack,Recorder::Log);
    let worker=a2_battle::ActorId(0);
    let mut answered=0u8;
    let mut slips=Vec::new();
    for event in &outcome.log.events {
        match event.kind {
            EventKind::ActionResolved {actor,ability,..} if actor==worker&&profile.phases.iter().any(|phase|phase.response==ability)=>answered=answered.checked_add(1).expect("a profile has few phases"),
            EventKind::StatusApplied {actor,status,..} if actor==worker=>if let Some(phase)=profile.phases.iter().find(|phase|phase.mishap==status) {
                slips.push(format!("{} left {}",phase.name,pack.statuses[status.index()].name.trim_start_matches(&format!("{}-",profile.name)).replace('-'," ")));
            },
            _=>{},
        }
    }
    Reading {signs:u8::try_from(profile.phases.len()).expect("a profile has few phases"),answered,slips}
}

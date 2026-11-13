//! What each marriage was, from what the chronicle holds of the two: the dates they kept and the
//! hunts they made together before the wedding, the heirs they named, the vow broken and with
//! whom, and whether they were still together when the record ends. Nothing here is a feeling;
//! every figure is a count of recorded events.
use std::collections::BTreeMap;
use a2_base::{SimTime,ids::{EventId,PlayerId}};
use a2_content::{Content,runtime::ChronicleName};
use a2_sim::{World,state::ChronicleEvent};

/// A vow broken: the event, when, who was unfaithful and with whom.
#[cfg_attr(test,derive(Debug,PartialEq,Eq))]
pub(super) struct Breach {pub event:EventId,pub at:SimTime,pub unfaithful:PlayerId,pub lover:PlayerId}
/// One marriage. `heirs` are (when, owner, heir) among the two, in the order they were named; `breaches`
/// are the vows broken, in the order they were.
#[cfg_attr(test,derive(Debug,PartialEq,Eq))]
pub(super) struct Couple {pub dates:u32,pub hunts:u32,pub heirs:Vec<(SimTime,PlayerId,PlayerId)>,pub breaches:Vec<Breach>,pub together:bool}

pub(super) type Wedding=(EventId,SimTime,PlayerId,PlayerId,i32);

pub(super) fn wedding(content:&Content,event:&ChronicleEvent)->Option<Wedding> {
    (content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Wedding)&&event.actors.len()>=2)
        .then(||(event.id,event.time,event.actors[0],event.actors[1],event.value))
}

/// Every marriage of a world, by the wedding that made it, and when each pair of people last married.
#[cfg_attr(test,derive(Debug,PartialEq,Eq))]
pub(super) struct Couples {couples:BTreeMap<EventId,Couple>,weddings:Vec<(SimTime,PlayerId,PlayerId)>}
impl Couples {
    pub(super) fn from_weddings(world:&World,content:&Content,weddings:Vec<Wedding>)->Self {
        let mut couples:BTreeMap<EventId,Couple>=weddings.iter().map(|(id,_,a,b,_)|(*id,Couple {dates:0,hunts:0,heirs:Vec::new(),breaches:Vec::new(),together:world.players[a.index()].is_alive()&&world.players[b.index()].is_alive()})).collect();
        let dated:Vec<(SimTime,PlayerId,PlayerId)>=weddings.iter().map(|(_,at,a,b,_)|(*at,*a,*b)).collect();
        if weddings.is_empty() {return Self {couples,weddings:dated};}
        for event in world.chronicle.held(..) {
            let Some(name)=content.runtime.chronicle_name(event.kind) else {continue;};
            if !matches!(name,ChronicleName::DateKept|ChronicleName::PartyHunt|ChronicleName::HeirNamed|ChronicleName::Separated|ChronicleName::Widowed|ChronicleName::FidelityBreached) {continue;}
            for (id,at,a,b,bond) in &weddings {
                let couple=couples.get_mut(id).expect("every wedding has a couple");
                if name==ChronicleName::FidelityBreached {
                    if event.value==*bond&&event.time>=*at&&event.actors.len()>=2&&[*a,*b].contains(&event.actors[0]) {couple.breaches.push(Breach {event:event.id,at:event.time,unfaithful:event.actors[0],lover:event.actors[1]});}
                    continue;
                }
                if !(event.actors.contains(a)&&event.actors.contains(b)) {continue;}
                match name {
                    ChronicleName::DateKept if event.time<=*at=>couple.dates+=1,
                    ChronicleName::PartyHunt if event.time<=*at=>couple.hunts+=1,
                    ChronicleName::HeirNamed if event.actors.len()==2=>couple.heirs.push((event.time,event.actors[0],event.actors[1])),
                    ChronicleName::Separated|ChronicleName::Widowed if event.time>=*at=>couple.together=false,
                    _=>{},
                }
            }
        }
        Self {couples,weddings:dated}
    }
    #[cfg(test)]
    pub(super) fn new(world:&World,content:&Content)->Self {
        // Each wedding with the marriage it made, which a vow broken names.
        let weddings:Vec<(EventId,SimTime,PlayerId,PlayerId,i32)>=world.chronicle.held(..)
            .filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Wedding)&&event.actors.len()>=2)
            .map(|event|(event.id,event.time,event.actors[0],event.actors[1],event.value)).collect();
        let mut couples:BTreeMap<EventId,Couple>=weddings.iter().map(|(id,_,a,b,_)|(*id,Couple {dates:0,hunts:0,heirs:Vec::new(),breaches:Vec::new(),together:world.players[a.index()].is_alive()&&world.players[b.index()].is_alive()})).collect();
        let dated:Vec<(SimTime,PlayerId,PlayerId)>=weddings.iter().map(|(_,at,a,b,_)|(*at,*a,*b)).collect();
        if weddings.is_empty() {return Self {couples,weddings:dated};}
        for event in world.chronicle.held(..) {
            let Some(name)=content.runtime.chronicle_name(event.kind) else {continue;};
            if !matches!(name,ChronicleName::DateKept|ChronicleName::PartyHunt|ChronicleName::HeirNamed|ChronicleName::Separated|ChronicleName::Widowed|ChronicleName::FidelityBreached) {continue;}
            for (id,at,a,b,bond) in &weddings {
                let couple=couples.get_mut(id).expect("every wedding has a couple");
                if name==ChronicleName::FidelityBreached {
                    if event.value==*bond&&event.time>=*at&&event.actors.len()>=2&&[*a,*b].contains(&event.actors[0]) {couple.breaches.push(Breach {event:event.id,at:event.time,unfaithful:event.actors[0],lover:event.actors[1]});}
                    continue;
                }
                if !(event.actors.contains(a)&&event.actors.contains(b)) {continue;}
                match name {
                    ChronicleName::DateKept if event.time<=*at=>couple.dates+=1,
                    ChronicleName::PartyHunt if event.time<=*at=>couple.hunts+=1,
                    ChronicleName::HeirNamed if event.actors.len()==2=>couple.heirs.push((event.time,event.actors[0],event.actors[1])),
                    ChronicleName::Separated|ChronicleName::Widowed if event.time>=*at=>couple.together=false,
                    _=>{},
                }
            }
        }
        Self {couples,weddings:dated}
    }
    pub(super) fn of(&self,wedding:EventId)->Option<&Couple> {self.couples.get(&wedding)}
    /// When two people last married each other, no later than `by`.
    pub(super) fn wedding_before(&self,a:PlayerId,b:PlayerId,by:SimTime)->Option<SimTime> {
        self.weddings.iter().filter(|(at,first,second)|*at<=by&&(*first==a&&*second==b||*first==b&&*second==a)).map(|(at,_,_)|*at).max()
    }
}

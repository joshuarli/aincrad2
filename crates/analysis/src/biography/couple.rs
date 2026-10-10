//! What each marriage was, from what the chronicle holds of the two: the dates they kept and the
//! hunts they made together before the wedding, the heirs they named, and whether they were
//! still together when the record ends. Nothing here is a feeling; every figure is a count of
//! recorded events that name both of them.
use std::collections::BTreeMap;
use a2_base::{SimTime,ids::{EventId,PlayerId}};
use a2_content::{Content,runtime::ChronicleName};
use a2_sim::World;

/// One marriage. `heirs` are (when, owner, heir) among the two, in the order they were named.
pub(super) struct Couple {pub dates:u32,pub hunts:u32,pub heirs:Vec<(SimTime,PlayerId,PlayerId)>,pub together:bool}

/// Every marriage of a world, by the wedding that made it, and when each pair of people last married.
pub(super) struct Couples {couples:BTreeMap<EventId,Couple>,weddings:Vec<(SimTime,PlayerId,PlayerId)>}
impl Couples {
    pub(super) fn new(world:&World,content:&Content)->Self {
        let weddings:Vec<(EventId,SimTime,PlayerId,PlayerId)>=world.chronicle.iter()
            .filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Wedding)&&event.actors.len()>=2)
            .map(|event|(event.id,event.time,event.actors[0],event.actors[1])).collect();
        let mut couples:BTreeMap<EventId,Couple>=weddings.iter().map(|(id,_,a,b)|(*id,Couple {dates:0,hunts:0,heirs:Vec::new(),together:world.players[a.index()].is_alive()&&world.players[b.index()].is_alive()})).collect();
        let dated:Vec<(SimTime,PlayerId,PlayerId)>=weddings.iter().map(|(_,at,a,b)|(*at,*a,*b)).collect();
        if weddings.is_empty() {return Self {couples,weddings:dated};}
        for event in &world.chronicle {
            let Some(name)=content.runtime.chronicle_name(event.kind) else {continue;};
            if !matches!(name,ChronicleName::DateKept|ChronicleName::PartyHunt|ChronicleName::HeirNamed|ChronicleName::Separated|ChronicleName::Widowed) {continue;}
            for (id,at,a,b) in &weddings {
                if !(event.actors.contains(a)&&event.actors.contains(b)) {continue;}
                let couple=couples.get_mut(id).expect("every wedding has a couple");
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

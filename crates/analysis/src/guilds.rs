//! Persistent company histories, reconstructed from typed chronicle receipts.
use a2_base::ids::{EventId,GroupId};
use a2_content::{ChronicleDomain,ChronicleFieldSlot,ChronicleValueType};
use a2_sim::World;
use serde::Serialize;
#[derive(Clone,Debug,Serialize)]
pub struct GroupHistory {pub group:GroupId,pub events:Vec<EventId>}
pub fn histories(world:&World)->Vec<GroupHistory> {
    let mut histories:Vec<_>=world.groups.iter().map(|group|GroupHistory {group:group.id,events:Vec::new()}).collect();
    let promises:Vec<_>=world.standing.commitments.iter().map(|promise|promise.obligations.iter().find_map(|duty|match duty.duty {
        a2_sim::state::Duty::Membership(group)|a2_sim::state::Duty::Dues {group,..}=>Some(group),_=>None,
    })).collect();
    for event in &world.chronicle {
        let mut named=Vec::new();
        for field in &world.content.chronicle_kinds[event.kind.index()].schema.fields {
            if field.value_type!=ChronicleValueType::Id(ChronicleDomain::Group){continue;}
            let raw=match field.slot {ChronicleFieldSlot::Value=>Some(event.value),ChronicleFieldSlot::Second=>event.second,_=>None};
            if let Some(raw)=raw {named.push(GroupId(u32::try_from(raw).expect("group receipts are nonnegative")));}
        }
        if let Some(group)=event.commitment.and_then(|promise|promises.get(promise.index()).copied().flatten()) {named.push(group);}
        named.sort();named.dedup();
        for group in named {histories[group.index()].events.push(event.id);}
    }
    histories
}

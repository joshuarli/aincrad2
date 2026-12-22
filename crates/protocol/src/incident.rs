//! A particular act as one person holds it: who is said to have done what to whom, when,
//! where, and on whose word. It is a claim its holder keeps, never the act itself.
use a2_base::{Permille,SimTime};
use a2_base::ids::{IncidentKindId,ItemId,LocationId,PlayerId};
use serde::{Deserialize,Serialize};
use crate::StoredEvidence;

/// How an incident reached its holder. The order is the order of standing: a holder who
/// took part is not made a hearer by being told the same thing afterwards.
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum IncidentSource {TookPart,Saw,Told {by:PlayerId},Read {item:ItemId},Board {location:LocationId}}
impl IncidentSource {
    /// Lower is nearer the act. Two tellers, two books or two boards are equally near.
    pub fn distance(self)->u8 {match self {Self::TookPart=>0,Self::Saw=>1,Self::Told {..}=>2,Self::Read {..}=>3,Self::Board {..}=>4}}
}
/// Whether the holder still takes the incident to be so. A withdrawn incident is kept:
/// it is evidence of having been misled.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum IncidentStatus {#[default] Held,Contested,Withdrawn}
/// The same kind, doer, target and day are one incident however often it arrives.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Incident {pub kind:IncidentKindId,pub doer:PlayerId,pub target:Option<PlayerId>,pub day:u32,pub place:Option<LocationId>,pub source:IncidentSource,pub evidence:StoredEvidence,pub confidence:Permille,pub hops:u8,pub learned:SimTime,pub status:IncidentStatus}
impl Incident {
    /// What makes two records the same incident, and the order a person's incidents are kept in.
    pub fn key(&self)->(IncidentKindId,PlayerId,Option<PlayerId>,u32) {(self.kind,self.doer,self.target,self.day)}
    /// How a controller names this incident when telling it.
    pub fn reference(&self)->crate::IncidentRef {crate::IncidentRef {kind:self.kind,doer:self.doer,target:self.target,day:self.day}}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EvidenceId;

    #[test]
    fn the_shared_incident_fixture_roundtrips_every_source_and_status() {
        let value:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/incidents.json")).unwrap();
        let incidents:Vec<Incident>=serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&incidents).unwrap(),value);
        assert_eq!(incidents.iter().map(|incident|incident.source).collect::<Vec<_>>(),[IncidentSource::TookPart,IncidentSource::Saw,IncidentSource::Told {by:PlayerId(5)},IncidentSource::Read {item:ItemId(40)},IncidentSource::Board {location:LocationId(3)}]);
        assert!(incidents.windows(2).all(|pair|pair[0].source.distance()<pair[1].source.distance()),"the sources are written nearest the act first");
        assert_eq!(incidents.iter().map(|incident|incident.status).collect::<Vec<_>>(),[IncidentStatus::Held,IncidentStatus::Contested,IncidentStatus::Withdrawn,IncidentStatus::Held,IncidentStatus::Held]);
        assert_eq!(incidents[0].key(),(IncidentKindId(0),PlayerId(4),Some(PlayerId(1)),12));
        assert_eq!((incidents[2].target,incidents[2].place,incidents[2].hops,incidents[2].confidence),(None,None,2,Permille::new(640)));
        assert_eq!(incidents[2].evidence.known_origin(),Some(EvidenceId {actor:PlayerId(8),at:SimTime(14500)}));
        // Nothing but these is said: the event an incident was learned at never crosses.
        for field in ["kind","doer","day","source","evidence","confidence","hops","learned","status"] {
            let mut missing=value[0].clone();missing.as_object_mut().unwrap().remove(field);
            assert!(serde_json::from_value::<Incident>(missing).is_err(),"{field}");
        }
        let mut more=value[0].clone();more.as_object_mut().unwrap().insert("learned_event".into(),7.into());
        assert!(serde_json::from_value::<Incident>(more).is_err());
        assert!(serde_json::from_str::<IncidentStatus>("\"standing\"").is_err());
    }
}

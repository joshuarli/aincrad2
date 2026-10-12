//! A reading of one person that its holder's own incidents add up to. It is what the holder
//! makes of what they took part in, saw and were told, never a fact about the person.
use a2_base::ids::{ImpressionId,PlayerId};
use serde::{Deserialize,Serialize};
use crate::IncidentRef;

/// How many of the incidents behind an impression are kept with it.
pub const IMPRESSION_SUPPORT:usize=4;

/// One impression held of one person, with the incidents of the holder's that it rests on:
/// the newest its clauses counted, at least one from each clause, newest first.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Impression {pub impression:ImpressionId,pub about:PlayerId,pub support:[Option<IncidentRef>;IMPRESSION_SUPPORT]}
impl Impression {
    /// The order a person's impressions are kept in: by whom they are of, then by which.
    pub fn key(&self)->(PlayerId,ImpressionId) {(self.about,self.impression)}
    /// The incidents it rests on, newest first.
    pub fn supporting(&self)->impl Iterator<Item=IncidentRef>+'_ {self.support.iter().flatten().copied()}
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::IncidentKindId;

    #[test]
    fn the_shared_impression_fixture_roundtrips_and_an_impression_is_small() {
        let value:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/impressions.json")).unwrap();
        let impressions:Vec<Impression>=serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&impressions).unwrap(),value);
        assert_eq!(impressions.iter().map(Impression::key).collect::<Vec<_>>(),[(PlayerId(4),ImpressionId(0)),(PlayerId(9),ImpressionId(3))]);
        assert_eq!(impressions[0].supporting().collect::<Vec<_>>(),[IncidentRef {kind:IncidentKindId(1),doer:PlayerId(4),target:Some(PlayerId(1)),day:11},IncidentRef {kind:IncidentKindId(1),doer:PlayerId(4),target:Some(PlayerId(1)),day:3}]);
        assert_eq!(impressions[1].supporting().count(),4);
        // Nothing but these is said, and each is needed.
        for field in ["impression","about","support"] {
            let mut missing=value[0].clone();missing.as_object_mut().unwrap().remove(field);
            assert!(serde_json::from_value::<Impression>(missing).is_err(),"{field}");
        }
        let mut extra=value[0].clone();extra.as_object_mut().unwrap().insert("weight".into(),1.into());
        assert!(serde_json::from_value::<Impression>(extra).is_err());
        assert_eq!(size_of::<Impression>(),88,"an impression held is two ids and four incident keys");
        // Weighed, it is a reason that names the impression and whom it is of, and no cause.
        let reason=crate::Reason {reference:crate::ReasonRef::Impression {impression:ImpressionId(2),about:PlayerId(4)},weight:-150};
        let wire=serde_json::json!({"ref":{"impression":{"impression":2,"about":4}},"weight":-150});
        assert_eq!(serde_json::to_value(&reason).unwrap(),wire);assert_eq!(serde_json::from_value::<crate::Reason>(wire).unwrap(),reason);
    }
}

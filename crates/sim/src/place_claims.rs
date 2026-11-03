use std::collections::BTreeMap;

use a2_base::ids::{LocationId,PlayerId};
use a2_base::SimTime;

use crate::state::LocationState;
use crate::World;

pub(crate) fn place_claim_order(seed:u64,minute:SimTime,place:LocationId,person:PlayerId)->(u32,PlayerId) {
    let mut rng=crate::rng::stream(seed,crate::rng::RngTag::PlaceClaim,u64::from(minute.0),u64::from(place.0));
    let salt=u64::from(rng.next_u32())<<32|u64::from(rng.next_u32());
    let mut person_rng=crate::rng::stream(salt,crate::rng::RngTag::PlaceClaim,u64::from(person.0),0);
    (person_rng.next_u32(),person)
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct EncounterRequest {pub person:PlayerId,pub place:LocationId,pub count:u16}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct EncounterGrant {pub request:EncounterRequest,pub granted:u16}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) enum EncounterClaims {Collecting(Vec<EncounterRequest>),Allocated(Vec<EncounterGrant>)}
impl Default for EncounterClaims {fn default()->Self {Self::Collecting(Vec::new())}}

pub(crate) enum EncounterAdmission {Granted,Refused,Unplanned}

impl EncounterClaims {
    pub(crate) fn requests(&self)->&[EncounterRequest] {
        match self {Self::Collecting(requests)=>requests,Self::Allocated(_)=>panic!("only speculative companies submit encounter requests")}
    }
    pub(crate) fn backing(&self)->u64 {
        match self {Self::Collecting(requests)=>crate::memory::vec_backing(requests),Self::Allocated(grants)=>crate::memory::vec_backing(grants)}
    }
    pub(crate) fn limit(&self,person:PlayerId,place:LocationId,pool:u16)->u16 {
        match self {
            Self::Collecting(_)=>pool,
            Self::Allocated(grants)=>grants.iter().find(|grant|grant.request.person==person&&grant.request.place==place&&grant.request.count>0).map_or(pool,|grant|grant.request.count),
        }
    }
    pub(crate) fn take(&mut self,person:PlayerId,place:LocationId)->EncounterAdmission {
        match self {
            Self::Collecting(requests)=>{
                if let Some(request)=requests.iter_mut().find(|request|request.person==person&&request.place==place) {
                    request.count=request.count.checked_add(1).expect("encounter requests fit the place pool");
                } else {requests.push(EncounterRequest {person,place,count:1});}
                EncounterAdmission::Granted
            },
            Self::Allocated(grants)=>{
                let Some(grant)=grants.iter_mut().find(|grant|grant.request.person==person&&grant.request.place==place&&grant.request.count>0) else {return EncounterAdmission::Unplanned;};
                grant.request.count-=1;
                if grant.granted==0 {EncounterAdmission::Refused}else {grant.granted-=1;EncounterAdmission::Granted}
            },
        }
    }
}

pub(crate) struct EncounterSettlement {pub grants:BTreeMap<PlayerId,Vec<EncounterGrant>>,pub claims:u64,pub refused:u64}

pub(crate) fn settle_encounter_claims(seed:u64,minute:SimTime,places:&[LocationState],companies:&[(PlayerId,Vec<EncounterRequest>)])->EncounterSettlement {
    let mut settlement=EncounterSettlement {grants:BTreeMap::new(),claims:0,refused:0};
    let mut requests=Vec::new();
    for (company,claims) in companies {
        assert!(settlement.grants.insert(*company,Vec::new()).is_none(),"each company submits once per minute");
        for (index,claim) in claims.iter().enumerate() {
            requests.push((claim.place,place_claim_order(seed,minute,claim.place,*company),index,*company,claim));
        }
    }
    requests.sort_by_key(|(place,order,index,_,_)|(*place,*order,*index));
    let mut remaining=BTreeMap::new();
    for (place,_,_,company,request) in requests {
        let pool=remaining.entry(place).or_insert(places[place.index()].pool);
        let granted=request.count.min(*pool);*pool-=granted;
        settlement.claims=settlement.claims.checked_add(u64::from(request.count)).expect("claim count fits");
        settlement.refused=settlement.refused.checked_add(u64::from(request.count-granted)).expect("claim refusal count fits");
        settlement.grants.get_mut(&company).expect("the company submitted its requests").push(EncounterGrant {request:request.clone(),granted});
    }
    settlement
}

impl World {
    pub(crate) fn encounter_limit(&self,person:PlayerId,place:LocationId)->u16 {
        let pool=self.locations[place.index()].pool;
        self.company_work.as_ref().map_or(pool,|company|company.encounters.limit(person,place,pool))
    }
    pub(crate) fn take_encounter_claim(&mut self,person:PlayerId,place:LocationId)->bool {
        let Some(company)=self.company_work.as_mut() else {return true;};
        match company.encounters.take(person,place) {
            EncounterAdmission::Granted=>{assert!(self.locations[place.index()].pool>0,"a granted encounter remains in its place pool");true},
            EncounterAdmission::Refused=>{self.refuse_encounter_claim(person);false},
            EncounterAdmission::Unplanned=>{
                self.barrier.claims=self.barrier.claims.checked_add(1).expect("claim count fits");
                self.barrier.claim_refusals=self.barrier.claim_refusals.checked_add(1).expect("claim refusal count fits");
                self.refuse_encounter_claim(person);false
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scarce_encounters_allocate_by_place_and_ignore_submission_order() {
        let places=vec![LocationState {pool:3,replenished:SimTime(0),discovered:true},LocationState {pool:1,replenished:SimTime(0),discovered:true}];
        let mut companies=vec![
            (PlayerId(0),vec![EncounterRequest {person:PlayerId(0),place:LocationId(0),count:2},EncounterRequest {person:PlayerId(0),place:LocationId(1),count:1}]),
            (PlayerId(1),vec![EncounterRequest {person:PlayerId(1),place:LocationId(0),count:2},EncounterRequest {person:PlayerId(1),place:LocationId(1),count:1}]),
        ];
        for seed in 0..8 {
            let first=settle_encounter_claims(seed,SimTime(60),&places,&companies);
            companies.reverse();
            let reversed=settle_encounter_claims(seed,SimTime(60),&places,&companies);
            assert_eq!(first.grants,reversed.grants);
            assert_eq!((first.claims,first.refused),(6,2));
            for place in [LocationId(0),LocationId(1)] {
                let winner=[PlayerId(0),PlayerId(1)].into_iter().min_by_key(|person|place_claim_order(seed,SimTime(60),place,*person)).unwrap();
                let granted:Vec<_>=first.grants.iter().flat_map(|(company,grants)|grants.iter().filter(move |grant|grant.request.place==place).map(move |grant|(*company,grant.granted))).collect();
                assert_eq!(granted.iter().map(|(_,count)|u32::from(*count)).sum::<u32>(),u32::from(places[place.index()].pool));
                assert_eq!(granted.iter().find(|(company,_)|*company==winner).unwrap().1,if place==LocationId(0) {2}else {1});
            }
        }
    }
}

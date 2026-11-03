use std::collections::BTreeMap;

use a2_base::ids::{EpisodeId,HoldsIds,LocationId,PlayerId,Rewrite,WaterId};
use a2_base::SimTime;

use crate::World;

pub(crate) fn place_claim_order(seed:u64,minute:SimTime,place:LocationId,person:PlayerId)->(u32,PlayerId) {
    let mut rng=crate::rng::stream(seed,crate::rng::RngTag::PlaceClaim,u64::from(minute.0),u64::from(place.0));
    let salt=u64::from(rng.next_u32())<<32|u64::from(rng.next_u32());
    let mut person_rng=crate::rng::stream(salt,crate::rng::RngTag::PlaceClaim,u64::from(person.0),0);
    (person_rng.next_u32(),person)
}

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub(crate) enum StockResource {Encounters(LocationId),Water(WaterId)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum StockClaim {
    Encounters {person:PlayerId,place:LocationId},
    Catch {person:PlayerId,leader:PlayerId,water:WaterId,episode:EpisodeId,hour:u32},
}
impl StockClaim {
    pub(crate) fn resource(self)->StockResource {
        match self {Self::Encounters {place,..}=>StockResource::Encounters(place),Self::Catch {water,..}=>StockResource::Water(water)}
    }
}
impl HoldsIds for StockClaim {
    fn rewrite_ids<R:Rewrite>(&mut self,rewrite:&R) {if let Self::Catch {episode,..}=self {*episode=rewrite.id(*episode);}}
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct StockRequest {pub claim:StockClaim,pub count:u16}
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct StockGrant {pub request:StockRequest,pub granted:u16}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct WaterView {pub claim:StockClaim,pub stock:u16}

#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub(crate) struct StockSubmission {pub requests:Vec<StockRequest>,pub waters:Vec<WaterId>,pub water_views:Vec<WaterView>}

#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub(crate) struct StockAllocation {
    pub grants:Vec<StockGrant>,
    isolated_waters:Vec<WaterId>,
    water_views:Vec<WaterView>,
    refused_catches:Vec<(PlayerId,WaterId,EpisodeId)>,
}
impl StockAllocation {
    pub(crate) fn is_limited(&self)->bool {self.grants.iter().any(|grant|grant.granted<grant.request.count)}
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) enum StockClaims {Collecting(StockSubmission),Allocated(StockAllocation)}
impl Default for StockClaims {fn default()->Self {Self::Collecting(StockSubmission::default())}}

pub(crate) enum StockAdmission {Granted,Refused,Unplanned}
pub(crate) enum CatchAccounting {Counted,Additional}

impl StockClaims {
    pub(crate) fn submission(&self)->&StockSubmission {
        match self {Self::Collecting(submission)=>submission,Self::Allocated(_)=>panic!("only speculative companies submit stock requests")}
    }
    pub(crate) fn backing(&self)->u64 {
        match self {
            Self::Collecting(submission)=>crate::memory::vec_backing(&submission.requests)+crate::memory::vec_backing(&submission.waters)+crate::memory::vec_backing(&submission.water_views),
            Self::Allocated(allocation)=>crate::memory::vec_backing(&allocation.grants)+crate::memory::vec_backing(&allocation.isolated_waters)+crate::memory::vec_backing(&allocation.refused_catches)+crate::memory::vec_backing(&allocation.water_views),
        }
    }
    pub(crate) fn encounter_limit(&self,person:PlayerId,place:LocationId,pool:u16)->u16 {
        let claim=StockClaim::Encounters {person,place};
        match self {
            Self::Collecting(_)=>pool,
            Self::Allocated(allocation)=>allocation.grants.iter().find(|grant|grant.request.claim==claim&&grant.request.count>0).map_or(pool,|grant|grant.request.count),
        }
    }
    fn record(&mut self,claim:StockClaim) {
        let Self::Collecting(submission)=self else {panic!("only speculative companies record stock requests");};
        if let Some(request)=submission.requests.iter_mut().find(|request|request.claim==claim) {
            assert!(matches!(claim,StockClaim::Encounters {..}),"a fishing hour keeps at most one fish");
            request.count=request.count.checked_add(1).expect("stock requests fit");
        }else {submission.requests.push(StockRequest {claim,count:1});}
    }
    fn take(&mut self,claim:StockClaim)->StockAdmission {
        match self {
            Self::Collecting(_)=>{self.record(claim);StockAdmission::Granted},
            Self::Allocated(allocation)=>{
                let Some(grant)=allocation.grants.iter_mut().find(|grant|grant.request.claim==claim&&grant.request.count>0) else {return StockAdmission::Unplanned;};
                grant.request.count-=1;
                if grant.granted==0 {StockAdmission::Refused}else {grant.granted-=1;StockAdmission::Granted}
            },
        }
    }
    fn water_snapshot(&mut self,claim:StockClaim,stock:u16)->u16 {
        let StockClaim::Catch {water,..}=claim else {panic!("a water snapshot belongs to a fishing hour");};
        match self {
            Self::Collecting(submission)=>{
                assert!(!submission.water_views.iter().any(|view|view.claim==claim),"a company resolves each fishing hour once");
                submission.water_views.push(WaterView {claim,stock});stock
            },
            Self::Allocated(allocation) if allocation.isolated_waters.contains(&water)=>stock,
            Self::Allocated(allocation)=>allocation.water_views.iter().find(|view|view.claim==claim).map_or(stock,|view|view.stock),
        }
    }
    pub(crate) fn water_touch(&mut self,person:PlayerId,water:WaterId,episode:EpisodeId)->bool {
        match self {
            Self::Collecting(submission)=>{if !submission.waters.contains(&water) {submission.waters.push(water);}false},
            Self::Allocated(allocation)=>allocation.refused_catches.contains(&(person,water,episode)),
        }
    }
    fn water_admission(&mut self,claim:StockClaim)->StockAdmission {
        let StockClaim::Catch {water,..}=claim else {panic!("a water admits a fishing attempt");};
        match self {
            Self::Collecting(_)=>StockAdmission::Granted,
            Self::Allocated(allocation) if allocation.isolated_waters.contains(&water)=>StockAdmission::Granted,
            Self::Allocated(_)=>self.take(claim),
        }
    }
    fn water_kept(&mut self,claim:StockClaim)->CatchAccounting {
        let StockClaim::Catch {water,..}=claim else {panic!("a water keeps a fishing attempt");};
        match self {
            Self::Collecting(_)=>{self.record(claim);CatchAccounting::Counted},
            Self::Allocated(allocation) if allocation.isolated_waters.contains(&water)=>{
                match self.take(claim) {StockAdmission::Granted=>CatchAccounting::Counted,StockAdmission::Refused|StockAdmission::Unplanned=>CatchAccounting::Additional}
            },
            Self::Allocated(_)=>CatchAccounting::Counted,
        }
    }
}
impl HoldsIds for StockClaims {
    fn rewrite_ids<R:Rewrite>(&mut self,rewrite:&R) {
        match self {
            Self::Collecting(submission)=>{
                for request in &mut submission.requests {request.claim.rewrite_ids(rewrite);}
                for view in &mut submission.water_views {view.claim.rewrite_ids(rewrite);}
            },
            Self::Allocated(allocation)=>{
                for grant in &mut allocation.grants {grant.request.claim.rewrite_ids(rewrite);}
                for view in &mut allocation.water_views {view.claim.rewrite_ids(rewrite);}
                for (_,_,episode) in &mut allocation.refused_catches {*episode=rewrite.id(*episode);}
            },
        }
    }
}

pub(crate) struct StockSettlement {pub allocations:BTreeMap<PlayerId,StockAllocation>,pub claims:u64,pub refused:u64}

pub(crate) fn settle_stock_claims(seed:u64,minute:SimTime,companies:Vec<(PlayerId,StockSubmission)>,capacity:impl Fn(StockResource)->(LocationId,u16))->StockSettlement {
    let mut touches=BTreeMap::<WaterId,u32>::new();
    for (_,submission) in &companies {for water in &submission.waters {*touches.entry(*water).or_default()+=1;}}
    let mut settlement=StockSettlement {allocations:BTreeMap::new(),claims:0,refused:0};
    let mut requests=Vec::new();
    for (company,submission) in companies {
        for request in &submission.requests {
            if let StockClaim::Catch {water,..}=request.claim {assert!(submission.waters.contains(&water),"a catch follows a recorded water touch");}
        }
        let isolated_waters=submission.waters.into_iter().filter(|water|touches[water]==1).collect();
        assert!(settlement.allocations.insert(company,StockAllocation {isolated_waters,water_views:submission.water_views,..Default::default()}).is_none(),"each company submits once per minute");
        for (index,request) in submission.requests.into_iter().enumerate() {
            let resource=request.claim.resource();let (place,_)=capacity(resource);
            requests.push((resource,place_claim_order(seed,minute,place,company),index,company,request));
        }
    }
    requests.sort_by_key(|(resource,order,index,_,_)|(*resource,*order,*index));
    let mut remaining=BTreeMap::new();
    for (resource,_,_,company,request) in requests {
        let pool=remaining.entry(resource).or_insert_with(||capacity(resource).1);
        let granted=request.count.min(*pool);*pool-=granted;
        settlement.claims=settlement.claims.checked_add(u64::from(request.count)).expect("claim count fits");
        settlement.refused=settlement.refused.checked_add(u64::from(request.count-granted)).expect("claim refusal count fits");
        let allocation=settlement.allocations.get_mut(&company).expect("the company submitted its requests");
        if granted<request.count&&let StockClaim::Catch {leader,water,episode,..}=request.claim {
            assert!(touches.contains_key(&water),"a catch follows a recorded water touch");
            if !allocation.refused_catches.contains(&(leader,water,episode)) {allocation.refused_catches.push((leader,water,episode));}
        }
        allocation.grants.push(StockGrant {request,granted});
    }
    settlement
}

impl World {
    pub(crate) fn encounter_limit(&self,person:PlayerId,place:LocationId)->u16 {
        let pool=self.locations[place.index()].pool;
        self.company_work.as_ref().map_or(pool,|company|company.stocks.encounter_limit(person,place,pool))
    }
    pub(crate) fn take_encounter_claim(&mut self,person:PlayerId,place:LocationId)->bool {
        let Some(company)=self.company_work.as_mut() else {return true;};
        let admission=company.stocks.take(StockClaim::Encounters {person,place});
        if !self.admit_stock(person,admission) {return false;}
        assert!(self.locations[place.index()].pool>0,"a granted encounter remains in its place pool");true
    }
    pub(crate) fn begin_fishing_claims(&mut self,leader:PlayerId,person:PlayerId,water:WaterId,episode:EpisodeId,hour:u32)->u16 {
        let pool=self.waters[water.index()].stock;
        let Some(company)=self.company_work.as_mut() else {assert!(!self.barrier_enabled(),"barrier fishing resolves inside company work");return pool;};
        let stock=company.stocks.water_snapshot(StockClaim::Catch {person,leader,water,episode,hour},pool);
        if company.stocks.water_touch(leader,water,episode) {self.refuse_place_claim(leader);}
        stock
    }
    pub(crate) fn take_water_claim(&mut self,leader:PlayerId,person:PlayerId,water:WaterId,episode:EpisodeId,hour:u32)->bool {
        let Some(company)=self.company_work.as_mut() else {return true;};
        let admission=company.stocks.water_admission(StockClaim::Catch {person,leader,water,episode,hour});
        if !self.admit_stock(leader,admission) {return false;}
        assert!(self.waters[water.index()].stock>0,"a granted catch remains in its water stock");true
    }
    pub(crate) fn note_water_catch(&mut self,leader:PlayerId,person:PlayerId,water:WaterId,episode:EpisodeId,hour:u32) {
        let Some(company)=self.company_work.as_mut() else {return;};
        if let CatchAccounting::Additional=company.stocks.water_kept(StockClaim::Catch {person,leader,water,episode,hour}) {
            self.barrier.claims=self.barrier.claims.checked_add(1).expect("claim count fits");
        }
    }
    fn admit_stock(&mut self,person:PlayerId,admission:StockAdmission)->bool {
        match admission {
            StockAdmission::Granted=>true,
            StockAdmission::Refused=>{self.refuse_place_claim(person);false},
            StockAdmission::Unplanned=>{
                self.barrier.claims=self.barrier.claims.checked_add(1).expect("claim count fits");
                self.barrier.claim_refusals=self.barrier.claim_refusals.checked_add(1).expect("claim refusal count fits");
                self.refuse_place_claim(person);false
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scarce_encounters_allocate_by_place_and_ignore_submission_order() {
        let request=|person,place,count|StockRequest {claim:StockClaim::Encounters {person,place},count};
        let mut companies=vec![
            (PlayerId(0),StockSubmission {requests:vec![request(PlayerId(0),LocationId(0),2),request(PlayerId(0),LocationId(1),1)],waters:Vec::new(),..Default::default()}),
            (PlayerId(1),StockSubmission {requests:vec![request(PlayerId(1),LocationId(0),2),request(PlayerId(1),LocationId(1),1)],waters:Vec::new(),..Default::default()}),
        ];
        let capacity=|resource|match resource {StockResource::Encounters(place)=>(place,if place==LocationId(0) {3}else {1}),StockResource::Water(_)=>panic!("this fixture claims encounters")};
        for seed in 0..8 {
            let first=settle_stock_claims(seed,SimTime(60),companies.clone(),capacity);
            companies.reverse();
            let reversed=settle_stock_claims(seed,SimTime(60),companies.clone(),capacity);
            assert_eq!(first.allocations,reversed.allocations);
            assert_eq!((first.claims,first.refused),(6,2));
            for place in [LocationId(0),LocationId(1)] {
                let winner=[PlayerId(0),PlayerId(1)].into_iter().min_by_key(|person|place_claim_order(seed,SimTime(60),place,*person)).unwrap();
                let granted:Vec<_>=first.allocations.iter().flat_map(|(company,allocation)|allocation.grants.iter().filter(move |grant|grant.request.claim.resource()==StockResource::Encounters(place)).map(move |grant|(*company,grant.granted))).collect();
                assert_eq!(granted.iter().map(|(_,count)|u32::from(*count)).sum::<u32>(),if place==LocationId(0) {3}else {1});
                assert_eq!(granted.iter().find(|(company,_)|*company==winner).unwrap().1,if place==LocationId(0) {2}else {1});
            }
        }
    }

    #[test]
    fn a_missed_water_touch_cannot_take_another_companys_reserved_catch() {
        let (water,place)=(WaterId(0),LocationId(3));
        let request=StockRequest {claim:StockClaim::Catch {person:PlayerId(1),leader:PlayerId(1),water,episode:EpisodeId(1),hour:1},count:1};
        let companies=vec![
            (PlayerId(0),StockSubmission {requests:Vec::new(),waters:vec![water],..Default::default()}),
            (PlayerId(1),StockSubmission {requests:vec![request.clone()],waters:vec![water],..Default::default()}),
        ];
        let mut settlement=settle_stock_claims(7,SimTime(120),companies,|_|(place,1));
        assert_eq!((settlement.claims,settlement.refused),(1,0));
        let mut missed=StockClaims::Allocated(settlement.allocations.remove(&PlayerId(0)).unwrap());
        assert!(matches!(missed.water_admission(StockClaim::Catch {person:PlayerId(0),leader:PlayerId(0),water,episode:EpisodeId(0),hour:0}),StockAdmission::Unplanned));
        let mut holder=StockClaims::Allocated(settlement.allocations.remove(&PlayerId(1)).unwrap());
        assert!(matches!(holder.water_admission(StockClaim::Catch {person:PlayerId(1),leader:PlayerId(1),water,episode:EpisodeId(1),hour:0}),StockAdmission::Unplanned));
        assert!(matches!(holder.water_admission(request.claim),StockAdmission::Granted));
        assert!(matches!(holder.water_admission(request.claim),StockAdmission::Unplanned));
    }

    #[test]
    fn a_companys_isolated_water_does_not_authorize_a_new_fallback_water() {
        let water=WaterId(0);
        let companies=vec![(PlayerId(0),StockSubmission {requests:Vec::new(),waters:vec![water],..Default::default()})];
        let mut settlement=settle_stock_claims(7,SimTime(60),companies,|_|(LocationId(0),1));
        let mut claims=StockClaims::Allocated(settlement.allocations.remove(&PlayerId(0)).unwrap());
        assert!(matches!(claims.water_admission(StockClaim::Catch {person:PlayerId(0),leader:PlayerId(0),water,episode:EpisodeId(0),hour:0}),StockAdmission::Granted));
        assert!(matches!(claims.water_admission(StockClaim::Catch {person:PlayerId(0),leader:PlayerId(0),water:WaterId(1),episode:EpisodeId(0),hour:0}),StockAdmission::Unplanned));
    }
}

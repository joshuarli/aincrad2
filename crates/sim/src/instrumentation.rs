//! Passive counts of gates actually evaluated, independent of controllers and run length.
pub const SCHEMA_VERSION:u32=1;
use a2_base::ids::BossId;
use a2_protocol::Failure;
use serde::{Deserialize,Serialize};
use std::cell::{Cell,RefCell};

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
pub enum Stage {BossDesired,BossCallCandidate,BossCalled,BossSignupCandidate,BossSignup,BossQualification,BossArrival,BossMuster,BossRoom,BossAttempt,BossWin,BossCallerPresent,MakingPractitioner,MakingRecipe,MakingMaterials,MakingStation,MakingOutput,MakingCollected,AscentCandidate,AscentDeparture,AscentArrival,HousingCandidate,HousingOffer,HousingTaken,TreatmentNeeded,TreatmentCandidate,TreatmentBegun,TreatmentCompleted,TreatmentLost,CommitmentCandidate,CommitmentProposed,CommitmentAccepted,CommitmentDue,CommitmentOutcome,MethodScore,MethodBinding,OfferCandidate,PartyCandidate,ResolverAct,ResolverAction,ResolverCompletion,BossFightReady,MakingChoice,HousingChoice,TreatmentChoice,LifeChoice,MakingStockRoom,MakingStationCandidate,TreatmentQuality,TreatmentAvailable,OfferPrerequisite,OfferConsideration,OfferPartners,OfferResources,OfferCooldown,CommitmentAttendance,MethodRank,MethodRetention,MakingExperiment,MadeSold,MadeEquipped,MadeTransferred,ItemsSold,ItemsUsed,StepBinding}
impl Stage {
    pub const ALL:[Self;65]=[Self::BossDesired,Self::BossCallCandidate,Self::BossCalled,Self::BossSignupCandidate,Self::BossSignup,Self::BossQualification,Self::BossArrival,Self::BossMuster,Self::BossRoom,Self::BossAttempt,Self::BossWin,Self::BossCallerPresent,Self::MakingPractitioner,Self::MakingRecipe,Self::MakingMaterials,Self::MakingStation,Self::MakingOutput,Self::MakingCollected,Self::AscentCandidate,Self::AscentDeparture,Self::AscentArrival,Self::HousingCandidate,Self::HousingOffer,Self::HousingTaken,Self::TreatmentNeeded,Self::TreatmentCandidate,Self::TreatmentBegun,Self::TreatmentCompleted,Self::TreatmentLost,Self::CommitmentCandidate,Self::CommitmentProposed,Self::CommitmentAccepted,Self::CommitmentDue,Self::CommitmentOutcome,Self::MethodScore,Self::MethodBinding,Self::OfferCandidate,Self::PartyCandidate,Self::ResolverAct,Self::ResolverAction,Self::ResolverCompletion,Self::BossFightReady,Self::MakingChoice,Self::HousingChoice,Self::TreatmentChoice,Self::LifeChoice,Self::MakingStockRoom,Self::MakingStationCandidate,Self::TreatmentQuality,Self::TreatmentAvailable,Self::OfferPrerequisite,Self::OfferConsideration,Self::OfferPartners,Self::OfferResources,Self::OfferCooldown,Self::CommitmentAttendance,Self::MethodRank,Self::MethodRetention,Self::MakingExperiment,Self::MadeSold,Self::MadeEquipped,Self::MadeTransferred,Self::ItemsSold,Self::ItemsUsed,Self::StepBinding];
    pub const fn name(self)->&'static str {match self {Self::BossDesired=>"boss-desired",Self::BossCallCandidate=>"boss-call-candidate",Self::BossCalled=>"boss-called",Self::BossSignupCandidate=>"boss-signup-candidate",Self::BossSignup=>"boss-signup",Self::BossQualification=>"boss-qualification",Self::BossArrival=>"boss-arrival",Self::BossMuster=>"boss-muster",Self::BossRoom=>"boss-room",Self::BossAttempt=>"boss-attempt",Self::BossWin=>"boss-win",Self::BossCallerPresent=>"boss-caller-present",Self::MakingPractitioner=>"making-practitioner",Self::MakingRecipe=>"making-recipe",Self::MakingMaterials=>"making-materials",Self::MakingStation=>"making-station",Self::MakingOutput=>"making-output",Self::MakingCollected=>"making-collected",Self::AscentCandidate=>"ascent-candidate",Self::AscentDeparture=>"ascent-departure",Self::AscentArrival=>"ascent-arrival",Self::HousingCandidate=>"housing-candidate",Self::HousingOffer=>"housing-offer",Self::HousingTaken=>"housing-taken",Self::TreatmentNeeded=>"treatment-needed",Self::TreatmentCandidate=>"treatment-candidate",Self::TreatmentBegun=>"treatment-begun",Self::TreatmentCompleted=>"treatment-completed",Self::TreatmentLost=>"treatment-lost",Self::CommitmentCandidate=>"commitment-candidate",Self::CommitmentProposed=>"commitment-proposed",Self::CommitmentAccepted=>"commitment-accepted",Self::CommitmentDue=>"commitment-due",Self::CommitmentOutcome=>"commitment-outcome",Self::MethodScore=>"method-score",Self::MethodBinding=>"method-binding",Self::OfferCandidate=>"offer-candidate",Self::PartyCandidate=>"party-candidate",Self::ResolverAct=>"resolver-act",Self::ResolverAction=>"resolver-action",Self::ResolverCompletion=>"resolver-completion",Self::BossFightReady=>"boss-fight-ready",Self::MakingChoice=>"making-choice",Self::HousingChoice=>"housing-choice",Self::TreatmentChoice=>"treatment-choice",Self::LifeChoice=>"life-choice",Self::MakingStockRoom=>"making-stock-room",Self::MakingStationCandidate=>"making-station-candidate",Self::TreatmentQuality=>"treatment-quality",Self::TreatmentAvailable=>"treatment-available",Self::OfferPrerequisite=>"offer-prerequisite",Self::OfferConsideration=>"offer-consideration",Self::OfferPartners=>"offer-partners",Self::OfferResources=>"offer-resources",Self::OfferCooldown=>"offer-cooldown",Self::CommitmentAttendance=>"commitment-attendance",Self::MethodRank=>"method-rank",Self::MethodRetention=>"method-retention",Self::MakingExperiment=>"making-experiment",Self::MadeSold=>"made-sold",Self::MadeEquipped=>"made-equipped",Self::MadeTransferred=>"made-transferred",Self::ItemsSold=>"items-sold",Self::ItemsUsed=>"items-used",Self::StepBinding=>"step-binding"}}
    pub const fn unit(self)->&'static str {match self {
        Self::BossDesired=>"goal adoptions",Self::BossCalled|Self::BossCallerPresent|Self::BossMuster=>"calls",
        Self::BossSignup=>"signup requests",Self::BossArrival=>"attendance duties",Self::BossRoom=>"raid arrivals",
        Self::BossAttempt|Self::BossWin=>"resolved fights",Self::AscentDeparture=>"group departures",Self::AscentArrival=>"people arriving",
        Self::MakingOutput=>"completed work",Self::MakingCollected=>"batch collections",Self::HousingTaken=>"rental actions",
        Self::TreatmentBegun|Self::TreatmentCompleted=>"treatment actions",Self::TreatmentLost=>"medical losses",Self::CommitmentOutcome=>"terminal duties",
        Self::MadeSold|Self::MadeEquipped|Self::MadeTransferred=>"item transactions",Self::ItemsSold|Self::ItemsUsed=>"item units",
        _=>"evaluations",
    }}
}

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
pub enum Reason {TargetUnavailable,NotAtLocation,NotAllowedHere,UnknownRoute,InsufficientCol,MissingItems,MissingSkill,WeaponBroken,PartyFull,BossEngaged,LieNotAllowed,InvalidParams,NoRoom,BossFallen,RouteBarred,UnderLevel,AnotherFloor,BusyPromise,Hurt,Late,CallerAbsent,Busy,AlreadyGrouped,TooFewSigned,TooFewPresent,Fled,WipedOut,UnknownRecipe,MissingFuel,MissingKeys,StationUnavailable,NoBuyer,Utility,Protected,ActBudget,Follower,UnknownRoom,UnknownMeeting,UnknownOrganizer,Distrusted,Duplicate,NoCare,InsufficientQuality,NoNeed,Reserve,WorseHome,NoVacancy,Withdrawn,Dead,Void,Risk,Refused,StockLimit,BatchLimit,BindingUnavailable,NoReadableBook,NoPendingMeeting,NoEligiblePartner,NoKnownSupplier,NoUsefulFact,NoEligibleSupplier,NoEligibleDestination,NoFeasibleRecipe,NoEligibleMethod,NoEligibleQuest,NoEligibleTarget}
impl Reason {
    pub const ALL:[Self;66]=[Self::TargetUnavailable,Self::NotAtLocation,Self::NotAllowedHere,Self::UnknownRoute,Self::InsufficientCol,Self::MissingItems,Self::MissingSkill,Self::WeaponBroken,Self::PartyFull,Self::BossEngaged,Self::LieNotAllowed,Self::InvalidParams,Self::NoRoom,Self::BossFallen,Self::RouteBarred,Self::UnderLevel,Self::AnotherFloor,Self::BusyPromise,Self::Hurt,Self::Late,Self::CallerAbsent,Self::Busy,Self::AlreadyGrouped,Self::TooFewSigned,Self::TooFewPresent,Self::Fled,Self::WipedOut,Self::UnknownRecipe,Self::MissingFuel,Self::MissingKeys,Self::StationUnavailable,Self::NoBuyer,Self::Utility,Self::Protected,Self::ActBudget,Self::Follower,Self::UnknownRoom,Self::UnknownMeeting,Self::UnknownOrganizer,Self::Distrusted,Self::Duplicate,Self::NoCare,Self::InsufficientQuality,Self::NoNeed,Self::Reserve,Self::WorseHome,Self::NoVacancy,Self::Withdrawn,Self::Dead,Self::Void,Self::Risk,Self::Refused,Self::StockLimit,Self::BatchLimit,Self::BindingUnavailable,Self::NoReadableBook,Self::NoPendingMeeting,Self::NoEligiblePartner,Self::NoKnownSupplier,Self::NoUsefulFact,Self::NoEligibleSupplier,Self::NoEligibleDestination,Self::NoFeasibleRecipe,Self::NoEligibleMethod,Self::NoEligibleQuest,Self::NoEligibleTarget];
    pub const fn name(self)->&'static str {match self {Self::TargetUnavailable=>"target-unavailable",Self::NotAtLocation=>"not-at-location",Self::NotAllowedHere=>"not-allowed-here",Self::UnknownRoute=>"unknown-route",Self::InsufficientCol=>"insufficient-col",Self::MissingItems=>"missing-items",Self::MissingSkill=>"missing-skill",Self::WeaponBroken=>"weapon-broken",Self::PartyFull=>"party-full",Self::BossEngaged=>"boss-engaged",Self::LieNotAllowed=>"lie-not-allowed",Self::InvalidParams=>"invalid-params",Self::NoRoom=>"no-room",Self::BossFallen=>"boss-fallen",Self::RouteBarred=>"route-barred",Self::UnderLevel=>"under-level",Self::AnotherFloor=>"another-floor",Self::BusyPromise=>"busy-promise",Self::Hurt=>"hurt",Self::Late=>"late",Self::CallerAbsent=>"caller-absent",Self::Busy=>"busy",Self::AlreadyGrouped=>"already-grouped",Self::TooFewSigned=>"too-few-signed",Self::TooFewPresent=>"too-few-present",Self::Fled=>"fled",Self::WipedOut=>"wiped-out",Self::UnknownRecipe=>"unknown-recipe",Self::MissingFuel=>"missing-fuel",Self::MissingKeys=>"missing-keys",Self::StationUnavailable=>"station-unavailable",Self::NoBuyer=>"no-buyer",Self::Utility=>"utility",Self::Protected=>"protected",Self::ActBudget=>"act-budget",Self::Follower=>"follower",Self::UnknownRoom=>"unknown-room",Self::UnknownMeeting=>"unknown-meeting",Self::UnknownOrganizer=>"unknown-organizer",Self::Distrusted=>"distrusted",Self::Duplicate=>"duplicate",Self::NoCare=>"no-care",Self::InsufficientQuality=>"insufficient-quality",Self::NoNeed=>"no-need",Self::Reserve=>"reserve",Self::WorseHome=>"worse-home",Self::NoVacancy=>"no-vacancy",Self::Withdrawn=>"withdrawn",Self::Dead=>"dead",Self::Void=>"void",Self::Risk=>"risk",Self::Refused=>"refused",Self::StockLimit=>"stock-limit",Self::BatchLimit=>"batch-limit",Self::BindingUnavailable=>"binding-unavailable",Self::NoReadableBook=>"no-readable-book",Self::NoPendingMeeting=>"no-pending-meeting",Self::NoEligiblePartner=>"no-eligible-partner",Self::NoKnownSupplier=>"no-known-supplier",Self::NoUsefulFact=>"no-useful-fact",Self::NoEligibleSupplier=>"no-eligible-supplier",Self::NoEligibleDestination=>"no-eligible-destination",Self::NoFeasibleRecipe=>"no-feasible-recipe",Self::NoEligibleMethod=>"no-eligible-method",Self::NoEligibleQuest=>"no-eligible-quest",Self::NoEligibleTarget=>"no-eligible-target"}}
}

impl From<&Failure> for Reason {
    fn from(failure:&Failure)->Self {match failure {Failure::TargetUnavailable=>Self::TargetUnavailable,Failure::NotAtLocation=>Self::NotAtLocation,Failure::NotAllowedHere=>Self::NotAllowedHere,Failure::UnknownRoute=>Self::UnknownRoute,Failure::InsufficientCol=>Self::InsufficientCol,Failure::MissingItems=>Self::MissingItems,Failure::MissingSkill=>Self::MissingSkill,Failure::WeaponBroken=>Self::WeaponBroken,Failure::PartyFull=>Self::PartyFull,Failure::BossEngaged=>Self::BossEngaged,Failure::LieNotAllowed=>Self::LieNotAllowed,Failure::InvalidParams=>Self::InvalidParams,Failure::NoRoom=>Self::NoRoom,Failure::BossFallen=>Self::BossFallen,Failure::RouteBarred=>Self::RouteBarred}}
}
/// A gate invocation either passes or has one immediate refusal. The denominator is
/// evaluations of this gate, not people or calls observed somewhere else.
#[derive(Clone,PartialEq,Eq,Debug,Default)]
pub struct GateCounts {pub attempts:u64,pub passed:u64,pub reasons:Vec<(Reason,u64)>}
impl GateCounts {pub fn refused(&self,reason:Reason)->u64 {self.reasons.iter().find(|(held,_)|*held==reason).map_or(0,|(_,count)|*count)}}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
pub(crate) struct GateKey {stage:Stage,reason:Option<Reason>}
const REASON_WIDTH:usize=Reason::ALL.len()+1;
const KEY_COUNT:usize=Stage::ALL.len()*REASON_WIDTH;
impl GateKey {#[inline] fn index(self)->usize {(self.stage as usize)*REASON_WIDTH+self.reason.map_or(0,|reason|reason as usize+1)}}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub(crate) struct Rows {entries:Vec<(GateKey,u64)>}
impl Rows {
    fn add(&mut self,key:GateKey,count:u64) {match self.entries.binary_search_by_key(&key,|(held,_)|*held) {
        Ok(at)=>self.entries[at].1=self.entries[at].1.checked_add(count).expect("gate count overflow"),
        Err(at)=>self.entries.insert(at,(key,count)),
    }}
    fn count(&self,stage:Stage)->GateCounts {
        let mut result=GateCounts::default();
        for (key,count) in self.entries.iter().filter(|(key,_)|key.stage==stage) {
            result.attempts=result.attempts.checked_add(*count).expect("gate denominator overflow");
            if let Some(reason)=key.reason {result.reasons.push((reason,*count));}else{result.passed=*count;}
        }
        result
    }
    fn valid(&self)->bool {self.entries.windows(2).all(|pair|pair[0].0<pair[1].0)&&self.entries.iter().all(|(_,count)|*count>0)}
    fn backing(&self)->u64 {crate::memory::vec_backing(&self.entries)}
}
/// Dense global enum counts and one sparse table per authored boss. Storage is
/// bounded by enum sizes and the pack's boss count, independently of run duration.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Tallies {all:Vec<u64>,pub(crate) bosses:Vec<Rows>}
impl Tallies {
    pub(crate) fn new(bosses:usize)->Self {Self {all:vec![0;KEY_COUNT],bosses:vec![Rows::default();bosses]}}
    pub fn count(&self,stage:Stage)->GateCounts {
        let start=(stage as usize)*REASON_WIDTH;let cells=&self.all[start..start+REASON_WIDTH];
        let mut result=GateCounts {attempts:cells[0],passed:cells[0],reasons:Vec::new()};
        for (reason,count) in Reason::ALL.iter().zip(&cells[1..]) {if *count>0 {result.attempts=result.attempts.checked_add(*count).expect("gate denominator overflow");result.reasons.push((*reason,*count));}}
        result
    }
    pub fn boss(&self,boss:BossId,stage:Stage)->GateCounts {self.bosses[boss.index()].count(stage)}
    pub fn state_bytes(&self)->u64 {u64::try_from(std::mem::size_of::<Self>()).expect("size fits")+self.backing()}
    pub(crate) fn backing(&self)->u64 {crate::memory::vec_backing(&self.all)+crate::memory::vec_backing(&self.bosses)+self.bosses.iter().map(Rows::backing).sum::<u64>()}
    #[inline]
    pub(crate) fn note(&mut self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>) {
        self.note_amount(stage,boss,result,1);
    }
    #[inline]
    pub(crate) fn note_amount(&mut self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>,count:u64) {
        if count==0 {return;}
        let key=GateKey {stage,reason:result.err()};let held=&mut self.all[key.index()];*held=held.checked_add(count).expect("gate count overflow");
        if let Some(boss)=boss {self.bosses[boss.index()].add(key,count);}
    }
    pub(crate) fn merge(&mut self,local:&mut DecisionTallies) {
        let touched=local.touched.get_mut();
        for &key in touched.inline.iter().chain(touched.overflow.iter()) {
            let held=&mut self.all[key.index()];*held=held.checked_add(u64::from(local.all[key.index()].replace(0))).expect("gate count overflow");
        }
        touched.inline.clear();touched.overflow.clear();
        let bosses=local.bosses.get_mut();for &((boss,key),count) in bosses.iter() {self.bosses[boss.index()].add(key,count);}bosses.clear();
    }
    pub(crate) fn validate(&self,bosses:usize)->Result<(),String> {
        if self.bosses.len()!=bosses||self.all.len()!=KEY_COUNT||self.bosses.iter().any(|rows|!rows.valid()) {return Err("gate tally table violated".into());}
        for stage in Stage::ALL {if self.bosses.iter().map(|rows|rows.count(stage).attempts).sum::<u64>()>self.count(stage).attempts {return Err("boss gate counts exceed total".into());}}
        Ok(())
    }
}
/// Working values from one native deliberation; no observation or protocol carries
/// them. Dense enum indexing avoids searching on every repeated predicate.
pub(crate) struct DecisionTallies {all:[Cell<u32>;KEY_COUNT],touched:RefCell<Touched>,bosses:RefCell<Vec<((BossId,GateKey),u64)>>}
/// Reusable allocation for native working counts. Empty capacity has no causal
/// meaning, so snapshots omit it and clones start without it. Retaining it avoids
/// initializing the dense enum array and allocating boss rows for every decision.
/// The mutex preserves shared-world inspection; native decisions have exclusive
/// access and take/return the allocation without acquiring a lock.
#[derive(Default)]
pub(crate) struct DecisionScratch {held:std::sync::Mutex<Option<Box<DecisionTallies>>>}
impl Clone for DecisionScratch {fn clone(&self)->Self {Self::default()}}
impl PartialEq for DecisionScratch {fn eq(&self,_other:&Self)->bool {true}}
impl Eq for DecisionScratch {}
impl std::fmt::Debug for DecisionScratch {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {f.write_str("DecisionScratch")}}
impl DecisionScratch {
    pub(crate) fn take(&mut self)->Box<DecisionTallies> {self.held.get_mut().expect("decision scratch poisoned").take().unwrap_or_else(||Box::new(DecisionTallies::default()))}
    pub(crate) fn put(&mut self,mut local:Box<DecisionTallies>) {let held=self.held.get_mut().expect("decision scratch poisoned");assert!(held.is_none(),"decision scratch already held");assert!(local.touched.get_mut().inline.is_empty()&&local.touched.get_mut().overflow.is_empty()&&local.bosses.get_mut().is_empty(),"decision counts must be drained");*held=Some(local);}
    pub(crate) fn backing(&self)->u64 {self.held.lock().expect("decision scratch poisoned").as_ref().map_or(0,|local|u64::try_from(std::mem::size_of::<DecisionTallies>()).expect("size fits")+crate::memory::vec_backing(&local.touched.borrow().overflow)+crate::memory::vec_backing(&local.bosses.borrow()))}
}
/// Common deliberations keep their touched keys inline; larger ones spill without a
/// capacity limit or discarded counts. This is storage layout, not a simulation rule.
#[derive(Default)]
struct Touched {inline:a2_base::FixedVec<GateKey,32>,overflow:Vec<GateKey>}
impl Touched {fn push(&mut self,key:GateKey) {if let Err(key)=self.inline.try_push(key) {self.overflow.push(key);}}}
impl Default for DecisionTallies {#[inline] fn default()->Self {Self {all:[const {Cell::new(0)};KEY_COUNT],touched:RefCell::new(Touched::default()),bosses:RefCell::new(Vec::new())}}}
impl DecisionTallies {
    #[inline]
    pub(crate) fn note(&self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>) {self.note_amount(stage,boss,result,1);}
    #[inline]
    pub(crate) fn note_amount(&self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>,amount:u32) {
        if amount==0 {return;}
        let key=GateKey {stage,reason:result.err()};let held=&self.all[key.index()];let count=held.get();
        if count==0 {self.touch(key);}held.set(count.checked_add(amount).expect("decision gate count overflow"));
        if let Some(boss)=boss {self.boss_note(boss,key,u64::from(amount));}
    }
    fn touch(&self,key:GateKey) {self.touched.borrow_mut().push(key);}
    fn boss_note(&self,boss:BossId,key:GateKey,amount:u64) {
        let key=(boss,key);let mut entries=self.bosses.borrow_mut();
        if let Some((_,count))=entries.iter_mut().find(|(held,_)|*held==key) {*count=count.checked_add(amount).expect("decision boss count overflow");}else{entries.push((key,amount));}
    }
}

pub(crate) fn action_gate(world:&crate::World,id:a2_base::ids::PlayerId,action:&a2_protocol::Action)->Option<(Stage,Option<BossId>)> {
    use a2_protocol::Action;
    let player=world.players.get(id.index())?;
    match action {
        Action::Travel {to} if world.content.locations.get(to.index()).is_some_and(|_|world.content.runtime.floor_of(*to)>world.content.runtime.floor_of(player.body.location))=>Some((Stage::AscentDeparture,None)),
        Action::Make {..}=>Some((Stage::MakingStation,None)),
        Action::Treat {..}=>Some((Stage::TreatmentBegun,None)),
        Action::FightBoss=>Some((Stage::BossFightReady,world.content.bosses.iter().find(|boss|boss.location==player.body.location).map(|boss|boss.id))),
        _=>None,
    }
}
pub(crate) fn act_gate(act:&a2_protocol::Act)->Option<(Stage,Option<BossId>)> {
    use a2_protocol::{Act,Proposal};
    match act {
        Act::AnnounceRaid {boss,..}=>Some((Stage::BossCalled,Some(*boss))),
        Act::Propose {proposal:Proposal::RaidSignup {boss},..}=>Some((Stage::BossSignup,Some(*boss))),
        Act::Propose {..}=>Some((Stage::CommitmentProposed,None)),
        Act::Rent {..}=>Some((Stage::HousingTaken,None)),
        Act::Collect {..}=>Some((Stage::MakingCollected,None)),
        _=>None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::BossId;
    #[test]
    fn boss_gate_counts_have_exact_units_and_keep_each_boss_separate() {
        let mut tallies=Tallies::new(2);
        tallies.note(Stage::BossMuster,Some(BossId(0)),Err(Reason::TooFewPresent));
        tallies.note(Stage::BossMuster,Some(BossId(1)),Ok(()));
        let all=tallies.count(Stage::BossMuster);
        assert_eq!((all.attempts,all.passed,all.refused(Reason::TooFewPresent)),(2,1,1));
        assert_eq!(tallies.boss(BossId(0),Stage::BossMuster).passed,0);
        assert_eq!(tallies.boss(BossId(1),Stage::BossMuster).passed,1);
    }
    #[test]
    fn decision_collection_is_transient_and_merge_preserves_gate_totals() {
        let mut local=DecisionTallies::default();
        local.note(Stage::HousingCandidate,None,Err(Reason::InsufficientCol));
        local.note(Stage::HousingCandidate,None,Ok(()));
        let mut tallies=Tallies::new(0);tallies.merge(&mut local);tallies.merge(&mut local);
        assert_eq!((tallies.count(Stage::HousingCandidate).attempts,tallies.count(Stage::HousingCandidate).passed),(2,1));
        tallies.validate(0).unwrap();
    }
    #[test]
    fn recycled_collection_clears_counts_and_clones_keep_no_working_values() {
        let mut scratch=DecisionScratch::default();let mut local=scratch.take();
        local.note(Stage::BossMuster,Some(BossId(0)),Err(Reason::TooFewPresent));
        let mut tallies=Tallies::new(1);tallies.merge(&mut local);scratch.put(local);
        assert!(scratch.backing()>0);assert_eq!(scratch.clone().backing(),0);
        let mut local=scratch.take();local.note(Stage::BossMuster,Some(BossId(0)),Ok(()));
        tallies.merge(&mut local);scratch.put(local);
        assert_eq!((tallies.count(Stage::BossMuster).attempts,tallies.count(Stage::BossMuster).passed),(2,1));
        assert_eq!(tallies.boss(BossId(0),Stage::BossMuster).refused(Reason::TooFewPresent),1);
    }
    #[test]
    fn external_rejections_and_snapshot_restore_keep_the_same_tallies() {
        use a2_base::ids::{PlayerId,LocationId};use a2_protocol::{Action,Turn,Failure};
        let content=crate::tests::fixture();let battle=a2_battle::BattlePack::default();let mut world=crate::World::new(&content,&battle,7);world.queue.clear();world.players[0].controller=crate::Controller::External(0);
        let report=world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1000)}});
        assert_eq!(report.action_failure,Some(Failure::UnknownRoute));assert_eq!(world.tallies.count(Stage::ResolverAction).refused(Reason::UnknownRoute),1);
        let restored=crate::World::restore(&content,&battle,&world.snapshot()).unwrap();assert_eq!(restored.tallies,world.tallies);assert_eq!(restored.hash(),world.hash());assert_eq!(crate::world::SAVE_FORMAT,36);
    }
    #[test]
    fn unknown_boss_input_records_rejection_without_boss_attribution() {
        use a2_base::{SimTime,ids::{PlayerId,LocationId}};use a2_protocol::{Action,Act,Proposal,Turn,Window};
        let content=crate::tests::fixture();let mut world=crate::World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let report=world.apply(PlayerId(0),Turn {acts:vec![Act::AnnounceRaid {boss:BossId(500),at:LocationId(0),window:Window {start:SimTime(10),end:SimTime(20)}},Act::Propose {to:PlayerId(1),proposal:Proposal::RaidSignup {boss:BossId(500)},via:None}],action:Action::Wait {minutes:1}});
        assert_eq!(report.act_failures,vec![(0,Failure::InvalidParams),(1,Failure::TargetUnavailable)]);
        assert_eq!(world.tallies.count(Stage::BossSignup).refused(Reason::TargetUnavailable),1);assert_eq!(world.tallies.count(Stage::ResolverAct).attempts,2);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn tracing_native_decisions_preserves_both_behavior_and_gate_counts() {
        use a2_base::{SimTime,ids::PlayerId};
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=16u16.max(u16::try_from(content.cast_present().count()).unwrap());content.resolve_runtime().unwrap();
        let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
        let mut plain=crate::World::new(&content,&battle,1);let mut traced=plain.clone();traced.trace_player=Some(PlayerId(0));
        plain.run_until(SimTime(360));traced.run_until(SimTime(360));
        assert_eq!(plain.tallies,traced.tallies);assert_eq!(plain.hash(),traced.hash());assert!(!traced.traces.is_empty());
        println!("tally_inline_bytes={} tally_state_bytes={} tally_snapshot_bytes={} scratch_inline_bytes={} collector_inline_bytes={} scratch_backing_bytes={} instrumentation_state_bytes={} world_state_bytes={}",std::mem::size_of::<Tallies>(),plain.tallies.state_bytes(),postcard::to_allocvec(&plain.tallies).unwrap().len(),std::mem::size_of::<DecisionScratch>(),std::mem::size_of::<DecisionTallies>(),plain.decision_scratch.backing(),plain.instrumentation_state_bytes(),crate::memory::state_allocation_bound(&plain));
        plain.validate_invariants().unwrap();traced.validate_invariants().unwrap();
    }

    #[test]
    fn disposition_counts_are_transactions_and_do_not_invent_fungible_made_origin() {
        use a2_base::ids::{PlayerId,ItemKindId,VendorId};use a2_protocol::{Action,Act,Turn};
        let content=crate::tests::fixture();let mut world=crate::World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let made=world.create_item(ItemKindId(0),PlayerId(0), crate::ledger::Source::Birth);world.items[made.index()].maker=Some(PlayerId(0));
        let report=world.apply(PlayerId(0),Turn {acts:vec![Act::Sell {vendor:VendorId(0),item:ItemKindId(0),qty:1}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty());assert_eq!(world.tallies.count(Stage::MadeSold).passed,1);assert_eq!(world.tallies.count(Stage::ItemsSold).passed,1);
        let second=world.create_item(ItemKindId(0),PlayerId(1), crate::ledger::Source::Birth);world.items[second.index()].maker=Some(PlayerId(1));
        world.transfer_item(second,crate::ItemOwner::Player(PlayerId(0)));world.transfer_item(second,crate::ItemOwner::Player(PlayerId(1)));
        assert_eq!(world.tallies.count(Stage::MadeTransferred).passed,2,"two transactions, one item");
        world.validate_invariants().unwrap();
    }

}

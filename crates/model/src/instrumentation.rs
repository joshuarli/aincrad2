//! Passive counts of gates actually evaluated, independent of controllers and run length.
pub const SCHEMA_VERSION:u32=1;
use a2_base::ids::BossId;
use a2_protocol::Failure;
use serde::{Deserialize,Serialize};
use std::cell::{Cell,RefCell};

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
pub enum Stage {BossDesired,BossCallCandidate,BossCalled,BossSignupCandidate,BossSignup,BossQualification,BossArrival,BossMuster,BossRoom,BossAttempt,BossWin,BossCallerPresent,MakingPractitioner,MakingRecipe,MakingMaterials,MakingStation,MakingOutput,MakingCollected,AscentCandidate,AscentDeparture,AscentArrival,HousingCandidate,HousingOffer,HousingTaken,TreatmentNeeded,TreatmentCandidate,TreatmentBegun,TreatmentCompleted,TreatmentLost,CommitmentCandidate,CommitmentProposed,CommitmentAccepted,CommitmentDue,CommitmentOutcome,MethodScore,MethodBinding,OfferCandidate,PartyCandidate,ResolverAct,ResolverAction,ResolverCompletion,BossFightReady,MakingChoice,HousingChoice,TreatmentChoice,LifeChoice,MakingStockRoom,MakingStationCandidate,TreatmentQuality,TreatmentAvailable,OfferPrerequisite,OfferConsideration,OfferPartners,OfferResources,OfferCooldown,CommitmentAttendance,MethodRank,MethodRetention,MakingExperiment,MadeSold,MadeEquipped,MadeTransferred,ItemsSold,ItemsUsed,StepBinding,MusterBriefing,GuildOrderCarried,QuartermasterIssue,PromiseBroken,NoShowFitness,RosterUnsigned,RosterUnsignedPresent,RosterCouldForm,RosterWeighed}
impl Stage {
    pub const ALL:[Self;74]=[Self::BossDesired,Self::BossCallCandidate,Self::BossCalled,Self::BossSignupCandidate,Self::BossSignup,Self::BossQualification,Self::BossArrival,Self::BossMuster,Self::BossRoom,Self::BossAttempt,Self::BossWin,Self::BossCallerPresent,Self::MakingPractitioner,Self::MakingRecipe,Self::MakingMaterials,Self::MakingStation,Self::MakingOutput,Self::MakingCollected,Self::AscentCandidate,Self::AscentDeparture,Self::AscentArrival,Self::HousingCandidate,Self::HousingOffer,Self::HousingTaken,Self::TreatmentNeeded,Self::TreatmentCandidate,Self::TreatmentBegun,Self::TreatmentCompleted,Self::TreatmentLost,Self::CommitmentCandidate,Self::CommitmentProposed,Self::CommitmentAccepted,Self::CommitmentDue,Self::CommitmentOutcome,Self::MethodScore,Self::MethodBinding,Self::OfferCandidate,Self::PartyCandidate,Self::ResolverAct,Self::ResolverAction,Self::ResolverCompletion,Self::BossFightReady,Self::MakingChoice,Self::HousingChoice,Self::TreatmentChoice,Self::LifeChoice,Self::MakingStockRoom,Self::MakingStationCandidate,Self::TreatmentQuality,Self::TreatmentAvailable,Self::OfferPrerequisite,Self::OfferConsideration,Self::OfferPartners,Self::OfferResources,Self::OfferCooldown,Self::CommitmentAttendance,Self::MethodRank,Self::MethodRetention,Self::MakingExperiment,Self::MadeSold,Self::MadeEquipped,Self::MadeTransferred,Self::ItemsSold,Self::ItemsUsed,Self::StepBinding,Self::MusterBriefing,Self::GuildOrderCarried,Self::QuartermasterIssue,Self::PromiseBroken,Self::NoShowFitness,Self::RosterUnsigned,Self::RosterUnsignedPresent,Self::RosterCouldForm,Self::RosterWeighed];
    pub const fn name(self)->&'static str {match self {Self::BossDesired=>"boss-desired",Self::BossCallCandidate=>"boss-call-candidate",Self::BossCalled=>"boss-called",Self::BossSignupCandidate=>"boss-signup-candidate",Self::BossSignup=>"boss-signup",Self::BossQualification=>"boss-qualification",Self::BossArrival=>"boss-arrival",Self::BossMuster=>"boss-muster",Self::BossRoom=>"boss-room",Self::BossAttempt=>"boss-attempt",Self::BossWin=>"boss-win",Self::BossCallerPresent=>"boss-caller-present",Self::MakingPractitioner=>"making-practitioner",Self::MakingRecipe=>"making-recipe",Self::MakingMaterials=>"making-materials",Self::MakingStation=>"making-station",Self::MakingOutput=>"making-output",Self::MakingCollected=>"making-collected",Self::AscentCandidate=>"ascent-candidate",Self::AscentDeparture=>"ascent-departure",Self::AscentArrival=>"ascent-arrival",Self::HousingCandidate=>"housing-candidate",Self::HousingOffer=>"housing-offer",Self::HousingTaken=>"housing-taken",Self::TreatmentNeeded=>"treatment-needed",Self::TreatmentCandidate=>"treatment-candidate",Self::TreatmentBegun=>"treatment-begun",Self::TreatmentCompleted=>"treatment-completed",Self::TreatmentLost=>"treatment-lost",Self::CommitmentCandidate=>"commitment-candidate",Self::CommitmentProposed=>"commitment-proposed",Self::CommitmentAccepted=>"commitment-accepted",Self::CommitmentDue=>"commitment-due",Self::CommitmentOutcome=>"commitment-outcome",Self::MethodScore=>"method-score",Self::MethodBinding=>"method-binding",Self::OfferCandidate=>"offer-candidate",Self::PartyCandidate=>"party-candidate",Self::ResolverAct=>"resolver-act",Self::ResolverAction=>"resolver-action",Self::ResolverCompletion=>"resolver-completion",Self::BossFightReady=>"boss-fight-ready",Self::MakingChoice=>"making-choice",Self::HousingChoice=>"housing-choice",Self::TreatmentChoice=>"treatment-choice",Self::LifeChoice=>"life-choice",Self::MakingStockRoom=>"making-stock-room",Self::MakingStationCandidate=>"making-station-candidate",Self::TreatmentQuality=>"treatment-quality",Self::TreatmentAvailable=>"treatment-available",Self::OfferPrerequisite=>"offer-prerequisite",Self::OfferConsideration=>"offer-consideration",Self::OfferPartners=>"offer-partners",Self::OfferResources=>"offer-resources",Self::OfferCooldown=>"offer-cooldown",Self::CommitmentAttendance=>"commitment-attendance",Self::MethodRank=>"method-rank",Self::MethodRetention=>"method-retention",Self::MakingExperiment=>"making-experiment",Self::MadeSold=>"made-sold",Self::MadeEquipped=>"made-equipped",Self::MadeTransferred=>"made-transferred",Self::ItemsSold=>"items-sold",Self::ItemsUsed=>"items-used",Self::StepBinding=>"step-binding",Self::MusterBriefing=>"muster-briefing",Self::GuildOrderCarried=>"guild-order-carried",Self::QuartermasterIssue=>"quartermaster-issue",Self::PromiseBroken=>"promise-broken",Self::NoShowFitness=>"no-show-fitness",Self::RosterUnsigned=>"roster-unsigned",Self::RosterUnsignedPresent=>"roster-unsigned-present",Self::RosterCouldForm=>"roster-could-form",Self::RosterWeighed=>"roster-weighed"}}
    pub const fn unit(self)->&'static str {match self {
        Self::BossDesired=>"goal adoptions",Self::BossCalled|Self::BossCallerPresent|Self::BossMuster=>"calls",
        Self::BossSignup=>"signup requests",Self::BossArrival=>"attendance duties",Self::BossRoom=>"raid arrivals",
        Self::BossAttempt|Self::BossWin=>"resolved fights",Self::AscentDeparture=>"group departures",Self::AscentArrival=>"people arriving",
        Self::MakingOutput=>"completed work",Self::MakingCollected=>"batch collections",Self::HousingTaken=>"rental actions",
        Self::TreatmentBegun|Self::TreatmentCompleted=>"treatment actions",Self::TreatmentLost=>"medical losses",Self::CommitmentOutcome=>"terminal duties",
        Self::MusterBriefing=>"beliefs told",Self::GuildOrderCarried=>"orders carried into fights",Self::QuartermasterIssue=>"supply rounds",Self::PromiseBroken=>"broken duties",Self::NoShowFitness=>"no-shows",Self::RosterUnsigned|Self::RosterUnsignedPresent=>"people",Self::RosterCouldForm=>"failed musters",Self::RosterWeighed=>"weighings",
        Self::MadeSold|Self::MadeEquipped|Self::MadeTransferred=>"item transactions",Self::ItemsSold|Self::ItemsUsed=>"item units",
        _=>"evaluations",
    }}
}

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
pub enum Reason {TargetUnavailable,NotAtLocation,NotAllowedHere,UnknownRoute,InsufficientCol,MissingItems,MissingSkill,WeaponBroken,PartyFull,BossEngaged,LieNotAllowed,InvalidParams,NoRoom,BossFallen,RouteBarred,UnderLevel,AnotherFloor,BusyPromise,Hurt,Late,CallerAbsent,Busy,AlreadyGrouped,TooFewSigned,TooFewPresent,Fled,WipedOut,UnknownRecipe,MissingFuel,MissingKeys,StationUnavailable,NoBuyer,Utility,Protected,ActBudget,Follower,UnknownRoom,UnknownMeeting,UnknownOrganizer,Distrusted,Duplicate,NoCare,InsufficientQuality,NoNeed,Reserve,WorseHome,NoVacancy,Withdrawn,Dead,Void,Risk,Refused,StockLimit,BatchLimit,BindingUnavailable,NoReadableBook,NoPendingMeeting,NoEligiblePartner,NoKnownSupplier,NoUsefulFact,NoEligibleSupplier,NoEligibleDestination,NoFeasibleRecipe,NoEligibleMethod,NoEligibleQuest,NoEligibleTarget,HarmfulFood,NoShow,LeftEarly,NerveWithdrawn}
impl Reason {
    pub const ALL:[Self;70]=[Self::TargetUnavailable,Self::NotAtLocation,Self::NotAllowedHere,Self::UnknownRoute,Self::InsufficientCol,Self::MissingItems,Self::MissingSkill,Self::WeaponBroken,Self::PartyFull,Self::BossEngaged,Self::LieNotAllowed,Self::InvalidParams,Self::NoRoom,Self::BossFallen,Self::RouteBarred,Self::UnderLevel,Self::AnotherFloor,Self::BusyPromise,Self::Hurt,Self::Late,Self::CallerAbsent,Self::Busy,Self::AlreadyGrouped,Self::TooFewSigned,Self::TooFewPresent,Self::Fled,Self::WipedOut,Self::UnknownRecipe,Self::MissingFuel,Self::MissingKeys,Self::StationUnavailable,Self::NoBuyer,Self::Utility,Self::Protected,Self::ActBudget,Self::Follower,Self::UnknownRoom,Self::UnknownMeeting,Self::UnknownOrganizer,Self::Distrusted,Self::Duplicate,Self::NoCare,Self::InsufficientQuality,Self::NoNeed,Self::Reserve,Self::WorseHome,Self::NoVacancy,Self::Withdrawn,Self::Dead,Self::Void,Self::Risk,Self::Refused,Self::StockLimit,Self::BatchLimit,Self::BindingUnavailable,Self::NoReadableBook,Self::NoPendingMeeting,Self::NoEligiblePartner,Self::NoKnownSupplier,Self::NoUsefulFact,Self::NoEligibleSupplier,Self::NoEligibleDestination,Self::NoFeasibleRecipe,Self::NoEligibleMethod,Self::NoEligibleQuest,Self::NoEligibleTarget,Self::HarmfulFood,Self::NoShow,Self::LeftEarly,Self::NerveWithdrawn];
    pub const fn name(self)->&'static str {match self {Self::TargetUnavailable=>"target-unavailable",Self::NotAtLocation=>"not-at-location",Self::NotAllowedHere=>"not-allowed-here",Self::UnknownRoute=>"unknown-route",Self::InsufficientCol=>"insufficient-col",Self::MissingItems=>"missing-items",Self::MissingSkill=>"missing-skill",Self::WeaponBroken=>"weapon-broken",Self::PartyFull=>"party-full",Self::BossEngaged=>"boss-engaged",Self::LieNotAllowed=>"lie-not-allowed",Self::InvalidParams=>"invalid-params",Self::NoRoom=>"no-room",Self::BossFallen=>"boss-fallen",Self::RouteBarred=>"route-barred",Self::UnderLevel=>"under-level",Self::AnotherFloor=>"another-floor",Self::BusyPromise=>"busy-promise",Self::Hurt=>"hurt",Self::Late=>"late",Self::CallerAbsent=>"caller-absent",Self::Busy=>"busy",Self::AlreadyGrouped=>"already-grouped",Self::TooFewSigned=>"too-few-signed",Self::TooFewPresent=>"too-few-present",Self::Fled=>"fled",Self::WipedOut=>"wiped-out",Self::UnknownRecipe=>"unknown-recipe",Self::MissingFuel=>"missing-fuel",Self::MissingKeys=>"missing-keys",Self::StationUnavailable=>"station-unavailable",Self::NoBuyer=>"no-buyer",Self::Utility=>"utility",Self::Protected=>"protected",Self::ActBudget=>"act-budget",Self::Follower=>"follower",Self::UnknownRoom=>"unknown-room",Self::UnknownMeeting=>"unknown-meeting",Self::UnknownOrganizer=>"unknown-organizer",Self::Distrusted=>"distrusted",Self::Duplicate=>"duplicate",Self::NoCare=>"no-care",Self::InsufficientQuality=>"insufficient-quality",Self::NoNeed=>"no-need",Self::Reserve=>"reserve",Self::WorseHome=>"worse-home",Self::NoVacancy=>"no-vacancy",Self::Withdrawn=>"withdrawn",Self::Dead=>"dead",Self::Void=>"void",Self::Risk=>"risk",Self::Refused=>"refused",Self::StockLimit=>"stock-limit",Self::BatchLimit=>"batch-limit",Self::BindingUnavailable=>"binding-unavailable",Self::NoReadableBook=>"no-readable-book",Self::NoPendingMeeting=>"no-pending-meeting",Self::NoEligiblePartner=>"no-eligible-partner",Self::NoKnownSupplier=>"no-known-supplier",Self::NoUsefulFact=>"no-useful-fact",Self::NoEligibleSupplier=>"no-eligible-supplier",Self::NoEligibleDestination=>"no-eligible-destination",Self::NoFeasibleRecipe=>"no-feasible-recipe",Self::NoEligibleMethod=>"no-eligible-method",Self::NoEligibleQuest=>"no-eligible-quest",Self::HarmfulFood=>"harmful-food",Self::NoEligibleTarget=>"no-eligible-target",Self::NoShow=>"no-show",Self::LeftEarly=>"left-early",Self::NerveWithdrawn=>"nerve-withdrawn"}}
}

impl From<&Failure> for Reason {
    fn from(failure:&Failure)->Self {match failure {Failure::TargetUnavailable=>Self::TargetUnavailable,Failure::NotAtLocation=>Self::NotAtLocation,Failure::NotAllowedHere=>Self::NotAllowedHere,Failure::UnknownRoute=>Self::UnknownRoute,Failure::InsufficientCol=>Self::InsufficientCol,Failure::MissingItems=>Self::MissingItems,Failure::MissingSkill=>Self::MissingSkill,Failure::WeaponBroken=>Self::WeaponBroken,Failure::PartyFull=>Self::PartyFull,Failure::BossEngaged=>Self::BossEngaged,Failure::LieNotAllowed=>Self::LieNotAllowed,Failure::InvalidParams=>Self::InvalidParams,Failure::NoRoom=>Self::NoRoom,Failure::BossFallen=>Self::BossFallen,Failure::RouteBarred=>Self::RouteBarred,Failure::HarmfulFood=>Self::HarmfulFood,Failure::TooFar=>Self::NotAllowedHere}}
}
/// A gate invocation either passes or has one immediate refusal. The denominator is
/// evaluations of this gate, not people or calls observed somewhere else.
#[derive(Clone,PartialEq,Eq,Debug,Default)]
pub struct GateCounts {pub attempts:u64,pub passed:u64,pub reasons:Vec<(Reason,u64)>}
impl GateCounts {pub fn refused(&self,reason:Reason)->u64 {self.reasons.iter().find(|(held,_)|*held==reason).map_or(0,|(_,count)|*count)}}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
pub struct GateKey {stage:Stage,reason:Option<Reason>}
/// What a company's tracked table counted after its base, by dense key and by boss row.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TallyDelta {pub counts:Vec<(u32,u64)>,pub bosses:Vec<(u32,GateKey,u64)>}
const REASON_WIDTH:usize=Reason::ALL.len()+1;
const KEY_COUNT:usize=Stage::ALL.len()*REASON_WIDTH;
impl GateKey {#[inline] fn index(self)->usize {(self.stage as usize)*REASON_WIDTH+self.reason.map_or(0,|reason|reason as usize+1)}
    #[inline] fn from_index(index:usize)->Self {let stage=Stage::ALL[index/REASON_WIDTH];let reason=index%REASON_WIDTH;Self {stage,reason:if reason==0 {None} else {Some(Reason::ALL[reason-1])}}}}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct Rows {entries:Vec<(GateKey,u64)>}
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
    fn backing(&self)->u64 {crate::vec_backing(&self.entries)}
}
/// Dense global enum counts and one sparse table per authored boss. Storage is
/// bounded by enum sizes and the pack's boss count, independently of run duration.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Tallies {all:Vec<u64>,pub bosses:Vec<Rows>,
    /// The keys this table counted since tracking began. A company's copy tracks so the
    /// barrier can take a sparse delta; the world's table does not and keeps none.
    #[serde(skip)] touched:Vec<u32>, #[serde(skip)] touched_bosses:Vec<(u32,u32)>, #[serde(skip)] tracking:bool}
impl Tallies {
    pub fn new(bosses:usize)->Self {Self {all:vec![0;KEY_COUNT],bosses:vec![Rows::default();bosses],touched:Vec::new(),touched_bosses:Vec::new(),tracking:false}}
    /// Starts recording the keys this table counts, for a sparse merge later.
    pub fn track(&mut self) {self.tracking=true;self.touched.clear();self.touched_bosses.clear();}
    #[inline]
    fn tracked(&mut self,index:usize) {if self.tracking {self.touched.push(u32::try_from(index).expect("gate key fits"));}}
    /// The counts this table accrued after `base`, by key, for a table that tracked them.
    pub fn tracked_delta(&self,base:&Self)->Result<TallyDelta,String> {
        if self.all.len()!=base.all.len()||self.bosses.len()!=base.bosses.len() {return Err("tally table shape differs".into());}
        let mut touched=self.touched.clone();
        touched.sort_unstable();
        touched.dedup();
        let mut counts=Vec::with_capacity(touched.len());
        for index in touched {
            let at=usize::try_from(index).expect("gate key fits");
            let now=*self.all.get(at).ok_or("gate key out of table")?;
            let delta=now.checked_sub(base.all[at]).ok_or("gate count decreased")?;
            if delta>0 {counts.push((index,delta));}
        }
        let mut bosses=Vec::new();
        let mut touched_bosses=self.touched_bosses.clone();
        touched_bosses.sort_unstable();
        touched_bosses.dedup();
        for (boss,key) in touched_bosses {
            let boss=usize::try_from(boss).expect("boss fits");
            let at=usize::try_from(key).expect("gate key fits");
            let now=self.bosses.get(boss).and_then(|rows|rows.entries.iter().find(|(held,_)|held.index()==at)).map(|(_,count)|*count).unwrap_or(0);
            let before=base.bosses.get(boss).and_then(|rows|rows.entries.iter().find(|(held,_)|held.index()==at)).map(|(_,count)|*count).unwrap_or(0);
            let delta=now.checked_sub(before).ok_or("boss gate count decreased")?;
            if delta>0 {bosses.push((u32::try_from(boss).expect("boss fits"),GateKey::from_index(at),delta));}
        }
        Ok(TallyDelta {counts,bosses})
    }
    /// Adds the counts a company's copy accrued after this table was taken as its base.
    pub fn absorb_delta(&mut self,delta:&TallyDelta)->Result<(),String> {
        for &(index,count) in &delta.counts {
            let held=self.all.get_mut(usize::try_from(index).expect("gate key fits")).ok_or("gate key out of table")?;
            *held=held.checked_add(count).ok_or("gate count overflow")?;
        }
        for &(boss,key,count) in &delta.bosses {
            self.bosses.get_mut(usize::try_from(boss).expect("boss fits")).ok_or("boss out of table")?.add(key,count);
        }
        Ok(())
    }
    pub fn count(&self,stage:Stage)->GateCounts {
        let start=(stage as usize)*REASON_WIDTH;let cells=&self.all[start..start+REASON_WIDTH];
        let mut result=GateCounts {attempts:cells[0],passed:cells[0],reasons:Vec::new()};
        for (reason,count) in Reason::ALL.iter().zip(&cells[1..]) {if *count>0 {result.attempts=result.attempts.checked_add(*count).expect("gate denominator overflow");result.reasons.push((*reason,*count));}}
        result
    }
    pub fn boss(&self,boss:BossId,stage:Stage)->GateCounts {self.bosses[boss.index()].count(stage)}
    pub fn state_bytes(&self)->u64 {u64::try_from(std::mem::size_of::<Self>()).expect("size fits")+self.backing()}
    pub fn backing(&self)->u64 {crate::vec_backing(&self.all)+crate::vec_backing(&self.bosses)+self.bosses.iter().map(Rows::backing).sum::<u64>()}
    #[inline]
    pub fn note(&mut self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>) {
        self.note_amount(stage,boss,result,1);
    }
    #[inline]
    pub fn note_amount(&mut self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>,count:u64) {
        if count==0 {return;}
        let key=GateKey {stage,reason:result.err()};let index=key.index();let held=&mut self.all[index];*held=held.checked_add(count).expect("gate count overflow");
        if self.tracking {self.tracked(index);}
        if let Some(boss)=boss {self.bosses[boss.index()].add(key,count);if self.tracking {self.touched_bosses.push((u32::try_from(boss.index()).expect("boss fits"),u32::try_from(index).expect("gate key fits")));}}
    }
    /// The counts this table accrued after `base` was taken from it.
    pub fn delta_from(&self,base:&Self)->Result<Self,String> {
        if self.all.len()!=base.all.len()||self.bosses.len()!=base.bosses.len() {return Err("tally table shape differs".into());}
        let mut result=Self::new(self.bosses.len());
        for ((held,now),before) in result.all.iter_mut().zip(&self.all).zip(&base.all) {*held=now.checked_sub(*before).ok_or("gate count decreased")?;}
        for (rows,(now,before)) in result.bosses.iter_mut().zip(self.bosses.iter().zip(&base.bosses)) {
            for (key,count) in &now.entries {
                let held=if let Ok(at)=before.entries.binary_search_by_key(key,|(held,_)|*held) {count.checked_sub(before.entries[at].1).ok_or("boss gate count decreased")?} else {*count};
                if held>0 {rows.add(*key,held);}
            }
        }
        Ok(result)
    }
    /// Adds the counts a company's copy accrued after this table was taken as its base.
    pub fn absorb(&mut self,delta:&Self)->Result<(),String> {
        if self.all.len()!=delta.all.len()||self.bosses.len()!=delta.bosses.len() {return Err("tally table shape differs".into());}
        for (held,amount) in self.all.iter_mut().zip(&delta.all) {*held=held.checked_add(*amount).ok_or("gate count overflow")?;}
        for (rows,delta) in self.bosses.iter_mut().zip(&delta.bosses) {
            for (key,count) in &delta.entries {rows.add(*key,*count);}
        }
        Ok(())
    }
    pub fn merge(&mut self,local:&mut DecisionTallies) {
        let tracking=self.tracking;let touched=local.touched.get_mut();
        for &key in touched.inline.iter().chain(touched.overflow.iter()) {
            let index=key.index();let held=&mut self.all[index];*held=held.checked_add(u64::from(local.all[index].replace(0))).expect("gate count overflow");
            if tracking {self.touched.push(u32::try_from(index).expect("gate key fits"));}
        }
        touched.inline.clear();touched.overflow.clear();
        let bosses=local.bosses.get_mut();for &((boss,key),count) in bosses.iter() {self.bosses[boss.index()].add(key,count);if tracking {self.touched_bosses.push((u32::try_from(boss.index()).expect("boss fits"),u32::try_from(key.index()).expect("gate key fits")));}}bosses.clear();
    }
    pub fn validate(&self,bosses:usize)->Result<(),String> {
        if self.bosses.len()!=bosses||self.all.len()!=KEY_COUNT||self.bosses.iter().any(|rows|!rows.valid()) {return Err("gate tally table violated".into());}
        for stage in Stage::ALL {if self.bosses.iter().map(|rows|rows.count(stage).attempts).sum::<u64>()>self.count(stage).attempts {return Err("boss gate counts exceed total".into());}}
        Ok(())
    }
}
/// Working values from one native deliberation; no observation or protocol carries
/// them. Dense enum indexing avoids searching on every repeated predicate.
pub struct DecisionTallies {all:[Cell<u32>;KEY_COUNT],touched:RefCell<Touched>,bosses:RefCell<Vec<((BossId,GateKey),u64)>>}
/// Reusable allocation for native working counts. Empty capacity has no causal
/// meaning, so snapshots omit it and clones start without it. Retaining it avoids
/// initializing the dense enum array and allocating boss rows for every decision.
/// The mutex preserves shared-world inspection; native decisions have exclusive
/// access and take/return the allocation without acquiring a lock.
#[derive(Default)]
pub struct DecisionScratch {held:std::sync::Mutex<Option<Box<DecisionTallies>>>}
impl Clone for DecisionScratch {fn clone(&self)->Self {Self::default()}}
impl PartialEq for DecisionScratch {fn eq(&self,_other:&Self)->bool {true}}
impl Eq for DecisionScratch {}
impl std::fmt::Debug for DecisionScratch {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {f.write_str("DecisionScratch")}}
impl DecisionScratch {
    pub fn take(&mut self)->Box<DecisionTallies> {self.held.get_mut().expect("decision scratch poisoned").take().unwrap_or_else(||Box::new(DecisionTallies::default()))}
    pub fn put(&mut self,mut local:Box<DecisionTallies>) {let held=self.held.get_mut().expect("decision scratch poisoned");assert!(held.is_none(),"decision scratch already held");assert!(local.touched.get_mut().inline.is_empty()&&local.touched.get_mut().overflow.is_empty()&&local.bosses.get_mut().is_empty(),"decision counts must be drained");*held=Some(local);}
    pub fn backing(&self)->u64 {self.held.lock().expect("decision scratch poisoned").as_ref().map_or(0,|local|u64::try_from(std::mem::size_of::<DecisionTallies>()).expect("size fits")+crate::vec_backing(&local.touched.borrow().overflow)+crate::vec_backing(&local.bosses.borrow()))}
}
/// Common deliberations keep their touched keys inline; larger ones spill without a
/// capacity limit or discarded counts. This is storage layout, not a simulation rule.
#[derive(Default)]
struct Touched {inline:a2_base::FixedVec<GateKey,32>,overflow:Vec<GateKey>}
impl Touched {fn push(&mut self,key:GateKey) {if let Err(key)=self.inline.try_push(key) {self.overflow.push(key);}}}
impl Default for DecisionTallies {#[inline] fn default()->Self {Self {all:[const {Cell::new(0)};KEY_COUNT],touched:RefCell::new(Touched::default()),bosses:RefCell::new(Vec::new())}}}
impl DecisionTallies {
    #[inline]
    pub fn note(&self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>) {self.note_amount(stage,boss,result,1);}
    #[inline]
    pub fn note_amount(&self,stage:Stage,boss:Option<BossId>,result:Result<(),Reason>,amount:u32) {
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

pub fn act_gate(act:&a2_protocol::Act)->Option<(Stage,Option<BossId>)> {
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
mod capacity_tests {
    use super::*;
    #[test]
    fn touched_keys_spill_past_inline_storage_without_losing_counts() {
        let mut local=DecisionTallies::default();
        for stage in Stage::ALL {local.note(stage,None,Ok(()));}
        assert_eq!(local.touched.borrow().inline.len(),32);
        assert_eq!(local.touched.borrow().overflow.len(),Stage::ALL.len()-32);
        let mut totals=Tallies::new(0);totals.merge(&mut local);
        for stage in Stage::ALL {assert_eq!(totals.count(stage).passed,1);}
        assert!(local.touched.borrow().inline.is_empty());
        assert!(local.touched.borrow().overflow.is_empty());
        totals.merge(&mut local);
        for stage in Stage::ALL {assert_eq!(totals.count(stage).passed,1);}
    }
}



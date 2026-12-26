//! Theft is judged through testimony. Its objective ledger is for the reader alone.
use a2_base::{ids::*,fixed::{mul_div,mul_div_wide},Permille};
use a2_content::{runtime::{ChronicleName,FactName},LocationKind};
use a2_model::theft::{self,TheftTerms,TheftSight};
use a2_protocol::{BribePurpose,Bundle,CrimeBoard,CrimePosting,Failure,Good,Mark,Proposal,Reason,ReasonRef,StoreTarget,TheftChoice,TheftTarget,WantedEntry,Window};
use serde::{Deserialize,Serialize};
use crate::{World,receipt::Receipt,state::{Belief,CPhase,Duty,FactKey,ItemOwner,OStatus,Source}};

const THEFT_EYES:usize=32;

#[derive(Clone,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct CrimeState {pub attempted:std::collections::BTreeMap<PlayerId,u32>,pub ledger:Vec<CrimeRecord>,pub accusations:Vec<Accusation>,pub postings:Vec<Posting>,pub bribes:Vec<BribeAgreement>,pub bounties:Vec<Bounty>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct CrimeRecord {pub event:EventId,pub thief:PlayerId,pub victim:Option<PlayerId>,pub target:TheftTarget,pub goods:Bundle,pub witnesses:Vec<PlayerId>,pub recognised:Vec<(PlayerId,ItemId)>,
    /// What the thief weighed in choosing this person, when the take was a lift from a person.
    pub weighed:Option<TheftTerms>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Accusation {pub event:EventId,pub accuser:PlayerId,pub person:PlayerId,pub fact:FactKey,pub weight:u32,pub location:LocationId,pub withdrawn:Option<EventId>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Posting {pub id:PostingId,pub person:PlayerId,pub location:LocationId,pub accusers:Vec<PlayerId>,pub weight:u32,pub event:EventId,pub fell:Option<EventId>,pub penance:Option<EventId>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct BribeAgreement {pub commitment:CommitmentId,pub briber:PlayerId,pub taker:PlayerId,pub purpose:BribePurpose,pub taken:EventId,pub broken:Option<EventId>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Bounty {pub payer:PlayerId,pub group:Option<GroupId>,pub target:PlayerId,pub amount:u32,pub event:EventId,pub collected:Option<(PlayerId,EventId)>}

fn col(bundle:&Bundle)->u32 {bundle.goods.iter().filter_map(|good|if let Good::Col {amount}=good {Some(*amount)}else{None}).try_fold(0u32,|sum,amount|sum.checked_add(amount)).expect("validated col fits")}
fn piece(bundle:&Bundle)->Option<ItemId> {bundle.goods.iter().find_map(|good|if let Good::Item {item}=good {Some(*item)}else{None})}
fn cause(event:EventId)->Reason {Reason {reference:ReasonRef::Event(event),weight:1000}}
impl World {
    pub(crate) fn note_crime_attempt(&mut self,id:PlayerId) {self.crimes.attempted.insert(id,self.time.day());}
    fn crime_person(&self,id:PlayerId)->Result<LocationId,Failure> {let person=self.players.get(id.index()).filter(|person|person.is_alive()).ok_or(Failure::TargetUnavailable)?;Ok(person.body.location)}
    fn crime_pair(&self,id:PlayerId,other:PlayerId)->Result<LocationId,Failure> {let at=self.crime_person(id)?;if id==other||self.crime_person(other)?!=at {return Err(Failure::TargetUnavailable);}Ok(at)}
    fn registry_for_crime(&self,id:PlayerId)->Result<LocationId,Failure> {let at=self.crime_person(id)?;if self.content.locations[at.index()].kind!=LocationKind::Town||self.players[id.index()].renown.mark!=Mark::Clear {return Err(Failure::NotAllowedHere);}Ok(at)}
    fn crime_deed(&self,name:&str)->DeedKindId {self.content.deeds.iter().find(|deed|deed.name==name).expect("crime deed is authored").id}
    fn deed_key(&self,person:PlayerId,name:&str)->FactKey {FactKey {kind:self.content.runtime.fact(FactName::Deed).expect("crime requires deed beliefs"),a:person.0,b:u32::from(self.crime_deed(name).0)}}
    fn teach_crime(&mut self,event:EventId,person:PlayerId,name:&str,witnesses:&[PlayerId]) {
        let deed=self.crime_deed(name);let key=self.deed_key(person,name);
        let counts=&mut self.players[person.index()].renown.deeds;
        if counts.is_empty() {counts.resize(self.content.deeds.len(),0);}
        counts[deed.index()]=counts[deed.index()].checked_add(1).expect("deeds fit");let value=i32::try_from(counts[deed.index()]).expect("deeds fit");
        for &witness in witnesses {
            // This is a personal lower bound, never the offender's private total.
            let value=if witness==person {value}else{self.knowledge_of(witness,&key).map_or(0,|held|held.value.max(0)).checked_add(1).expect("known deeds fit")};
            self.learn_with_causes(witness,Belief {learned_event:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event]);}
        self.witness_guild_deed_to(event,person,deed,1,witnesses);
        self.witness_incidents_by(event,witnesses,Some(person));
    }
    fn crime_evidence(&self,id:PlayerId,key:FactKey)->Vec<Reason> {
        self.knowledge_of(id,&key).and_then(|held|held.learned_event).map(|event|vec![cause(event)]).unwrap_or_default()
    }
    fn validate_stolen(&self,goods:&Bundle)->Result<(),Failure> {
        if goods.goods.is_empty()||goods.goods.iter().any(|good|matches!(good,Good::Fact {..}|Good::Col {amount:0})) {return Err(Failure::InvalidParams);}
        Ok(())
    }
    fn steal_person_goods(&mut self,id:PlayerId,from:PlayerId,goods:&Bundle)->Result<(),Failure> {
        self.validate_stolen(goods)?;self.validate_bundle(from,goods)?;
        if !self.bundle_fits(id,goods,None) {return Err(Failure::NoRoom);}
        // Validate the entire bundle before any holding moves, including repeated stock.
        for good in &goods.goods {match good {
            Good::Col {amount}=>{self.players[from.index()].wallet-=amount;self.players[id.index()].wallet=self.players[id.index()].wallet.checked_add(*amount).expect("validated wallet");},
            Good::Graded {kind,grade,qty}=>{let lots=self.lots_cut(from,*kind,*grade,*qty);self.give_up(from,good).expect("validated pantry");self.receive(id,good).expect("validated pack");self.pass_lots(from,id,&lots,None);},
            _=>{self.give_up(from,good).expect("validated goods");self.receive(id,good).expect("validated pack");},
        }}
        Ok(())
    }
    fn theft_witnesses(&self,id:PlayerId,base:u16)->Vec<PlayerId> {
        let at=self.players[id.index()].body.location;let attempt=u64::try_from(self.crimes.ledger.len()).expect("crimes fit");
        let settled=self.settled_at(at);
        let thief=settled.binary_search(&id).ok();
        let around=settled.len()-usize::from(thief.is_some());
        let mut present:Vec<PlayerId>=crate::observation::drawn_positions(around,THEFT_EYES,||crate::rng::stream(self.seed,crate::rng::RngTag::Crime,attempt|(1<<34),u64::from(id.0)))
            .into_iter().map(|position|settled[thief.map_or(position,|thief|if position>=thief {position+1} else {position})]).collect();
        present.sort_unstable();
        let others=||present.iter().map(|other|&self.players[other.index()]);
        let crowd=u32::try_from(others().count()).expect("crowd fits").max(1);
        let hand=self.rate(id,a2_content::stats::Stat::Fight(a2_content::stats::FightAttribute::Agility)).max(1).checked_mul(1000).expect("hand fits");
        others().filter(|person|{
            let notice=self.rate(person.id,a2_content::stats::Stat::Notice);
            let watch=self.rate(person.id,a2_content::stats::Stat::Fight(a2_content::stats::FightAttribute::Perception));
            let watch=notice.checked_mul(watch).expect("watch fits");
            // The hand divisor can offset a wide noticing product without reducing the odds.
            let notice=u32::try_from(mul_div_wide(i64::from(base),watch,hand)).expect("notice fits");
            // A crowd conceals each hand and supplies independent eyes. Scaling the
            // draw range preserves small notice chances without rounding them to zero.
            self.chance(a2_content::DrawKind::CrimeNotice,id,attempt,u64::from(person.id.0),crate::chance::Odds::range(0,crowd.checked_mul(1000).expect("crowd odds fit"))).value<notice
        }).map(|person|person.id).collect()
    }
    fn record_theft(&mut self,id:PlayerId,target:TheftTarget,goods:Bundle,witnesses:Vec<PlayerId>,robbery:bool) {
        self.record_theft_caused(id,target,goods,witnesses,robbery,None,None);
    }
    fn record_theft_caused(&mut self,id:PlayerId,target:TheftTarget,goods:Bundle,witnesses:Vec<PlayerId>,robbery:bool,original:Option<EventId>,weighed:Option<theft::Weighing>) {
        let at=self.players[id.index()].body.location;
        let victim=match target {TheftTarget::Person(person)=>Some(person),TheftTarget::Home(home)=>self.dwellings[home.index()].tenants.first().copied(),TheftTarget::Group(group)=>self.groups[group.index()].leader};
        let receipt=if robbery {Receipt::Robbed {thief:id,victim:victim.expect("robbery victim"),thing:piece(&goods),amount:i32::try_from(col(&goods)).expect("validated col")}} else {Receipt::Stole {thief:id,victim,thing:piece(&goods),amount:i32::try_from(col(&goods)).expect("validated col"),grounds:weighed.and_then(|weighing|weighing.leading_ground(&self.content)).map(theft::Ground::code)}};
        // A kept-back entrusted piece is told through the broken word that led to it; any other theft through the nature that drove it.
        let evidence=if original.is_some() {Vec::new()} else {self.theft_evidence(id,weighed.and(victim))};
        let event=self.record_weighed(receipt,at,id,evidence,original.map(cause).into_iter().collect());
        self.note_crime_attempt(id);
        let group=if let TheftTarget::Group(group)=target {Some(group)}else{None};
        self.crimes.ledger.push(CrimeRecord {event,thief:id,victim,target,goods:goods.clone(),witnesses:witnesses.clone(),recognised:Vec::new(),weighed:weighed.map(|weighing|weighing.terms)});
        let mut known=witnesses.clone();known.push(id);known.sort();known.dedup();self.teach_crime(event,id,if robbery {"robber"}else{"thief"},&known);
        for witness in witnesses {self.record_with_causes(Receipt::CaughtStealing {thief:id,witness,thing:piece(&goods)},at,Some(Vec::new()),vec![cause(event)],None);}
        if let Some(group)=group {self.record_group_theft(group,id,&goods,event);}
        self.harm_strain(id,self.content.crime.theft_strain,event);
    }
    // Failed custody becomes actual theft only while the entrusted piece is
    // still held. Its lender learns the failed word, not the hidden custody.
    pub(crate) fn kept_entrusted_item(&mut self,keeper:PlayerId,lender:PlayerId,item:ItemId,broken:EventId) {
        if self.items[item.index()].owner!=ItemOwner::Player(keeper) {return;}
        self.record_theft_caused(keeper,TheftTarget::Person(lender),Bundle {goods:vec![Good::Item {item}]},Vec::new(),false,Some(broken),None);
    }


    pub(crate) fn npc_sale_item_price(&self,person:PlayerId,item:ItemId)->u32 {
        self.npc_sale_item_price_haggled(person,item,self.stat(person,a2_content::stats::Stat::Haggle,0))
    }
    /// `npc_sale_item_price` for a seller whose haggling stat is `haggle`.
    fn npc_sale_item_price_haggled(&self,person:PlayerId,item:ItemId,haggle:i32)->u32 {
        let base=crate::conditions::haggled(u32::from(self.content.items[self.items[item.index()].kind.index()].sell_price),haggle,self.content.tuning.haggle_step,1);
        // System vendors use the public mark and visible item, not the seller's thoughts.
        if self.players[person.index()].renown.mark!=Mark::Clear {u32::try_from(mul_div(i64::from(base),i64::from(self.content.crime.stolen_sale_share),1000)).expect("a sale share fits")}else{base}
    }
    // A kind quote names the next unequipped unit in stable item order. A
    // batch of unique goods sums these per-item prices in the same order.
    pub(crate) fn npc_sale_unit_price(&self,person:PlayerId,kind:ItemKindId)->u32 {
        self.npc_sale_unit_price_haggled(person,kind,self.stat(person,a2_content::stats::Stat::Haggle,0))
    }
    /// `npc_sale_unit_price` for a seller whose haggling stat is `haggle`, so that one
    /// reading serves every quote made to the same seller in the same instant.
    pub(crate) fn npc_sale_unit_price_haggled(&self,person:PlayerId,kind:ItemKindId,haggle:i32)->u32 {
        let actor=&self.players[person.index()];
        // Only the marked are paid less for a thing of their own than for its kind.
        if actor.renown.mark!=Mark::Clear&&let Some(item)=actor.unique_items.iter().copied().find(|item|self.items[item.index()].kind==kind&&actor.weapon!=Some(*item)&&!actor.armor.contains(*item)) {self.npc_sale_item_price_haggled(person,item,haggle)}else{crate::conditions::haggled(u32::from(self.content.items[kind.index()].sell_price),haggle,self.content.tuning.haggle_step,1)}
    }

    /// What the thief had before them when they chose this person: the same sight a deciding thief
    /// takes of someone standing by, built from the thief's own perception of the place.
    fn theft_sight(&self,thief:PlayerId,from:PlayerId)->TheftSight {
        let person=&self.players[thief.index()];let other=&self.players[from.index()];
        let tie=person.relations.binary_search_by_key(&from,|tie|tie.to).ok().map(|slot|&person.relations[slot]);
        TheftSight {
            thief_level:person.body.level,thief_col:person.wallet,
            victim_level:other.body.level,
            victim_kit_price:other.weapon.map_or(0,|item|u32::from(self.content.items[self.items[item.index()].kind.index()].sell_price)),
            bystanders:u32::try_from(self.attended_players(person).into_iter().filter(|seen|*seen!=from).count()).expect("company fits"),
            affinity:tie.map_or(0,|tie|tie.affinity.get()),trust:tie.map_or(0,|tie|tie.trust.get()),
        }
    }
    /// A hand in a purse comes out with at most what the purse holds: a reach for more than a person
    /// carries takes all of it. A person with nothing to take is still refused.
    fn reach_into_purse(&self,from:PlayerId,goods:Bundle)->Bundle {
        let held=self.players[from.index()].wallet;
        match goods.goods.as_slice() {
            [Good::Col {amount}] if *amount>held&&held>0=>Bundle {goods:vec![Good::Col {amount:held}]},
            _=>goods,
        }
    }
    pub fn lift(&mut self,id:PlayerId,from:PlayerId,goods:Bundle)->Result<(),Failure> {
        self.crime_pair(id,from)?;
        let witnesses=self.theft_witnesses(id,self.content.crime.lift_notice);
        let weighed=theft::weigh(&self.content,&self.theft_sight(id,from));
        let goods=self.reach_into_purse(from,goods);
        self.steal_person_goods(id,from,&goods)?;self.record_theft_caused(id,TheftTarget::Person(from),goods,witnesses,false,None,Some(weighed));Ok(())
    }
    pub fn steal(&mut self,id:PlayerId,target:StoreTarget,goods:Bundle)->Result<(),Failure> {
        let target=match target {StoreTarget::Home(home)=>TheftTarget::Home(home),StoreTarget::Group(group)=>TheftTarget::Group(group)};
        let at=self.crime_person(id)?;self.validate_stolen(&goods)?;
        let mut store=match target {
            TheftTarget::Home(home)=>{let definition=self.content.dwellings.get(home.index()).ok_or(Failure::TargetUnavailable)?;if definition.location!=at {return Err(Failure::NotAtLocation);}if !self.dwellings[home.index()].tenants.contains(&id)&&self.content.household.tenure(definition.rung).is_none_or(|tenure|tenure.entry!=a2_content::Entry::Open) {return Err(Failure::NotAllowedHere);}self.dwellings[home.index()].store.clone()},
            TheftTarget::Group(group)=>{self.validate_group_theft(id,group)?;let group=self.groups.get(group.index()).filter(|group|group.dissolved.is_none()).ok_or(Failure::TargetUnavailable)?;if group.address!=at {return Err(Failure::NotAtLocation);}group.store.clone()},
            TheftTarget::Person(_)=>unreachable!(),
        };
        for good in &goods.goods {crate::life::home::draw(&mut store,id,good)?;}
        if !self.bundle_fits(id,&goods,None) {return Err(Failure::NoRoom);}
        let witnesses=self.theft_witnesses(id,self.content.crime.take_notice);
        // Store planning is local and reversible; physical pieces move only after all checks.
        let before=self.players[id.index()].clone();let tuning_before=self.tuning_trace.clone();
        for good in goods.goods.iter().filter(|good|!matches!(good,Good::Item {..})) {
            if let Err(failure)=self.receive(id,good) {self.players[id.index()]=before;self.tuning_trace=tuning_before;return Err(failure);}
        }
        match target {TheftTarget::Home(home)=>self.dwellings[home.index()].store=store,TheftTarget::Group(group)=>self.groups[group.index()].store=store,TheftTarget::Person(_)=>unreachable!()}
        for good in &goods.goods {if let Good::Item {item}=good {self.transfer_item(*item,ItemOwner::Player(id));}}
        self.record_theft(id,target,goods,witnesses,false);
        Ok(())
    }
    pub fn rob(&mut self,id:PlayerId,from:PlayerId,goods:Bundle)->Result<(),Failure> {
        self.crime_pair(id,from)?;
        // A threatened person judges the robber through their own held name and ties.
        let name=self.held_name(from,id);
        let fear=name.standing.saturating_neg().max(0) as u32;
        if fear<u32::from(self.content.crime.robbery_fear) {return Err(Failure::TargetUnavailable);}
        let at=self.players[id.index()].body.location;
        let witnesses=self.players_at(at).iter().map(|present|&self.players[present.index()]).filter(|person|person.id!=id&&person.is_alive()&&person.body.location==at).map(|person|person.id).collect();
        self.steal_person_goods(id,from,&goods)?;self.record_theft(id,TheftTarget::Person(from),goods,witnesses,true);Ok(())
    }
    pub fn caught_thief(&self,defender:PlayerId,thief:PlayerId)->bool {self.crimes.ledger.iter().rev().any(|crime|crime.thief==thief&&crime.witnesses.contains(&defender)&&self.chronicle.time_of(crime.event.index())==Some(self.time))}
    pub fn witness_threat_allowed(&self,briber:PlayerId,witness:PlayerId)->bool {
        self.standing.commitments.iter().any(|promise|promise.created_by==briber&&promise.recipient==witness&&promise.phase==CPhase::Refused&&matches!(&promise.proposal,Proposal::Bribe {purpose:BribePurpose::Silence {fact},..} if fact.a==briber.0&&self.knowledge_of(witness,&FactKey::from(fact)).is_some()))
    }
    pub fn criminal_mark(&self,id:PlayerId)->Mark {self.players[id.index()].renown.mark}
    pub fn mark_criminal(&mut self,id:PlayerId,mark:Mark) {
        let current=self.players[id.index()].renown.mark;
        if current==Mark::Red||mark==Mark::Clear {return;}
        self.set_mark(id,mark);let renown=&mut self.players[id.index()].renown;renown.harmed_at=self.time;
        if mark==Mark::Orange {renown.restitution=renown.restitution.max(self.content.crime.restitution);}
        if current!=mark {self.record(Receipt::Marked {person:id,mark:match mark {Mark::Clear=>0,Mark::Orange=>1,Mark::Red=>2}},self.players[id.index()].body.location);}
    }
    fn accusation_weight(&self,accuser:PlayerId,holder:PlayerId,confidence:Permille)->u32 {
        let location=self.players[holder.index()].body.location;
        let posted=self.posted_registry(location).and_then(|board|board.names.iter().find(|name|name.person==accuser));
        if posted.is_some_and(|name|name.standing<0) {return 0;}
        let weight=posted.map_or(0,|name|name.weight);
        let trusted=u32::from(self.content.crime.accusation_base).checked_add(u32::try_from(mul_div(i64::from(weight),i64::from(self.content.crime.accusation_name_weight),1000)).expect("name weight fits")).expect("accusation weight fits");
        u32::try_from(mul_div(i64::from(trusted),i64::from(confidence.get()),1000)).expect("evidence fits")
    }
    pub fn accuse(&mut self,id:PlayerId,person:PlayerId,fact:a2_protocol::FactRef)->Result<(),Failure> {
        let at=self.registry_for_crime(id)?;self.crime_person(person)?;if id==person {return Err(Failure::InvalidParams);}
        let key=FactKey::from(&fact);let held=self.knowledge_of(id,&key).ok_or(Failure::InvalidParams)?;
        if Some(key.kind)!=self.content.runtime.fact(FactName::Deed)||key.a!=person.0||held.value<=0||self.content.deeds.get(key.b as usize).is_none_or(|deed|!self.content.crime.accusation_deeds.contains(&deed.id)) {return Err(Failure::InvalidParams);}
        if self.crimes.accusations.iter().any(|entry|entry.accuser==id&&entry.person==person&&entry.fact==key&&entry.location==at&&entry.withdrawn.is_none()) {return Err(Failure::InvalidParams);}
        self.break_silence(id,key);
        let weight=self.accusation_weight(id,id,held.confidence);let causes=self.crime_evidence(id,key);
        let event=self.record_with_causes(Receipt::Accused {accuser:id,accused:person,what:key,weight:i32::try_from(weight).expect("accusation weight fits")},at,Some(vec![Reason {reference:ReasonRef::Belief(fact),weight:i32::try_from(weight).expect("evidence fits")}]),causes,None);
        self.note_crime_attempt(id);
        self.crimes.accusations.push(Accusation {event,accuser:id,person,fact:key,weight,location:at,withdrawn:None});self.accusation_made();
        let entries:Vec<_>=self.crimes.accusations.iter().filter(|entry|entry.person==person&&entry.location==at&&entry.withdrawn.is_none()).collect();
        let mut accusers=Vec::new();let mut total=0u32;
        for entry in entries {if !accusers.contains(&entry.accuser) {accusers.push(entry.accuser);total=total.checked_add(entry.weight).expect("accusations fit");}}
        accusers.sort();
        if total>=u32::from(self.content.crime.accusation_threshold)&&!self.crimes.postings.iter().any(|posting|posting.person==person&&posting.location==at&&posting.fell.is_none()&&posting.penance.is_none()) {
            let posted=self.record_with_causes(Receipt::Posted {accused:person,weight:i32::try_from(total).expect("posting fits")},at,Some(Vec::new()),vec![cause(event)],None);
            let posting=Posting {id:PostingId(u32::try_from(self.crimes.postings.len()).expect("postings fit")),person,location:at,accusers,weight:total,event:posted,fell:None,penance:None};self.crimes.postings.push(posting);self.mark_criminal(person,Mark::Orange);
        }
        Ok(())
    }
    pub fn answer_posting(&mut self,id:PlayerId,posting:PostingId,facts:Vec<a2_protocol::FactRef>)->Result<(),Failure> {
        let at=self.crime_person(id)?;if self.content.locations[at.index()].kind!=LocationKind::Town {return Err(Failure::NotAllowedHere);}
        let posted=self.crimes.postings.get(posting.index()).filter(|posted|posted.fell.is_none()&&posted.penance.is_none()&&posted.location==at).cloned().ok_or(Failure::TargetUnavailable)?;
        if facts.is_empty() {return Err(Failure::InvalidParams);}
        let mut keys=std::collections::BTreeSet::new();let mut total=0u32;let mut causes=Vec::new();
        for fact in &facts {
            let key=FactKey::from(fact);let held=self.knowledge_of(id,&key).ok_or(Failure::InvalidParams)?;
            if !keys.insert(key)||Some(key.kind)!=self.content.runtime.fact(FactName::Deed)||self.content.deeds.get(key.b as usize).is_none() {return Err(Failure::InvalidParams);}
            let regard=self.content.deeds[key.b as usize].regard;
            // Credible denial of the accused's harm, or evidence of an accuser's lying,
            // carries the standing of the actual source, never the world's secret ledger.
            if !(key.a==posted.person.0&&regard<0&&held.value<=0||posted.accusers.contains(&PlayerId(key.a))&&regard<0&&held.value>0) {return Err(Failure::InvalidParams);}
            let voice=match held.source {Source::Told(person)=>person,_=>id};
            total=total.checked_add(self.accusation_weight(voice,id,held.confidence)).expect("answers fit");causes.extend(self.crime_evidence(id,key));
        }
        if total<posted.weight {return Err(Failure::InvalidParams);}
        causes.push(cause(posted.event));causes.sort_by_key(|reason|match reason.reference {ReasonRef::Event(event)=>event.0,_=>u32::MAX});causes.dedup_by(|a,b|a.reference==b.reference);if causes.len()>8 {return Err(Failure::InvalidParams);}
        let event=self.record_with_causes(Receipt::PostingFell {accused:posted.person,answerer:id,accusers:posted.accusers.clone()},at,Some(facts.into_iter().map(|fact|Reason {reference:ReasonRef::Belief(fact),weight:1000}).collect()),causes,None);
        self.crimes.postings[posting.index()].fell=Some(event);
        let mut fallen=Vec::new();
        for entry in &mut self.crimes.accusations {if entry.person==posted.person&&entry.location==at&&entry.withdrawn.is_none() {entry.withdrawn=Some(event);fallen.push((entry.accuser,entry.fact));}}
        let witnesses=self.players_at(at).iter().map(|present|&self.players[present.index()]).filter(|person|person.is_alive()&&person.body.location==at).map(|person|person.id).collect::<Vec<_>>();
        // Whoever stands there no longer takes an accuser's word for the acts they charged the accused with.
        for (accuser,charge) in fallen {if let Ok(deed)=u16::try_from(charge.b).map(DeedKindId) {for &witness in &witnesses {self.withdraw_word_of(witness,accuser,posted.person,deed);}}}
        for accuser in posted.accusers {self.teach_crime(event,accuser,"false-accuser",&witnesses);}
        if !self.crimes.postings.iter().any(|other|other.person==posted.person&&other.fell.is_none()&&other.penance.is_none())&&self.players[posted.person.index()].renown.mark==Mark::Orange {
            // An overturned posting clears only its own mark; an actual blow remains.
            let cleared=self.recorded(ChronicleName::PenanceDone).rev().find(|event|event.actors.first()==Some(&posted.person)).map_or(a2_base::SimTime::ZERO,|event|event.time);
            let violence=self.violence.fights.iter().any(|fight|fight.time>=cleared&&matches!(fight.kind,crate::violence::ViolenceKind::Attack {attacker,exempt:false,..} if attacker==posted.person)&&fight.harmed[usize::from(fight.pair[0]==posted.person)]);
            if !violence {self.set_mark(posted.person,Mark::Clear);self.players[posted.person.index()].renown.restitution=0;}
        }
        Ok(())
    }
    pub fn validate_bribe(&self,from:PlayerId,to:PlayerId,amount:u32,purpose:&BribePurpose,at:LocationId,window:&Window)->Result<(),Failure> {
        if self.crime_pair(from,to)?!=at {return Err(Failure::NotAtLocation);}
        if amount==0||amount>i32::MAX as u32||window.end<=window.start {return Err(Failure::InvalidParams);}
        if self.players[from.index()].wallet<amount {return Err(Failure::InsufficientCol);}
        if self.players[to.index()].wallet.checked_add(amount).is_none() {return Err(Failure::InvalidParams);}
        match purpose {
            BribePurpose::Silence {fact}=>{let key=FactKey::from(fact);if Some(key.kind)!=self.content.runtime.fact(FactName::Deed)||self.knowledge_of(from,&key).is_none() {return Err(Failure::InvalidParams);}},
            BribePurpose::FalseWitness {fact,value}=>{if *value<0 {return Err(Failure::InvalidParams);}let key=FactKey::from(fact);if Some(key.kind)!=self.content.runtime.fact(FactName::Deed)||key.a as usize>=self.players.len()||self.content.deeds.get(key.b as usize).is_none()||self.knowledge_of(from,&key).is_none() {return Err(Failure::InvalidParams);}},
            BribePurpose::Vote {group,candidate}=>self.validate_bought_vote(to,*group,*candidate)?,
            BribePurpose::BlindEye {group}=>self.validate_blind_eye(to,*group,from)?,
        }
        Ok(())
    }
    // Only the recipient's own reply can inspect whether a purchased account
    // would contradict what they hold. Offering it reveals none of that knowledge.
    pub(crate) fn validate_bribe_acceptance(&self,promise:CommitmentId)->Result<(),Failure> {
        let commitment=&self.standing.commitments.get(promise.index()).expect("commitment ID is valid");
        if let Proposal::Bribe {purpose:BribePurpose::FalseWitness {fact,value},..}=&commitment.proposal {
            if self.knowledge_of(commitment.recipient,&FactKey::from(fact)).is_some_and(|held|held.value==*value) {return Err(Failure::InvalidParams);}
        }
        Ok(())
    }

    pub fn bribe_refused(&mut self,promise:CommitmentId) {
        let commitment=&self.standing.commitments.get(promise.index()).expect("commitment ID is valid");let Proposal::Bribe {amount,purpose,..}=&commitment.proposal else {return;};let (briber,witness)=(commitment.created_by,commitment.recipient);
        let evidence=self.bribe_answer_evidence(witness,briber,*amount,purpose);
        let event=self.record_weighed(Receipt::BribeRefused {briber,witness,promise,amount:i32::try_from(*amount).expect("bribe fits")},self.players[witness.index()].body.location,witness,evidence,commitment.receipt.map(cause).into_iter().collect());
        self.teach_crime(event,briber,"briber",&[witness]);
    }
    pub fn settle_bribe(&mut self,promise:CommitmentId) {
        if self.crimes.bribes.iter().any(|bribe|bribe.commitment==promise) {return;}
        let commitment=self.standing.commitments.get(promise.index()).expect("commitment ID is valid").clone();
        let Proposal::Bribe {amount,purpose,at,..}=commitment.proposal else {return;};
        if commitment.phase!=CPhase::Open||self.time<commitment.window.start||self.time>commitment.window.end {return;}
        let (briber,taker)=(commitment.created_by,commitment.recipient);
        if self.validate_bribe_acceptance(promise).is_err() {return;}
        if self.crime_pair(briber,taker)!=Ok(at)||self.players[briber.index()].wallet<amount||self.players[taker.index()].wallet.checked_add(amount).is_none() {return;}
        if match &purpose {BribePurpose::Vote {group,candidate}=>self.validate_bought_vote(taker,*group,*candidate),BribePurpose::BlindEye {group}=>self.validate_blind_eye(taker,*group,briber),_=>Ok(())}.is_err() {return;}
        self.players[briber.index()].wallet-=amount;self.players[taker.index()].wallet+=amount;
        for index in 0..commitment.obligations.len() {if matches!(commitment.obligations[index].duty,Duty::BePresent|Duty::Pay(_))&&commitment.obligations[index].status==OStatus::Pending {self.terminal_obligation(promise,index,OStatus::Met);}}
        let evidence=self.bribe_answer_evidence(taker,briber,amount,&purpose);
        let event=self.record_weighed(Receipt::BribeTaken {briber,witness:taker,promise,amount:i32::try_from(amount).expect("bribe fits")},at,taker,evidence,commitment.receipt.map(cause).into_iter().collect());
        self.teach_crime(event,briber,"briber",&[taker]);
        self.crimes.bribes.push(BribeAgreement {commitment:promise,briber,taker,purpose:purpose.clone(),taken:event,broken:None});
        match purpose {
            BribePurpose::FalseWitness {fact,value}=>{
                let key=FactKey::from(&fact);
                // The taker knows this is a purchased statement. Public testimony is
                // submitted separately; accepting col never teaches a lie as observation.
                let lie=self.record_with_causes(Receipt::FalseWitness {liar:taker,briber,promise,what:key},at,Some(Vec::new()),vec![cause(event)],None);self.teach_crime(lie,taker,"false-witness",&[taker,briber]);
                self.paid_testimony(taker,key,value,event);
            },
            BribePurpose::Vote {group,candidate}=>self.bought_vote(taker,group,candidate,event).expect("validated bought vote"),
            BribePurpose::BlindEye {group}=>{self.buy_blind_eye(taker,group,briber,event).expect("validated blind eye");self.teach_crime(event,taker,"broken-word",&[briber,taker]);},
            BribePurpose::Silence {..}=>{},
        }
        self.harm_strain(briber,self.content.crime.bribe_strain,event);
        if self.players[taker.index()].is_alive() {self.harm_strain(taker,self.content.crime.bribe_strain,event);}
    }
    fn paid_testimony(&mut self,id:PlayerId,key:FactKey,value:i32,event:EventId) {
        let at=self.players[id.index()].body.location;
        let listeners=self.players_at(at).iter().map(|present|&self.players[present.index()]).filter(|person|person.id!=id&&person.is_alive()&&person.body.location==at).map(|person|person.id).collect::<Vec<_>>();
        for listener in listeners {self.tell_fact_with_cause(id,listener,Belief {learned_event:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},Some(event));}
    }
    pub fn can_tell_crime_fact(&self,person:PlayerId,key:FactKey)->bool {self.crimes.bribes.iter().all(|bribe|bribe.taker!=person||bribe.broken.is_some()||!matches!(&bribe.purpose,BribePurpose::Silence {fact} if FactKey::from(fact)==key))}
    pub fn break_silence(&mut self,person:PlayerId,key:FactKey) {
        let breaks=self.crimes.bribes.iter().enumerate().filter(|(_,bribe)|bribe.taker==person&&bribe.broken.is_none()&&matches!(&bribe.purpose,BribePurpose::Silence {fact} if FactKey::from(fact)==key)).map(|(index,bribe)|(index,bribe.clone())).collect::<Vec<_>>();
        for (index,bribe) in breaks {
            let event=self.record_with_causes(Receipt::SilenceBroken {witness:person,briber:bribe.briber,promise:bribe.commitment,what:key},self.players[person.index()].body.location,Some(Vec::new()),vec![cause(bribe.taken)],None);
            self.crimes.bribes[index].broken=Some(event);
        }
    }
    pub fn crime_col(&self)->u64 {self.crimes.bounties.iter().filter(|bounty|bounty.collected.is_none()).map(|bounty|u64::from(bounty.amount)).sum()}
    pub fn marked_bounty(&self,target:PlayerId)->bool {self.players.get(target.index()).is_some_and(|person|person.renown.mark!=Mark::Clear)&&self.crimes.bounties.iter().any(|bounty|bounty.target==target&&bounty.collected.is_none())}
    pub fn post_bounty(&mut self,id:PlayerId,target:PlayerId,amount:u32)->Result<(),Failure> {
        let at=self.registry_for_crime(id)?;self.validate_bounty(id,target,amount)?;
        if self.players[id.index()].wallet<amount {return Err(Failure::InsufficientCol);}
        self.players[id.index()].wallet-=amount;self.record_bounty(id,None,target,amount,at);Ok(())
    }
    pub fn post_group_bounty(&mut self,id:PlayerId,group:GroupId,target:PlayerId,amount:u32)->Result<(),Failure> {
        let at=self.registry_for_crime(id)?;self.validate_bounty(id,target,amount)?;
        self.validate_group_bounty(id,group,amount)?;
        self.groups[group.index()].purse-=amount;self.record_bounty(id,Some(group),target,amount,at);Ok(())
    }
    fn validate_bounty(&self,id:PlayerId,target:PlayerId,amount:u32)->Result<(),Failure> {self.crime_person(target)?;if id==target||amount==0||amount>i32::MAX as u32||self.players[target.index()].renown.mark==Mark::Clear {return Err(Failure::InvalidParams);}Ok(())}
    fn record_bounty(&mut self,payer:PlayerId,group:Option<GroupId>,target:PlayerId,amount:u32,at:LocationId) {
        let event=self.record(Receipt::BountyPosted {payer,wanted:target,amount:i32::try_from(amount).expect("bounty fits")},at);self.crimes.bounties.push(Bounty {payer,group,target,amount,event,collected:None});self.wanted_board.take();
    }
    pub fn collect_bounty(&mut self,hunter:PlayerId,target:PlayerId,_fight:FightId,killed:EventId) {
        assert!(!self.players[target.index()].is_alive(),"a bounty is collected only for a death");
        let at=self.players[hunter.index()].body.location;if self.content.locations[at.index()].kind==LocationKind::Town {return;}
        let indices=self.crimes.bounties.iter().enumerate().filter(|(_,bounty)|bounty.target==target&&bounty.collected.is_none()).map(|(index,_)|index).collect::<Vec<_>>();
        let amount=indices.iter().map(|&index|u64::from(self.crimes.bounties[index].amount)).sum::<u64>();
        let paid=u32::try_from(amount).expect("bounties fit purse");self.players[hunter.index()].wallet=self.players[hunter.index()].wallet.checked_add(paid).expect("bounty wallet fits");
        for index in indices {
            let bounty=self.crimes.bounties[index].clone();let event=self.record_with_causes(Receipt::BountyPaid {hunter,wanted:target,amount:i32::try_from(bounty.amount).expect("bounty fits")},at,Some(Vec::new()),vec![cause(bounty.event),cause(killed)],None);self.crimes.bounties[index].collected=Some((hunter,event));
        }
    }
    pub fn paid_vote(&self,person:PlayerId,group:GroupId)->Option<PlayerId> {self.crimes.bribes.iter().rev().filter(|bribe|bribe.taker==person&&bribe.broken.is_none()).find_map(|bribe|match bribe.purpose {BribePurpose::Vote {group:promised,candidate} if promised==group=>Some(candidate),_=>None})}
    pub fn bought_blind_eye(&self,person:PlayerId,group:GroupId)->bool {self.crimes.bribes.iter().any(|bribe|bribe.taker==person&&bribe.broken.is_none()&&matches!(bribe.purpose,BribePurpose::BlindEye {group:promised} if promised==group))}
    pub fn pay_crime_restitution(&mut self,id:PlayerId)->Result<(),Failure> {
        let amount=self.players[id.index()].renown.restitution;if amount==0 {return Ok(());}
        let victim=self.crimes.ledger.iter().rev().find(|crime|crime.thief==id&&!crime.witnesses.is_empty()).and_then(|crime|crime.victim)
            .or_else(||self.recorded(ChronicleName::AttackedPlayer).rev().find(|event|event.actors.first()==Some(&id)).and_then(|event|event.actors.get(1).copied()))
            .or_else(||self.crimes.postings.iter().rev().find(|posting|posting.person==id&&posting.fell.is_none()&&posting.penance.is_none()).and_then(|posting|posting.accusers.first().copied())).ok_or(Failure::TargetUnavailable)?;
        if self.players[id.index()].wallet<amount {return Err(Failure::InsufficientCol);}
        let mut returned=std::collections::BTreeMap::new();
        for crime in self.crimes.ledger.iter().rev().filter(|crime|crime.thief==id&&!crime.witnesses.is_empty()) {if let Some(owner)=crime.victim {for good in &crime.goods.goods {if let Good::Item {item}=good {if self.items[item.index()].owner==ItemOwner::Player(id) {returned.entry(*item).or_insert(owner);}}}}}
        let mut counts=std::collections::BTreeMap::<PlayerId,usize>::new();for &owner in returned.values() {*counts.entry(owner).or_default()+=1;}
        if counts.iter().any(|(owner,count)|self.players[owner.index()].unique_items.len()+count>16) {return Err(Failure::NoRoom);}
        let wallet=self.players[victim.index()].wallet.checked_add(amount).ok_or(Failure::InvalidParams)?;
        for (item,owner) in returned {self.transfer_item(item,ItemOwner::Player(owner));}
        self.players[id.index()].wallet-=amount;self.players[victim.index()].wallet=wallet;self.players[id.index()].renown.restitution=0;Ok(())
    }
    pub fn crime_day(&mut self) {
        let promises=self.crimes.bribes.iter().filter(|bribe|bribe.broken.is_none()).cloned().collect::<Vec<_>>();
        for bribe in promises {if let BribePurpose::Silence {fact}=bribe.purpose {
            let key=FactKey::from(&fact);
            if self.players[bribe.taker.index()].is_alive()&&self.chance(a2_content::DrawKind::BribeSilence,bribe.briber,(1u64<<32)|u64::from(bribe.commitment.0),u64::from(self.time.day()),crate::chance::Odds::roll(Permille::new(i32::from(self.content.crime.bribe_break_odds)))).happened() {
                self.break_silence(bribe.taker,key);
                if let Some(held)=self.knowledge_of(bribe.taker,&key) {
                    let at=self.players[bribe.taker.index()].body.location;
                    let audience=self.attended_players(&self.players[bribe.taker.index()]);
                    for listener in audience {if listener!=bribe.taker&&self.players[listener.index()].body.location==at {self.tell_fact(bribe.taker,listener,held.clone());}}
                }
            }
        }}
        self.recognise_stolen_items();
        let posted=self.posted_bounties();
        for raw in 0..self.players.len() {if self.players[raw].is_alive() {self.read_crime_board_from(PlayerId(u32::try_from(raw).expect("players fit")),&posted);}}
        for raw in 0..self.players.len() {
            let id=PlayerId(u32::try_from(raw).expect("players fit"));let person=&self.players[raw];
            if !person.is_alive()||person.renown.mark!=Mark::Orange||self.time.day().saturating_sub(person.renown.harmed_at.day())<u32::from(self.content.crime.penance_days) {continue;}
            if self.pay_crime_restitution(id).is_err() {continue;}
            self.set_mark(id,Mark::Clear);
            let event=self.record(Receipt::PenanceDone {person:id},self.players[raw].body.location);
            for posting in &mut self.crimes.postings {if posting.person==id&&posting.fell.is_none()&&posting.penance.is_none() {posting.penance=Some(event);}}
        }
    }
    pub fn recognise_stolen_items(&mut self) {
        let mut noticed=Vec::new();
        for (index,crime) in self.crimes.ledger.iter().enumerate() {
            for good in &crime.goods.goods {let Good::Item {item}=good else {continue;};let held=&self.items[item.index()];let ItemOwner::Player(carrier)=held.owner else {continue;};if crime.victim==Some(carrier) {continue;}
                let at=self.players[carrier.index()].body.location;
                for witness in self.players_at(at).iter().map(|present|&self.players[present.index()]).filter(|person|person.id!=carrier&&person.is_alive()&&person.body.location==at) {
                    // An item in a private pack is hidden. Its known maker and prior
                    // owners recognise it when its new carrier wears it in public.
                    if self.players[carrier.index()].weapon!=Some(*item)&&!self.players[carrier.index()].armor.contains(*item) {continue;}
                    if !held.owners.iter().any(|&owner|owner==witness.id)&&held.maker!=Some(witness.id)&&!crime.witnesses.contains(&witness.id) {continue;}
                    if !crime.recognised.contains(&(witness.id,*item)) {noticed.push((index,witness.id,carrier,*item,at,crime.event));}
                }
            }
        }
        for (index,witness,carrier,item,at,original) in noticed {
            let event=self.record_with_causes(Receipt::CaughtStealing {thief:carrier,witness,thing:Some(item)},at,Some(Vec::new()),vec![cause(original)],None);
            self.crimes.ledger[index].recognised.push((witness,item));
            // Recognition reveals the current possession. An innocent buyer can be
            // suspected; the witness cannot see the previous carrier's secret act.
            let key=self.deed_key(carrier,"thief");let value=self.knowledge_of(witness,&key).map_or(1,|belief|belief.value.max(1));
            self.learn_with_causes(witness,Belief {learned_event:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event]);
            self.witness_incidents(event,&[witness]);
        }
    }
    pub fn read_crime_board(&mut self,id:PlayerId) {let posted=self.posted_bounties();self.read_crime_board_from(id,&posted);}
    /// Each person a standing bounty names, with the col posted on them and the last posting's event.
    fn posted_bounties(&self)->Vec<(PlayerId,(u32,EventId))> {
        let mut posted=std::collections::BTreeMap::<PlayerId,(u32,EventId)>::new();
        for bounty in &self.crimes.bounties {if bounty.collected.is_none() {let entry=posted.entry(bounty.target).or_insert((0,bounty.event));entry.0=entry.0.checked_add(bounty.amount).expect("bounties fit");entry.1=bounty.event;}}
        posted.into_iter().collect()
    }
    /// `read_crime_board` with the board's standing bounties already gathered.
    fn read_crime_board_from(&mut self,id:PlayerId,posted:&[(PlayerId,(u32,EventId))]) {
        let at=self.players[id.index()].body.location;
        if self.content.locations[at.index()].kind!=LocationKind::Town {return;}
        let Some(kind)=self.content.runtime.fact(FactName::Bounty) else {return;};
        for &(person,(amount,event)) in posted {
            let key=FactKey {kind,a:person.0,b:u32::from(at.0)};
            if self.knowledge_of(id,&key).is_some_and(|belief|belief.value==i32::try_from(amount).expect("board col fits")) {continue;}
            self.learn_with_causes(id,Belief {learned_event:None,evidence:Default::default(),key,value:i32::try_from(amount).expect("board col fits"),confidence:Permille::ONE,source:Source::Registry(at),hops:0,learned:self.time,contested:false},&[event]);
        }
    }
    pub fn subjective_crime(&self,id:PlayerId)->CrimeBoard {self.subjective_crime_among(id,&self.attended_players(&self.players[id.index()]))}
    /// `subjective_crime` for a person whose attended company, `attended_players`, is already known.
    pub(crate) fn subjective_crime_among(&self,id:PlayerId,attended:&[PlayerId])->CrimeBoard {
        let person=&self.players[id.index()];let at=person.body.location;let registry=self.content.locations[at.index()].kind==LocationKind::Town;
        let postings=if registry {self.crimes.postings.iter().filter(|posting|posting.location==at&&posting.fell.is_none()&&posting.penance.is_none()).map(|posting|CrimePosting {id:posting.id,person:posting.person,location:posting.location,accusers:posting.accusers.clone(),weight:posting.weight}).collect()}else{Vec::new()};
        let wanted=if registry {self.wanted_board.get_or_init(||self.marked().iter().map(|id|&self.players[id.index()]).filter(|person|person.is_alive()).map(|person|WantedEntry {person:person.id,mark:person.renown.mark,bounty:self.crimes.bounties.iter().filter(|bounty|bounty.target==person.id&&bounty.collected.is_none()).map(|bounty|bounty.amount).try_fold(0u32,|sum,amount|sum.checked_add(amount)).expect("bounties fit")}).collect()).clone()}else{
            let kind=self.content.runtime.fact(FactName::Bounty);
            attended.iter().copied().filter_map(|other| {
                let marked=self.players[other.index()].renown.mark;if marked==Mark::Clear {return None;}
                let bounty=kind.map_or(0,|kind|{
                    let subject=(kind,other.0);
                    let beliefs=&person.beliefs;
                    let start=beliefs.partition_point(|held|(held.key.kind,held.key.a)<subject);
                    let end=start+beliefs[start..].partition_point(|held|(held.key.kind,held.key.a)==subject);
                    beliefs[start..end].iter().map(|held|held.value.max(0) as u32).max().unwrap_or(0)
                });
                Some(WantedEntry {person:other,mark:marked,bounty})
            }).collect()
        };
        let mut thefts=Vec::with_capacity(attended.len());
        for &other in attended {if other==id||!self.players[other.index()].is_alive() {continue;}
            // A purse is never listed: nobody can see what another person carries, and how much to reach for is the thief's own reckoning.
            if let Some(item)=self.players[other.index()].weapon {thefts.push(TheftChoice {target:TheftTarget::Person(other),good:Good::Item {item}});}
        }
        let here=self.content.runtime.dwellings_at(at,self.content.dwellings.len());
        let all=here.is_none().then(||0..self.dwellings.len()).into_iter().flatten();
        for raw in all.chain(here.into_iter().flatten().map(|id|id.index())) {
            let home=&self.dwellings[raw];
            if home.store.is_empty() {continue;}
            let definition=&self.content.dwellings[raw];if definition.location!=at {continue;}
            let open=self.content.household.tenure(definition.rung).is_some_and(|tenure|tenure.entry==a2_content::Entry::Open);
            if !home.tenants.contains(&id)&&!open {continue;}
            for lot in &home.store {if lot.by!=id {thefts.push(TheftChoice {target:TheftTarget::Home(DwellingId(u16::try_from(raw).expect("dwellings fit"))),good:lot.good.clone()});}}
        }
        if let Some(membership)=person.group {let group=&self.groups[membership.group.index()];if group.address==at {for lot in &group.store {if lot.by!=id {thefts.push(TheftChoice {target:TheftTarget::Group(group.id),good:lot.good.clone()});}}}}
        let acc_ids=self.accusations_by(id);
        let accused=if acc_ids.is_empty() {Vec::new()} else {acc_ids.iter().map(|index|&self.crimes.accusations[usize::try_from(*index).expect("accusations fit")]).filter(|entry|entry.location==at).map(|entry|entry.fact).collect::<std::collections::BTreeSet<_>>().into_iter().map(Into::into).collect()};
        CrimeBoard {accused,attempted_today:self.crimes.attempted.get(&id)==Some(&self.time.day()),postings,wanted,thefts}
    }
    pub fn validate_crime(&self)->Result<(),String> {
        if self.crimes.attempted.iter().any(|(person,day)|person.index()>=self.players.len()||*day>self.time.day()) {return Err("crime attempt ownership is invalid".into());}
        if self.players.iter().any(|person|person.renown.harmed_at>self.time) {return Err("criminal mark is dated in the future".into());}

        if self.crimes.attempted.iter().any(|(person,day)|person.index()>=self.players.len()||*day>self.time.day()) {return Err("crime action days are invalid".into());}
        for crime in &self.crimes.ledger {if crime.thief.index()>=self.players.len()||crime.event.index()>=self.chronicle.len()||crime.witnesses.windows(2).any(|pair|pair[0]>=pair[1])||crime.witnesses.iter().any(|person|person.index()>=self.players.len())||crime.goods.goods.iter().any(|good|matches!(good,Good::Item {item} if item.index()>=self.items.len())) {return Err("crime evidence references are invalid".into());}}
        for (index,posting) in self.crimes.postings.iter().enumerate() {if posting.id.index()!=index||posting.person.index()>=self.players.len()||posting.event.index()>=self.chronicle.len()||posting.accusers.windows(2).any(|pair|pair[0]>=pair[1]) {return Err("crime posting references are invalid".into());}}
        for accusation in &self.crimes.accusations {if accusation.accuser.index()>=self.players.len()||accusation.person.index()>=self.players.len()||accusation.event.index()>=self.chronicle.len()||accusation.withdrawn.is_some_and(|event|event.index()>=self.chronicle.len()) {return Err("accusation evidence references are invalid".into());}}
        for bribe in &self.crimes.bribes {if bribe.commitment.index()>=self.standing.commitments.len()||bribe.briber.index()>=self.players.len()||bribe.taker.index()>=self.players.len()||bribe.taken.index()>=self.chronicle.len() {return Err("bribe evidence references are invalid".into());}}
        for bounty in &self.crimes.bounties {if bounty.amount==0||bounty.payer.index()>=self.players.len()||bounty.target.index()>=self.players.len()||bounty.event.index()>=self.chronicle.len() {return Err("bounty references are invalid".into());}}
        Ok(())
    }
}

#[cfg(test)]
mod tests;

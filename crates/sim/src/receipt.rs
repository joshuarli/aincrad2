//! Typed native chronicle payloads and their sole conversion to stored slots.

use a2_base::FixedVec;
use a2_base::ids::*;
use a2_content::{Content, ChronicleDomain, ChronicleValueType, runtime::ChronicleName};
use crate::state::{Combatant, DeathCause, FactKey, OStatus, BreakReason, ChronicleEvent};
use a2_protocol::{Reason, ReasonRef};
use crate::World;

// A group can be empty even when its role is required. Required individual roles
// determine the minimum; all individual roles and the group bound determine the maximum.
pub(crate) fn actor_count_bounds(schema:&a2_content::ChronicleSchemaDef)->(usize,usize) {
    let group=schema.roles.iter().find_map(|role|match role.value_type {ChronicleValueType::Group {max}=>Some(max),_=>None});
    let singles=schema.roles.iter().filter(|role|matches!(role.value_type,ChronicleValueType::Id(_))).count();
    let required_singles=schema.roles.iter().filter(|role|!role.optional&&matches!(role.value_type,ChronicleValueType::Id(_))).count();
    (required_singles,singles+usize::from(group.unwrap_or(0)))
}

trait ReceiptField {const TYPE:ChronicleValueType;}
impl ReceiptField for i32 {const TYPE:ChronicleValueType=ChronicleValueType::Number;}
impl ReceiptField for FactKey {const TYPE:ChronicleValueType=ChronicleValueType::Fact;}
impl<T:ReceiptField> ReceiptField for Option<T> {const TYPE:ChronicleValueType=T::TYPE;}
impl<const N:usize> ReceiptField for FixedVec<PlayerId,N> {
    const TYPE:ChronicleValueType={assert!(N>0&&N<=u16::MAX as usize);ChronicleValueType::Group {max:N as u16}};
}
// Lifecycle receipts name every historical participant except their primary actor.
// Withdrawals free active raid slots, so this set is bounded by the roster instead.
impl ReceiptField for Vec<PlayerId> {
    const TYPE:ChronicleValueType=ChronicleValueType::Group {max:u16::MAX-1};
}
const fn same_type(a:ChronicleValueType,b:ChronicleValueType)->bool {
    match (a,b) {
        (ChronicleValueType::Number,ChronicleValueType::Number)|(ChronicleValueType::Fact,ChronicleValueType::Fact)=>true,
        (ChronicleValueType::Id(a),ChronicleValueType::Id(b))=>a as usize==b as usize,
        (ChronicleValueType::Group {max:a},ChronicleValueType::Group {max:b})=>a==b,
        _=>false,
    }
}
macro_rules! field_type {
    (actors,$domain:ident,$max:literal)=>{ChronicleValueType::Group {max:$max}};
    (fact,$domain:ident,$max:literal)=>{ChronicleValueType::Fact};
    (fact_optional,$domain:ident,$max:literal)=>{ChronicleValueType::Fact};
    ($slot:ident,Number,$max:literal)=>{ChronicleValueType::Number};
    ($slot:ident,$domain:ident,$max:literal)=>{ChronicleValueType::Id(ChronicleDomain::$domain)};
}
trait ReceiptValue {fn raw(self,content:&Content)->i32;}
impl ReceiptValue for i32 {fn raw(self,_:&Content)->i32 {self}}
macro_rules! id_values {
    ($($id:ident=>$domain:ident),* $(,)?) => {$(
        impl ReceiptField for $id {const TYPE:ChronicleValueType=ChronicleValueType::Id(ChronicleDomain::$domain);}
        impl ReceiptValue for $id {fn raw(self,_:&Content)->i32 {i32::try_from(self.0).expect("chronicle id fits")}}
    )*};
}
id_values!(IncidentKindId=>Incident,FactKindId=>Fact,LocationId=>Location,PlayerId=>Person,ItemId=>Item,ItemKindId=>ItemKind,CommitmentId=>Commitment,MonsterId=>Monster,BossId=>Boss,CareerId=>Career,GoalKindId=>Goal,ConditionId=>Condition,PastimeId=>Pastime,TraitId=>Trait,QuestId=>Quest,SkillId=>Skill,WaterId=>Water,ChestId=>Chest,DwellingId=>Dwelling,TrapId=>Trap,RoomId=>HiddenRoom,PatternId=>Pattern,MethodId=>Method,RecipeId=>Recipe,HabitId=>Habit,FeastDayId=>Feast,ExpeditionId=>Expedition,StoryletId=>Storylet,StressCauseId=>StressCause,NerveEntryId=>NerveEntry,DeedKindId=>Deed,FortuneKindId=>Fortune,MomentId=>Moment,GroupId=>Group,MarriageId=>Marriage);
impl ReceiptField for Combatant {const TYPE:ChronicleValueType=ChronicleValueType::Id(ChronicleDomain::Combatant);}
impl ReceiptValue for Combatant {
    fn raw(self,content:&Content)->i32 {
        let index=match self {Self::Monster(id)=>id.index(),Self::Boss(id)=>content.monsters.len().checked_add(id.index()).expect("combatant index fits")};
        i32::try_from(index).expect("combatant fits chronicle value")
    }
}
impl ReceiptField for DeathCause {const TYPE:ChronicleValueType=ChronicleValueType::Id(ChronicleDomain::DeathCause);}
impl ReceiptValue for DeathCause {
    fn raw(self,content:&Content)->i32 {
        let offset=match self {Self::Combatant(target)=>return target.raw(content),Self::Trap=>0,Self::Bleeding=>1,Self::Infection=>2,Self::Unknown=>3,Self::Player(person)=>4+person.index()};
        let index=content.monsters.len().checked_add(content.bosses.len()).and_then(|count|count.checked_add(offset)).expect("death cause index fits");
        i32::try_from(index).expect("death cause fits chronicle value")
    }
}

struct Payload {
    name:ChronicleName, actors:Vec<PlayerId>, item:Option<ItemId>, commitment:Option<CommitmentId>, fact:Option<FactKey>, value:i32, second:Option<i32>,
}
impl Payload {
    fn new(name:ChronicleName,actors:usize)->Self {Self {name,actors:Vec::with_capacity(actors),item:None,commitment:None,fact:None,value:0,second:None}}
}
macro_rules! actor_count {
    (actor,$field:ident)=>{1};
    (actor_optional,$field:ident)=>{usize::from($field.is_some())};
    (actors,$field:ident)=>{$field.len()};
    ($slot:ident,$field:ident)=>{0};
}
macro_rules! receipt_slot {
    ($payload:ident,$content:ident,actor,$field:ident) => {$payload.actors.push($field)};
    ($payload:ident,$content:ident,actor_optional,$field:ident) => {$payload.actors.extend($field)};
    ($payload:ident,$content:ident,actors,$field:ident) => {$payload.actors.extend($field)};
    ($payload:ident,$content:ident,item,$field:ident) => {$payload.item=Some($field)};
    ($payload:ident,$content:ident,item_optional,$field:ident) => {$payload.item=$field};
    ($payload:ident,$content:ident,commitment,$field:ident) => {$payload.commitment=Some($field)};
    ($payload:ident,$content:ident,commitment_optional,$field:ident) => {$payload.commitment=$field};
    ($payload:ident,$content:ident,fact,$field:ident) => {$payload.fact=Some($field)};
    ($payload:ident,$content:ident,fact_optional,$field:ident) => {$payload.fact=$field};
    ($payload:ident,$content:ident,value,$field:ident) => {$payload.value=$field.raw($content)};
    ($payload:ident,$content:ident,second,$field:ident) => {$payload.second=Some($field.raw($content))};
    ($payload:ident,$content:ident,second_optional,$field:ident) => {$payload.second=$field.map(|value|value.raw($content))};
}
macro_rules! define_receipts {
    ($($variant:ident($name:literal,$caused:literal,$decision:expr) {$($field:ident:$ty:ty => $slot:ident($label:literal,$domain:ident,$optional:literal,$max:literal),)*})*) => {
        /// Each native kind accepts only the named roles and fields it declares.
        /// The authored schema is checked against these same contracts before a run.
        ///
        /// ```compile_fail
        /// use a2_sim::receipt::Receipt;
        /// use a2_base::ids::PlayerId;
        /// let receipt=Receipt::PackFull {carrier:PlayerId(0), count:1};
        /// ```
        ///
        /// ```compile_fail
        /// use a2_sim::receipt::Receipt;
        /// use a2_base::ids::{PlayerId,ItemKindId};
        /// let receipt=Receipt::GoalAdopted {seeker:PlayerId(0), goal:ItemKindId(0)};
        /// ```
        #[derive(Clone, PartialEq, Eq, Debug)]
        pub enum Receipt {$($variant {$($field:$ty),*}),*}
        const _:()={ $($(assert!(same_type(<$ty as ReceiptField>::TYPE,field_type!($slot,$domain,$max)),"native receipt field type disagrees with its schema");)*)* };
        impl Receipt {
            fn into_payload(self,content:&Content)->Payload {
                match self {$(
                    Self::$variant {$($field),*}=>{
                        let actors=0 $(+actor_count!($slot,$field))*;
                        let mut payload=Payload::new(ChronicleName::$variant,actors);
                        $(receipt_slot!(payload,content,$slot,$field);)*
                        payload
                    }
                ),*}
            }
        }
    };
}
a2_content::native_chronicles!(define_receipts);

/// The agreement an act carried out, as the reason it was done.
pub(crate) fn promise_reason(commitment:CommitmentId)->Reason {Reason {reference:ReasonRef::Commitment(commitment),weight:1000}}

/// How many earlier events and promises one record may name as its direct causes.
pub(crate) const MAX_DIRECT_CAUSES:usize=8;

// The retained prefix preserves the first causal weight and leaves repeated
// noncausal terms intact, without a separate set for these short reason lists.
fn deduplicate_causal_reasons(reasons:&mut Vec<Reason>) {
    let mut retained=0;
    for read in 0..reasons.len() {
        let reference=&reasons[read].reference;
        if matches!(reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))&&reasons[..retained].iter().any(|reason|&reason.reference==reference) {continue;}
        if retained!=read {reasons.swap(retained,read);}
        retained+=1;
    }
    reasons.truncate(retained);
}

/// An earlier event named as the cause of the one being recorded.
pub(crate) fn event_reason(event:EventId)->Reason {Reason {reference:ReasonRef::Event(event),weight:1000}}

impl World {
    /// The death of `dead` as the cause of what followed it; nothing for someone still alive.
    pub(crate) fn death_reason(&self,dead:PlayerId)->Option<Reason> {
        match self.players[dead.index()].life {crate::state::Life::Dead {event,..}=>Some(event_reason(event)),crate::state::Life::Alive=>None}
    }
    pub(crate) fn record(&mut self,receipt:Receipt,location:LocationId)->EventId {
        self.record_with_causes(receipt,location,None,Vec::new(),None)
    }
    pub(crate) fn record_with_evidence(&mut self,receipt:Receipt,location:LocationId,reasons:Vec<Reason>,decision_actor:Option<PlayerId>)->EventId {
        self.record_with_causes(receipt,location,Some(reasons),Vec::new(),decision_actor)
    }
    pub(crate) fn record_with_decision(&mut self,receipt:Receipt,location:LocationId,decision_actor:PlayerId)->EventId {
        self.record_with_causes(receipt,location,None,Vec::new(),Some(decision_actor))
    }
    pub(crate) fn record_with_causes(&mut self,receipt:Receipt,location:LocationId,reasons:Option<Vec<Reason>>,causes:Vec<Reason>,decision_actor:Option<PlayerId>)->EventId {
        self.record_with_consequence_context(receipt,location,reasons,causes,decision_actor,None,None)
    }
    /// Records an act with the evidence that weighed on `weigher`, who did it. A memory among that
    /// evidence is named by its slot, and a slot later holds another memory; so a kind that keeps
    /// causes also cites the event each weighed memory is of, as the slot stands at this moment.
    pub(crate) fn record_weighed(&mut self,receipt:Receipt,location:LocationId,weigher:PlayerId,reasons:Vec<Reason>,causes:Vec<Reason>)->EventId {
        self.record_with_consequence_context(receipt,location,Some(reasons),causes,None,None,Some(weigher))
    }
    /// Records how one duty of a promise ended. A kept or broken duty cites the promise's first
    /// event (its proposal) when it has one; the other endings carry no cause.
    pub(crate) fn record_obligation(&mut self,receipt:Receipt,location:LocationId,status:&OStatus)->EventId {
        let broken_word=match status {OStatus::Broken(reason)=>Some(reason),_=>None};
        let causes=match &receipt {
            Receipt::CommitmentKept {promise,..}|Receipt::CommitmentBroken {promise,..}=>self.standing.commitments.get(promise.index()).expect("commitment ID is valid").receipt.map(|_|promise_reason(*promise)).into_iter().collect(),
            _=>Vec::new(),
        };
        self.record_with_consequence_context(receipt,location,None,causes,None,broken_word,None)
    }
    fn record_with_consequence_context(&mut self,receipt:Receipt,location:LocationId,reasons:Option<Vec<Reason>>,mut causes:Vec<Reason>,decision_actor:Option<PlayerId>,broken_word:Option<&BreakReason>,weigher:Option<PlayerId>)->EventId {
        let Payload {name,actors,item,commitment,fact,value,second}=receipt.into_payload(&self.content);
        if matches!(name,ChronicleName::NerveStrained|ChronicleName::NerveEased) {
            assert!((0..=i32::from(u16::MAX)).contains(&value),"stress reading exceeds the meter storage domain");
        }
        let kind=self.content.runtime.chronicle(name).unwrap_or_else(||panic!("missing chronicle kind {}",name.name()));
        let definition=&self.content.chronicle_kinds[kind.index()];
        let id=EventId(u32::try_from(self.chronicle.len()).expect("chronicle fits"));
        let decision_actor=self.decision_actor(&definition.schema,&actors,decision_actor);
        // Only a kind that declares who decided it takes that person's plan as its reasons. An act the plan
        // did not choose records the evidence its resolver names, and nothing else.
        let terms=reasons.unwrap_or_else(||decision_actor.and_then(|id|self.players[id.index()].mind.intention.as_ref()).map(|intention|intention.reasons.iter().cloned().collect()).unwrap_or_default());
        assert!(definition.schema.caused||causes.is_empty(),"chronicle `{}` receives causes without declaring `caused`",definition.name);
        if let Some(weigher)=weigher && definition.schema.caused {
            let ties=&self.players[weigher.index()].relations;
            causes.extend(terms.iter().filter_map(|reason|match reason.reference {
                ReasonRef::Memory {about,slot}=>Some(Reason {reference:ReasonRef::Event(ties.iter().find(|tie|tie.to==about).and_then(|tie|tie.memories.get(usize::from(slot))).expect("a weighed memory is held by whoever weighed it").event),weight:reason.weight}),
                _=>None,
            }));
        }
        let mut reasons=if terms.is_empty() {
            // Learned facts supply causes without decision terms. Their owned
            // buffer can become the stored reasons after filtering in place.
            let mut reasons=causes;
            reasons.retain(|reason|matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_)));
            reasons
        } else {
            let mut reasons=Vec::new();let mut direct_causes=causes;
            for reason in terms {
                if matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_)) {if definition.schema.caused {direct_causes.push(reason);}}
                else {reasons.push(reason);}
            }
            reasons.extend(direct_causes.into_iter().filter(|reason|matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))));
            reasons
        };
        if let Some(actor)=decision_actor && let Some(event)=self.players.get(actor.index()).and_then(|player|player.mind.intention.receipt()) {
            reasons.push(Reason {reference:ReasonRef::Event(event),weight:1000});
        }
        deduplicate_causal_reasons(&mut reasons);
        // What happens to people who are out belongs to their outing, and where it is a kind of thing a log tells, goes into it.
        let expedition=actors.iter().find_map(|actor|self.players[actor.index()].expedition);
        self.validate_record_schema(kind,&actors,item,commitment,fact,value,second,&reasons);
        self.chronicle.push(ChronicleEvent {id,time:self.time,kind,actors,location,reasons,item,commitment,fact,value,second,expedition});
        if let Some(recorded)=self.chronicle.last() {self.services.note(recorded.time,name,recorded.location,recorded.value,&recorded.actors);}
        if let Some(commitment)=commitment {
            let mut commitments=self.standing.commitments.reader();
            let prior=commitments.get(commitment.index()).expect("commitment ID is valid").receipt;
            if prior.is_none_or(|prior|self.chronicle.time_of(prior.index()).is_some_and(|known|(known,prior)>(self.time,id))) {
                self.standing.commitments.get_mut(commitment.index()).expect("an earlier receipt requires a mutable commitment").receipt=Some(id);
            }
        }
        if let Some(expedition)=expedition {self.expedition_event(expedition,name,id,value);}
        self.tuning_receipt(id);
        self.chronicle_consequences(id,broken_word);
        id}
    fn decision_actor(&self,schema:&a2_content::ChronicleSchemaDef,actors:&[PlayerId],requested:Option<PlayerId>)->Option<PlayerId> {
        let Some(name)=schema.decided_by.as_deref() else {assert!(requested.is_none(),"a chronicle writer supplied a decision actor to a schema without `decided-by`");return None;};
        let mut offset=0usize;
        for role in &schema.roles {
            if role.name==name {
                let actor=match role.value_type {
                    a2_content::ChronicleValueType::Id(a2_content::ChronicleDomain::Person)=>actors.get(offset).copied(),
                    a2_content::ChronicleValueType::Group {..}=>requested.filter(|actor|actors[offset..].contains(actor)),
                    _=>panic!("chronicle schema has an invalid decided-by role `{name}`"),
                };
                let actor=actor.expect("a chronicle's decided-by role names its decision maker");
                assert!(requested.is_none_or(|requested|requested==actor),"the supplied chronicle decision maker does not fill its decided-by role");
                return Some(actor);
            }
            match role.value_type {
                a2_content::ChronicleValueType::Id(a2_content::ChronicleDomain::Person)=>{
                    if offset<actors.len(){offset+=1;}else{assert!(role.optional,"chronicle is missing required actor `{}`",role.name);}
                },
                a2_content::ChronicleValueType::Group {..}=>offset=actors.len(),
                _=>unreachable!("chronicle roles are people"),
            }
        }
        unreachable!("compiled decided-by role exists")
    }
    fn validate_record_schema(&self,kind:ChronicleKindId,actors:&[PlayerId],item:Option<ItemId>,commitment:Option<CommitmentId>,fact:Option<FactKey>,value:i32,second:Option<i32>,reasons:&[Reason]) {
        let definition=&self.content.chronicle_kinds[kind.index()];
        let schema=&definition.schema;
        let (min_actors,max_actors)=actor_count_bounds(schema);
        assert!((min_actors..=max_actors).contains(&actors.len()),"chronicle `{}` has {} actors; its schema allows {min_actors}..={max_actors}",definition.name,actors.len());
        assert!(actors.iter().all(|actor|actor.index()<self.players.len()),"chronicle `{}` names an unknown actor",definition.name);
        let (mut has_item,mut item_required)=(false,false);
        let (mut has_commitment,mut commitment_required)=(false,false);
        let (mut has_fact,mut fact_required)=(false,false);
        let (mut has_value,mut has_second,mut second_required)=(false,false,false);
        for field in &schema.fields {
            match field.slot {
                a2_content::ChronicleFieldSlot::Item|a2_content::ChronicleFieldSlot::ItemKind=>{has_item=true;item_required|=!field.optional;},
                a2_content::ChronicleFieldSlot::Commitment=>{has_commitment=true;commitment_required|=!field.optional;},
                a2_content::ChronicleFieldSlot::Fact=>{has_fact=true;fact_required|=!field.optional;},
                a2_content::ChronicleFieldSlot::Value=>{has_value=true;},
                a2_content::ChronicleFieldSlot::Second=>{has_second=true;second_required|=!field.optional;},
            }
            let raw=match field.slot {a2_content::ChronicleFieldSlot::Value=>Some(value),a2_content::ChronicleFieldSlot::Second=>second,_=>None};
            let (Some(raw),a2_content::ChronicleValueType::Id(domain))=(raw,field.value_type) else {continue;};
            let id=u32::try_from(raw).expect("typed chronicle ids are nonnegative");
            let len=self.content.domain_len(domain).unwrap_or_else(||match domain {
                a2_content::ChronicleDomain::Person=>self.players.len(),a2_content::ChronicleDomain::Item=>self.items.len(),a2_content::ChronicleDomain::Commitment=>self.standing.commitments.len(),
                a2_content::ChronicleDomain::Group=>self.groups.len(),
                a2_content::ChronicleDomain::Marriage=>self.marriages.len(),
                a2_content::ChronicleDomain::Expedition=>usize::try_from(self.expedition_count).expect("expedition count fits usize"),
                _=>unreachable!("every other domain is the pack's"),
            });
            assert!(usize::try_from(id).expect("chronicle ids fit usize")<len,"chronicle `{}` field `{}` names an unknown {} id {id}",definition.name,field.name,domain.name());
        }
        assert!(!item_required||item.is_some(),"chronicle `{}` is missing its required item",definition.name);
        assert!(item.is_none()||has_item,"chronicle `{}` carries an undeclared item",definition.name);
        if let Some(item)=item {assert!(item.index()<self.items.len(),"chronicle `{}` names an unknown item",definition.name);}
        assert!(!commitment_required||commitment.is_some(),"chronicle `{}` is missing its required commitment",definition.name);
        assert!(commitment.is_none()||has_commitment,"chronicle `{}` carries an undeclared commitment",definition.name);
        if let Some(commitment)=commitment {assert!(commitment.index()<self.standing.commitments.len(),"chronicle `{}` names an unknown commitment",definition.name);}
        assert!(!fact_required||fact.is_some(),"chronicle `{}` is missing its required fact",definition.name);
        assert!(fact.is_none()||has_fact,"chronicle `{}` carries an undeclared fact",definition.name);
        if let Some(fact)=fact {assert!(fact.kind.index()<self.content.facts.len(),"chronicle `{}` names an unknown fact kind",definition.name);}
        assert!(has_value||value==0,"chronicle `{}` has an undeclared primary number",definition.name);
        assert!(!second_required||second.is_some(),"chronicle `{}` is missing its required second number",definition.name);
        assert!(second.is_none()||has_second,"chronicle `{}` has an undeclared second number",definition.name);
        let count=reasons.iter().filter(|reason|matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))).count();
        assert!(schema.caused||count==0,"chronicle `{}` records causes without declaring `caused`",definition.name);
        assert!(count<=MAX_DIRECT_CAUSES,"chronicle `{}` records more than eight direct causes",definition.name);
        let id=EventId(u32::try_from(self.chronicle.len()).expect("chronicle fits"));
        for reason in reasons {
            match reason.reference {
                ReasonRef::Event(prior)=>{
                    assert!(self.chronicle.time_of(prior.index()).is_some_and(|at|(at,prior)<(self.time,id)),"chronicle `{}` cites an event that is not strictly earlier",definition.name);
                },
                ReasonRef::Commitment(prior)=>{
                    let valid=self.standing.commitments.get(prior.index()).and_then(|commitment|commitment.receipt).filter(|receipt|receipt.index()<self.chronicle.len()).is_some_and(|receipt| {
                        // One kept from the sealed stretch was read whole when it was recorded, and is not opened again for this.
                        if receipt.index()<self.chronicle.first_recent()&&let Some(at)=self.chronicle.time_of(receipt.index()) {
                            (at,receipt)<(self.time,id)
                        } else if let Some(event)=self.chronicle.get(receipt.index()) {
                            event.id==receipt&&event.commitment==Some(prior)&&(event.time,event.id)<(self.time,id)
                        } else {
                            self.chronicle.held(receipt.index()..=receipt.index()).next().filter(|event|event.id==receipt).is_some_and(|event|event.commitment==Some(prior)&&(event.time,event.id)<(self.time,id))
                        }
                    });
                    assert!(valid,"chronicle `{}` cites a commitment with no earlier event",definition.name);
                },
                _=>{},
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_protocol::{IntentionStatus, Proposal, Window};

    fn world()->World {World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),3)}
    #[test]
    fn actor_bounds_allow_empty_groups_and_require_individual_roles() {
        assert_eq!(actor_count_bounds(&ChronicleName::RoomRested.native_schema()),(0,64));
        assert_eq!(actor_count_bounds(&ChronicleName::StoryletOffer.native_schema()),(1,4));
        assert_eq!(actor_count_bounds(&ChronicleName::CommitmentWithdrawn.native_schema()),(1,usize::from(u16::MAX)));
    }
    #[test]
    fn lifecycle_receipts_hold_every_other_person_in_the_full_roster() {
        let content=Content::empty("lifecycle-roster");
        let others:Vec<_>=(1..u32::from(u16::MAX)).map(PlayerId).collect();
        let receipts=[
            Receipt::CommitmentBroken {breaker:PlayerId(0),wronged:others.clone(),promise:CommitmentId(0)},
            Receipt::CommitmentKept {keeper:PlayerId(0),beneficiaries:others.clone(),promise:CommitmentId(0)},
            Receipt::CommitmentVoid {promiser:PlayerId(0),participants:others.clone(),promise:CommitmentId(0)},
            Receipt::CommitmentWithdrawn {withdrawer:PlayerId(0),participants:others.clone(),promise:CommitmentId(0)},
        ];
        for receipt in receipts {
            let payload=receipt.into_payload(&content);
            assert_eq!(payload.actors.len(),usize::from(u16::MAX));
            assert_eq!(payload.actors[0],PlayerId(0));
            assert_eq!(&payload.actors[1..],others);
        }
    }
    #[test]
    fn stress_receipts_keep_the_meter_range_at_recording_and_restore() {
        let mut content=crate::tests::fixture();
        let kind=ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap());
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:kind,name:"nerve-eased".into(),significance:0,magnitude_curve:None,schema:crate::tests::shipped_schema("nerve-eased"),consequences:Vec::new()});
        let battle=a2_battle::BattlePack::default();let mut world=World::new(&content,&battle,3);
        for value in [0,i32::from(u16::MAX)] {world.record(Receipt::NerveEased {who:PlayerId(0),value,source:None},LocationId(0));}
        World::restore(&content,&battle,&world.snapshot()).unwrap();
        for value in [-1,i32::from(u16::MAX)+1] {
            let before=world.snapshot();
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||world.record(Receipt::NerveEased {who:PlayerId(0),value,source:None},LocationId(0)))).is_err());
            assert_eq!(world.snapshot(),before);
            world.chronicle.last_mut().unwrap().value=value;
            assert!(World::restore(&content,&battle,&world.snapshot()).unwrap_err().contains("stress reading exceeds"));
            world.chronicle.last_mut().unwrap().value=i32::from(u16::MAX);
        }
    }

    fn reason(reference:ReasonRef,weight:i32)->Reason {Reason {reference,weight}}
    fn change()->Receipt {Receipt::IntentionChange {planner:PlayerId(0),active:0,method:None}}
    fn promise(world:&mut World)->CommitmentId {
        let id=CommitmentId(u32::try_from(world.standing.commitments.len()).unwrap());
        world.standing.commitments.push(crate::Commitment {receipt:None,id,created:world.time,created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Membership,window:Window {start:world.time,end:SimTime(60)},location:Some(LocationId(0)),obligations:Vec::new(),phase:crate::CPhase::Closed,via:None});
        world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise:id,expected_answer:None},LocationId(0));
        id
    }
    #[test]
    fn recording_a_later_event_keeps_a_sealed_commitments_earliest_receipt() {
        let mut world=world();let promise=promise(&mut world);
        let first=world.standing.commitments.get(promise.index()).unwrap().receipt.unwrap();
        world.standing.commitments.seal_all_terminal();
        let later=world.record(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0));
        assert!(first<later);
        assert_eq!(world.standing.commitments.get(promise.index()).unwrap().receipt,Some(first));
    }
    #[test]
    fn a_cause_may_cite_a_commitment_whose_receipt_is_sealed_and_not_resident() {
        let mut world=world();let promise=promise(&mut world);
        world.standing.commitments.seal_all_terminal();
        let upto=world.chronicle.len();world.chronicle.seal(upto,|_|false);
        assert!(world.chronicle.get(world.standing.commitments.get(promise.index()).unwrap().receipt.unwrap().index()).is_none());
        let event=world.record_with_causes(change(),LocationId(0),Some(Vec::new()),vec![reason(ReasonRef::Commitment(promise),23)],None);
        assert_eq!(world.chronicle[event.index()].reasons,vec![reason(ReasonRef::Commitment(promise),23)]);
    }
    fn rejection(world:&mut World,receipt:Receipt,terms:Vec<Reason>,causes:Vec<Reason>)->String {
        let before=world.snapshot();
        let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||world.record_with_causes(receipt,LocationId(0),Some(terms),causes,None))).expect_err("invalid causes must fail before recording an event");
        assert_eq!(world.snapshot(),before);
        panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|message|(*message).to_owned())).expect("receipt rejection has a message")
    }

    #[test]
    fn recording_keeps_reason_order_first_causal_weights_and_repeated_noncausal_terms() {
        let mut world=world();let promise=promise(&mut world);
        let first=world.record(change(),LocationId(0));let second=world.record(change(),LocationId(0));
        let adoption=world.record(Receipt::IntentionChange {planner:PlayerId(0),active:1,method:None},LocationId(0));
        world.players[0].mind.intention=Some(IntentionStatus {goal:0,method:MethodId(0),step:0,steps:FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:FixedVec::new(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:FixedVec::new()}).into();
        world.players[0].mind.intention.record_adoption(adoption);
        let memory=ReasonRef::Memory {about:PlayerId(1),slot:0};
        let terms=vec![reason(ReasonRef::Event(first),99),reason(memory.clone(),7),reason(ReasonRef::Commitment(promise),98),reason(memory.clone(),11),reason(ReasonRef::Event(second),37),reason(ReasonRef::Event(second),97)];
        let causes=vec![reason(ReasonRef::Event(first),13),reason(ReasonRef::Commitment(promise),29)];
        let event=world.record_with_causes(Receipt::CommitmentProposed {proposer:PlayerId(0),recipient:PlayerId(1),promise,expected_answer:None},LocationId(0),Some(terms),causes,None);
        assert_eq!(world.chronicle[event.index()].reasons,vec![reason(memory.clone(),7),reason(memory,11),reason(ReasonRef::Event(first),13),reason(ReasonRef::Commitment(promise),29),reason(ReasonRef::Event(second),37),reason(ReasonRef::Event(adoption),1000)]);
        assert!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").receipt.unwrap()<event);
    }

    #[test]
    fn empty_terms_filter_supplied_noncausal_reasons_and_keep_first_causal_weights() {
        let mut world=world();let promise=promise(&mut world);let prior=world.record(change(),LocationId(0));
        let causes=vec![reason(ReasonRef::Memory {about:PlayerId(1),slot:0},5),reason(ReasonRef::Event(prior),17),reason(ReasonRef::Trait(TraitId(0)),6),reason(ReasonRef::Event(prior),71),reason(ReasonRef::Commitment(promise),23)];
        let event=world.record_with_causes(change(),LocationId(0),Some(Vec::new()),causes,None);
        assert_eq!(world.chronicle[event.index()].reasons,vec![reason(ReasonRef::Event(prior),17),reason(ReasonRef::Commitment(promise),23)]);
    }

    #[test]
    fn supplied_causes_require_permission_before_noncausal_entries_are_filtered() {
        let mut world=world();
        let message=rejection(&mut world,Receipt::Misinformed {learner:PlayerId(0),teller:PlayerId(1),what:FactKey {kind:FactKindId(0),a:0,b:0},confidence:1,actual:0},Vec::new(),vec![reason(ReasonRef::Trait(TraitId(0)),1)]);
        assert_eq!(message,"chronicle `misinformed` receives causes without declaring `caused`");
    }

    #[test]
    fn recording_accepts_eight_distinct_causes_after_duplicates_and_rejects_nine() {
        let mut world=world();
        let prior:Vec<_>=(0..9).map(|_|world.record(change(),LocationId(0))).collect();
        let causes:Vec<_>=prior[..8].iter().chain(&prior[..8]).map(|&event|reason(ReasonRef::Event(event),1)).collect();
        let event=world.record_with_causes(change(),LocationId(0),Some(Vec::new()),causes,None);
        assert_eq!(world.chronicle[event.index()].reasons,prior[..8].iter().map(|&event|reason(ReasonRef::Event(event),1)).collect::<Vec<_>>());
        let causes=prior.iter().map(|&event|reason(ReasonRef::Event(event),1)).collect();
        assert_eq!(rejection(&mut world,change(),Vec::new(),causes),"chronicle `intention-change` records more than eight direct causes");
        let unknown=EventId(u32::try_from(world.chronicle.len()).unwrap());
        let causes=std::iter::once(reason(ReasonRef::Event(unknown),1)).chain(prior[..8].iter().map(|&event|reason(ReasonRef::Event(event),1))).collect();
        assert_eq!(rejection(&mut world,change(),Vec::new(),causes),"chronicle `intention-change` records more than eight direct causes");
    }

    #[test]
    fn recording_rejects_unknown_and_future_events_and_commitment_receipts() {
        let mut world=world();let promise=promise(&mut world);let prior=world.record(change(),LocationId(0));
        let unknown=EventId(u32::try_from(world.chronicle.len()).unwrap());
        for reference in [ReasonRef::Event(unknown),ReasonRef::Commitment(CommitmentId(promise.0+1))] {
            let expected=if matches!(reference,ReasonRef::Event(_)) {"chronicle `intention-change` cites an event that is not strictly earlier"}else{"chronicle `intention-change` cites a commitment with no earlier event"};
            assert_eq!(rejection(&mut world,change(),Vec::new(),vec![reason(reference,1)]),expected);
        }
        world.chronicle[prior.index()].time=SimTime(60);
        assert_eq!(rejection(&mut world,change(),Vec::new(),vec![reason(ReasonRef::Event(prior),1)]),"chronicle `intention-change` cites an event that is not strictly earlier");
        let receipt=world.standing.commitments.get(promise.index()).expect("commitment ID is valid").receipt.unwrap();world.chronicle[receipt.index()].time=SimTime(60);
        assert_eq!(rejection(&mut world,change(),Vec::new(),vec![reason(ReasonRef::Commitment(promise),1)]),"chronicle `intention-change` cites a commitment with no earlier event");
    }
}

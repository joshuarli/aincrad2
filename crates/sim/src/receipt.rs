//! Typed native chronicle payloads and their sole conversion to stored slots.

use a2_base::FixedVec;
use a2_base::ids::*;
use a2_content::{Content, ChronicleDomain, ChronicleValueType, runtime::ChronicleName};
use crate::state::{Combatant, DeathCause, FactKey, OStatus, BreakReason, ChronicleEvent};
use a2_protocol::{Reason, ReasonRef};
use crate::World;

trait ReceiptField {const TYPE:ChronicleValueType;}
impl ReceiptField for i32 {const TYPE:ChronicleValueType=ChronicleValueType::Number;}
impl ReceiptField for FactKey {const TYPE:ChronicleValueType=ChronicleValueType::Fact;}
impl<T:ReceiptField> ReceiptField for Option<T> {const TYPE:ChronicleValueType=T::TYPE;}
impl<const N:usize> ReceiptField for FixedVec<PlayerId,N> {
    const TYPE:ChronicleValueType={assert!(N>0&&N<=64);ChronicleValueType::Group {max:N as u8}};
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
id_values!(FactKindId=>Fact,LocationId=>Location,PlayerId=>Person,ItemId=>Item,ItemKindId=>ItemKind,CommitmentId=>Commitment,MonsterId=>Monster,BossId=>Boss,CareerId=>Career,GoalKindId=>Goal,ConditionId=>Condition,PastimeId=>Pastime,TraitId=>Trait,QuestId=>Quest,SkillId=>Skill,WaterId=>Water,ChestId=>Chest,DwellingId=>Dwelling,TrapId=>Trap,RoomId=>HiddenRoom,PatternId=>Pattern,MethodId=>Method,RecipeId=>Recipe,HabitId=>Habit,FeastDayId=>Feast,ExpeditionId=>Expedition,StoryletId=>Storylet,StressCauseId=>StressCause,NerveEntryId=>NerveEntry,DeedKindId=>Deed,FortuneKindId=>Fortune,MomentId=>Moment,GroupId=>Group);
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
        let offset=match self {Self::Combatant(target)=>return target.raw(content),Self::Trap=>0,Self::Bleeding=>1,Self::Infection=>2,Self::Unknown=>3};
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

fn deduplicate_causal_reasons(reasons:&mut Vec<Reason>) {
    let mut seen=Vec::<ReasonRef>::new();
    reasons.retain(|reason|match &reason.reference {
        reference @ (ReasonRef::Event(_)|ReasonRef::Commitment(_))=>if seen.contains(reference){false}else{seen.push(reference.clone());true},
        _=>true,
    });
}

impl World {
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
        self.record_with_consequence_context(receipt,location,reasons,causes,decision_actor,None)
    }
    pub(crate) fn record_obligation(&mut self,receipt:Receipt,location:LocationId,status:&OStatus)->EventId {
        let broken_word=match status {OStatus::Broken(reason)=>Some(reason),_=>None};
        self.record_with_consequence_context(receipt,location,None,Vec::new(),None,broken_word)
    }
    fn record_with_consequence_context(&mut self,receipt:Receipt,location:LocationId,reasons:Option<Vec<Reason>>,causes:Vec<Reason>,decision_actor:Option<PlayerId>,broken_word:Option<&BreakReason>)->EventId {
        let Payload {name,actors,item,commitment,fact,value,second}=receipt.into_payload(&self.content);
        let kind=self.content.runtime.chronicle(name).unwrap_or_else(||panic!("missing chronicle kind {}",name.name()));
        let definition=&self.content.chronicle_kinds[kind.index()];
        let id=EventId(u32::try_from(self.chronicle.len()).expect("chronicle fits"));
        let decision_actor=self.decision_actor(&definition.schema,&actors,decision_actor);
        let terms=reasons.unwrap_or_else(||decision_actor.or_else(||actors.first().copied()).and_then(|id|self.players[id.index()].mind.intention.as_ref()).map(|intention|intention.reasons.iter().cloned().collect()).unwrap_or_default());
        assert!(definition.schema.caused||causes.is_empty(),"chronicle `{}` receives causes without declaring `caused`",definition.name);
        let mut reasons=Vec::new();let mut direct_causes=causes;
        for reason in terms {
            if matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_)) {if definition.schema.caused {direct_causes.push(reason);}}
            else {reasons.push(reason);}
        }
        reasons.extend(direct_causes.into_iter().filter(|reason|matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))));
        if let Some(actor)=decision_actor && let Some(event)=self.players.get(actor.index()).and_then(|player|player.mind.intention.receipt()) {
            reasons.push(Reason {reference:ReasonRef::Event(event),weight:1000});
        }
        deduplicate_causal_reasons(&mut reasons);
        // What happens to people who are out belongs to their outing, and where it is a kind of thing a log tells, goes into it.
        let expedition=actors.iter().find_map(|actor|self.players[actor.index()].expedition);
        self.validate_record_schema(kind,&actors,item,commitment,fact,value,second,&reasons);
        self.chronicle.push(ChronicleEvent {id,time:self.time,kind,actors,location,reasons,item,commitment,fact,value,second,expedition});
        // Establish the promise's receipt before consequences can cite it.
        if let Some(commitment)=commitment {
            let held=&mut self.standing.commitments[commitment.index()];
            if held.receipt.is_none_or(|prior|(self.chronicle[prior.index()].time,prior)>(self.time,id)) {held.receipt=Some(id);}
        }
        if let Some(expedition)=expedition {self.expedition_event(expedition,name,id,value);}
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
        let group=schema.roles.iter().find_map(|role|match role.value_type {a2_content::ChronicleValueType::Group {max}=>Some((role.optional,max)),_=>None});
        let singles=schema.roles.iter().filter(|role|matches!(role.value_type,a2_content::ChronicleValueType::Id(_))).count();
        let required_singles=schema.roles.iter().filter(|role|!role.optional&&matches!(role.value_type,a2_content::ChronicleValueType::Id(_))).count();
        let max_actors=singles+usize::from(group.map_or(0,|(_,max)|max));
        let min_actors=required_singles;
        assert!((min_actors..=max_actors).contains(&actors.len()),"chronicle `{}` has {} actors; its schema allows {min_actors}..={max_actors}",definition.name,actors.len());
        assert!(actors.iter().all(|actor|actor.index()<self.players.len()),"chronicle `{}` names an unknown actor",definition.name);
        if let Some((_,max))=group {assert!(actors.len().saturating_sub(singles)<=usize::from(max),"chronicle `{}` exceeds its group role bound",definition.name);}
        let has_item=schema.fields.iter().any(|field|matches!(field.slot,a2_content::ChronicleFieldSlot::Item|a2_content::ChronicleFieldSlot::ItemKind));
        let item_required=schema.fields.iter().any(|field|matches!(field.slot,a2_content::ChronicleFieldSlot::Item|a2_content::ChronicleFieldSlot::ItemKind)&&!field.optional);
        assert!(!item_required||item.is_some(),"chronicle `{}` is missing its required item",definition.name);
        assert!(item.is_none()||has_item,"chronicle `{}` carries an undeclared item",definition.name);
        if let Some(item)=item {assert!(item.index()<self.items.len(),"chronicle `{}` names an unknown item",definition.name);}
        let has_commitment=schema.fields.iter().any(|field|field.slot==a2_content::ChronicleFieldSlot::Commitment);
        let commitment_required=schema.fields.iter().any(|field|field.slot==a2_content::ChronicleFieldSlot::Commitment&&!field.optional);
        assert!(!commitment_required||commitment.is_some(),"chronicle `{}` is missing its required commitment",definition.name);
        assert!(commitment.is_none()||has_commitment,"chronicle `{}` carries an undeclared commitment",definition.name);
        if let Some(commitment)=commitment {assert!(commitment.index()<self.standing.commitments.len(),"chronicle `{}` names an unknown commitment",definition.name);}
        let has_fact=schema.fields.iter().any(|field|field.slot==a2_content::ChronicleFieldSlot::Fact);
        let fact_required=schema.fields.iter().any(|field|field.slot==a2_content::ChronicleFieldSlot::Fact&&!field.optional);
        assert!(!fact_required||fact.is_some(),"chronicle `{}` is missing its required fact",definition.name);
        assert!(fact.is_none()||has_fact,"chronicle `{}` carries an undeclared fact",definition.name);
        if let Some(fact)=fact {assert!(fact.kind.index()<self.content.facts.len(),"chronicle `{}` names an unknown fact kind",definition.name);}
        let has_value=schema.fields.iter().any(|field|field.slot==a2_content::ChronicleFieldSlot::Value);
        let has_second=schema.fields.iter().any(|field|field.slot==a2_content::ChronicleFieldSlot::Second);
        let second_required=schema.fields.iter().any(|field|field.slot==a2_content::ChronicleFieldSlot::Second&&!field.optional);
        assert!(has_value||value==0,"chronicle `{}` has an undeclared primary number",definition.name);
        assert!(!second_required||second.is_some(),"chronicle `{}` is missing its required second number",definition.name);
        assert!(second.is_none()||has_second,"chronicle `{}` has an undeclared second number",definition.name);
        for field in &schema.fields {
            let raw=match field.slot {a2_content::ChronicleFieldSlot::Value=>Some(value),a2_content::ChronicleFieldSlot::Second=>second,_=>None};
            let (Some(raw),a2_content::ChronicleValueType::Id(domain))=(raw,field.value_type) else {continue;};
            let id=u32::try_from(raw).expect("typed chronicle ids are nonnegative");
            let len=self.content.domain_len(domain).unwrap_or_else(||match domain {
                a2_content::ChronicleDomain::Person=>self.players.len(),a2_content::ChronicleDomain::Item=>self.items.len(),a2_content::ChronicleDomain::Commitment=>self.standing.commitments.len(),
                a2_content::ChronicleDomain::Group=>self.groups.len(),
                a2_content::ChronicleDomain::Expedition=>usize::try_from(self.expedition_count).expect("expedition count fits usize"),
                _=>unreachable!("every other domain is the pack's"),
            });
            assert!(usize::try_from(id).expect("chronicle ids fit usize")<len,"chronicle `{}` field `{}` names an unknown {} id {id}",definition.name,field.name,domain.name());
        }
        let causal=reasons.iter().filter(|reason|matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))).collect::<Vec<_>>();
        assert!(schema.caused||causal.is_empty(),"chronicle `{}` records causes without declaring `caused`",definition.name);
        assert!(causal.len()<=8,"chronicle `{}` records more than eight direct causes",definition.name);
        let id=EventId(u32::try_from(self.chronicle.len()).expect("chronicle fits"));
        for reason in causal {
            match reason.reference {
                ReasonRef::Event(prior)=>assert!(self.chronicle.get(prior.index()).is_some_and(|event|event.id==prior&&(event.time,event.id)<(self.time,id)),"chronicle `{}` cites an event that is not strictly earlier",definition.name),
                ReasonRef::Commitment(prior)=>assert!(self.standing.commitments.get(prior.index()).and_then(|commitment|commitment.receipt).and_then(|receipt|self.chronicle.get(receipt.index()).filter(|event|event.id==receipt)).is_some_and(|event|event.commitment==Some(prior)&&(event.time,event.id)<(self.time,id)),"chronicle `{}` cites a commitment with no earlier event",definition.name),
                _=>unreachable!("only event and commitment references are causal"),
            }
        }
    }
}

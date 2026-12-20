//! Existing strain declared on chronicle kinds, applied in authored order.

use a2_base::ids::{EventId, PlayerId};
use a2_content::{ChronicleConsequence, ChronicleValueType, StrainAmount, StrainWhen};
use crate::state::BreakReason;
use crate::World;

impl World {
    pub(crate) fn chronicle_consequences(&mut self,event:EventId,broken_word:Option<&BreakReason>) {
        let kind=self.chronicle[event.index()].kind;
        if self.content.chronicle_kinds[kind.index()].consequences.is_empty() {return;}
        let content=self.content.clone();
        let definition=&content.chronicle_kinds[kind.index()];
        for &consequence in &definition.consequences {
            match consequence {
                ChronicleConsequence::Luck {role,amount}=>{
                    let actors=self.consequence_people(event,role);
                    for person in actors {self.witness_luck(event,person,amount);}
                },
                ChronicleConsequence::Deed {role,kind}=>{
                    if matches!(broken_word,Some(BreakReason::InsufficientCol|BreakReason::GoodsUnavailable)) {continue;}
                    let actors=self.consequence_people(event,role);
                    for person in actors {self.witness_deed(event,person,kind);}
                },
                // Who knows of a private act is settled only after it is recorded, so its incidents are
                // given where its deed and its memories are, to the same people.
                ChronicleConsequence::Incident {..}=>{},
                ChronicleConsequence::Karma {role,amount}=>{
                    if matches!(broken_word,Some(BreakReason::InsufficientCol|BreakReason::GoodsUnavailable)) {continue;}
                    let actors=self.consequence_people(event,role);
                    for person in actors {let state=&mut self.players[person.index()].renown;state.karma=(i32::from(state.karma)+i32::from(amount)).clamp(-i32::from(content.renown.karma_limit),i32::from(state.ceiling)) as i16;}
                },
                ChronicleConsequence::Ease {role,amount,cause}=>{let start=usize::from(role);let end=if matches!(definition.schema.roles[start].value_type,ChronicleValueType::Group {..}) {self.chronicle[event.index()].actors.len()} else {start+1};for at in start..end {if let Some(&person)=self.chronicle[event.index()].actors.get(at) {self.ease_nerve_caused(person,amount,cause,Some(event));}}},
                ChronicleConsequence::Strain {role,cause,amount,when}=>{
                    let role=usize::from(role);
                    let actors=&self.chronicle[event.index()].actors;
                    let start=role.min(actors.len());
                    let end=match definition.schema.roles[role].value_type {
                        ChronicleValueType::Group {..}=>actors.len(),
                        _=>(start+1).min(actors.len()),
                    };
                    for at in start..end {
                        let person=self.chronicle[event.index()].actors[at];
                        if !self.strain_applies(event,person,when,broken_word) {continue;}
                        let amount=match amount {StrainAmount::Rule=>i64::from(content.leisure.strain_of(cause)),StrainAmount::Value=>i64::from(self.chronicle[event.index()].value)};
                        self.strain_by_caused(person,cause,amount,Some(event));
                    }
                },
            }
        }
    }
    fn consequence_people(&self,event:EventId,role:u8)->Vec<PlayerId> {
        let event=&self.chronicle[event.index()];let definition=&self.content.chronicle_kinds[event.kind.index()];let start=usize::from(role).min(event.actors.len());
        let end=if matches!(definition.schema.roles[usize::from(role)].value_type,ChronicleValueType::Group {..}) {event.actors.len()} else {(start+1).min(event.actors.len())};
        event.actors[start..end].to_vec()
    }
    fn strain_applies(&self,event:EventId,person:PlayerId,when:StrainWhen,broken_word:Option<&BreakReason>)->bool {
        if when==StrainWhen::Always {return true;}
        let event=&self.chronicle[event.index()];
        let breaker=event.actors[0];
        let commitment=&self.standing.commitments.get(event.commitment.expect("promise strain has a commitment").index()).expect("commitment ID is valid");
        let Some(reason)=broken_word else {return false;};
        let came=|who:PlayerId|commitment.location==Some(self.players[who.index()].body.location);
        if *reason==BreakReason::NoShow&&came(breaker) {return false;}
        match when {
            StrainWhen::BrokenWord=>!matches!(reason,BreakReason::InsufficientCol|BreakReason::GoodsUnavailable),
            StrainWhen::Debt=>*reason==BreakReason::InsufficientCol,
            StrainWhen::LetDown=>!matches!(reason,BreakReason::InsufficientCol|BreakReason::GoodsUnavailable)&&(*reason!=BreakReason::NoShow||came(person)),
            StrainWhen::Always=>unreachable!(),
        }
    }
}

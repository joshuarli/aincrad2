//! Existing strain declared on chronicle kinds, applied in authored order.

use a2_base::ids::{EventId, PlayerId};
use a2_content::{ChronicleConsequence, ChronicleValueType, StrainAmount, StrainWhen};
use crate::state::BreakReason;
use crate::World;

impl World {
    pub(crate) fn chronicle_consequences(&mut self,event:EventId,broken_word:Option<&BreakReason>) {
        let content=self.content.clone();
        let kind=self.chronicle[event.index()].kind;
        let definition=&content.chronicle_kinds[kind.index()];
        for &consequence in &definition.consequences {
            match consequence {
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
                        self.strain_by(person,cause,amount);
                    }
                },
            }
        }
    }
    fn strain_applies(&self,event:EventId,person:PlayerId,when:StrainWhen,broken_word:Option<&BreakReason>)->bool {
        if when==StrainWhen::Always {return true;}
        let event=&self.chronicle[event.index()];
        let breaker=event.actors[0];
        let commitment=&self.standing.commitments[event.commitment.expect("promise strain has a commitment").index()];
        let Some(reason)=broken_word else {return false;};
        let came=|who:PlayerId|commitment.location==Some(self.players[who.index()].body.location);
        if *reason==BreakReason::NoShow&&came(breaker) {return false;}
        match when {
            StrainWhen::BrokenWord=>*reason!=BreakReason::InsufficientCol,
            StrainWhen::Debt=>*reason==BreakReason::InsufficientCol,
            StrainWhen::LetDown=>*reason!=BreakReason::NoShow||came(person),
            StrainWhen::Always=>unreachable!(),
        }
    }
}

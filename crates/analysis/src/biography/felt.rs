//! A feeling told beside a line of a life: only where the person's own event, close to the line's
//! event, records it, and only in the words the telling pack authors.
use std::collections::BTreeSet;
use a2_base::{calibration::highlights as weigh,ids::{EventId,PlayerId}};
use a2_content::runtime::ChronicleName;
use crate::{highlights::{self,Felt},told::{Entity,Told}};
use super::{BiographyLine,Context};

impl Context<'_> {
    /// What the person felt close to the event a line is about, if any event of theirs records it. A
    /// line that is itself a reaction, or a death, has its feeling in its own words.
    pub(super) fn felt_near(&self,player:PlayerId,line:&BiographyLine)->Option<Felt> {
        if line.tally {return None;}
        let anchor=self.lead(line)?;
        // A feeling is told beside what put something at stake, and only one the pack has words for.
        if self.stakes(anchor)<weigh::MANDATORY_STAKES||self.is_reaction(anchor)||self.content.runtime.chronicle_name(anchor.kind)==Some(ChronicleName::Death) {return None;}
        let sayable=|felt:&Felt|felt.cause().is_none_or(|cause|self.has(&format!("felt-cause-{}",self.content.stress_causes[cause.index()].name)));
        highlights::felt_near(self.content,player,self.events[player.index()].iter().map(|(event,_)|*event),anchor,sayable)
    }
    /// The line with its felt clause, where it has one; the clause's event is among what the line rests on.
    pub(super) fn felt(&self,player:PlayerId,mut line:BiographyLine,told:&mut BTreeSet<EventId>)->BiographyLine {
        let Some(felt)=self.felt_near(player,&line).filter(|felt|!told.contains(&felt.event())) else {return line;};
        told.insert(felt.event());
        let mut told=Told {text:std::mem::take(&mut line.text),mentions:std::mem::take(&mut line.mentions)};
        told.push(" ");
        told.push(self.felt_told(felt));
        line.text=told.text;line.mentions=told.mentions;
        if !line.evidence.contains(&felt.event()) {line.evidence.push(felt.event());}
        line.felt=Some(felt);
        line
    }
    /// A cause of strain or relief as a noun phrase, in the pack's words.
    pub(super) fn cause_phrase(&self,cause:a2_base::ids::StressCauseId)->Told {
        let name=&self.content.stress_causes[cause.index()].name;
        self.authored(&format!("felt-cause-{name}")).text.as_str().into()
    }
    fn felt_told(&self,felt:Felt)->Told {
        match felt {
            Felt::Broke {entry,cause,..}=>{
                let mark=&self.content.traits[self.content.nerve_entries[entry.index()].mark.index()];
                self.template("felt-broke",&[("{cause}",self.cause_phrase(cause)),("{mark}",Told::naming(&mark.title.to_lowercase(),Entity::Trait(mark.id)))])
            }
            Felt::Held {cause,..}=>self.template("felt-held",&[("{cause}",self.cause_phrase(cause))]),
            Felt::Mourned {of,..}=>self.template("felt-mourned",&[("{other}",self.player(of))]),
            Felt::Strain {to,cause,..}=>self.template("felt-strain",&[("{level}",self.content.nerve.levels[usize::from(to)-1].title.as_str().into()),("{cause}",self.cause_phrase(cause))]),
            Felt::Steadied {by,..}=>self.template("felt-steadied",&[("{other}",self.player(by))]),
            Felt::Eased {cause,..}=>self.template("felt-eased",&[("{cause}",self.cause_phrase(cause))]),
        }
    }
}

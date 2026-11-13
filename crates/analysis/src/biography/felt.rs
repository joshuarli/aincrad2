//! A feeling told beside a line of a life: only where the person's own event, close to the line's
//! event, records it, and only in the words the telling pack authors.
use std::collections::BTreeSet;
use a2_base::ids::{EventId,PlayerId};
use a2_content::runtime::ChronicleName;
use a2_sim::state::Life;
use crate::{highlights::Felt,told::{Entity,Told}};
use super::{BiographyLine,Context};

/// How close to the person's death a nerve easing is taken to be of that death.
const EASED_NEAR_DEATH_MINUTES:u32=60;

impl Context<'_> {
    /// What the person felt close to the event a line is about, if any event of theirs records it. A
    /// line that is itself a reaction, or a death, has its feeling in its own words.
    pub(super) fn felt_near(&self,player:PlayerId,line:&BiographyLine)->Option<Felt> {
        if line.tally {return None;}
        let id=*line.evidence.first()?;
        let anchor=self.life_context.anchors.get(id.index())?;
        let kind=anchor.kind?;
        if self.reaction_kind(kind)||self.content.runtime.chronicle_name(kind)==Some(ChronicleName::Death) {return None;}
        let widowing=(self.content.runtime.chronicle_name(kind)==Some(ChronicleName::Widowed)).then(||self.life_context.widowed.binary_search_by_key(&id,|(event,_)|*event).ok().map(|at|self.life_context.widowed[at].1)).flatten();
        let sayable=|felt:&Felt|!matches!(felt,Felt::Mourned {of,..} if Some(*of)==widowing)&&felt.cause().is_none_or(|cause|self.has(&format!("felt-cause-{}",self.content.stress_causes[cause.index()].name)));
        self.own.felt_near(player,id,anchor,sayable)
    }
    /// The feeling a line is itself, where its lead event is a recorded reaction of the person's: a break or a hold, a
    /// mourning, a heartening. The line says it in its own words, so it has no clause beside it, and the event it rests on is the feeling's.
    pub(super) fn own_felt(&self,player:PlayerId,line:&BiographyLine)->Option<Felt> {
        if line.tally {return None;}
        let kind=line.evidence.first().and_then(|id|self.event_kind(*id))?;
        if !self.reaction_kind(kind) {return None;}
        self.own.lead_felt(player,*line.evidence.first()?)
            .filter(|felt|felt.cause().is_none_or(|cause|self.has(&format!("felt-cause-{}",self.content.stress_causes[cause.index()].name))))
    }
    /// The line with its felt clause, where it has one; the clause's event is among what the line rests on.
    /// `told` is the events whose feeling the life has told, and `said` the clauses it has said: the same feeling in the same words is not said twice.
    pub(super) fn felt(&self,player:PlayerId,mut line:BiographyLine,told:&mut BTreeSet<EventId>,said:&mut BTreeSet<String>)->BiographyLine {
        let Some(felt)=self.felt_near(player,&line).filter(|felt|!told.contains(&felt.event())).filter(|felt|!self.eased_over_a_death(player,*felt,&line)) else {return line;};
        // "There" is said only where the line names a place and the feeling was recorded in it; otherwise the feeling is said as around then.
        let named_place=line.mentions.iter().any(|mention|matches!(mention.entity,Entity::Location(_)));
        let there=named_place&&line.evidence.first().and_then(|id|self.event_anchor(*id)).zip(self.event_anchor(felt.event())).is_some_and(|(anchor,own)|own.location==anchor.location||own.expedition.is_some()&&own.expedition==anchor.expedition);
        // Beside a widowing the death a nerve gave way or held under is the spouse's: the one friend who died then.
        let spouse=line.evidence.first().and_then(|id|self.event_kind(*id)).is_some_and(|kind|self.content.runtime.chronicle_name(kind)==Some(ChronicleName::Widowed));
        let clause=self.felt_told(felt,there,spouse);
        if !said.insert(clause.text.clone()) {return line;}
        told.insert(felt.event());
        let mut told=Told {text:std::mem::take(&mut line.text),mentions:std::mem::take(&mut line.mentions)};
        told.push(" ");
        told.push(clause);
        line.text=told.text;line.mentions=told.mentions;
        if !line.evidence.contains(&felt.event()) {line.evidence.push(felt.event());}
        line.felt=Some(felt);
        line
    }
    /// Whether a feeling is a nerve easing said beside a line of the hour of the person's own death, or of an easing in that hour: relief
    /// said over the fight a life ended in is a feeling the dead one did not live to have.
    fn eased_over_a_death(&self,player:PlayerId,felt:Felt,line:&BiographyLine)->bool {
        let Life::Dead {at,..}=self.world.players[player.index()].life else {return false;};
        let Felt::Eased {..}=felt else {return false;};
        let near=|anchor:&crate::highlights::FeelingAnchor|anchor.time.0.abs_diff(at.0)<=EASED_NEAR_DEATH_MINUTES;
        self.event_anchor(felt.event()).is_some_and(near)||line.evidence.first().and_then(|id|self.event_anchor(*id)).is_some_and(near)
    }
    /// A cause of strain or relief as a noun phrase, in the pack's words.
    pub(super) fn cause_phrase(&self,cause:a2_base::ids::StressCauseId)->Told {
        let name=&self.content.stress_causes[cause.index()].name;
        self.authored(&format!("felt-cause-{name}")).text.as_str().into()
    }
    fn felt_told(&self,felt:Felt,there:bool,spouse:bool)->Told {
        let named=|name:&str|if there {name.to_owned()} else {format!("{name}-around")};
        let cause_phrase=|cause:a2_base::ids::StressCauseId|if spouse&&self.content.stress_causes[cause.index()].name=="friend-died" {self.authored("felt-cause-spouse-died").text.as_str().into()} else {self.cause_phrase(cause)};
        match felt {
            Felt::Broke {entry,cause,..}=>{
                let mark=&self.content.traits[self.content.nerve_entries[entry.index()].mark.index()];
                self.template(&named("felt-broke"),&[("{cause}",cause_phrase(cause)),("{mark}",Told::naming(&mark.title.to_lowercase(),Entity::Trait(mark.id)))])
            }
            Felt::Held {cause,..}=>self.template(&named("felt-held"),&[("{cause}",cause_phrase(cause))]),
            Felt::Mourned {of,..}=>self.template("felt-mourned",&[("{other}",self.player(of))]),
            Felt::Strain {to,cause,..}=>self.template("felt-strain",&[("{level}",self.content.nerve.levels[usize::from(to)-1].title.as_str().into()),("{cause}",cause_phrase(cause))]),
            Felt::Steadied {by,..}=>self.template(&named("felt-steadied"),&[("{other}",self.player(by))]),
            Felt::Eased {cause,..}=>self.template(&named("felt-eased"),&[("{cause}",cause_phrase(cause))]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use a2_base::{SimTime,ids::LocationId};
    use a2_content::runtime::ChronicleName;
    use a2_sim::state::ChronicleEvent;
    use crate::{biography::{self,Context},highlights,history};

    #[test]
    fn own_reaction_feelings_match_reader_and_need_no_segment_reopen() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=3;
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let rung=content.nerve.levels.iter().map(|level|i32::from(level.at)).find(|at|*at>0).unwrap();
        let event=|id,time,name,actors:Vec<PlayerId>,value,second|ChronicleEvent {id:EventId(id),time:SimTime(time),kind:content.runtime.chronicle(name).unwrap(),actors,location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,fact:None,value,second,expedition:None};
        use ChronicleName::*;
        whole.chronicle=vec![
            event(0,10,NerveStrained,vec![PlayerId(0)],rung,Some(0)),
            event(1,10,Broke,vec![PlayerId(0),PlayerId(0)],0,Some(0)),
            event(2,10,Held,vec![PlayerId(1),PlayerId(0)],0,Some(0)),
            event(3,10,Grief,vec![PlayerId(0),PlayerId(1)],0,None),
            event(4,9,Heartened,vec![PlayerId(1),PlayerId(0)],0,None),
            event(5,11,Confided,vec![PlayerId(0),PlayerId(1)],0,None),
            event(6,12,NerveEased,vec![PlayerId(0)],0,Some(0)),
            event(7,12,Broke,vec![PlayerId(2)],0,None),
            event(8,12,Held,vec![PlayerId(0)],0,Some(0)),
            event(9,12,BossAttempt,vec![PlayerId(0)],0,None),
        ].into();
        let mut sealed=whole.clone();sealed.chronicle.seal(5,|event|event.id==EventId(3));sealed.chronicle.seal(10,|_|false);
        let mut sparse=whole.clone();sparse.chronicle[9].id=EventId(50);
        let mut sparse_sealed=sparse.clone();sparse_sealed.chronicle.seal(5,|_|false);sparse_sealed.chronicle.seal(10,|_|false);
        let mut shifted=whole.clone();shifted.chronicle[1].id=EventId(3);shifted.chronicle[3].id=EventId(1);shifted.chronicle[9].id=EventId(50);
        let mut shifted_sealed=shifted.clone();shifted_sealed.chronicle.seal(5,|_|false);shifted_sealed.chronicle.seal(10,|_|false);
        let mut shifted_kept=shifted.clone();shifted_kept.chronicle.seal(5,|event|event.id==EventId(1));shifted_kept.chronicle.seal(10,|_|false);
        let mut duplicate=whole.clone();duplicate.chronicle[1].id=EventId(3);duplicate.chronicle[2].id=EventId(3);
        let mut duplicate_sealed=duplicate.clone();duplicate_sealed.chronicle.seal(5,|event|event.id==EventId(3));duplicate_sealed.chronicle.seal(10,|_|false);
        for source in [&whole,&sealed,&sparse,&sparse_sealed,&shifted,&shifted_sealed,&shifted_kept,&duplicate,&duplicate_sealed] {
            let recall=vec![BTreeSet::new();source.players.len()];let cognition=hashbrown::HashMap::new();
            let histories=vec![Vec::new();source.players.len()];
            let all:Vec<_>=source.chronicle.held(..).map(|event|event.into_owned()).collect();
            for omit_causes in [false,true] {
                let mut templates:hashbrown::HashMap<_,_>=source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
                if omit_causes {templates.retain(|name,_|!name.starts_with("felt-cause-"));}
                let context=Context {life_context:biography::LifeContext::new(source,&content),nerve:biography::nerve::NerveIndex::read(source,&content),promise_outcomes:biography::fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates,events:&histories,recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(source),clears:crate::floors::clears(source,&content),ledgers:biography::work::Ledgers::read(source,&content),outings:crate::outings::Outings::new(source,&content),couples:biography::couple::Couples::new(source,&content),floor:i32::MIN,reads:biography::reading_kinds(&content),cognition:&cognition};
                let mut found=0;
                for person in (0..3).map(PlayerId) {
                    let own=highlights::OwnEvents::new(all.iter().filter(|event|event.actors.contains(&person)));
                    for id in (0..11).chain([50,u32::MAX]) {
                        for tally in [false,true] {
                            let line=BiographyLine {from:SimTime(10),to:SimTime(10),text:String::new(),mentions:Vec::new(),evidence:vec![EventId(id)],tally,felt:None};
                            let expected=if tally {None} else {source.chronicle.reader().get(id as usize).filter(|event|event.id==EventId(id)).filter(|event|context.reaction_kind(event.kind)).and_then(|event|highlights::felt_of(&content,person,&own,event)).filter(|felt|felt.cause().is_none_or(|cause|context.has(&format!("felt-cause-{}",content.stress_causes[cause.index()].name))))};
                            if std::ptr::eq(source,&whole)&&person==PlayerId(0)&&id==1&&!tally {assert_eq!(expected.is_some(),!omit_causes);}
                            if std::ptr::eq(source,&shifted_kept)&&person==PlayerId(0)&&id==1&&!tally {assert!(matches!(expected,Some(Felt::Mourned {of:PlayerId(1),event:EventId(1),..})));}
                            if std::ptr::eq(source,&shifted_sealed)&&id==1 {assert_eq!(expected,None);}
                            found+=usize::from(expected.is_some());
                            let _borrow=context.reader.borrow();
                            assert_eq!(context.own_felt(person,&line),expected,"id={id} person={person:?} tally={tally} omitted={omit_causes} sealed={}",source.chronicle.is_sealed());
                        }
                    }
                }
                assert!(found>0,"the oracle must exercise recorded feelings");
                let empty=BiographyLine {from:SimTime(10),to:SimTime(10),text:String::new(),mentions:Vec::new(),evidence:Vec::new(),tally:false,felt:None};
                assert_eq!(context.own_felt(PlayerId(0),&empty),None);
            }
        }
    }
}

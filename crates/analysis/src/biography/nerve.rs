//! A nerve chapter reads recorded crossings and relief, never today's memory ring.
use a2_base::ids::PlayerId;
use a2_content::runtime::ChronicleName;
use super::{BiographyLine,Context};

#[derive(Clone,Copy)]
struct Test {id:a2_base::ids::EventId,time:a2_base::SimTime,value:i32,held:bool}

#[derive(Default)]
struct Person {tests:Vec<Test>,confided:Option<usize>,turned_back:Option<usize>,pushed_on:Option<usize>}

pub(super) struct NerveIndex {people:Vec<Person>}
pub(super) struct NerveBuilder {people:Vec<Person>,reads:Vec<bool>}
impl NerveBuilder {
    pub(super) fn new(people:usize,content:&a2_content::Content)->Self {
        Self {reads:super::reading_kinds(content),people:(0..people).map(|_|Person::default()).collect()}
    }
    pub(super) fn push(&mut self,content:&a2_content::Content,position:usize,event:&a2_sim::state::ChronicleEvent) {
        if !self.reads[event.kind.index()] {return;}
        match content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::Broke|ChronicleName::Held)=>if let Some(person)=event.actors.first() {
                self.people[person.index()].tests.push(Test {id:event.id,time:event.time,value:event.value,held:content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Held)});
            },
            Some(ChronicleName::Confided)=>if let Some(person)=event.actors.first() {self.people[person.index()].confided=Some(position);},
            Some(ChronicleName::TurnedBack)=>if let Some(person)=event.actors.get(1) {self.people[person.index()].turned_back=Some(position);},
            Some(ChronicleName::PushedOn)=>if let Some(person)=event.actors.get(1) {self.people[person.index()].pushed_on=Some(position);},
            _=>{}
        }
    }
    pub(super) fn finish(self)->NerveIndex {NerveIndex {people:self.people}}
}
impl NerveIndex {
    #[cfg(test)]
    pub(super) fn read(world:&a2_sim::World,content:&a2_content::Content)->Self {
        let mut builder=NerveBuilder::new(world.players.len(),content);
        for (position,event) in world.chronicle.held(..).enumerate() {builder.push(content,position,&event);}
        builder.finish()
    }
}

impl Context<'_> {
    pub(super) fn nerve_chapter(&self,id:PlayerId,told:&std::collections::BTreeSet<a2_base::ids::EventId>)->Vec<BiographyLine> {
        let person=&self.nerve.people[id.index()];
        let tests=&person.tests;
        let mut lines=Vec::new();
        if let (Some(first),Some(last))=(tests.first(),tests.last()) {
            let held=tests.iter().filter(|event|event.held).count();
            let highest=tests.iter().map(|event|self.content.nerve_entries[usize::try_from(event.value).expect("nerve entry fits")].level).max().expect("at least one test");
            let marks=self.list(tests.iter().map(|event|self.content.nerve_entries[usize::try_from(event.value).expect("nerve entry fits")].mark).collect::<std::collections::BTreeSet<_>>().into_iter().take(2).map(|kind|crate::told::Told::naming(&self.content.traits[kind.index()].title.to_lowercase(),crate::told::Entity::Trait(kind))));
            lines.push(self.told_with_lead(first.time,last.time,if tests.iter().any(|event|told.contains(&event.id)) {"biography-nerve-level"} else if held==0 {"biography-nerve-course-broke"} else if held==tests.len() {"biography-nerve-course-held"} else {"biography-nerve-course"},vec![("{level}",crate::scales::numeral(highest).into()),("{breaks}",self.times(tests.len()-held)),("{holds}",self.times(held)),("{marks}",marks)],tests.iter().map(|event|event.id).collect(),None).line);
        }
        for position in [person.confided,person.turned_back,person.pushed_on].into_iter().flatten() {
            let event=self.event_at(position).expect("nerve event is recorded");
            if let Some((line,_))=self.leisure_turn(&event,id,self.kind(&event),id) {lines.push(line.line);}
        }
        lines.sort_by_key(|line|(line.from,line.evidence.first().copied()));lines
    }
}

#[cfg(test)]
mod tests {
    use a2_base::{ids::*,SimTime};
    use a2_sim::state::ChronicleEvent;
    use crate::biography::{BiographyIndex,BiographyLine};
    use a2_content::runtime::ChronicleName;
    impl super::Context<'_> {
    fn reference_chapter(&self,id:PlayerId,told:&std::collections::BTreeSet<a2_base::ids::EventId>)->Vec<BiographyLine> {
        let (mut tests,mut confided,mut turned_back,mut pushed_on)=(Vec::new(),None,None,None);
        for (event,_) in self.events[id.index()].iter().filter(|(event,_)|self.reads[event.kind.index()]) {
            let name=self.content.runtime.chronicle_name(event.kind);
            if event.actors.first()==Some(&id) {
                match name {
                    Some(ChronicleName::Broke|ChronicleName::Held)=>tests.push(*event),
                    Some(ChronicleName::Confided)=>confided=Some(*event),
                    _=>{}
                }
            }
            if event.actors.get(1)==Some(&id) {
                match name {
                    Some(ChronicleName::TurnedBack)=>turned_back=Some(*event),
                    Some(ChronicleName::PushedOn)=>pushed_on=Some(*event),
                    _=>{}
                }
            }
        }
        let mut lines=Vec::new();
        if let (Some(first),Some(last))=(tests.first(),tests.last()) {
            let held=tests.iter().filter(|event|self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Held)).count();
            let highest=tests.iter().map(|event|self.content.nerve_entries[usize::try_from(event.value).expect("nerve entry fits")].level).max().expect("at least one test");
            let marks=self.list(tests.iter().map(|event|self.content.nerve_entries[usize::try_from(event.value).expect("nerve entry fits")].mark).collect::<std::collections::BTreeSet<_>>().into_iter().take(2).map(|kind|crate::told::Told::naming(&self.content.traits[kind.index()].title.to_lowercase(),crate::told::Entity::Trait(kind))));
            lines.push(self.told(first.time,last.time,if tests.iter().any(|event|told.contains(&event.id)) {"biography-nerve-level"} else if held==0 {"biography-nerve-course-broke"} else if held==tests.len() {"biography-nerve-course-held"} else {"biography-nerve-course"},vec![("{level}",crate::scales::numeral(highest).into()),("{breaks}",self.times(tests.len()-held)),("{holds}",self.times(held)),("{marks}",marks)],tests.iter().map(|event|event.id).collect()).line);
        }
        for event in [confided,turned_back,pushed_on].into_iter().flatten() {
            if let Some((line,_))=self.leisure_turn(event,id,self.kind(event),id) {lines.push(line.line);}
        }
        lines.sort_by_key(|line|(line.from,line.evidence.first().copied()));lines
    }
    }

    #[test]
    fn nerve_index_matches_reference_for_whole_and_sealed_chapters() {
        use std::{cell::RefCell,collections::BTreeSet};
        use crate::{biography::{self,Context},highlights,history};
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=3;
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);whole.chronicle.clear();
        let entry=|level,held|i32::from(content.nerve_entries.iter().find(|entry|entry.level==level&&entry.held==held).unwrap().id.0);
        let event=|id,time,name,actors:Vec<PlayerId>,value|ChronicleEvent {id:EventId(id),time:SimTime(time),kind:content.runtime.chronicle(name).unwrap(),actors,location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,fact:None,value,second:Some(0),expedition:None};
        use a2_content::runtime::ChronicleName::*;
        whole.chronicle=vec![
            event(0,30,Broke,vec![PlayerId(0),PlayerId(0)],entry(1,false)),
            event(1,10,Held,vec![PlayerId(0),PlayerId(1)],entry(3,true)),
            event(2,20,Broke,vec![PlayerId(1),PlayerId(0)],entry(2,false)),
            event(3,40,Confided,vec![PlayerId(0),PlayerId(1),PlayerId(0)],0),
            event(4,50,Confided,vec![PlayerId(0),PlayerId(2)],0),
            event(5,60,TurnedBack,vec![PlayerId(1),PlayerId(0),PlayerId(0)],0),
            event(6,70,TurnedBack,vec![PlayerId(2),PlayerId(0)],0),
            event(7,80,PushedOn,vec![PlayerId(1),PlayerId(0)],0),
            event(8,90,PushedOn,vec![PlayerId(0),PlayerId(0)],0),
            event(9,100,Held,vec![PlayerId(2),PlayerId(0)],entry(1,true)),
        ].into();
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|event|event.id==EventId(1));sealed.chronicle.seal(7,|_|false);sealed.chronicle.seal(9,|_|false);
        assert!(sealed.chronicle.get(0).is_none()&&sealed.chronicle.get(1).is_some()&&sealed.chronicle.get(8).is_none());
        let run=|world:&a2_sim::World,reference:&a2_sim::World| {
            let mut histories=vec![Vec::new();reference.players.len()];
            for event in reference.chronicle.iter() {for player in biography::named_once(event) {histories[player.index()].push((event,0));}}
            let templates=world.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
            let recall=vec![BTreeSet::new();world.players.len()];
            let cognition=hashbrown::HashMap::new();
            let shared=biography::BiographyInputs::read(world,&content,None);
            let context=Context {life_context:biography::LifeContext::new(world,&content),promise_outcomes:biography::fare::PromiseOutcomes::read(world,&content),world,reader:RefCell::new(world.chronicle.reader()),content:&content,templates,events:&histories,nerve:shared.nerve,recall:&recall,own:highlights::FeelingIndex::new(&content,world.players.len(),&world.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(world),clears:crate::floors::clears(world,&content),ledgers:biography::work::Ledgers::read(world,&content),outings:crate::outings::Outings::new(world,&content),couples:biography::couple::Couples::new(world,&content),floor:i32::MIN,reads:biography::reading_kinds(&content),cognition:&cognition};
            let mut chapters=Vec::new();
            for player in 0..3 {for told in [BTreeSet::new(),BTreeSet::from([EventId(0)]),BTreeSet::from([EventId(2),EventId(9)])] {
                let id=PlayerId(player);
                let expected=context.reference_chapter(id,&told);
                let actual=context.nerve_chapter(id,&told);
                assert_eq!(actual,expected,"player {player}, told {told:?}");
                chapters.push(actual);
            }}
            chapters
        };
        let expected=run(&whole,&whole);let actual=run(&sealed,&whole);assert_eq!(actual,expected);
        for sparse in [false,true] {
            let mut altered=whole.clone();
            if sparse {altered.chronicle[2].id=EventId(20);} else {altered.chronicle[1].id=EventId(2);altered.chronicle[2].id=EventId(1);}
            let mut sealed=altered.clone();sealed.chronicle.seal(3,|event|event.id==EventId(1));sealed.chronicle.seal(7,|_|false);sealed.chronicle.seal(9,|_|false);
            assert_eq!(run(&sealed,&altered),run(&altered,&altered));
        }
        let course=expected[0].iter().find(|line|line.evidence==[EventId(0),EventId(1)]).unwrap();
        assert_eq!((course.from,course.to),(SimTime(30),SimTime(10)));
        assert!(course.text.contains("level III")&&course.text.contains("broke")&&course.text.contains("held"));
        assert!(expected[1].iter().any(|line|line.text=="Reached nerve level III."&&line.evidence==[EventId(0),EventId(1)]));
        assert_eq!(expected[0].iter().flat_map(|line|line.evidence.iter().copied()).collect::<Vec<_>>(),vec![EventId(0),EventId(1),EventId(4),EventId(6),EventId(8)]);
        assert!(expected[3].iter().any(|line|line.evidence==[EventId(2)]));
        assert!(expected[6].iter().any(|line|line.evidence==[EventId(9)]));
    }

    #[test]
    fn nerve_chapter_reads_crossings_and_marks_from_events_without_current_state() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=3;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();
        let broke=content.runtime.chronicle(a2_content::runtime::ChronicleName::Broke).unwrap();
        let held=content.runtime.chronicle(a2_content::runtime::ChronicleName::Held).unwrap();
        let entry=|level,holding|i32::from(content.nerve_entries.iter().find(|entry|entry.level==level&&entry.held==holding).unwrap().id.0);
        world.chronicle=vec![ChronicleEvent {id:EventId(0),time:SimTime(1440),kind:broke,actors:vec![PlayerId(0)],location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,fact:None,value:entry(1,false),second:Some(0),expedition:None},ChronicleEvent {id:EventId(1),time:SimTime(2880),kind:held,actors:vec![PlayerId(0)],location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,fact:None,value:entry(3,true),second:Some(0),expedition:None}].into();
        world.time=SimTime(3000);world.players[0].nerve.course.marks.clear();
        let index=BiographyIndex::new(&world,&content,&[100,100]);let chapter=index.nerve(PlayerId(0));assert_eq!(chapter.len(),1);
        // The life's own lines tell the break and the hold, so the course is the level they reached and not the count again.
        assert_eq!(chapter[0].text,"Reached nerve level III.");assert_eq!(chapter[0].evidence,vec![EventId(0),EventId(1)]);
        assert!(index.nerve(PlayerId(1)).is_empty());
    }
}

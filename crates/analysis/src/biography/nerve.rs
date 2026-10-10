//! A nerve chapter reads recorded crossings and relief, never today's memory ring.
use a2_base::ids::PlayerId;
use a2_content::runtime::ChronicleName;
use super::{BiographyLine,Context};

impl Context<'_> {
    pub(super) fn nerve_chapter(&self,id:PlayerId)->Vec<BiographyLine> {
        let events:Vec<_>=self.events[id.index()].iter().map(|(event,_)|*event).filter(|event|event.actors.first()==Some(&id)).collect();
        let tests:Vec<_>=events.iter().copied().filter(|event|matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::Broke|ChronicleName::Held))).collect();
        let mut lines=Vec::new();
        if let (Some(first),Some(last))=(tests.first(),tests.last()) {
            let held=tests.iter().filter(|event|self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Held)).count();
            let highest=tests.iter().map(|event|self.content.nerve_entries[usize::try_from(event.value).expect("nerve entry fits")].level).max().expect("at least one test");
            let marks=self.list(tests.iter().map(|event|self.content.nerve_entries[usize::try_from(event.value).expect("nerve entry fits")].mark).collect::<std::collections::BTreeSet<_>>().into_iter().take(2).map(|kind|crate::told::Told::naming(&self.content.traits[kind.index()].title.to_lowercase(),crate::told::Entity::Trait(kind))));
            lines.push(self.told(first.time,last.time,if held==0 {"biography-nerve-course-broke"} else if held==tests.len() {"biography-nerve-course-held"} else {"biography-nerve-course"},vec![("{level}",crate::scales::numeral(highest).into()),("{breaks}",self.times(tests.len()-held)),("{holds}",self.times(held)),("{marks}",marks)],tests.iter().map(|event|event.id).collect()).line);
        }
        // Someone turned back for, or pushed on past, is the second actor: the stake is theirs.
        let second:Vec<_>=self.events[id.index()].iter().map(|(event,_)|*event).filter(|event|event.actors.get(1)==Some(&id)).collect();
        for kind in [ChronicleName::Confided,ChronicleName::TurnedBack,ChronicleName::PushedOn] {
            let held=if kind==ChronicleName::Confided {&events} else {&second};
            if let Some(event)=held.iter().rev().find(|event|self.content.runtime.chronicle_name(event.kind)==Some(kind)) {
                if let Some((line,_))=self.leisure_turn(event,id,self.kind(event),id) {lines.push(line.line);}
            }
        }
        lines.sort_by_key(|line|(line.from,line.evidence.first().copied()));lines
    }
}

#[cfg(test)]
mod tests {
    use a2_base::{ids::*,SimTime};
    use a2_sim::{World,state::ChronicleEvent};
    use crate::biography::BiographyIndex;
    #[test]
    fn nerve_chapter_reads_crossings_and_marks_from_events_without_current_state() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=3;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();
        let broke=content.runtime.chronicle(a2_content::runtime::ChronicleName::Broke).unwrap();
        let held=content.runtime.chronicle(a2_content::runtime::ChronicleName::Held).unwrap();
        let entry=|level,holding|i32::from(content.nerve_entries.iter().find(|entry|entry.level==level&&entry.held==holding).unwrap().id.0);
        world.chronicle=vec![ChronicleEvent {id:EventId(0),time:SimTime(1440),kind:broke,actors:vec![PlayerId(0)],location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,fact:None,value:entry(1,false),second:Some(0),expedition:None},ChronicleEvent {id:EventId(1),time:SimTime(2880),kind:held,actors:vec![PlayerId(0)],location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,fact:None,value:entry(3,true),second:Some(0),expedition:None}];
        world.time=SimTime(3000);world.players[0].nerve.course.marks.clear();
        let index=BiographyIndex::new(&world,&content,&[100,100]);let chapter=index.nerve(PlayerId(0));assert_eq!(chapter.len(),1);
        assert!(chapter[0].text.contains("level III"));assert!(chapter[0].text.contains("broke once and held once"));assert_eq!(chapter[0].evidence,vec![EventId(0),EventId(1)]);
        assert!(index.nerve(PlayerId(1)).is_empty());
    }
}

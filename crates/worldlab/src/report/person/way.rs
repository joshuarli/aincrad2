//! When someone came by a way of life, for the line their sheet says it in.
use std::collections::BTreeMap;
use a2_base::ids::{PlayerId,TraitId};
use a2_content::runtime::ChronicleName;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    /// The day they first came by a way of life since the first day: the earliest line of the chronicle that earned it or
    /// a nerve test that left it. Nothing where it was held before the stretch the record keeps.
    pub(super) fn way_began(&self,who:PlayerId,kind:TraitId)->Option<u32> {
        // Each person's events are read once for every way of life they hold, and not once for each.
        self.ways_began.borrow_mut().entry(who).or_insert_with(||self.ways_began_of(who)).get(&kind.0).copied()
    }

    fn ways_began_of(&self,who:PlayerId)->BTreeMap<u16,u32> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let mut began=BTreeMap::new();
        // The chronicle runs in time order, so the first line of a way is the earliest.
        for event in self.events_led_by(who) {
            let way=match content.runtime.chronicle_name(event.kind) {
                Some(ChronicleName::LifestyleEarned|ChronicleName::LifestyleLost|ChronicleName::WayEarned|ChronicleName::WayLost)=>u16::try_from(event.value).ok(),
                // A test broken or held names the entry it was a test of, and the entry the way it leaves.
                Some(ChronicleName::Broke|ChronicleName::Held)=>usize::try_from(event.value).ok().and_then(|entry|content.nerve_entries.get(entry)).map(|entry|entry.mark.0),
                _=>None,
            };
            if let Some(way)=way {began.entry(way).or_insert(event.time.day());}
        }
        for mark in &world.players[who.index()].nerve.course.marks {
            let way=content.nerve_entries[mark.entry.index()].mark.0;
            let day=began.entry(way).or_insert(mark.day);
            *day=(*day).min(mark.day);
        }
        began
    }
}

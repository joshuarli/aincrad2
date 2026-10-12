//! When someone came by a way of life, for the line their sheet says it in.
use a2_base::ids::{PlayerId,TraitId};
use a2_content::runtime::ChronicleName;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    /// The day they first came by a way of life since the first day: the earliest line of the chronicle that earned it or
    /// a nerve test that left it. Nothing where it was held before the stretch the record keeps.
    pub(super) fn way_began(&self,who:PlayerId,kind:TraitId)->Option<u32> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let of_way=|event:&a2_sim::state::ChronicleEvent|match content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::LifestyleEarned|ChronicleName::LifestyleLost|ChronicleName::WayEarned|ChronicleName::WayLost)=>event.value==i32::from(kind.0),
            // A test broken or held names the entry it was a test of, and the entry the way it leaves.
            Some(ChronicleName::Broke|ChronicleName::Held)=>usize::try_from(event.value).ok().and_then(|entry|content.nerve_entries.get(entry)).is_some_and(|entry|entry.mark==kind),
            _=>false,
        };
        let marks=world.players[who.index()].nerve.course.marks.iter().filter(|mark|content.nerve_entries[mark.entry.index()].mark==kind).map(|mark|mark.day);
        // The chronicle runs in time order, so the first line of the way is the earliest.
        self.events_led_by(who).iter().copied().find(|event|of_way(event)).map(|event|event.time.day()).into_iter().chain(marks).min()
    }
}

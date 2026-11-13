//! Floors as a history reads them: which a place or a boss belongs to, and which have
//! been completed and when. The pack says what each built floor holds; the chronicle says
//! when its boss fell.
use a2_base::{SimTime,ids::{BossId,EventId,LocationId}};
use a2_content::{Content,FloorDef};
use a2_sim::World;

/// One floor completed: its boss fell with someone left standing. `event` is the recorded
/// clear, and `time` its minute.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Clear {pub floor:u8,pub boss:BossId,pub time:SimTime,pub event:EventId}

/// The floor a boss's fall completes, when the pack gives it one.
pub fn of_boss(content:&Content,boss:BossId)->Option<&FloorDef> {content.floors.iter().find(|floor|floor.boss==Some(boss))}
/// The floor a place was written under.
pub fn of_location(content:&Content,location:LocationId)->Option<&FloorDef> {content.floors.iter().find(|floor|floor.locations.contains(&location))}

/// The floors completed so far, in the order they fell. A boss of no floor completes
/// nothing, and a floor counts once however its boss is met again.
pub fn clears(world:&World,content:&Content)->Vec<Clear> {crate::frozen::clears(world,||read_clears(world,content))}
fn read_clears(world:&World,content:&Content)->Vec<Clear> {
    let Some(mut collector)=ClearCollector::new(content) else {return Vec::new();};
    for event in world.chronicle.held(..) {collector.observe(&event);}
    collector.finish()
}

pub(crate) struct ClearCollector<'a> {
    content:&'a Content,
    kind:a2_base::ids::ChronicleKindId,
    found:Vec<Clear>,
}

impl<'a> ClearCollector<'a> {
    pub(crate) fn new(content:&'a Content)->Option<Self> {
        let kind=content.chronicle_kinds.iter().find(|kind|kind.name=="boss-cleared")?.id;
        Some(Self {content,kind,found:Vec::new()})
    }

    pub(crate) fn observe(&mut self,event:&a2_sim::ChronicleEvent) {
        if event.kind!=self.kind {return;}
        let Some(boss)=u16::try_from(event.value).ok().map(BossId) else {return;};
        let Some(floor)=of_boss(self.content,boss) else {return;};
        if self.found.iter().all(|known|known.floor!=floor.number) {self.found.push(Clear {floor:floor.number,boss,time:event.time,event:event.id});}
    }

    pub(crate) fn finish(self)->Vec<Clear> {self.found}
}

#[cfg(test)]
pub(crate) fn legacy_read_clears(world:&World,content:&Content)->Vec<Clear> {
    let Some(cleared)=content.chronicle_kinds.iter().find(|kind|kind.name=="boss-cleared").map(|kind|kind.id) else {return Vec::new();};
    let mut found:Vec<Clear>=Vec::new();
    for event in world.chronicle.held(..).filter(|event|event.kind==cleared) {
        let Some(boss)=u16::try_from(event.value).ok().map(BossId) else {continue;};
        let Some(floor)=of_boss(content,boss) else {continue;};
        if found.iter().all(|known|known.floor!=floor.number) {found.push(Clear {floor:floor.number,boss,time:event.time,event:event.id});}
    }
    found
}

/// The first built floor not yet completed: the one a world's front is on. `None` once
/// every built floor has fallen, and in a pack that names no floors.
pub fn frontier<'a>(content:&'a Content,clears:&[Clear])->Option<&'a FloorDef> {
    content.floors.iter().find(|floor|clears.iter().all(|clear|clear.floor!=floor.number))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{ChronicleKindId,PlayerId};
    use a2_content::ChronicleKindDef;
    use a2_sim::state::ChronicleEvent;

    /// A pack of two floors with a boss each, a third boss that is no floor's, and the one
    /// chronicle kind a clear is recorded as.
    fn two_floors()->Content {
        let mut content=Content::empty("two floors");
        let floor=|number,place,boss|FloorDef {number,locations:vec![LocationId(place)],monsters:Vec::new(),boss:Some(BossId(boss)),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,0,0),floor(2,1,2)];
        content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(0),name:"boss-cleared".into(),significance:0,magnitude_curve:None,schema:crate::test_run::shipped_schema("boss-cleared"),consequences:Vec::new()});
        content
    }
    fn cleared(id:u32,time:u32,boss:i32)->ChronicleEvent {
        ChronicleEvent {id:EventId(id),time:SimTime(time),kind:ChronicleKindId(0),actors:vec![PlayerId(0)],location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,value:boss,expedition:None,fact:None,second:None}
    }

    #[test]
    fn a_floor_is_complete_when_its_own_boss_is_recorded_as_cleared_and_only_once() {
        let content=two_floors();let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        assert!(clears(&world,&content).is_empty());
        assert_eq!(frontier(&content,&[]).map(|floor|floor.number),Some(1));
        // The boss of no floor falls first, then the first floor's twice, then the second's.
        world.chronicle=vec![cleared(0,10,1),cleared(1,20,0),cleared(2,30,0),cleared(3,40,2)].into();
        let found=clears(&world,&content);
        assert_eq!(found,vec![Clear {floor:1,boss:BossId(0),time:SimTime(20),event:EventId(1)},Clear {floor:2,boss:BossId(2),time:SimTime(40),event:EventId(3)}]);
        assert_eq!(frontier(&content,&found[..1]).map(|floor|floor.number),Some(2));
        assert_eq!(frontier(&content,&found),None,"nothing is left to clear");
        assert_eq!(of_location(&content,LocationId(1)).map(|floor|floor.number),Some(2));
        assert_eq!(of_boss(&content,BossId(1)).map(|floor|floor.number),None);
    }
}

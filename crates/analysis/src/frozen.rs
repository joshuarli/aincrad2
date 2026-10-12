//! What a render reads from a frozen world once, for every reader of that world while the render is under way.
//!
//! A history page reads the same few worlds (one for each tab, and the final world twice over) through many
//! surfaces, and some of what they ask for is found by reading the whole chronicle: the shape of its cause
//! relation, the floors it completed. Inside `scoped` the first reader of a world finds the answer and the rest are
//! handed it, and a scope reads each world against the one content its run was made with. Outside a scope every reader
//! reads the chronicle itself and gets the same answer.
use std::cell::{OnceCell,RefCell};
use std::rc::Rc;
use std::sync::Arc;
use a2_sim::World;
use a2_sim::state::ChronicleEvent;
use crate::floors::Clear;
use crate::history::CauseShape;
use crate::knowledge::{Dealings,Travel};
use crate::retelling::Landmarks;
use crate::ties::Ties;
use a2_content::Content;

/// Which world a reader holds: where it stands, where its chronicle stands and how long that is. A world is borrowed for as
/// long as the scope it is read in, so none of these changes under a reader; the three together keep a world that was dropped
/// and another that took its place apart.
#[derive(Clone,Copy,PartialEq,Eq)]
struct WorldKey {world:*const World,chronicle:*const ChronicleEvent,len:usize}
impl WorldKey {
    fn of(world:&World)->Self {Self {world:std::ptr::from_ref(world),chronicle:world.chronicle.as_ptr(),len:world.chronicle.len()}}
}

/// What has been read of one world so far.
struct Frozen {
    shape:OnceCell<Arc<CauseShape>>,
    clears:OnceCell<Vec<Clear>>,
    landmarks:OnceCell<Rc<Landmarks>>,
    ties:OnceCell<Rc<Ties>>,
    travels:OnceCell<Rc<Vec<Travel>>>,
    dealings:OnceCell<Rc<Vec<Dealings>>>,
}

thread_local! {
    /// The worlds read by the scope this thread is in, if it is in one.
    static SCOPE:RefCell<Option<Vec<(WorldKey,Rc<Frozen>)>>>=const {RefCell::new(None)};
}

/// Runs `read` with what it asks of each world found once. The scope is this thread's and ends with `read`, however it ends.
pub fn scoped<R>(read:impl FnOnce()->R)->R {
    struct Restore(Option<Vec<(WorldKey,Rc<Frozen>)>>);
    impl Drop for Restore {fn drop(&mut self) {SCOPE.with(|scope|*scope.borrow_mut()=self.0.take());}}
    let _restore=Restore(SCOPE.with(|scope|scope.borrow_mut().replace(Vec::new())));
    read()
}

/// The record of `world` in the scope, made when it is first read; nothing outside a scope.
fn of(world:&World)->Option<Rc<Frozen>> {
    let key=WorldKey::of(world);
    SCOPE.with(|scope|{
        let mut scope=scope.borrow_mut();
        let worlds=scope.as_mut()?;
        if let Some((_,known))=worlds.iter().find(|(known,_)|*known==key) {return Some(known.clone());}
        let frozen=Rc::new(Frozen {shape:OnceCell::new(),clears:OnceCell::new(),landmarks:OnceCell::new(),ties:OnceCell::new(),travels:OnceCell::new(),dealings:OnceCell::new()});
        worlds.push((key,frozen.clone()));
        Some(frozen)
    })
}

/// The shape of the cause relation of the world's chronicle.
pub(crate) fn cause_shape(world:&World)->Arc<CauseShape> {
    match of(world) {
        Some(frozen)=>frozen.shape.get_or_init(||Arc::new(CauseShape::of(world))).clone(),
        None=>Arc::new(CauseShape::of(world)),
    }
}

/// The floors the world completed, as `read` finds them. A scope reads each world against the one content the run was made with.
pub(crate) fn clears(world:&World,read:impl FnOnce()->Vec<Clear>)->Vec<Clear> {
    match of(world) {
        Some(frozen)=>frozen.clears.get_or_init(read).clone(),
        None=>read(),
    }
}

/// What the chronicle says of its own past, for the retellings of its events.
pub(crate) fn landmarks(world:&World)->Rc<Landmarks> {
    match of(world) {
        Some(frozen)=>frozen.landmarks.get_or_init(||Rc::new(Landmarks::of(world))).clone(),
        None=>Rc::new(Landmarks::of(world)),
    }
}

/// What the people of the world were to one another.
pub fn ties(world:&World,content:&Content)->Rc<Ties> {
    match of(world) {
        Some(frozen)=>frozen.ties.get_or_init(||Rc::new(Ties::new(world,content))).clone(),
        None=>Rc::new(Ties::new(world,content)),
    }
}

/// How every fact of note travelled.
pub fn travels(world:&World,content:&Content)->Rc<Vec<Travel>> {
    match of(world) {
        Some(frozen)=>frozen.travels.get_or_init(||Rc::new(crate::knowledge::travels(world,content))).clone(),
        None=>Rc::new(crate::knowledge::travels(world,content)),
    }
}

/// What each person did with what they knew, from `travels`, which are the world's.
pub fn dealings(world:&World,content:&Content,travels:&[Travel])->Rc<Vec<Dealings>> {
    match of(world) {
        Some(frozen)=>frozen.dealings.get_or_init(||Rc::new(crate::knowledge::dealings_all(world,content,travels))).clone(),
        None=>Rc::new(crate::knowledge::dealings_all(world,content,travels)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Causes;

    #[test]
    fn inside_a_scope_a_world_is_read_once_and_outside_it_every_reader_reads_it() {
        let (content,world)=crate::test_run::twelve_days();
        let outside=(Causes::new(world).shape(),Causes::new(world).shape());
        assert!(!Arc::ptr_eq(&outside.0,&outside.1),"without a scope each reader reads the chronicle");
        let floors=crate::floors::clears(world,content);
        scoped(|| {
            let (first,second)=(Causes::new(world).shape(),Causes::new(world).shape());
            assert!(Arc::ptr_eq(&first,&second),"the second reader is handed what the first found");
            assert_eq!(crate::floors::clears(world,content),floors,"what is handed over is what a reading finds");
            assert_eq!(crate::floors::clears(world,content),floors);
            let other=world.clone();
            assert!(!Arc::ptr_eq(&Causes::new(&other).shape(),&first),"another world is another reading");
        });
        assert!(!Arc::ptr_eq(&Causes::new(world).shape(),&Causes::new(world).shape()),"the scope ended with its reader");
    }
}

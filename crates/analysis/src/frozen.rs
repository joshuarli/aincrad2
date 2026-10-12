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
        let frozen=Rc::new(Frozen {shape:OnceCell::new(),clears:OnceCell::new()});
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

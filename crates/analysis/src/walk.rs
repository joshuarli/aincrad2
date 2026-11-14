//! One ordinal walk over the chronicle a batch already holds, shared by every reader of it, so a
//! sealed chronicle is decoded once per measurement instead of once per reader.
use a2_sim::World;
use a2_sim::ChronicleEvent;
use a2_model::chronicle::ChronicleViewCell;

/// Visits every event in traversal order, with the preconstructed batch view when one is given and the log's own held walk otherwise.
pub(crate) fn for_each_event(world:&World,view:Option<&ChronicleViewCell<'_>>,mut body:impl FnMut(usize,&ChronicleEvent)) {
    match view {
        Some(cell)=>{
            let mut guard=cell.borrow_mut();
            for position in 0..guard.len() {
                let event=guard.get_ref(position).expect("a view yields every event it counts");
                body(position,event);
            }
        }
        None=>{
            for (position,event) in world.chronicle.held(..).enumerate() {body(position,&event);}
        }
    }
}

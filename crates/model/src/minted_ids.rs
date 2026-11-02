use a2_base::holds_ids;

use crate::state::{Belief, ChronicleEvent, ItemInstance, Memory, Relationship};

holds_ids!(ChronicleEvent { id, reasons, item, expedition });
holds_ids!(Belief { learned_event,source });
impl a2_base::ids::HoldsIds for crate::state::Source {
    fn rewrite_ids<R:a2_base::ids::Rewrite>(&mut self,rewrite:&R) {
        if let Self::Book(item)=self {a2_base::ids::HoldsIds::rewrite_ids(item,rewrite);}
    }
}
holds_ids!(Memory { event });
holds_ids!(Relationship { memories });
holds_ids!(ItemInstance { id, facts });

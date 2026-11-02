use a2_base::holds_ids;

use crate::state::{Belief, ChronicleEvent, ItemInstance, Memory, Relationship};

holds_ids!(ChronicleEvent { id, reasons, item, expedition });
holds_ids!(Belief { learned_event });
holds_ids!(Memory { event });
holds_ids!(Relationship { memories });
holds_ids!(ItemInstance { id, facts });

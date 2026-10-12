//! What a person takes another to know, read when choosing what to say or sell to them. The
//! entries are the holder's own and may be stale or wrong: a listener who forgot, disbelieved
//! or was corrected since is still taken to hold what the holder last had reason to think so, and
//! nothing here looks past the holder's own relationship to correct it.
use a2_base::ids::PlayerId;
use a2_content::Content;
use a2_protocol::{FactRef, IncidentRef, Presumed, PresumedWhat};
use crate::view::AgentView;

/// Whether a ring of presumed entries has the other holding this fact at exactly this value.
pub fn presumes_fact(ring: &[Presumed], fact: &FactRef, value: i32) -> bool {
    ring.iter().any(|held| matches!(&held.what, PresumedWhat::Fact { fact: kept, value: held_value } if kept == fact && *held_value == value))
}

/// Whether a ring of presumed entries has the other holding this act.
pub fn presumes_incident(ring: &[Presumed], incident: &IncidentRef) -> bool {
    let key = PresumedWhat::Incident { incident: *incident }.key();
    ring.iter().any(|held| held.key() == key)
}

fn ring<'a>(view: &AgentView<'a>, other: PlayerId) -> &'a [Presumed] {
    view.relationships.with(other).map_or(&[], |edge| edge.presumed)
}

/// Whether the viewer takes `other` to hold `fact` at the value the viewer holds it at. A fact the
/// viewer holds no longer is not presumed of anyone: there is nothing to compare.
pub fn presumes_viewer_fact(view: &AgentView<'_>, content: &Content, other: PlayerId, fact: &FactRef) -> bool {
    let ring = ring(view, other);
    !ring.is_empty() && view.knowledge_of(content, fact).is_some_and(|held| presumes_fact(ring, fact, held.value))
}

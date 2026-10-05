//! Trace diff: where two recorded battles first stop meaning the same thing.

use a2_battle::record::{Event, Log};

/// The first position at which the logs differ, with the event on each side (if any).
pub fn first_divergence<'a>(a: &'a Log, b: &'a Log) -> Option<(usize, Option<&'a Event>, Option<&'a Event>)> {
    let shared = a.events.len().min(b.events.len());
    for index in 0..shared {
        if a.events[index] != b.events[index] { return Some((index, Some(&a.events[index]), Some(&b.events[index]))); }
    }
    if a.events.len() == b.events.len() { None } else { Some((shared, a.events.get(shared), b.events.get(shared))) }
}

pub fn report(a: &Log, b: &Log) -> String {
    match first_divergence(a, b) {
        None => "identical".to_owned(),
        Some((index, left, right)) => {
            let show = |event: Option<&Event>| event.map_or("(log ends)".to_owned(), |event| format!("{} at tick {}: {:?}", event.kind.key(), event.tick, event.kind));
            format!("diverge at event {index}\n  a: {}\n  b: {}", show(left), show(right))
        }
    }
}

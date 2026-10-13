use super::*;

#[test]
fn print_rules() {
    println!("RULES {}", crate::wire::encode_json(&rules_json(&external_world(3))));
}

#[test]
fn print_queue() {
    for n in [2usize, 3, 4] {
        let w = external_world(n);
        println!("QUEUE {n} seq {} {}", w.seq, crate::wire::encode_json(&project(&w)));
    }
}

#[test]
fn probe_dead() {
    let mut w = external_world(3);
    w.players[1].life = a2_sim::state::Life::Dead { at: SimTime(0), event: a2_base::ids::EventId(0) };
    w.players[1].body.hp = 0;
    w.decision_queue = vec![PlayerId(1); 3];
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.advance_bounded(SimTime(0), 100)));
    println!("PROBE {:?}", r.is_ok());
}

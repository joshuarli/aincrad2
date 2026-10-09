//! The view-leak harness: two battles that differ only in what a combatant cannot
//! observe must show that combatant byte-identical views and draw identical decisions.

use a2_battle::state::State;
use a2_battle::{ActorId, Battle, BattlePack, Decider, Doctrine, EventKind, Recorder, Setup, Step};

/// Two fights that are the same to `viewer` and different underneath.
pub struct Twin {
    pub a: Setup,
    pub b: Setup,
    pub viewer: ActorId,
    /// Hidden changes to make to the second battle's opening state.
    pub edit: fn(&BattlePack, &mut State),
}

fn band(pack: &BattlePack, state: &State, actor: usize) -> i64 {
    let vitality = state.actors[actor].gauges[pack.core.vitality.index()];
    if vitality.max <= 0 || vitality.cur <= 0 { 0 } else { (i64::from(vitality.cur) * i64::from(pack.rules.health_bands) + i64::from(vitality.max) - 1) / i64::from(vitality.max) }
}

/// Other combatants' exact gauges and internal event identifiers are not observations.
/// Compare the remaining events by tick and meaning, and vitality by its visible band.
fn same_observables(pack: &BattlePack, a: &Battle<'_>, b: &Battle<'_>, viewer: ActorId) -> bool {
    let observed = |event: &&a2_battle::record::Event| !matches!(event.kind, EventKind::GaugeChanged { actor, .. } if actor != viewer);
    a.log().events.iter().filter(&observed).map(|event| (event.tick, &event.kind)).eq(b.log().events.iter().filter(observed).map(|event| (event.tick, &event.kind)))
        && (0..a.state().actors.len()).all(|actor| band(pack, a.state(), actor) == band(pack, b.state(), actor))
}

/// Runs the twins in lockstep with the doctrine AI. Returns how many of the viewer's
/// decisions were compared before the fights observably diverged, or the leak.
pub fn compare(pack: &BattlePack, twin: &Twin) -> Result<usize, String> {
    let mut a = Battle::new(pack, &twin.a, Recorder::Log);
    let original=Battle::new(pack,&twin.b,Recorder::Log);let header=original.snapshot()[..40].to_vec();let mut state=original.state().clone();
    (twin.edit)(pack, &mut state);
    let mut b = Battle::restore(pack, &postcard::to_extend(&state,header).map_err(|error| error.to_string())?);
    let mut doctrine = Doctrine::new(pack);
    let mut compared = 0;
    loop {
        let (Step::Need(first), Step::Need(second)) = (a.advance(), b.advance()) else { return Ok(compared); };
        if first.actor != second.actor { return Ok(compared); }
        let (chosen_a, chosen_b) = (doctrine.choose(&first.view), doctrine.choose(&second.view));
        if first.actor == twin.viewer {
            let (bytes_a, bytes_b) = (postcard::to_allocvec(&first.view).map_err(|error| error.to_string())?, postcard::to_allocvec(&second.view).map_err(|error| error.to_string())?);
            // Decisions consume this view alone. Internal history can differ while
            // the complete subjective input remains identical, so those choices count.
            if bytes_a != bytes_b {
                if !same_observables(pack, &a, &b, twin.viewer) { return Ok(compared); }
                return Err(format!("at tick {} the viewer's views differ although nothing observable does:\n  a: {:?}\n  b: {:?}", first.view.now, first.view, second.view));
            }
            if chosen_a != chosen_b { return Err(format!("at tick {} identical views drew different decisions", first.view.now)); }
            compared += 1;
        }
        a.submit(first.actor, chosen_a).map_err(|reject| format!("{reject:?}"))?;
        b.submit(second.actor, chosen_b).map_err(|reject| format!("{reject:?}"))?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_gauge_drift_does_not_end_comparison_before_the_viewer_chooses() {
        let lab = crate::tests::lab();
        let twin = crate::check::hidden_twin(&lab, 1).unwrap();
        let mut a = Battle::new(&lab.pack, &twin.a, Recorder::Log);
        let mut b = Battle::new(&lab.pack, &twin.b, Recorder::Log);
        let (Step::Need(first), Step::Need(second)) = (a.advance(), b.advance()) else { panic!("the twins must reach a choice") };
        assert_eq!(first.actor, twin.viewer);
        assert_eq!(first.view, second.view);
        for gauge in [lab.pack.core.poise.unwrap(), lab.pack.core.stamina.unwrap()] {
            assert_ne!(a.state().actors[1].gauges[gauge.index()].cur, b.state().actors[1].gauges[gauge.index()].cur, "private gauges still differ when the viewer chooses");
        }
        assert_ne!(a.log().events, b.log().events, "private gauge regeneration is recorded internally");
        assert!(compare(&lab.pack, &twin).unwrap() > 0, "private records cannot end comparison of identical views");
    }

    #[test]
    fn private_gauge_variations_leave_enough_choices_to_check_for_leaks() {
        let lab = crate::tests::lab();
        let seeds = 40;
        let compared: usize = (1..=seeds).map(|seed| compare(&lab.pack, &crate::check::hidden_twin(&lab, seed).unwrap()).unwrap()).sum();
        assert!(compared >= crate::bounds::LEAK_MIN_VIEWS * seeds as usize, "only {compared} choices stayed comparable across {seeds} twins");
    }

    #[test]
    fn a_fighters_own_gauge_drift_is_observable_to_them() {
        let lab = crate::tests::lab();
        let mut twin = crate::check::hidden_twin(&lab, 1).unwrap();
        twin.b = twin.a.clone();
        twin.edit = |_, _| {};
        let poise = lab.pack.core.poise.unwrap();
        twin.b.combatants.iter_mut().find(|actor| actor.id == twin.viewer).unwrap().start_gauges.push((poise, 41));
        assert_eq!(compare(&lab.pack, &twin).unwrap(), 0, "the fighter can feel their own changed poise");
    }
}

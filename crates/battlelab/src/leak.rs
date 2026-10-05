//! The view-leak harness: two battles that differ only in what a combatant cannot
//! observe must show that combatant byte-identical views and draw identical decisions.

use a2_battle::state::State;
use a2_battle::{ActorId, Battle, BattlePack, Decider, Doctrine, Recorder, Setup, Step};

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

/// Everything about the fight that anyone could observe: the log, and each combatant's
/// health band. While these agree, the viewer has seen the same things in both battles.
fn same_observables(pack: &BattlePack, a: &Battle<'_>, b: &Battle<'_>) -> bool {
    a.log().events == b.log().events && (0..a.state().actors.len()).all(|actor| band(pack, a.state(), actor) == band(pack, b.state(), actor))
}

/// Runs the twins in lockstep with the doctrine AI. Returns how many of the viewer's
/// decisions were compared before the fights observably diverged, or the leak.
pub fn compare(pack: &BattlePack, twin: &Twin) -> Result<usize, String> {
    let mut a = Battle::new(pack, &twin.a, Recorder::Log);
    let mut state: State = postcard::from_bytes(&Battle::new(pack, &twin.b, Recorder::Log).snapshot()).map_err(|error| error.to_string())?;
    (twin.edit)(pack, &mut state);
    let mut b = Battle::restore(pack, &postcard::to_allocvec(&state).map_err(|error| error.to_string())?);
    let mut doctrine = Doctrine::new(pack);
    let mut compared = 0;
    loop {
        let (Step::Need(first), Step::Need(second)) = (a.advance(), b.advance()) else { return Ok(compared); };
        if !same_observables(pack, &a, &b) || first.actor != second.actor { return Ok(compared); }
        let (chosen_a, chosen_b) = (doctrine.choose(&first.view), doctrine.choose(&second.view));
        if first.actor == twin.viewer {
            let (bytes_a, bytes_b) = (postcard::to_allocvec(&first.view).map_err(|error| error.to_string())?, postcard::to_allocvec(&second.view).map_err(|error| error.to_string())?);
            if bytes_a != bytes_b { return Err(format!("at tick {} the viewer's views differ although nothing observable does:\n  a: {:?}\n  b: {:?}", first.view.now, first.view, second.view)); }
            if chosen_a != chosen_b { return Err(format!("at tick {} identical views drew different decisions", first.view.now)); }
            compared += 1;
        }
        a.submit(first.actor, chosen_a).map_err(|reject| format!("{reject:?}"))?;
        b.submit(second.actor, chosen_b).map_err(|reject| format!("{reject:?}"))?;
    }
}

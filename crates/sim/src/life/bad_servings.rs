//! Bad servings: the servings of a pot whose step of preparation went wrong. Each looks like any
//! other serving of its dish, so nobody can tell, its cook included, and each makes whoever eats
//! it ill. The mark goes with the serving from hand to hand across the table, and is eaten or lost
//! with the sitting like the serving itself; taking servings of a kind and grade takes the bad
//! ones first.

use a2_base::ids::{ConditionId, ItemKindId, PlayerId};
use serde::{Deserialize, Serialize};
use crate::World;

/// How many of the servings of a kind and grade someone holds are bad, the condition they bring
/// on, and who handed them over: their cook, or whoever passed them on since.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BadServing { pub kind: ItemKindId, pub grade: u8, pub qty: u16, pub condition: ConditionId, pub server: PlayerId }

impl World {
    /// `qty` servings of `kind` at `grade` that `cook` has just made are bad, each bringing on
    /// `condition`.
    pub(crate) fn mark_bad(&mut self, cook: PlayerId, kind: ItemKindId, grade: u8, qty: u16, condition: ConditionId) {
        self.hold_bad(cook, BadServing { kind, grade, qty, condition, server: cook });
    }
    fn hold_bad(&mut self, id: PlayerId, bad: BadServing) {
        let held = &mut self.players[id.index()].larder.bad;
        match held.iter_mut().find(|known| (known.kind, known.grade, known.condition, known.server) == (bad.kind, bad.grade, bad.condition, bad.server)) {
            Some(known) => known.qty = known.qty.checked_add(bad.qty).expect("no more are bad than the pantry holds"),
            None => held.push(bad),
        }
    }
    /// What taking `qty` of a kind and grade out of someone's pantry takes of their bad servings:
    /// the bad go first, the longest held first. Asked before the taking.
    pub(crate) fn bad_cut(&self, id: PlayerId, kind: ItemKindId, grade: u8, qty: u16) -> Vec<BadServing> {
        let mut left = qty;
        let mut cut = Vec::new();
        for bad in self.players[id.index()].larder.bad.iter().filter(|bad| (bad.kind, bad.grade) == (kind, grade)) {
            if left == 0 { break; }
            let taken = bad.qty.min(left);
            cut.push(BadServing { qty: taken, ..*bad });
            left -= taken;
        }
        cut
    }
    /// `taken` servings of a kind and grade have left someone's pantry: as many of their bad ones
    /// go with them, by the order [`World::bad_cut`] says. Every taking from a pantry ends here.
    pub(crate) fn trim_bad(&mut self, id: PlayerId, kind: ItemKindId, grade: u8, taken: u16) {
        let held = &mut self.players[id.index()].larder.bad;
        if held.is_empty() { return; }
        let mut left = taken;
        for bad in held.iter_mut().filter(|bad| (bad.kind, bad.grade) == (kind, grade)) {
            if left == 0 { break; }
            let gone = bad.qty.min(left);
            bad.qty -= gone;
            left -= gone;
        }
        held.retain(|bad| bad.qty > 0);
    }
    /// What `cut` took from `from` is `to`'s now, with `from` as whoever served it.
    pub(crate) fn pass_bad(&mut self, from: PlayerId, to: PlayerId, cut: &[BadServing]) {
        for bad in cut { self.hold_bad(to, BadServing { server: from, ..*bad }); }
    }
    /// Every bad serving is a cooked dish its holder's pantry holds at least as many of, a living
    /// person's, with a condition of the pack and a server who is someone in the world.
    pub(crate) fn validate_bad_servings(&self) -> Result<(), String> {
        for player in &self.players {
            for bad in &player.larder.bad {
                let held = player.larder.pantry.iter().find(|held| (held.kind, held.grade) == (bad.kind, bad.grade)).map_or(0, |held| held.qty);
                let bad_held: u16 = player.larder.bad.iter().filter(|other| (other.kind, other.grade) == (bad.kind, bad.grade)).map(|other| other.qty).sum();
                if bad.qty == 0 || bad_held > held || !self.content.cooked_dish(bad.kind) || bad.condition.index() >= self.content.conditions.len() || bad.server.index() >= self.players.len() {
                    return Err(format!("player {} holds a bad serving that is no serving of theirs", player.id.0));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

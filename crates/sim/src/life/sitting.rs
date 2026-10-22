//! The sitting a cooked meal belongs to. A dish cooked to be eaten at once is made for a
//! sitting at one table on one day and is held by no one outside it: it is eaten there, or
//! it is lost when its holder leaves the table, goes to bed or the day turns. What travels
//! is the fed condition it leaves, and food that keeps. Nothing but the pantry holds a
//! cooked serving, and the pantry holds it only while its holder's sitting is open.

use a2_base::ids::{ItemKindId, LocationId, PlayerId};
use a2_protocol::{Action, Bundle, Failure, Good};
use serde::{Deserialize, Serialize};
use crate::World;

/// Where and on what day a person's cooked servings were made or served to them, and what made
/// the cooking of them one to remember, if anything did.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Sitting { pub at: LocationId, pub day: u32, pub memory: Option<a2_protocol::MealMemory> }

impl World {
    /// How many cooked servings someone holds, whatever their sitting.
    pub fn cooked_held(&self, id: PlayerId) -> u32 {
        self.players[id.index()].larder.pantry.iter().filter(|held| self.content.cooked_dish(held.kind)).map(|held| u32::from(held.qty)).sum()
    }
    /// Seats someone at the table where they stand with the servings they hold. A table that
    /// is not one the pack names cannot hold a sitting, and nothing is cooked or served there.
    pub(crate) fn open_sitting(&mut self, id: PlayerId) -> Result<(), Failure> {
        let at = self.players[id.index()].body.location;
        if !self.content.seat_at(at) { return Err(Failure::NotAllowedHere); }
        let day = self.time.day();
        // The same table on the same day keeps what made it one to remember.
        let memory = self.players[id.index()].larder.sitting.filter(|open| open.at == at && open.day == day).and_then(|open| open.memory);
        self.players[id.index()].larder.sitting = Some(Sitting { at, day, memory });
        Ok(())
    }
    /// Ends someone's sitting: whatever cooked servings they still hold are lost, never carried.
    pub(crate) fn end_sitting(&mut self, id: PlayerId) {
        let cooked: Vec<_> = self.players[id.index()].larder.pantry.iter().filter(|held| self.content.cooked_dish(held.kind)).map(|held| (held.kind, held.grade, held.qty)).collect();
        for (kind, grade, qty) in cooked {
            self.take_graded(id, kind, grade, qty, Some(crate::ledger::Loss::Discarded)).expect("what the pantry holds can be thrown away");
            let tally = &mut self.players[id.index()].larder.tally;
            tally.wasted = tally.wasted.saturating_add(qty);
        }
        self.players[id.index()].larder.sitting = None;
    }
    /// Whether an action takes someone from the table where they sit: any that leaves the
    /// place, goes out after game or finds, takes the night or faces a lord. Waiting, work at
    /// a station, company, care and pastimes are all done at the table.
    pub(crate) fn leaves_the_table(action: &Action) -> bool {
        matches!(action, Action::Travel { .. } | Action::Rest { .. } | Action::RestToHeal { .. } | Action::Hunt { .. } | Action::Explore | Action::FightBoss | Action::Forage { .. } | Action::Fish { .. } | Action::Stalk { .. })
    }
    /// Whether the goods in a bundle may pass from one person to another: nothing the giver knows
    /// to harm, and a cooked serving only at the table, so both must be alive and at the same
    /// place, which has a seat.
    pub(crate) fn cooked_hand_over_ok(&self, from: PlayerId, to: PlayerId, bundle: &Bundle) -> bool {
        if self.bundle_known_harmful(from, bundle) { return false; }
        let cooked = |kind: &ItemKindId| self.content.cooked_dish(*kind);
        if !bundle.goods.iter().any(|good| matches!(good, Good::Graded { kind, .. } | Good::Items { kind, .. } if cooked(kind))) { return true; }
        let (giver, taker) = (&self.players[from.index()], &self.players[to.index()]);
        giver.is_alive() && taker.is_alive() && giver.body.location == taker.body.location && self.content.seat_at(giver.body.location)
    }
    /// Whether a bundle can be handed from one person to another now: the giver holds it,
    /// the taker has room, and a cooked serving is handed over only at the table.
    pub(crate) fn can_hand_over(&self, from: PlayerId, to: PlayerId, bundle: &Bundle, back: Option<&Bundle>) -> bool {
        self.validate_bundle(from, bundle).is_ok() && self.bundle_fits(to, bundle, back) && self.cooked_hand_over_ok(from, to, bundle)
    }
    /// A store keeps no cooked serving: a dwelling's, or a guild's.
    pub(crate) fn refuse_cooked_in_store(&self, goods: &Bundle) -> Result<(), Failure> {
        if goods.goods.iter().any(|good| matches!(good, Good::Graded { kind, .. } if self.content.cooked_dish(*kind))) { return Err(Failure::NotAllowedHere); }
        Ok(())
    }
    /// One serving passes from the cook to a diner at the same table, which seats the diner there,
    /// and the diner eats it at once: it is given, not sold, and the cook stays on record as its
    /// maker. The caller has checked that it can be.
    fn serve_across_table(&mut self, cook: PlayerId, diner: PlayerId, dish: ItemKindId, grade: u8, under: Option<a2_base::ids::CommitmentId>) {
        let (cut, bad) = (self.lots_cut(cook, dish, grade, 1), self.bad_cut(cook, dish, grade, 1));
        self.tuning_transfer_begin(cook);
        self.take_graded(cook, dish, grade, 1, None).expect("the cook holds the serving");
        self.add_graded(diner, dish, grade, 1, None).expect("the diner has room at the table");
        self.tuning_served(cook, diner, dish, grade);
        self.pass_lots(cook, diner, &cut, under);
        self.pass_bad(cook, diner, &bad);
        let doubles = self.doubles_suffered(diner);
        self.eat_or_drink(diner, dish, grade).expect("a cooked serving at the table can be eaten");
        self.served_meal_eaten(cook, diner, dish, grade, !bad.is_empty() || self.doubles_suffered(diner) > doubles);
    }
    /// The grade of the best serving of a cooked dish someone holds, if they hold one.
    fn served_grade(&self, host: PlayerId, dish: ItemKindId) -> Option<u8> {
        self.players[host.index()].larder.pantry.iter().filter(|held| held.kind == dish && held.qty > 0).map(|held| held.grade).max()
    }
    /// Whether a meal can be served now: a cooked dish the host holds and does not know to harm,
    /// both of them alive at the table at `at`, and room for the serving in the guest's pantry.
    pub(crate) fn meal_can_be_served(&self, host: PlayerId, guest: PlayerId, dish: ItemKindId, at: LocationId) -> Result<(), Failure> {
        if host == guest || guest.index() >= self.players.len() || dish.index() >= self.content.items.len() || !self.content.cooked_dish(dish) { return Err(Failure::InvalidParams); }
        self.refuse_harmful_food(host, dish)?;
        let (giver, taker) = (&self.players[host.index()], &self.players[guest.index()]);
        if !giver.is_alive() || !taker.is_alive() { return Err(Failure::TargetUnavailable); }
        if giver.body.location != at || taker.body.location != at { return Err(Failure::NotAtLocation); }
        // Nobody sits down to a dish they know harms, nor while they are refusing food.
        if !self.content.seat_at(at) || self.knows_harm(guest, dish) || self.time.day() < taker.nerve.course.unfed_until { return Err(Failure::NotAllowedHere); }
        let grade = self.served_grade(host, dish).ok_or(Failure::MissingItems)?;
        if !self.bundle_fits(guest, &Bundle { goods: vec![Good::Graded { kind: dish, grade, qty: 1 }] }, None) { return Err(Failure::NoRoom); }
        Ok(())
    }
    /// A meal offered at the host's table: both are to be there, and it lapses unanswered at the
    /// end of its window, wronging nobody.
    pub(crate) fn propose_meal(&mut self, host: PlayerId, guest: PlayerId, dish: ItemKindId, at: LocationId, window: &a2_protocol::Window) -> Result<(), Failure> {
        self.meal_can_be_served(host, guest, dish, at)?;
        let present = |who| crate::state::Obligation { who, duty: crate::state::Duty::BePresent, status: crate::state::OStatus::Pending };
        self.commit_proposal(host, guest, a2_protocol::Proposal::Meal { dish, at, window: window.clone() }, (window.clone(), Some(at), vec![present(host), present(guest)]), None)
    }
    /// An agreed meal is served at once: the host's best serving of the dish passes to the guest
    /// across the table, which seats them there, and the guest eats it. It is told, as a meal
    /// returned where the host owed the guest one; the host remembers having fed the guest and
    /// the guest, warmer, having been fed.
    pub(crate) fn settle_meal(&mut self, id: a2_base::ids::CommitmentId) {
        use a2_content::runtime::RelRuleName;
        let commitment = self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        let a2_protocol::Proposal::Meal { dish, at, .. } = commitment.proposal else { unreachable!("only a meal is served here") };
        let (host, guest) = (commitment.created_by, commitment.recipient);
        if self.meal_can_be_served(host, guest, dish, at).is_err() { return; }
        let grade = self.served_grade(host, dish).expect("a meal that can be served is held");
        let returned = self.owes_a_meal(host, guest);
        self.serve_across_table(host, guest, dish, grade, Some(id));
        for index in 0..commitment.obligations.len() { self.terminal_obligation(id, index, crate::state::OStatus::Met); }
        let tally = &mut self.players[host.index()].larder.tally; tally.hosted = tally.hosted.saturating_add(1);
        let tally = &mut self.players[guest.index()].larder.tally; tally.guested = tally.guested.saturating_add(1);
        let receipt = if returned { crate::receipt::Receipt::MealReturned { host, guest, dish_kind: dish } } else { crate::receipt::Receipt::HostedMeal { host, guest, dish_kind: dish } };
        let event = self.record(receipt, at);
        if self.content.runtime.rel_rule(RelRuleName::HostedMeal).is_some() {
            self.relation_effect(host, guest, RelRuleName::HostedMeal, event, Some(id));
            self.relation_effect(guest, host, RelRuleName::HostedMe, event, Some(id));
        }
    }
    /// Whether `host` owes `guest` a meal: their tie remembers being fed at the guest's table more
    /// lately than they last fed the guest at their own.
    pub(crate) fn owes_a_meal(&self, host: PlayerId, guest: PlayerId) -> bool {
        use a2_content::runtime::MemoryName;
        let (Some(fed_me), Some(fed_them)) = (self.content.runtime.memory(MemoryName::HostedMe), self.content.runtime.memory(MemoryName::HostedMeal)) else { return false; };
        let Some(tie) = self.players[host.index()].relations.iter().find(|tie| tie.to == guest) else { return false; };
        let last = |kind| tie.memories.iter().filter(|memory| memory.kind == kind).map(|memory| memory.event).max();
        last(fed_me).is_some_and(|fed| last(fed_them).is_none_or(|fed_back| fed > fed_back))
    }
    /// Serves someone at a hall's table from a pot a member of its company cooked for it and holds
    /// there: the lowest-numbered cook's best serving of a dish neither of them knows to harm.
    /// Counted and not told, as a routine table is. Says whose pot it was and what was eaten.
    pub(crate) fn serve_from_hall_pot(&mut self, diner: PlayerId, group: a2_base::ids::GroupId) -> Option<(PlayerId, ItemKindId)> {
        let at = self.players[diner.index()].body.location;
        let pot = self.groups[group.index()].members.iter().copied().filter(|&cook| cook != diner && self.players[cook.index()].is_alive() && self.players[cook.index()].body.location == at)
            .flat_map(|cook| self.players[cook.index()].larder.pantry.iter().filter(|held| held.qty > 0 && self.content.cooked_dish(held.kind)).map(move |held| (cook, held.kind, held.grade)))
            .filter(|&(cook, kind, grade)| self.refuse_harmful_food(cook, kind).is_ok() && !self.knows_harm(diner, kind) && self.bundle_fits(diner, &Bundle { goods: vec![Good::Graded { kind, grade, qty: 1 }] }, None))
            .min_by_key(|&(cook, kind, grade)| (cook, std::cmp::Reverse(grade), kind));
        let (cook, kind, grade) = pot?;
        self.serve_across_table(cook, diner, kind, grade, None);
        let tally = &mut self.players[diner.index()].larder.tally; tally.hall_meals = tally.hall_meals.saturating_add(1);
        Some((cook, kind))
    }
    /// Every cooked serving in the world is held by someone alive, in a sitting that is open
    /// today at the place they stand, which has a seat; nobody has an open sitting without
    /// one; and no store holds one.
    pub(crate) fn validate_sittings(&self) -> Result<(), String> {
        let today = self.time.day();
        for player in &self.players {
            let cooked = self.cooked_held(player.id);
            match player.larder.sitting {
                None if cooked == 0 => {},
                Some(sitting) if cooked > 0 && player.is_alive() && sitting.at == player.body.location && self.content.seat_at(sitting.at)
                    && (sitting.day == today || sitting.day + 1 == today && self.time.minute_of_day() == 0) => {},
                other => return Err(format!("player {} holds {cooked} cooked servings with sitting {other:?}", player.id.0)),
            }
        }
        let cooked_lot = |good: &Good| matches!(good, Good::Graded { kind, .. } if self.content.cooked_dish(*kind));
        if self.dwellings.iter().any(|dwelling| dwelling.store.iter().any(|lot| cooked_lot(&lot.good))) || self.groups.iter().any(|group| group.store.iter().any(|lot| cooked_lot(&lot.good))) {
            return Err("a store holds a cooked serving".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::larder::provisions::{cook, give, held, kind, open_ground, recipe, world, P, Q};
    use a2_protocol::{Gift, Turn};

    /// Someone in the town who has just cooked a pot of porridge: four servings and a sitting.
    fn with_porridge() -> World {
        let mut world = world();
        give(&mut world, P, "Barley", 2, 2);
        give(&mut world, P, "Milk", 2, 1);
        let porridge = recipe(&world.content, "porridge");
        cook(&mut world, P, porridge).unwrap();
        world
    }
    fn act(world: &mut World, id: PlayerId, action: Action) -> Result<(), Failure> {
        world.players[id.index()].activity = None;
        world.apply(id, Turn { acts: Vec::new(), action }).action_failure.map_or(Ok(()), Err)
    }

    #[test]
    fn a_cooked_meal_is_made_for_a_sitting_at_the_table_it_was_cooked_at() {
        let world = with_porridge();
        let here = world.players[P.index()].body.location;
        assert_eq!(held(&world, P, "Barley Porridge"), [(1, 4)]);
        assert_eq!(world.players[P.index()].larder.sitting, Some(Sitting { at: here, day: world.time.day(), memory: None }));
        assert_eq!(world.cooked_held(P), 4);
        world.validate_invariants().unwrap();
        // Eating them all closes it.
        let mut world = world;
        let porridge = kind(&world.content, "Barley Porridge");
        for _ in 0..3 { world.eat_or_drink(P, porridge, 1).unwrap(); }
        assert!(world.players[P.index()].larder.sitting.is_some());
        world.eat_or_drink(P, porridge, 1).unwrap();
        assert_eq!(world.players[P.index()].larder.sitting, None);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn leaving_the_table_loses_what_was_not_eaten_and_keeps_what_keeps() {
        for leaving in 0..3 {
            let mut world = with_porridge();
            give(&mut world, P, "Hardtack", 2, 2);
            give(&mut world, P, "Flour", 2, 1);
            let here = world.players[P.index()].body.location;
            let action = match leaving {
                0 => Action::Travel { to: world.content.edges.iter().find(|edge| edge.from == here).expect("a way out").to },
                1 => Action::Rest { hours: 1 },
                _ => Action::Wait { minutes: 5 },
            };
            act(&mut world, P, action).unwrap();
            if leaving < 2 {
                assert_eq!(world.cooked_held(P), 0, "case {leaving}: a serving does not go out of the door or to bed");
                assert_eq!(world.players[P.index()].larder.sitting, None);
                assert_eq!(world.players[P.index()].larder.tally.wasted, 4);
                assert_eq!(held(&world, P, "Hardtack"), [(2, 2)], "food that keeps is packed");
                assert_eq!(held(&world, P, "Flour"), [(2, 1)]);
            } else {
                assert_eq!(world.cooked_held(P), 4, "waiting is done at the table");
            }
            world.validate_invariants().unwrap();
        }
    }

    #[test]
    fn the_whole_party_leaves_the_table_when_its_leader_goes() {
        let mut world = with_porridge();
        give(&mut world, Q, "Barley", 2, 2);
        give(&mut world, Q, "Milk", 2, 1);
        let porridge = recipe(&world.content, "porridge");
        cook(&mut world, Q, porridge).unwrap();
        world.join_party(P, Q).unwrap();
        let here = world.players[P.index()].body.location;
        let to = world.content.edges.iter().find(|edge| edge.from == here).expect("a way out").to;
        act(&mut world, P, Action::Travel { to }).unwrap();
        assert_eq!((world.cooked_held(P), world.cooked_held(Q)), (0, 0), "nobody sets out with a cooked meal");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn the_turn_of_the_day_ends_every_sitting() {
        let mut world = with_porridge();
        world.day_larder();
        assert_eq!((world.cooked_held(P), world.players[P.index()].larder.sitting), (0, None));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_meal_changes_hands_only_across_the_table() {
        let mut world = with_porridge();
        let porridge = kind(&world.content, "Barley Porridge");
        let dish = Bundle { goods: vec![Good::Graded { kind: porridge, grade: 1, qty: 1 }] };
        // Someone beside them is handed one, and sits down with it.
        assert!(world.cooked_hand_over_ok(P, Q, &dish));
        act(&mut world, P, Action::Wait { minutes: 1 }).unwrap();
        world.players[P.index()].activity = None;
        world.apply(P, Turn { acts: vec![a2_protocol::Act::GiveGift { gift: Gift::Food { kind: porridge, grade: 1 }, to: Q }], action: Action::Wait { minutes: 1 } });
        assert_eq!((world.cooked_held(P), world.cooked_held(Q)), (3, 1));
        assert_eq!(world.players[Q.index()].larder.sitting, Some(Sitting { at: world.players[P.index()].body.location, day: world.time.day(), memory: None }));
        // Someone elsewhere is not: the same bundle is refused, and so is every way of putting a meal by.
        world.players[Q.index()].body.location = open_ground(&world.content);
        assert!(!world.cooked_hand_over_ok(P, Q, &dish) && !world.can_hand_over(P, Q, &dish, None));
        let hardtack = Bundle { goods: vec![Good::Graded { kind: kind(&world.content, "Hardtack"), grade: 2, qty: 1 }] };
        assert!(world.cooked_hand_over_ok(P, Q, &hardtack), "food that keeps goes anywhere");
        assert_eq!(world.refuse_cooked_in_store(&dish), Err(Failure::NotAllowedHere));
        assert_eq!(world.refuse_cooked_in_store(&hardtack), Ok(()));
    }

    #[test]
    fn a_serving_held_outside_a_sitting_is_a_broken_world() {
        let world = with_porridge();
        world.validate_invariants().unwrap();
        // Without its sitting, at another place, from another day, or held by the dead.
        let broken = |change: &dyn Fn(&mut World)| { let mut world = world.clone(); change(&mut world); world.validate_invariants().is_err() };
        assert!(broken(&|world| world.players[P.index()].larder.sitting = None));
        assert!(broken(&|world| world.players[P.index()].body.location = open_ground(&world.content)));
        assert!(broken(&|world| world.players[P.index()].larder.sitting.as_mut().unwrap().day += 3));
        assert!(broken(&|world| { world.players[P.index()].life = crate::state::Life::Dead { at: world.time, event: a2_base::ids::EventId(0) }; world.players[P.index()].body.hp = 0; }));
        let porridge = kind(&world.content, "Barley Porridge");
        let mut sat = world.clone();
        sat.players[Q.index()].larder.pantry.push(a2_protocol::Graded { kind: porridge, grade: 1, qty: 1 });
        assert!(sat.validate_invariants().is_err(), "a serving that was never served to anyone");
        // And a table that is not a seat in the pack holds no sitting.
        let mut bare = world.clone();
        std::sync::Arc::make_mut(&mut bare.content).fare.as_mut().unwrap().seats.clear();
        assert!(bare.validate_invariants().is_err());
        give(&mut bare, Q, "Barley", 2, 2);
        give(&mut bare, Q, "Milk", 2, 1);
        let porridge = recipe(&bare.content, "porridge");
        assert_eq!(cook(&mut bare, Q, porridge), Err(Failure::NotAllowedHere), "nothing is cooked where there is nowhere to eat it");
    }

    #[test]
    fn every_place_with_a_kitchen_has_a_table_to_eat_at() {
        let content = crate::tests::shipped_pack();
        for place in &content.locations {
            let kitchen = [a2_base::Station::Kitchen, a2_base::Station::Campfire].into_iter().any(|station| content.public_station(place.id, station).is_some());
            assert!(!kitchen || content.seat_at(place.id), "{} has a fire and nowhere to sit", place.name);
        }
        for dwelling in content.dwellings.iter().filter(|dwelling| dwelling.features.contains(&a2_content::DwellingFeature::Kitchen)) {
            assert!(content.seat_at(dwelling.location), "{} cooks and has no table", dwelling.name);
        }
        assert!(content.towns.iter().all(|town| content.public_station(town.location, a2_base::Station::Kitchen).is_some()), "every town has a public kitchen");
    }

    /// The cook offers the one beside them a serving of the porridge, at their table, for an hour.
    fn offer(world: &mut World, dish: &str) -> Result<(), Failure> {
        let dish = kind(&world.content, dish);
        let at = world.players[P.index()].body.location;
        let window = a2_protocol::Window { start: world.time, end: world.time.plus_minutes(60) };
        world.propose(P, Q, a2_protocol::Proposal::Meal { dish, at, window }, None)
    }
    fn answer(world: &mut World, accept: bool) -> Result<(), Failure> {
        let message = *world.players[Q.index()].standing.inbox.last().expect("an offer");
        world.reply(Q, message, accept)
    }
    fn told(world: &World, name: &str) -> Vec<Vec<PlayerId>> {
        world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == name).map(|event| event.actors.iter().copied().collect()).collect()
    }

    #[test]
    fn a_host_seats_a_guest_at_their_table_and_the_guest_eats_there() {
        let mut world = with_porridge();
        offer(&mut world, "Barley Porridge").unwrap();
        assert_eq!(held(&world, P, "Barley Porridge"), [(1, 4)], "nothing is served before it is agreed to");
        answer(&mut world, true).unwrap();
        assert_eq!(held(&world, P, "Barley Porridge"), [(1, 3)]);
        assert_eq!(world.cooked_held(Q), 0, "eaten at the table it was served at");
        assert!(world.players[Q.index()].larder.ate_today);
        assert_eq!((world.players[P.index()].larder.tally.hosted, world.players[Q.index()].larder.tally.guested), (1, 1));
        assert_eq!(told(&world, "hosted-meal"), [vec![P, Q]]);
        let warmed = |from: PlayerId, to: PlayerId| world.players[from.index()].relations.iter().find(|tie| tie.to == to).is_some_and(|tie| tie.affinity.get() > 0);
        assert!(warmed(Q, P) && warmed(P, Q), "a meal at someone's table warms both");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_meal_is_offered_only_across_the_table_and_agreed_to_only_while_it_is_still_there() {
        // Refused, nothing passes.
        let mut world = with_porridge();
        offer(&mut world, "Barley Porridge").unwrap();
        answer(&mut world, false).unwrap();
        assert_eq!((held(&world, P, "Barley Porridge"), world.players[Q.index()].larder.tally.guested), (vec![(1, 4)], 0));
        // The host goes to bed before the answer: the pot is lost, and the answer comes to nothing and wrongs nobody.
        let mut world = with_porridge();
        offer(&mut world, "Barley Porridge").unwrap();
        act(&mut world, P, Action::Rest { hours: 1 }).unwrap();
        assert_eq!(answer(&mut world, true), Err(Failure::TargetUnavailable));
        let offered = world.standing.commitments.last().unwrap();
        assert_eq!((offered.phase.clone(), world.players[Q.index()].larder.tally.guested), (crate::state::CPhase::Proposed, 0));
        world.validate_invariants().unwrap();
        // Nobody elsewhere is offered one; nor food that keeps, nor a dish the host does not hold.
        let mut world = with_porridge();
        world.players[Q.index()].body.location = open_ground(&world.content);
        assert_eq!(offer(&mut world, "Barley Porridge"), Err(Failure::TargetUnavailable), "nobody can be asked who is not there to be spoken to");
        let mut world = with_porridge();
        give(&mut world, P, "Hardtack", 2, 1);
        assert_eq!(offer(&mut world, "Hardtack"), Err(Failure::InvalidParams));
        assert_eq!(offer(&mut world, "Griddle Bread"), Err(Failure::MissingItems));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn the_death_of_a_diner_leaves_no_meal_to_an_heir() {
        let mut world = with_porridge();
        world.life_death(P);
        assert_eq!(world.cooked_held(P), 0);
        assert_eq!(world.players[P.index()].larder.sitting, None);
    }

    /// A deterministic stream of small numbers for choosing what the people of a test do.
    struct Dice(u64);
    impl Dice { fn roll(&mut self, below: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; usize::try_from(self.0 % below as u64).unwrap() } }

    #[test]
    fn however_people_cook_eat_trade_travel_and_sleep_no_cooked_serving_is_held_outside_a_sitting() {
        let mut wasted = 0;
        for seed in 1..=4u64 {
            let mut world = world();
            let content = world.content.clone();
            let mut dice = Dice(seed.wrapping_mul(0x9e3779b97f4a7c15) | 1);
            let people: Vec<PlayerId> = (0..6).map(PlayerId).collect();
            let plain: Vec<_> = content.recipes.iter().filter(|recipe| content.plain_fare(recipe)).map(|recipe| recipe.id).collect();
            let grocer = content.vendors.iter().find(|vendor| vendor.name.ends_with("-grocer") && vendor.location == world.players[0].body.location).expect("a grocer in the first town");
            let (mut cooked_seen, mut days) = (0u32, 0u32);
            for step in 0..400 {
                let id = people[dice.roll(people.len())];
                if !world.players[id.index()].is_alive() { continue; }
                let here = world.players[id.index()].body.location;
                let mut acts = Vec::new();
                // Stock up when there is a shop, and eat or give away something held.
                if world.content.vendors.iter().any(|vendor| vendor.location == here && vendor.id == grocer.id) {
                    let stock = &grocer.stock[dice.roll(grocer.stock.len().min(12))];
                    acts.push(a2_protocol::Act::Buy { vendor: grocer.id, item: stock.item, qty: 1 + u16::try_from(dice.roll(3)).unwrap() });
                }
                let pantry = world.players[id.index()].larder.pantry.clone();
                if !pantry.is_empty() {
                    let held = &pantry[dice.roll(pantry.len())];
                    match dice.roll(4) {
                        0 => acts.push(a2_protocol::Act::Consume { kind: held.kind, grade: held.grade }),
                        1 => acts.push(a2_protocol::Act::GiveGift { gift: Gift::Food { kind: held.kind, grade: held.grade }, to: people[dice.roll(people.len())] }),
                        2 => acts.push(a2_protocol::Act::Stow { goods: Bundle { goods: vec![Good::Graded { kind: held.kind, grade: held.grade, qty: 1 }] } }),
                        _ => acts.push(a2_protocol::Act::GroupStow { goods: Bundle { goods: vec![Good::Graded { kind: held.kind, grade: held.grade, qty: 1 }] } }),
                    }
                }
                let ways: Vec<_> = content.edges.iter().filter(|edge| edge.from == here && content.locations[edge.to.index()].safe).map(|edge| edge.to).collect();
                let action = match dice.roll(6) {
                    0 | 1 | 2 if !plain.is_empty() => Action::Make { recipe: plain[dice.roll(plain.len())], item: None, patient: None, commission: None },
                    3 if !ways.is_empty() => Action::Travel { to: ways[dice.roll(ways.len())] },
                    4 => Action::Rest { hours: 1 },
                    _ => Action::Wait { minutes: 10 },
                };
                world.players[id.index()].activity = None;
                let report = world.apply(id, Turn { acts, action });
                let _ = report;
                if let Some(activity) = world.players[id.index()].activity.clone() {
                    world.time = activity.ends;
                    world.sync_fame_fixture();
                    world.complete_episode(id);
                }
                // Nothing here is scheduled: what is held is let go rather than left without its end.
                world.queue.clear();
                for player in &mut world.players { player.conditions.clear(); }
                // The clock is moved by hand here, so the turn of the day is too.
                while days < world.time.day() { days += 1; world.day_larder(); }
                if let Err(error) = world.validate_invariants() { panic!("seed {seed} step {step}: {error}"); }
                cooked_seen += world.players.iter().map(|player| world.cooked_held(player.id)).sum::<u32>();
                let outside = world.players.iter().filter(|player| world.cooked_held(player.id) > 0 && player.larder.sitting.is_none()).count();
                assert_eq!(outside, 0, "seed {seed} step {step}");
            }
            assert!(cooked_seen > 20, "the people of seed {seed} cooked");
            wasted += world.players.iter().map(|player| u32::from(player.larder.tally.wasted)).sum::<u32>();
        }
        assert!(wasted > 0, "some meal was lost uneaten by someone who left it");
    }
}

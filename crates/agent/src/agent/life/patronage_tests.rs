//! A house's dealings beyond its menu, as the people in it decide them: leftovers given away,
//! what is given taken by those in want, and a soup kitchen waited for.
use a2_base::ids::*;
use a2_base::Permille;
use a2_content::*;
use a2_protocol::*;
use super::Candidate;
use crate::agent::fixtures::{pack, subjective, view};
use crate::agent::life::fixtures::fixture::{self, Table};
use crate::agent::Deliberation;

const COOKING: SkillId = SkillId(3);
const GREED: TraitId = TraitId(3);
const KEEPER: PlayerId = PlayerId(1);

/// The cognition pack with a table laid in the town (a tavern selling bread at four col), a
/// cook's craft, counters, a day with its evening and night, three days of bed and board kept
/// back, and a bunk at ten col.
fn laid() -> (Content, Table) {
    let mut content = pack();
    let table = fixture::lay(&mut content);
    content.skills.push(SkillDef { id: COOKING, name: "cooking".into() });
    content.counters = CounterDef { diners_per_hour: 6, menu_lines: 6, stall_grade: 2, stall_price: 7, stall_fee: 2, restaurant_kitchen_cap: 5, markup: 500 };
    content.leisure.evening_from = 1080;
    content.leisure.day = DayDef { wake: 360, night_from: 1380, late_per_level: 0, night_urge: 3000, work_urge: 3000, keep_days: 3, meals_a_day: 2 };
    content.locations[0].inn_price = 10;
    content.materials_rules.leaning = 600;
    content.guilds.mess_minute = 1080;
    content.patronage = PatronageDef { want_days: 2, want_markup: 1500, alms_below: 10, alms_wait: 180 };
    (content, table)
}
fn decided<F: Fn(&Deliberation, &Content) -> Vec<Candidate>>(actor: &Observation, content: &Content, by: F) -> Vec<Candidate> {
    let mut content = content.clone();
    let subject = subjective(actor, &mut content);
    by(&Deliberation::new(&subject, &content), &content)
}
fn at(actor: &mut Observation, minute: u32) { actor.time.minute_of_day = minute; }

/// A keeper of a stall in the town in the evening, with two servings of bread left on it.
fn keeping(table: &Table, greed: i32) -> Observation {
    let mut actor = view();
    actor.me.skills.push(SkillStatus { slot: 1, skill: COOKING, proficiency: Permille::new(200) });
    actor.me.counter = Some(CounterStatus { at: LocationId(0), kind: CounterKind::Stall, menu: vec![MenuLine { kind: table.bread, price: 4 }], shift: 0, served: 0, takings: 0 });
    actor.me.larder.pantry = vec![Graded { kind: table.bread, grade: 2, qty: 2 }];
    actor.me.conditions = vec![ConditionStatus { kind: table.fed, grade: 2, until: a2_base::SimTime(100_000) }];
    actor.mind.traits.push(TraitStatus { kind: GREED, value: Permille::new(greed) });
    at(&mut actor, 1100);
    actor
}

#[test]
fn an_open_handed_keeper_gives_the_evenings_leftovers_and_a_grasping_one_lets_them_go() {
    let (content, table) = laid();
    let open_handed = keeping(&table, 300);
    let offers = decided(&open_handed, &content, super::counter::candidates);
    assert_eq!(offers, [
        Candidate { score: 0, acts: vec![Act::PostMenu { menu: vec![MenuLine { kind: table.bread, price: 0 }] }], action: None },
        Candidate { score: 3000, acts: Vec::new(), action: Some(Action::KeepCounter { hours: 1 }) },
    ]);
    // Already posted free, they keep it an hour more and post nothing new.
    let mut posted = open_handed.clone();
    posted.me.counter.as_mut().unwrap().menu[0].price = 0;
    assert_eq!(decided(&posted, &content, super::counter::candidates), [Candidate { score: 3000, acts: Vec::new(), action: Some(Action::KeepCounter { hours: 1 }) }]);
    // A grasping keeper lets it go to waste, and nothing is left to give once it is gone.
    assert!(decided(&keeping(&table, 800), &content, super::counter::candidates).is_empty());
    let mut empty = open_handed;
    empty.me.larder.pantry.clear();
    assert!(!decided(&empty, &content, super::counter::candidates).iter().any(|offer| offer.action == Some(Action::KeepCounter { hours: 1 })));
}

/// Someone hungry in the town with `col` to their name, where a counter is giving away bread.
fn at_a_free_counter(table: &Table, col: u32) -> Observation {
    let mut actor = view();
    actor.me.col = col;
    actor.me.conditions = vec![ConditionStatus { kind: table.hungry, grade: 1, until: a2_base::SimTime(100_000) }];
    actor.here.life.counters = vec![CounterQuote { keeper: KEEPER, kind: CounterKind::Stall, servings: vec![CounterServing { kind: table.bread, grade: 2, qty: 3, price: 0 }], places: 6 }];
    actor
}

#[test]
fn a_free_serving_is_taken_by_the_hard_up_and_left_by_anyone_who_can_pay() {
    let (content, table) = laid();
    let free = Act::Order { keeper: KEEPER, kind: table.bread, grade: 2 };
    // Twenty col does not cover three days of two plain meals and a bunk: they are in want.
    let poor = at_a_free_counter(&table, 20);
    assert!(decided(&poor, &content, super::larder::candidates).iter().any(|offer| offer.acts.contains(&free)));
    // Someone with their keep in hand leaves what is given to those who need it.
    let comfortable = at_a_free_counter(&table, 1000);
    assert!(!decided(&comfortable, &content, super::larder::candidates).iter().any(|offer| offer.acts.contains(&free)));
}

/// Someone hard up whose meal has worn off, in the town where the tavern sells bread.
fn hard_up_at_the_tavern(content: &Content, table: &Table) -> Observation {
    let mut actor = view();
    actor.me.col = 20;
    let shop = &content.vendors[table.tavern.index()];
    actor.here.vendors = vec![VendorStatus { vendor: shop.id, stock: shop.stock.iter().map(|stock| VendorStock { kind: stock.item, buy_price: u32::from(stock.price), sell_price: 0 }).collect(), buyback: Vec::new(), services: Vec::new() }];
    actor
}

#[test]
fn someone_hard_up_holds_off_buying_supper_when_a_soup_kitchen_lays_its_places_soon() {
    let (content, table) = laid();
    let bought = |offers: &[Candidate]| offers.iter().flat_map(|offer| &offer.acts).any(|act| matches!(act, Act::Buy { item, .. } if *item == table.bread));
    let mut actor = hard_up_at_the_tavern(&content, &table);
    at(&mut actor, 1000);
    assert!(bought(&decided(&actor, &content, super::larder::candidates)), "with no soup kitchen here, supper is bought");
    actor.here.life.soup_kitchens = vec![GroupId(0)];
    assert!(!bought(&decided(&actor, &content, super::larder::candidates)), "eighty minutes before the kitchen's meal, they wait for it");
    // Too long before it, or once already hungry, they eat as they would.
    at(&mut actor, 700);
    assert!(bought(&decided(&actor, &content, super::larder::candidates)));
    at(&mut actor, 1000);
    actor.me.conditions = vec![ConditionStatus { kind: table.hungry, grade: 1, until: a2_base::SimTime(100_000) }];
    assert!(bought(&decided(&actor, &content, super::larder::candidates)));
}

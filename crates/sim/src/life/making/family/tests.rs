use a2_base::{Permille, SimTime};
use a2_base::ids::*;
use a2_content::IngredientNeed;
use a2_protocol::{CourtshipStatus, HandedDown, Proposal, ReasonRef, Window};
use crate::life::larder::provisions::{cook, cooking, world, P, Q};
use crate::World;

const R: PlayerId = PlayerId(2);

/// A home recipe the shipped pack's cooks know by their trade, asking only for things named.
fn home_recipe(world: &World) -> RecipeId {
    let content = &world.content;
    content.recipes.iter().find(|recipe| content.home_recipe(recipe) && content.trade_recipe(recipe) && recipe.ingredients.iter().all(|(need, _)| matches!(need, IngredientNeed::Item(_))))
        .expect("the pack has a home recipe of the cook's trade").id
}
fn court(world: &mut World, a: PlayerId, b: PlayerId) {
    for (from, to) in [(a, b), (b, a)] { world.players[from.index()].romance.courtships.push(CourtshipStatus { partner: to, dates: 2, last_date: SimTime::ZERO, last_intimacy: None }); }
}
fn slot_cooking(world: &mut World, id: PlayerId) {
    let craft = cooking(&world.content);
    world.players[id.index()].slots[0] = Some(craft);
    world.players[id.index()].proficiency.insert(craft, Permille::new(500));
}
fn accept(world: &mut World, to: PlayerId) { let message = *world.players[to.index()].standing.inbox.last().unwrap(); world.reply(to, message, true).unwrap(); }
/// A free lesson of the recipe, accepted and sat through to its end.
fn lesson(world: &mut World, teacher: PlayerId, pupil: PlayerId, recipe: RecipeId) {
    let at = world.players[teacher.index()].body.location;
    world.players[pupil.index()].body.location = at;
    let window = Window { start: world.time, end: world.time.plus_minutes(u32::from(world.content.materials_rules.lesson_minutes).max(60)) };
    world.propose(teacher, pupil, Proposal::Lesson { recipe, fee: 0, at, window: window.clone() }, None).unwrap();
    accept(world, pupil);
    world.time = window.end;
    world.settle_commitments(teacher);
    // The lesson was settled by hand, so what the scheduler would have done in its hour is dropped.
    let now = world.time;
    world.queue.retain(|&(time, _), _| time >= now);
}
fn handed_down(world: &World) -> Vec<&a2_model::state::ChronicleEvent> {
    world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == "recipe-handed-down").collect()
}
/// What the recipe asks for, bought into the cook's pantry.
fn makings(world: &mut World, id: PlayerId, recipe: RecipeId) {
    let asked: Vec<_> = world.content.recipes[recipe.index()].ingredients.iter().map(|(need, qty)| match need { IngredientNeed::Item(kind) => (*kind, *qty), IngredientNeed::AnyOf(_) => unreachable!("chosen for named ingredients") }).collect();
    for (kind, qty) in asked { world.add_graded(id, kind, 2, qty, Some(crate::ledger::Source::Bought)).unwrap(); }
}

#[test]
fn a_home_recipe_is_handed_down_to_family_who_do_not_cook_and_they_cook_it_after_without_the_craft() {
    let mut world = world();
    let recipe = home_recipe(&world);
    let craft = cooking(&world.content);
    slot_cooking(&mut world, P);
    court(&mut world, P, Q);
    // Unslotted, the pupil cannot cook it before it is handed down.
    makings(&mut world, Q, recipe);
    assert_eq!(cook(&mut world, Q, recipe), Err(a2_protocol::Failure::MissingSkill));
    lesson(&mut world, P, Q, recipe);
    assert!(world.knows_recipe(Q, recipe), "family need not practise the craft to be taught a home recipe");
    let told = handed_down(&world);
    assert_eq!(told.len(), 1);
    assert_eq!((told[0].actors.clone(), told[0].value, told[0].second), (vec![P, Q], i32::from(recipe.0), Some(1)));
    let lesson_given = world.chronicle.iter().find(|event| world.content.chronicle_kinds[event.kind.index()].name == "lesson-given").unwrap().id;
    assert!(told[0].reasons.iter().any(|reason| reason.reference == ReasonRef::Event(lesson_given)));
    assert_eq!(world.players[Q.index()].making.handed, [HandedDown { recipe, from: P, event: told[0].id, hands: 1, cooked: false }]);
    // Now they cook it at a beginner's hand, craft or none, and the craft learns nothing from it.
    cook(&mut world, Q, recipe).unwrap();
    assert!(world.players[Q.index()].making.handed[0].cooked);
    assert!(world.players[Q.index()].proficiency.get(&craft).is_none_or(|held| held.get() == 0));
    world.validate_invariants().unwrap();
}

#[test]
fn a_stranger_who_does_not_cook_is_not_taught_it_and_the_line_runs_on_through_family() {
    let mut world = world();
    let recipe = home_recipe(&world);
    slot_cooking(&mut world, P);
    // A recipe known only by trade is offered to family alone; one learned may be offered to anyone,
    // so it is the pupil's want of the craft that refuses the stranger.
    world.learn_recipe(P, recipe);
    lesson(&mut world, P, R, recipe);
    assert!(!world.knows_recipe(R, recipe) && handed_down(&world).is_empty(), "not family: the lesson keeps its old rule");
    court(&mut world, P, Q);
    lesson(&mut world, P, Q, recipe);
    court(&mut world, Q, R);
    lesson(&mut world, Q, R, recipe);
    let told = handed_down(&world);
    assert_eq!(told.iter().map(|event| (event.actors.clone(), event.second)).collect::<Vec<_>>(), [(vec![P, Q], Some(1)), (vec![Q, R], Some(2))]);
    assert!(told[1].reasons.iter().any(|reason| reason.reference == ReasonRef::Event(told[0].id)), "the line is kept as a chain of causes");
    assert_eq!(world.players[R.index()].making.handed[0].hands, 2);
    world.validate_invariants().unwrap();
}

/// Family who refuse every free lesson the moment it is offered, while the teacher's other offers
/// to someone who never answers keep the teacher's list of agreements full. However often the
/// teacher decides in that one minute, no recipe goes out twice: each offer wakes the one it is
/// made to, so offering again what they have just refused would never let the minute end.
#[test]
fn a_refused_lesson_is_not_offered_again_in_its_window_however_full_the_teacher_s_agreements() {
    let mut world = world();
    // Late in an evening, when the teacher has nothing better to do than offer it in passing.
    world.time = SimTime(28675);
    slot_cooking(&mut world, P);
    court(&mut world, P, Q);
    let at = world.players[P.index()].body.location;
    assert!(world.content.locations[at.index()].safe, "the teacher starts somewhere safe to teach");
    for id in [Q, R] { world.players[id.index()].body.location = at; }
    for _ in 0..7 { world.propose(P, R, Proposal::Meet { at, window: Window { start: world.time.plus_minutes(600), end: world.time.plus_minutes(660) } }, None).unwrap(); }
    let mut offered = Vec::new();
    for _ in 0..8 {
        for act in crate::agent::decide(&world.observe(P), &world.content).acts {
            let a2_protocol::Act::Propose { to: Q, proposal: proposal @ Proposal::Lesson { recipe, .. }, .. } = act else { continue; };
            world.propose(P, Q, proposal, None).unwrap();
            let message = *world.players[Q.index()].standing.inbox.last().unwrap();
            world.reply(Q, message, false).unwrap();
            offered.push(recipe);
        }
    }
    assert!(!offered.is_empty(), "family here are offered a home recipe");
    let mut distinct = offered.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), offered.len(), "a recipe refused within its window is offered again: {offered:?}");
    for id in [P, Q, R] { assert!(world.players[id.index()].standing.commitments.len() <= 8, "the lists of agreements keep their bound"); }
}

#[test]
fn no_more_than_eight_recipes_are_handed_down_to_one_person() {
    let mut world = world();
    let recipe = home_recipe(&world);
    slot_cooking(&mut world, P);
    court(&mut world, P, Q);
    let event = EventId(0);
    world.players[Q.index()].making.handed = (0..crate::life::making::MAX_HANDED_DOWN).map(|at| HandedDown { recipe: RecipeId(u16::try_from(at).unwrap() + 30000), from: P, event, hands: 1, cooked: false }).collect();
    lesson(&mut world, P, Q, recipe);
    assert!(!world.knows_recipe(Q, recipe) && handed_down(&world).is_empty(), "a ninth is refused");
}

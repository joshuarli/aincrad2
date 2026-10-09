//! Comfort meals: the right dish at a town's table ends the passing response it soothes.

use super::*;
use a2_base::Permille;
use a2_content::NerveEntryDef;

const P:PlayerId=PlayerId(0);

fn shipped()->World {
    static PACK:std::sync::OnceLock<(Content,a2_battle::BattlePack)>=std::sync::OnceLock::new();
    let (content,battle)=PACK.get_or_init(||{let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&root).unwrap(),a2_cardinal::battle::compile_battle(&root).unwrap())});
    let mut content=content.clone();content.population.count=2;content.nerve.gain_share=Permille::ONE;
    let mut world=World::new(&content,battle,91);
    world.queue.clear();
    for player in &mut world.players {player.conditions.clear();player.nerve.stress=0;player.activity=None;player.relations.clear();player.larder.ate_today=false;}
    world
}
fn entry(world:&World,name:&str)->NerveEntryDef {world.content.nerve_entries.iter().find(|row|row.name==name).unwrap().clone()}
fn item(world:&World,name:&str)->ItemKindId {world.content.items.iter().find(|def|def.name==name).unwrap().id}
fn town(world:&World)->LocationId {world.content.towns[0].location}
fn wild(world:&World)->LocationId {world.content.locations.iter().find(|place|world.content.town(place.id).is_none()&&world.content.seat_at(place.id)).unwrap().id}
/// The person breaks with the response, standing where they will eat, with stress at thirty.
fn marked(world:&mut World,name:&str,at:LocationId)->EventId {
    world.players[P.index()].body.location=at;
    world.players[P.index()].nerve.stress=30;
    let row=entry(world,name);
    let cause=world.cause_named("fight").unwrap();
    world.nerve_mark_outcome(P,&row,cause,None);
    world.chronicle.last().unwrap().id
}
fn holds_mark(world:&World,mark:a2_base::ids::TraitId)->bool {
    world.players[P.index()].nerve.leisure.lifestyle.iter().any(|held|held.0==mark)&&world.players[P.index()].nerve.course.marks.iter().any(|row|world.content.nerve_entries[row.entry.index()].mark==mark)
}
fn eat(world:&mut World,dish:&str) {
    let kind=item(world,dish);
    world.add_graded(P,kind,2,1,Some(crate::ledger::Source::Made)).unwrap();
    world.eat_or_drink(P,kind,2).unwrap();
}
fn soothed(world:&World)->Vec<&a2_model::state::ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="soothed").collect()}

#[test]
fn the_right_dish_at_a_town_table_ends_the_passing_response_it_soothes_and_eases() {
    let mut world=shipped();
    let at=town(&world);
    let broke=marked(&mut world,"bad-night",at);
    let bad_night=entry(&world,"bad-night");
    assert!(holds_mark(&world,bad_night.mark)&&world.players[P.index()].nerve.course.no_rest_until>world.time,"a bad night keeps them from rest and marks them");
    eat(&mut world,"Barley Porridge");
    assert!(!holds_mark(&world,bad_night.mark),"porridge at a town's table soothes a bad night");
    assert!(world.players[P.index()].nerve.course.no_rest_until<=world.time,"and the night it stood in the way of is theirs again");
    assert_eq!(world.players[P.index()].nerve.stress,26,"eased by what the dish gives");
    let told=soothed(&world);
    assert_eq!(told.len(),1);
    assert_eq!((told[0].actors.clone(),told[0].value,told[0].second),(vec![P],i32::from(bad_night.id.0),Some(i32::from(item(&world,"Barley Porridge").0))));
    assert!(told[0].reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Event(broke)),"the soothing is caused by the break that set the mark");
    world.validate_invariants().unwrap();
}

#[test]
fn the_wrong_dish_a_field_fire_or_a_lasting_mark_soothe_nothing() {
    // The wrong dish: the mark stays its full course.
    let mut world=shipped();
    let at=town(&world);
    marked(&mut world,"bad-night",at);
    let mark=entry(&world,"bad-night").mark;
    eat(&mut world,"Boiled Eggs");
    assert!(holds_mark(&world,mark)&&soothed(&world).is_empty());
    assert_eq!(world.players[P.index()].nerve.stress,30);
    // The right dish at a fire in the open is a meal and no comfort.
    let mut world=shipped();
    let out=wild(&world);
    marked(&mut world,"bad-night",out);
    eat(&mut world,"Barley Porridge");
    assert!(holds_mark(&world,mark)&&soothed(&world).is_empty());
    // A lasting response is not a meal's to end, though the dish were said to soothe it.
    let mut world=shipped();
    let leaver=entry(&world,"walked-out");
    assert!(leaver.persistent);
    let porridge=item(&world,"Barley Porridge");
    std::sync::Arc::make_mut(&mut world.content).soothing.push(a2_content::SoothingDef {dish:porridge,mark:leaver.mark,eases:9});
    marked(&mut world,"walked-out",at);
    eat(&mut world,"Barley Porridge");
    assert!(holds_mark(&world,leaver.mark)&&soothed(&world).is_empty());
}

#[test]
fn whoever_eats_the_comfort_is_rid_of_the_mark_days_before_whoever_does_not() {
    // Two alike, both shaken into bad dreams on the same day; one sits down to mushroom soup, the other to porridge.
    let mut soothed_world=shipped();
    let mut unsoothed=shipped();
    let at=town(&soothed_world);
    for world in [&mut soothed_world,&mut unsoothed] {marked(world,"bad-dreams",at);}
    let mark=entry(&soothed_world,"bad-dreams").mark;
    eat(&mut soothed_world,"Mushroom Soup");
    eat(&mut unsoothed,"Barley Porridge");
    let mut days_marked=[0u32;2];
    for _ in 0..10 {
        for (at,world) in [&mut soothed_world,&mut unsoothed].into_iter().enumerate() {
            if holds_mark(world,mark) {days_marked[at]+=1;}
            world.time=a2_base::SimTime(world.time.0+a2_base::time::MINUTES_PER_DAY);
            world.daily_nerve(P);
        }
    }
    assert_eq!(days_marked[0],0,"the comfort ended it at the table");
    assert!(days_marked[1]>=7,"without it the dreams ran their course: {days_marked:?}");
    assert!(world_poor_sleep(&soothed_world)<world_poor_sleep(&unsoothed));
}
fn world_poor_sleep(world:&World)->u32 {world.players[P.index()].nerve.course.poor_sleep_until}

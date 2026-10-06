use super::*;
use crate::life::apothecary::tests::{shelf_world, Shelved};
use crate::World;

fn offered(world:&World,id:PlayerId)->Vec<Candidate> {
    let observed=world.observe(id);
    let view=crate::view::AgentView::from_observation(&observed);
    candidates(&Deliberation::new(&view,&world.content),&world.content)
}
fn packing(world:&World,id:PlayerId,to:LocationId)->Vec<Act> {
    let observed=world.observe(id);
    let view=crate::view::AgentView::from_observation(&observed);
    let mut acts=Vec::new();
    pack(&Deliberation::new(&view,&world.content),&world.content,&Action::Travel {to},&mut acts);
    acts
}
fn believe(world:&mut World,id:PlayerId,name:FactName,place:LocationId,value:i32) {
    let kind=world.content.runtime.fact(name).expect("the fixture has the fact");
    world.players[id.index()].beliefs.retain(|held|!(held.key.kind==kind&&held.key.a==u32::from(place.0)));
    world.players[id.index()].beliefs.push(crate::state::Belief {key:crate::state::FactKey {kind,a:u32::from(place.0),b:0},value,confidence:a2_base::Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:world.time,contested:false});
    world.players[id.index()].beliefs.sort_by_key(|held|held.key);
}

#[test]
fn a_belt_is_hung_for_how_dangerous_the_place_is_believed_to_be() {
    let Shelved {mut world,me,field,draught,bandage,slow,..}=shelf_world();
    world.players[me.index()].wallet=10_000;
    let hung=|world:&World|packing(world,me,field).into_iter().find_map(|act|match act {Act::Belt {places}=>Some(places.into_iter().map(|place|place.kind).collect::<Vec<_>>()),_=>None}).unwrap_or_default();
    let bought=|world:&World|packing(world,me,field).into_iter().filter_map(|act|match act {Act::Buy {item,qty,..}=>Some((item,qty)),_=>None}).collect::<Vec<_>>();
    // A place believed no stronger than they are: the first two things of what anyone
    // carries and one more for going alone, one of each.
    believe(&mut world,me,FactName::ZoneDanger,field,1);
    assert_eq!(hung(&world),[draught,bandage,slow]);
    assert_eq!(bought(&world),[(bandage,1),(slow,1)],"the draught they came with is enough of that");
    // Two levels above them: as far as the belt goes, and three of each.
    believe(&mut world,me,FactName::ZoneDanger,field,3);
    assert_eq!(hung(&world).len(),4);
    assert!(bought(&world).iter().all(|(item,qty)|*qty==if *item==draught {2} else {3}),"{:?}",bought(&world));
    // With nothing to spare, the belt is what they already hold.
    world.players[me.index()].wallet=0;
    assert_eq!((hung(&world),bought(&world)),(vec![draught],Vec::new()));
}

#[test]
fn an_antidote_is_packed_only_for_a_place_said_to_hold_venom_true_or_not() {
    let Shelved {mut world,me,field,antidote,..}=shelf_world();
    world.players[me.index()].wallet=10_000;
    believe(&mut world,me,FactName::ZoneDanger,field,1);
    let packs_antidote=|world:&World|packing(world,me,field).iter().any(|act|matches!(act,Act::Buy {item,..} if *item==antidote));
    assert!(!packs_antidote(&world),"nobody has said the place poisons");
    // Nothing in the fixture's field poisons: someone told it does packs one for nothing.
    believe(&mut world,me,FactName::ZoneVenom,field,1);
    assert!(packs_antidote(&world));
    believe(&mut world,me,FactName::ZoneVenom,field,0);
    assert!(!packs_antidote(&world));
}

#[test]
fn nobody_packs_from_anywhere_but_a_safe_place_and_nothing_is_packed_for_one() {
    let Shelved {mut world,me,field,town,..}=shelf_world();
    world.players[me.index()].wallet=10_000;
    assert!(packing(&world,me,town).is_empty(),"going to a town asks for nothing");
    world.players[me.index()].body.location=field;
    assert!(packing(&world,me,field).is_empty(),"there is nothing to pack from in a field");
}

#[test]
fn away_from_a_town_a_hurt_person_drinks_the_slow_draught_first_and_a_quick_one_only_when_the_last_has_passed() {
    let Shelved {mut world,me,field,draught,slow,sick,..}=shelf_world();
    world.queue.clear();
    world.players[me.index()].body.location=field;
    world.players[me.index()].body.hp=world.players[me.index()].body.hp_max/4;
    world.add_graded(me,slow,2,1, Some(crate::ledger::Source::Birth)).unwrap();
    let drinks=|world:&World|offered(world,me).into_iter().flat_map(|candidate|candidate.acts).find_map(|act|match act {Act::Use {kind,..}=>Some(kind),_=>None});
    assert_eq!(drinks(&world),Some(slow));
    world.take_graded(me,slow,2,1, Some(crate::ledger::Loss::Used)).unwrap();
    assert_eq!(drinks(&world),Some(draught));
    world.apply_condition(me,sick,1);
    assert_eq!(drinks(&world),None,"another on top of the last would do little");
    world.players[me.index()].conditions.clear();
    world.players[me.index()].body.hp=world.players[me.index()].body.hp_max;
    assert_eq!(drinks(&world),None,"whoever is whole drinks nothing");
}

use super::*;
use crate::agent::life::fixtures::{shelf_content, Scene};
use a2_protocol::ConditionStatus;

struct Shelved {scene:Scene,me:PlayerId,town:LocationId,field:LocationId,draught:ItemKindId,bandage:ItemKindId,slow:ItemKindId,antidote:ItemKindId,sick:ConditionId}
fn shelf_scene()->Shelved {
    let mut scene=Scene::new(shelf_content());
    let kit=Graded {kind:ItemKindId(1),grade:PLAIN,qty:1};
    let me=&mut scene.observers[0].me;
    me.larder.pantry=vec![kit.clone()];
    me.pack=a2_protocol::PackStatus {places:6,used:1,belt_places:4,belt:vec![kit],packed:false,style:None};
    Shelved {scene,me:PlayerId(0),town:LocationId(0),field:LocationId(1),draught:ItemKindId(1),bandage:ItemKindId(2),slow:ItemKindId(3),antidote:ItemKindId(4),sick:ConditionId(0)}
}
fn offered(scene:&Scene,id:PlayerId)->Vec<Candidate> {
    let observed=scene.observation(id);
    let view=crate::view::AgentView::from_observation(&observed);
    candidates(&Deliberation::new(&view,&scene.content),&scene.content)
}
fn packing(scene:&Scene,id:PlayerId,to:LocationId)->Vec<Act> {
    let observed=scene.observation(id);
    let view=crate::view::AgentView::from_observation(&observed);
    let mut acts=Vec::new();
    pack(&Deliberation::new(&view,&scene.content),&scene.content,&Action::Travel {to},&mut acts);
    acts
}
fn believe(scene:&mut Scene,id:PlayerId,name:FactName,place:LocationId,value:i32) {scene.believe(id,name,u32::from(place.0),0,value);}

#[test]
fn a_belt_is_hung_for_how_dangerous_the_place_is_believed_to_be() {
    let Shelved {mut scene,me,field,draught,bandage,slow,..}=shelf_scene();
    scene.observers[me.index()].me.col=10_000;
    let hung=|scene:&Scene|packing(scene,me,field).into_iter().find_map(|act|match act {Act::Belt {places}=>Some(places.into_iter().map(|place|place.kind).collect::<Vec<_>>()),_=>None}).unwrap_or_default();
    let bought=|scene:&Scene|packing(scene,me,field).into_iter().filter_map(|act|match act {Act::Buy {item,qty,..}=>Some((item,qty)),_=>None}).collect::<Vec<_>>();
    // A place believed no stronger than they are: the first two things of what anyone
    // carries and one more for going alone, one of each.
    believe(&mut scene,me,FactName::ZoneDanger,field,1);
    assert_eq!(hung(&scene),[draught,bandage,slow]);
    assert_eq!(bought(&scene),[(bandage,1),(slow,1)],"the draught they came with is enough of that");
    // Two levels above them: as far as the belt goes, and three of each.
    believe(&mut scene,me,FactName::ZoneDanger,field,3);
    assert_eq!(hung(&scene).len(),4);
    assert!(bought(&scene).iter().all(|(item,qty)|*qty==if *item==draught {2} else {3}),"{:?}",bought(&scene));
    // With nothing to spare, the belt is what they already hold.
    scene.observers[me.index()].me.col=0;
    assert_eq!((hung(&scene),bought(&scene)),(vec![draught],Vec::new()));
}

#[test]
fn an_antidote_is_packed_only_for_a_place_said_to_hold_venom_true_or_not() {
    let Shelved {mut scene,me,field,antidote,..}=shelf_scene();
    scene.observers[me.index()].me.col=10_000;
    believe(&mut scene,me,FactName::ZoneDanger,field,1);
    let packs_antidote=|scene:&Scene|packing(scene,me,field).iter().any(|act|matches!(act,Act::Buy {item,..} if *item==antidote));
    assert!(!packs_antidote(&scene),"nobody has said the place poisons");
    // Nothing in the fixture's field poisons: someone told it does packs one for nothing.
    believe(&mut scene,me,FactName::ZoneVenom,field,1);
    assert!(packs_antidote(&scene));
    believe(&mut scene,me,FactName::ZoneVenom,field,0);
    assert!(!packs_antidote(&scene));
}

#[test]
fn nobody_packs_from_anywhere_but_a_safe_place_and_nothing_is_packed_for_one() {
    let Shelved {mut scene,me,field,town,..}=shelf_scene();
    scene.observers[me.index()].me.col=10_000;
    assert!(packing(&scene,me,town).is_empty(),"going to a town asks for nothing");
    scene.observers[me.index()].me.location=field;
    assert!(packing(&scene,me,field).is_empty(),"there is nothing to pack from in a field");
}

#[test]
fn away_from_a_town_a_hurt_person_drinks_the_slow_draught_first_and_a_quick_one_only_when_the_last_has_passed() {
    let Shelved {mut scene,me,field,draught,slow,sick,..}=shelf_scene();
    scene.observers[me.index()].me.location=field;
    scene.observers[me.index()].me.hp=scene.observers[me.index()].me.hp_max/4;
    scene.observers[me.index()].me.larder.pantry.push(Graded {kind:slow,grade:2,qty:1});
    let drinks=|scene:&Scene|offered(scene,me).into_iter().flat_map(|candidate|candidate.acts).find_map(|act|match act {Act::Use {kind,..}=>Some(kind),_=>None});
    assert_eq!(drinks(&scene),Some(slow));
    scene.observers[me.index()].me.larder.pantry.retain(|held|held.kind!=slow);
    assert_eq!(drinks(&scene),Some(draught));
    scene.observers[me.index()].me.conditions.push(ConditionStatus {kind:sick,grade:1,until:scene.time.plus_minutes(90)});
    assert_eq!(drinks(&scene),None,"another on top of the last would do little");
    scene.observers[me.index()].me.conditions.clear();
    scene.observers[me.index()].me.hp=scene.observers[me.index()].me.hp_max;
    assert_eq!(drinks(&scene),None,"whoever is whole drinks nothing");
}

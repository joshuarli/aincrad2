//! History reads the same discoveries, journals and provenance the resolver saved.
use super::*;
use a2_base::ids::ItemId;
use a2_sim::{life::whimsy::First, ItemOwner};

#[test]
fn whimsy_history_names_first_finders_tells_keepsake_origins_and_changes_nothing() {
    let mut saved=fixture();
    let def=saved.content.moments.iter().find(|moment|moment.keepsake.is_some()).unwrap().clone();
    let me=PlayerId(0);let other=PlayerId(1);let day=2;
    saved.world.moments[def.id.index()]=a2_sim::life::whimsy::MomentState {first_finder:Some(me),found:Some(SimTime(day*1440)),name:Some("<Rain bells>".into())};
    saved.world.players[0].whimsy.note(First::Moment(def.id),day);
    saved.world.players[0].whimsy.note(First::Keepsake(def.id),day);
    // A place first stood in and a dish first tasted are firsts too, told elsewhere on the sheet.
    let dish=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Food).expect("the pack has a dish").id;
    saved.world.players[0].whimsy.note(First::Place(saved.content.population.start),day);
    saved.world.players[0].whimsy.note(First::Dish(dish),day);
    // Only a thing of a rare kind has its story followed, so the keepsake's kind is one.
    saved.content.items[def.keepsake.unwrap().index()].rarity=a2_content::ItemRarity::Rare;
    let source=saved.world.players[0].weapon.unwrap();let mut keepsake=saved.world.items[source.index()].clone();
    keepsake.id=ItemId(u32::try_from(saved.world.items.len()).unwrap());keepsake.kind=def.keepsake.unwrap();keepsake.created=SimTime(day*1440);keepsake.author=Some(me);keepsake.owner=ItemOwner::Player(other);keepsake.owners=vec![me,other];keepsake.plus=0;
    let item=keepsake.id;saved.world.items.push(keepsake);saved.world.players[1].unique_items.push(item);
    let first=event(&mut saved,"moment-found",vec![me],day*1440);saved.world.chronicle[first.index()].value=i32::from(def.id.0);saved.world.chronicle[first.index()].location=def.location;saved.world.chronicle[first.index()].item=Some(item);
    let transfer=event(&mut saved,"item-transferred",vec![other,me],3*1440);saved.world.chronicle[transfer.index()].item=Some(item);
    let given=event(&mut saved,"keepsake-given",vec![me,other],3*1440);saved.world.chronicle[given.index()].item=Some(item);saved.world.chronicle[given.index()].value=i32::from(def.id.0);
    let before=saved.world.snapshot();
    let ctx=context(&saved);
    // A person's sheet has no journal of firsts. What they were first to taste is a row of how they lived, with no count, and a place first stood in is not listed.
    let sheet_of=sheet(&ctx,Ref::Player(me));
    let living=super::section_of(&sheet_of,"living").expect("the sheet says how they lived");
    assert!(!sheet_of.contains("Journal of firsts")&&!sheet_of.contains("Stood in")&&!sheet_of.contains("Kept from"),"{sheet_of}");
    assert!(living.split("<span class=\"k\">Tasted</span><span>").nth(1).expect("a first dish is a row of Living").split("</div>").next().unwrap().contains(&format!("data-ref=\"{}\"",Ref::Kind(dish).key())));
    // The record of discoveries names the place and what was found, and nobody's being first.
    let board=ctx.moments_section("moments",Scope::WHOLE);assert!(board.contains("&lt;Rain bells&gt;")&&board.contains(&escape(&def.describe)));assert!(!board.contains("first found by")&&!board.contains("<Rain bells>"));
    let story=sheet(&ctx,Ref::Gear(item));assert!(story.contains(&escape(&def.describe)),"the thing remembers its discovery");assert!(story.contains("gave it to"),"its passing is identified as a gift");
    let metrics=a2_analysis::metrics::measure(&saved.world,&saved.content);assert_eq!(metrics.values["whimsy.moments_found"],1);assert_eq!(metrics.values["whimsy.keepsakes_given"],1);assert_eq!(metrics.values["whimsy.journal_firsts"],4);
    assert_eq!(saved.world.snapshot(),before);
}

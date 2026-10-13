//! The injuries row of a person's sheet: what is lost, what is only hurt, and what is told once.
use super::*;
use a2_battle::record::Condition;
use a2_sim::bridge::Wounding;

#[test]
fn a_part_that_is_only_hurt_is_not_lost_and_a_wound_on_a_lost_part_is_not_told_twice() {
    let mut saved=fixture();
    let body=saved.battle.species[saved.battle.bridge.as_ref().expect("the fixture fights").player_species.index()].body;
    let name=|part:u8|saved.battle.bodies[body.index()].parts[usize::from(part)].name.replace('-'," ");
    let (hurt,gone,gone_wounded,cut)=(name(0),name(1),name(2),name(3));
    let at=SimTime(0);
    // Four parts: one hurt and whole, one lost, one lost that also holds an old wound, and one cut that is also marked as hurt.
    let hurt_part=Wounding {condition:Condition::Wounded,damage:5,..Wounding::fresh(0,None,1,false,true,at,None)};
    let lost_part=Wounding::fresh(1,None,3,true,true,at,None);
    let wound_on_lost=Wounding {condition:Condition::Gone,..Wounding::fresh(2,Some(0),1,false,true,at,None)};
    let lost_above=Wounding::fresh(2,None,3,true,true,at,None);
    let cut_part=Wounding::fresh(3,Some(0),1,false,true,at,None);
    let hurt_beside_cut=Wounding {condition:Condition::Wounded,damage:2,..Wounding::fresh(3,None,1,false,true,at,None)};
    saved.world.players[0].fighting.injuries=vec![hurt_part,lost_part,wound_on_lost,lost_above,cut_part,hurt_beside_cut];
    let html=render(&saved);
    let standing=unlinked(section_of(sheet_in(&html,"p0"),"standing").expect("how they stand is a part of the sheet"));
    let row=standing.split("<span class=\"k\">Injuries</span><span>").nth(1).expect("an injuries row").split("</span></div>").next().unwrap().to_owned();
    let told:Vec<&str>=row.split(" · ").collect();
    assert_eq!(told.len(),4,"{row}");
    assert!(told.contains(&format!("the {hurt} hurt").as_str()),"a hurt part is not a lost one: {row}");
    assert!(told.contains(&format!("the {gone} lost").as_str())&&told.contains(&format!("the {gone_wounded} lost").as_str()),"{row}");
    assert_eq!(row.matches(&gone_wounded).count(),1,"a wound on a lost part is the loss: {row}");
    assert_eq!(row.matches(&cut).count(),1,"a part cut and hurt is told by the cut: {row}");
    assert_eq!(row.matches("lost").count(),2,"{row}");
}

/// Two hurts of one kind on one part read alike: the row tells it once with how many.
#[test]
fn two_alike_injuries_on_one_part_are_one_entry_with_how_many() {
    let mut saved=fixture();
    let body=saved.battle.species[saved.battle.bridge.as_ref().expect("the fixture fights").player_species.index()].body;
    let part=saved.battle.bodies[body.index()].parts[0].name.replace('-'," ");
    let hurt=|damage:i32|Wounding {condition:Condition::Wounded,damage,..Wounding::fresh(0,Some(0),1,false,true,SimTime(0),None)};
    saved.world.players[0].fighting.injuries=vec![hurt(5),hurt(6)];
    let html=render(&saved);
    let standing=unlinked(section_of(sheet_in(&html,"p0"),"standing").expect("how they stand is a part of the sheet"));
    let row=standing.split("<span class=\"k\">Injuries</span><span>").nth(1).expect("an injuries row").split("</span></div>").next().unwrap().to_owned();
    assert_eq!(row.matches(&part).count(),1,"{row}");
    assert!(row.ends_with(" ×2"),"{row}");
}

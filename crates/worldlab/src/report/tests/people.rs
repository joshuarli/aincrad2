//! Wording and counts on a person's sheet that must read the same wherever they are said.
use super::*;


#[test]
fn a_trait_held_from_two_sources_is_one_line_of_who_they_are_at_the_highest_level() {
    let mut saved=fixture();
    let gift=saved.content.traits.iter().find(|def|def.family==a2_content::TraitFamily::Gift).expect("a gift").clone();
    let player=&mut saved.world.players[0];
    player.sheet.traits=vec![(gift.id,1)];
    // The same name earned as a mark of nerve, one level higher.
    player.nerve.leisure.lifestyle=vec![(gift.id,2)];
    let html=render(&saved);
    let character=unlinked(section_of(sheet_in(&html,"p0"),"character").expect("who they are is a part of the sheet"));
    let gifts=character.split("<span class=\"k\">Gifts</span><span>").nth(1).expect("a gifts row").split("</span>").next().unwrap();
    assert_eq!(gifts,format!("{} II",gift.title),"the gift is said once: {character}");
}


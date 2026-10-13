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


#[test]
fn what_a_person_knew_and_where_they_ranked_are_one_link_and_never_a_label_that_opens_nothing() {
    let (_,html)=climb();
    let mut both=0;
    for (_,_,body) in templates(html) {
        let Some(onward)=body.split("<p class=\"onward\">").nth(1).map(|rest|rest.split("</p>").next().unwrap()) else {continue;};
        assert!(!onward.contains("quiet"),"a link that opens nothing is drawn beside the one that does: {onward}");
        if onward.contains("their work and rankings") {both+=1;assert_eq!(onward.matches("data-kind=\"record\"").count(),1,"the one ledger is linked once: {onward}");}
    }
    assert!(both>0,"some sheet has both a ledger of what was known and a ranking");
}


#[test]
fn a_pack_over_its_places_is_counted_the_way_a_pack_within_them_is() {
    let mut saved=fixture();
    let content=saved.content.clone();
    let kind=content.items.iter().find(|item|content.per_place(item.id)>0).expect("some good takes a place").id;
    let (places,full)=(a2_sim::life::apothecary::pack_places(&content,&saved.world.players[0]),a2_sim::life::apothecary::pack_used(&content,&saved.world.players[0]));
    assert!(places!=u32::MAX&&full<=places);
    saved.world.players[0].inventory.insert(kind,u16::MAX);saved.world.ledger.items[kind.index()].sources[a2_sim::ledger::Source::Birth as usize]+=u64::from(u16::MAX);
    let used=a2_sim::life::apothecary::pack_used(&content,&saved.world.players[0]);
    assert!(used>places,"the pack is over its places");
    let html=render(&saved);
    let kit=unlinked(section_of(sheet_in(&html,"p0"),"kit").expect("what they have is a part of the sheet"));
    assert!(kit.contains(&format!("{used} of {places} places")),"{kit}");
    assert!(!kit.contains("over the"),"{kit}");
}


#[test]
fn two_axes_that_name_their_band_alike_are_told_apart_and_a_lone_word_is_not_qualified() {
    use a2_base::fixed::Permille;
    let mut saved=fixture();
    let axis=|name:&str|saved.content.traits.iter().find(|def|def.name==name).unwrap().id;
    let (curiosity,longing,boldness)=(axis("curiosity"),axis("longing"),axis("boldness"));
    // The value on an axis whose band is called `word`.
    let at=|axis,word:&str|(0..=1000).map(Permille::new).find(|value|a2_analysis::character::temperament_word(&saved.content,axis,*value).is_some_and(|(said,_)|said==word)).expect("the axis has the band");
    let (settled_curious,settled_homesick,bold)=(at(curiosity,"Settled"),at(longing,"Settled"),at(boldness,"Brave"));
    saved.world.players[0].traits.clear();
    saved.world.players[0].traits.insert(curiosity,settled_curious);saved.world.players[0].traits.insert(longing,settled_homesick);saved.world.players[0].traits.insert(boldness,bold);
    let html=render(&saved);
    let character=unlinked(section_of(sheet_in(&html,"p0"),"character").expect("who they are is a part of the sheet"));
    let row=character.split("<span class=\"k\">Temperament</span><span>").nth(1).expect("a temperament row").split("</span>").next().unwrap();
    assert!(row.contains("Settled (curiosity)")&&row.contains("Settled (longing)")&&row.contains("Brave")&&!row.contains("Brave ("),"{row}");
}

use super::*;

/// The signed lines of one list in a sheet, as (tone, words with links taken away).
fn lines(sheet:&str,when:&str)->Vec<(String,String)> {
    let list=sheet.split(&format!("<ul class=\"effects\" data-when=\"{when}\">")).nth(1).unwrap_or_else(||panic!("no {when} list in {sheet}")).split("</ul>").next().unwrap();
    list.split("<li data-tone=\"").skip(1).map(|line|{let (tone,rest)=line.split_once("\">").unwrap();(tone.to_owned(),unlinked(rest.split("</li>").next().unwrap()))}).collect()
}

#[test]
fn a_belt_draught_is_named_by_grade_and_its_sheet_gives_the_figures_of_that_grade() {
    let mut saved=fixture();
    let tonic=saved.content.items.iter().find(|item|item.name=="Quickening Tonic").expect("the shipped shelf has the tonic").id;
    saved.world.players[0].apothecary.belt=vec![(tonic,3)];
    let html=render(&saved);
    let kit=sheet_in(&html,"p0").split("class=\"kit\"").nth(1).expect("a belt is drawn");
    assert!(unlinked(kit).contains("Quickening Tonic III")&&!kit.contains("grade 3"),"{kit}");
    // Grade III is a better-made tonic: what it restores and how long it works are both a share more of the plain figures.
    let fight=lines(sheet_in(&html,&Ref::Graded(tonic,3).key()),"In a fight");
    let said=|tone:&str,words:&str|(tone.to_owned(),words.to_owned());
    assert_eq!(fight,[said("gain","+46% max stamina"),said("gain","+hasted (138 ticks)"),said("gain","+tonic working (138 ticks)")]);
    // The plain grade says the plain figures.
    saved.world.players[0].apothecary.belt=vec![(tonic,a2_content::making::PLAIN)];
    let html=render(&saved);
    let plain=lines(sheet_in(&html,&Ref::Graded(tonic,a2_content::making::PLAIN).key()),"In a fight");
    assert_eq!(plain,[said("gain","+40% max stamina"),said("gain","+hasted (120 ticks)"),said("gain","+tonic working (120 ticks)")]);
}

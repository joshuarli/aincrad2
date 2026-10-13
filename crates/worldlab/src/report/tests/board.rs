//! The floor guide names the fields people are ranked by; the directory says how many there are.
use super::*;

#[test]
fn the_guide_names_every_field_people_are_ranked_by_and_the_directory_says_how_many() {
    let mut saved=fixture();
    // Someone has earned experience, so that fighting ranks them.
    saved.world.players[0].body.xp=50;
    let html=render(&saved);
    let tab=tabs(&saved).last().unwrap().key.clone();
    let guide=html.split("<aside class=\"world-sidebar\">").nth(1).unwrap().split("</aside>").next().unwrap();
    assert!(guide.contains("data-shortcut=\"world\"")&&guide.contains("Floor guide"));
    assert!(!html.contains("class=\"fields\"")&&!html.contains("Best in each field"));
    let first=entry_in(&html,&tab,"directory-floor");
    assert!(first.contains("<span class=\"tag\">Fighting</span>")&&!first.contains("Fishing"),"{first}");

    let fishing=saved.content.runtime.skill(a2_content::runtime::SkillName::Fishing).unwrap();
    saved.world.players[2].larder.angling=a2_sim::life::Angling {hours:6,caught:4,traded:0,to_cooks:0,sold:0,earned:0,records:Vec::new()};
    saved.world.players[2].proficiency.insert(fishing,a2_base::Permille::new(450));
    let html=render(&saved);
    let tab=tabs(&saved).last().unwrap().key.clone();
    let first=entry_in(&html,&tab,"directory-floor");
    assert!(first.contains("<span class=\"tag\">Fighting</span>")&&first.contains("<span class=\"tag\">Fishing</span>"),"{first}");
    assert!(entry_in(&html,&tab,"directory-all").contains("also ranked by fighting, fishing"));
}

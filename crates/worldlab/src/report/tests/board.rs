//! The floor guide keeps its four ranked columns together, with player fields sorted in place.
use super::*;

#[test]
fn the_directory_has_a_sort_for_every_field_and_keeps_the_recorded_figures() {
    let mut saved=fixture();
    let html=render(&saved);
    let tab=tabs(&saved).last().unwrap().key.clone();
    let guide=html.split("<aside class=\"world-sidebar\">").nth(1).unwrap().split("</aside>").next().unwrap();
    let directory=entry_in(&html,&tab,"directory-floor");
    assert!(guide.contains("data-shortcut=\"world\"")&&guide.contains("Floor guide"));
    assert!(!html.contains("class=\"fields\"")&&!html.contains("Best in each field"));
    assert!(directory.contains("<div class=\"directory-sort\"")&&directory.contains("class=\"directory-field\" data-metric=\"xp\"")&&directory.contains("data-rank-xp="));

    let fishing=saved.content.runtime.skill(a2_content::runtime::SkillName::Fishing).unwrap();
    saved.world.players[2].larder.angling=a2_sim::life::Angling {hours:6,caught:4,traded:0,to_cooks:0,sold:0,earned:0,records:Vec::new()};
    saved.world.players[2].proficiency.insert(fishing,a2_base::Permille::new(450));
    let html=render(&saved);
    let tab=tabs(&saved).last().unwrap().key.clone();
    let directory=entry_in(&html,&tab,"directory-floor");
    assert!(directory.contains(">Fishing</option>")&&directory.contains("data-score-f0=\"4 landed in 6 hours\""),"{directory}");
    assert!(directory.contains("data-rank-f0=\"1\"")&&directory.contains("class=\"life-spark\""));
}

#[test]
fn directory_rank_progress_uses_only_the_snapshots_reached_by_its_tab() {
    let (mut saved,first,mut second)=two_floors();
    second.world.players[2].larder.angling.caught=3;
    saved.world=second.world.clone();saved.floors=vec![first,second];
    let html=render(&saved);
    let lower=entry_in(&html,"floor-1","directory-floor");
    let upper=entry_in(&html,"floor-2","directory-floor");
    assert!(lower.contains("data-moments=\"[&quot;Floor 1&quot;]\"")&&!lower.contains("Fishing"),"{lower}");
    assert!(upper.contains("data-moments=\"[&quot;Floor 1&quot;,&quot;Floor 2&quot;]\"")&&upper.contains(">Fishing</option>"),"{upper}");
    // Fighting is always the first course of a row; the other fields follow it.
    assert!(lower.contains("data-progress=\"{&quot;xp&quot;:[")&&upper.contains("data-progress=\"{&quot;xp&quot;:["));
    let fishing=upper.split(">Fishing</option>").next().unwrap().rsplit("<option value=\"").next().unwrap().split('"').next().unwrap();
    assert!(upper.contains(&format!(",&quot;{fishing}&quot;:[")),"a row carries a course for the field its menu offers: {fishing}");
}

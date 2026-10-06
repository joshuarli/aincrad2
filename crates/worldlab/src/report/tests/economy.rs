//! The economy at a glance, as the page shows it.
use super::*;

/// The section of a story panel, if it has one.
fn section(story:&str)->Option<&str> {story.split(" class=\"economy\">").nth(1).map(|rest|rest.split("</section>").next().unwrap())}
/// One card of the section by its heading.
fn card<'a>(section:&'a str,heading:&str)->&'a str {
    section.split(&format!("<article class=\"econ\"><h3>{heading}</h3>")).nth(1).unwrap_or_else(||panic!("a card headed {heading}")).split("</article>").next().unwrap()
}
/// A world in which a little was made, caught, eaten, earned and spent.
fn busy()->SavedRun {
    let mut saved=fixture();
    let cooking=a2_sim::life::crafting::CRAFTS.iter().position(|craft|*craft==a2_content::runtime::SkillName::Cooking).unwrap();
    saved.world.players[0].making.works.made[cooking]=[0,3,1,0,0];
    saved.world.waters[0].tally.caught[1]=[5,0,0,0,0];saved.world.waters[0].tally.caught[3]=[0,0,0,0,1];
    saved.world.players[1].larder.tally=a2_sim::life::Tally {meals:1200,fed_days:9,days:10,cups:30,drinks:0,drunk_days:0,spent_food:250,spent_drink:0};
    saved.world.players[2].home.inn_paid=125;saved.world.players[3].home.rent_paid=500;
    let bought=event(&mut saved,"buy",vec![PlayerId(0)],100);saved.world.chronicle[bought.index()].value=100;
    saved.world.money_sinks=1000;
    let sold=event(&mut saved,"sell",vec![PlayerId(0)],100);saved.world.chronicle[sold.index()].value=40;
    saved.world.money_sources=400;
    saved
}

#[test]
fn a_world_in_which_nothing_changed_hands_has_no_economy_to_show() {
    let html=render(&fixture());
    assert!(!html.contains("class=\"economy\"")&&!html.contains("href=\"#economy\""));
}

#[test]
fn the_economy_is_bars_a_divided_bar_and_lines_with_every_figure_in_the_text() {
    let saved=busy();
    let html=render(&saved);
    let sidebar=html.split("<aside class=\"world-sidebar\">").nth(1).unwrap().split("</aside>").next().unwrap();
    assert!(sidebar.contains("<a href=\"#economy\" data-chapter=\"economy\">The economy at a glance</a>")&&html.contains("<section id=\"economy\" class=\"economy\">"));
    let section=section(&html).expect("the economy section");
    assert!(unlinked(section).contains(&format!("The world began with {} col in its purses. 400 more came in and 1,000 went out for good;",grouped(saved.world.money_initial))),"{section}");
    // A bar for each sort, as long as its share of the largest, with its count beside it.
    let bar=|label:&str,share:u32,count:&str|format!("<li><span class=\"bar-label\">{label}</span><span class=\"bar-track\"><span class=\"bar\" style=\"--share:{share}\" aria-hidden=\"true\"></span><span class=\"bar-value\">{count}</span></span></li>");
    let made=card(section,"Made");
    let crafts=saved.content.skills.iter().filter(|skill|saved.content.recipes.iter().any(|recipe|recipe.craft==skill.id)).count();
    assert_eq!(made.matches("<li>").count(),crafts,"every craft of the pack has a bar, made in or not");
    assert!(made.contains(&bar("cooking",100,"4"))&&made.contains(&bar("smithing",0,"0")),"{made}");
    assert!(card(section,"Caught").contains(&bar("common",100,"5"))&&card(section,"Caught").contains(&bar("rare",20,"1")));
    assert!(card(section,"Eaten and drunk").contains(&bar("meals",100,"1,200"))&&card(section,"Eaten and drunk").contains(&bar("cups",2,"30")));
    assert!(!section.contains("<h3>Sold</h3>"),"a tally with nothing in it is left out");
    // Where the col went: one bar divided part by part, and the same parts named and counted under it.
    let went=card(section,"Where the col went");
    let parts=[("food and drink","250","25%"),("beds at an inn","125","12.5%"),("rent","500","50%"),("goods from shops and estate sales","100","10%"),("fees: repairs, tempering, stations and pastimes","25","2.5%")];
    for (index,(label,col,share)) in parts.iter().enumerate() {
        let slot=index+1;
        assert!(went.contains(&format!("<span data-series=\"{slot}\" style=\"flex-grow:{col}\" title=\"{label}: {col} col ({share})\"></span>")),"{label} is a part of the bar: {went}");
        assert!(went.contains(&format!("<li><i data-series=\"{slot}\" aria-hidden=\"true\"></i><span>{label}</span><b>{col} col</b><small>{share}</small></li>")),"{label} is named and counted: {went}");
    }
    assert_eq!(went.matches("data-series=").count(),2*parts.len(),"a part takes the next colour and none is used twice");
    // Where it came from is counted the same way, without a bar.
    let came=card(section,"Where the col came from");
    assert!(!came.contains("class=\"stack\"")&&came.contains("<li><span>loot and stock sold to shops</span><b>40 col</b><small>10%</small></li>")&&came.contains("<b>360 col</b><small>90%</small>"),"{came}");
    // Records that come to more than the world counted are shown as they are, and the page says they disagree.
    let mut short=saved.clone();short.world.money_sinks=900;
    let short=render(&short);
    assert!(card(self::section(&short).unwrap(),"Where the col went").contains("The records disagree: these parts come to 75 col more than the 900 the world counted.")&&!went.contains("The records disagree"));
    // A town's price for each stock is a line through its weeks, with this week's beside it and every week's in words.
    let prices=card(section,"Town prices for stock");
    let markets=&saved.content.stock_markets;
    assert_eq!(prices.matches("<svg class=\"spark\"").count(),markets.len()*a2_base::Stock::ALL.len());
    let (town,stock)=(markets[0].location,a2_base::Stock::ALL[0]);
    let weeks=saved.world.stock_prices_by_week(town,stock).unwrap();
    assert_eq!(weeks.len(),2,"the fixture stands on day ten, in the second week");
    let said=format!("{} in {}, week by week: {}, {}",stock.name(),proper_name(&saved.content.locations[town.index()].name),weeks[0],weeks[1]);
    assert!(prices.contains(&format!("role=\"img\" aria-label=\"{said}\"><title>{said}</title><polyline points=\"")),"{prices}");
    assert!(prices.contains(&format!("</svg><span class=\"bar-value\">{}</span>",weeks[1])));
    assert!(prices.contains(&format!("data-ref=\"l{}\"",town.0)),"a town is a link to its place");
    // The page stays one file with one script and says no figure in thousandths.
    assert_eq!(html.matches("<script").count(),1);
    assert!(!section.contains('‰')&&!section.contains("permille"));
    let style=include_str!("../style.css");
    for mode in ["--series-1: #2a78d6;","--series-1: #3987e5;"] {assert!(style.contains(mode),"the bar colours have a step for each of light and dark: {mode}");}
}

#[test]
fn each_tab_has_the_economy_as_it_stood_at_its_moment() {
    let (mut saved,mut first,mut second)=two_floors();
    first.world.money_sinks=100;first.world.players[0].home.inn_paid=100;
    second.world.money_sinks=300;second.world.players[0].home.inn_paid=300;
    saved.world=second.world.clone();saved.floors=vec![first,second];
    let html=render(&saved);
    let (lower_guide,lower_story)=tab_panels(&html,"floor-1");let (upper_guide,upper_story)=tab_panels(&html,"floor-2");
    assert!(lower_story.contains("<section id=\"floor-1/economy\" class=\"economy\">")&&lower_guide.contains("href=\"#floor-1/economy\" data-chapter=\"floor-1/economy\""));
    assert!(upper_story.contains("<section id=\"economy\" class=\"economy\">")&&upper_guide.contains("href=\"#economy\" data-chapter=\"economy\""));
    assert!(card(section(lower_story).unwrap(),"Where the col went").contains("<b>100 col</b><small>100%</small>"));
    assert!(card(section(upper_story).unwrap(),"Where the col went").contains("<b>300 col</b><small>100%</small>"));
    // The first floor fell on day five, in the first week, and the second on day nine, in the second.
    let weeks=|story:&str|card(section(story).unwrap(),"Town prices for stock").split("<polyline points=\"").nth(1).unwrap().split('"').next().unwrap().split(' ').count();
    assert_eq!((weeks(lower_story),weeks(upper_story)),(1,2));
}

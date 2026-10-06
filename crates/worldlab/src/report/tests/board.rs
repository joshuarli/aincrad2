//! The board of the best in each field, as the page shows it.
use super::*;
use crate::report::board::PLACES;

/// The board's cards in a story panel, in page order: each card's heading, the players it
/// names from first place down, and what it says with its links taken away.
fn cards(story:&str)->Vec<(String,Vec<u32>,String)> {
    let Some(section)=story.split(" class=\"fields\">").nth(1) else {return Vec::new();};
    section.split("</section>").next().unwrap().split("<article class=\"field\">").skip(1).map(|card|{
        let card=card.split("</article>").next().unwrap();
        let title=unlinked(card.split("<h3>").nth(1).unwrap().split("</h3>").next().unwrap());
        let players=card.split("data-ref=\"p").skip(1).map(|rest|rest.split('"').next().unwrap().parse().unwrap()).collect();
        (title,players,unlinked(card))
    }).collect()
}
fn headings(story:&str)->Vec<String> {cards(story).into_iter().map(|(title,..)|title).collect()}

#[test]
fn a_field_is_on_the_board_only_when_someone_worked_in_it() {
    let mut saved=fixture();
    let html=render(&saved);
    assert!(!html.contains("class=\"fields\"")&&!html.contains("href=\"#fields\""),"a world in which nobody has done anything has no board and no link to one");
    // One person fishes: the board is that one card, and the guide links to it.
    let fishing=saved.content.runtime.skill(a2_content::runtime::SkillName::Fishing).unwrap();
    saved.world.players[2].larder.angling=a2_sim::life::Angling {hours:6,caught:4,traded:0,to_cooks:0,sold:0,earned:0,records:Vec::new()};
    saved.world.players[2].proficiency.insert(fishing,a2_base::Permille::new(450));
    let html=render(&saved);
    let board=cards(&html);
    assert_eq!(board.iter().map(|(title,players,_)|(title.as_str(),players.clone())).collect::<Vec<_>>(),[("Fishing",vec![2])]);
    let sidebar=html.split("<aside class=\"world-sidebar\">").nth(1).unwrap().split("</aside>").next().unwrap();
    assert!(sidebar.contains("<a href=\"#fields\" data-chapter=\"fields\">The best in each field</a>")&&html.contains("<section id=\"fields\" class=\"fields\">"));
    // The card says what its order is by, how many worked at it, what earned the place, and how practised the person is.
    let card=&board[0].2;
    let reading=scales::read(&saved.content,ScaleName::SkillProficiency,450).short();
    assert!(card.contains("By named fish landed, then fish landed. 1 person.")&&card.contains("<small>4 landed in 6 hours</small>")&&card.contains(&format!("<span class=\"field-skill\">{reading}</span>")),"{card}");
    // The name opens the life, and the heading the skill.
    assert!(html.contains("<span class=\"field-rank\">1</span><div class=\"field-person\"><a class=\"ref\" data-ref=\"p2\" data-kind=\"player\""));
    assert_eq!(html.matches("data-sheet=\"p2\"").count(),1);
    assert!(html.contains(&format!("<h3><a data-term=\"{key}\">Fishing</a></h3>",key=Ref::Term(Term::Skill(fishing)).key())));
    // Fighting joins it once anyone has won experience, and comes first.
    saved.world.players[4].body.xp=10;
    assert_eq!(headings(&render(&saved)),["Fighting","Fishing"]);
    // A second kind of work is a second card, in the board's order, and the first is as it was.
    let key=saved.content.keys[0].item;
    let taken=event(&mut saved,"key-taken",vec![PlayerId(1)],100);saved.world.chronicle[taken.index()].value=i32::from(key.0);
    let html=render(&saved);
    assert_eq!(headings(&html),["Fighting","Fishing","Hunting for keys"]);
    assert!(cards(&html)[2].2.contains(&format!("1 key taken · rarest: {}",proper_name(&saved.content.items[key.index()].name))),"{}",cards(&html)[2].2);
    assert!(html.contains(&format!("rarest: <a class=\"ref\" data-ref=\"k{id}\" data-kind=\"item\"",id=key.0)),"what a figure names is a link");
}

#[test]
fn a_card_names_the_first_few_in_order_and_equal_scores_go_to_the_lower_id() {
    let mut saved=fixture();
    for (player,xp) in [(0,50),(1,90),(2,50),(3,50),(4,70),(5,50)] {saved.world.players[player].body.xp=xp;}
    let html=render(&saved);
    let board=cards(&html);
    assert_eq!(board.len(),1);
    assert_eq!((board[0].0.as_str(),&board[0].1),("Fighting",&vec![1,4,0,2,3]),"the best first, and those level with each other by id");
    assert_eq!(board[0].1,Standings::new(&saved).order.iter().take(PLACES).map(|id|id.0).collect::<Vec<_>>(),"fighting is ranked as the standings are");
    assert!(board[0].2.contains("6 people.")&&!board[0].1.contains(&5),"everyone who fought is counted and only the first {PLACES} are named");
    let ranks:Vec<&str>=html.split("<span class=\"field-rank\">").skip(1).map(|rest|rest.split('<').next().unwrap()).collect();
    assert_eq!(ranks,["1","2","3","4","5"],"a place on a card is the field's own");
    assert!(board[0].2.contains("<small>level 1 · 90 XP</small>"),"{}",board[0].2);
    assert_eq!(html,render(&saved),"the board renders the same twice");
    // The rows of a card are not rows of the standings: the script reads standings from the guide's leaderboard alone.
    assert_eq!(html.matches("class=\"leaderboard-row\"").count(),6);
}

#[test]
fn each_tab_has_the_board_as_things_stood_at_its_moment() {
    let (mut saved,first,mut second)=two_floors();
    // By the second fall someone had fished; when the first floor fell nobody had.
    second.world.players[2].larder.angling.caught=3;
    saved.world=second.world.clone();saved.floors=vec![first,second];
    let html=render(&saved);
    let (lower_guide,lower_story)=tab_panels(&html,"floor-1");let (upper_guide,upper_story)=tab_panels(&html,"floor-2");
    assert_eq!((headings(lower_story),headings(upper_story)),(vec!["Fighting".to_owned()],vec!["Fighting".to_owned(),"Fishing".to_owned()]));
    // Fighting is each moment's standings: the sixth player led at the first fall and the first by the second.
    assert_eq!((cards(lower_story)[0].1[0],cards(upper_story)[0].1[0]),(5,0));
    // An earlier tab's board is under the tab's own name, so no two share an address.
    assert!(lower_story.contains("<section id=\"floor-1/fields\" class=\"fields\">")&&lower_guide.contains("href=\"#floor-1/fields\" data-chapter=\"floor-1/fields\""));
    assert!(upper_story.contains("<section id=\"fields\" class=\"fields\">")&&upper_guide.contains("href=\"#fields\" data-chapter=\"fields\""));
}

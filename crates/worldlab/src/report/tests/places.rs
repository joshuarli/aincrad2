//! Where it happened: the floors as maps, the weeks as a strip, and a sheet for every place.
use super::*;
use a2_analysis::places;

fn opened(fragment:&str)->Vec<&str> {fragment.split("data-ref=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect()}
/// The maps of a story panel, by floor: each floor's drawing and the strip under it.
fn maps<'a>(story:&'a str,anchor:&str)->Vec<(u8,&'a str)> {
    let section=story.split(&format!("<section id=\"{anchor}\" class=\"places\">")).nth(1).expect("the places section").split("</section>").next().unwrap();
    section.split("<h3>Floor ").skip(1).map(|rest|{let (number,drawn)=rest.split_once("</h3>").unwrap();(number.parse().unwrap(),drawn)}).collect()
}

#[test]
fn each_floor_reached_is_a_map_of_its_places_with_who_is_there_and_where_the_dead_fell() {
    let (saved,html)=climb();let content=&saved.content;
    for (tab,world,reached) in [("floor-1",&saved.floors[0].world,1u8),("floor-2",&saved.world,2)] {
        let (guide,story)=tab_panels(html,tab);
        let anchor=if tab=="floor-2" {"places".to_owned()} else {format!("{tab}/places")};
        assert!(guide.contains(&format!("<li><a href=\"#{anchor}\" data-chapter=\"{anchor}\">The floors as they stood</a></li>")));
        let drawn=maps(story,&anchor);
        assert_eq!(drawn.iter().map(|(floor,_)|*floor).collect::<Vec<_>>(),(1..=reached).collect::<Vec<_>>(),"{tab} draws the floors it has reached and no other");
        let figures=places::figures(world,content);
        for (number,map) in drawn {
            let floor=content.floors.iter().find(|floor|floor.number==number).unwrap();
            let layout=places::layout(content,floor);
            // Every place of the floor is a mark that opens it, and says how many are there.
            let mut marked:Vec<&str>=opened(map).into_iter().filter(|key|key.starts_with('l')).collect();marked.sort();
            let mut wanted:Vec<String>=floor.locations.iter().map(|place|Ref::Location(*place).key()).collect();wanted.sort();
            assert_eq!(marked,wanted,"{tab}: floor {number} marks each of its places once");
            let (mut here,mut fell)=(0,0);
            for spot in &layout.spots {
                let held=&figures[spot.place.index()];
                let key=Ref::Location(spot.place).key();
                let mark=map.split(&format!("data-ref=\"{key}\"")).nth(1).unwrap().split("</a>").next().unwrap();
                assert!(mark.contains(&format!("data-note=\"{} here",held.here.len())),"{mark}");
                assert_eq!(mark.contains(&format!("<text class=\"map-count\"")),!held.here.is_empty());
                if !held.here.is_empty() {assert!(mark.contains(&format!(">{}</text><text class=\"map-name\"",held.here.len())),"{mark}");}
                // Each of the dead is a mark of their own beside the place's, and opens that death.
                assert!(!mark.contains("class=\"tl-death\""),"{mark}");
                for (player,at,_) in &held.fell {assert!(map.contains(&format!("<a class=\"tl-mark\" data-ref=\"{}\" data-kind=\"death\" data-note=\"Died here on day {}\"><rect class=\"tl-death\"",Ref::Death(*player).key(),at.day())),"a square for each who died there");}
                here+=held.here.len();fell+=held.fell.len();
            }
            assert_eq!(map.matches("class=\"tl-death\"").count(),fell,"{tab}: floor {number} has one square for each of its dead");
            assert!(map.contains(&format!("aria-label=\"Floor {number}: {here} people in {} places, {fell} deaths here\"",layout.spots.len())));
            // The ways of the floor are drawn, a closed one as closed.
            let inner:Vec<&a2_content::EdgeDef>=content.edges.iter().filter(|edge|floor.locations.contains(&edge.from)&&floor.locations.contains(&edge.to)).collect();
            assert_eq!(map.matches("class=\"map-way\"").count(),inner.len());
            assert_eq!(map.matches("class=\"map-way\" data-closed").count(),inner.iter().filter(|edge|!places::way_open(world,content,edge)).count());
            // The strip under it is as many weeks as the run has had; a floor nobody has spent a minute on has none.
            let weeks=places::traffic(world,content,&a2_analysis::timeline::stays(world,content));
            let spent:u64=weeks.iter().map(|week|layout.spots.iter().map(|spot|week[spot.place.index()]).sum::<u64>()).sum();
            match map.split("class=\"tl-plot traffic\"").nth(1) {
                Some(strip)=>assert_eq!(strip.matches("<text ").count(),weeks.len()),
                None=>assert_eq!(spent,0,"{tab}: floor {number} has a strip of its weeks"),
            }
        }
    }
    // The way up from floor 1 is closed until its boss falls, and open in the tab that stands after the fall.
    let chamber=saved.content.bosses[0].location;
    let up=saved.content.edges.iter().find(|edge|edge.from==chamber||edge.to==chamber).filter(|edge|matches!(edge.opens,a2_content::Opens::Fallen(_)));
    if let Some(up)=up {assert!(places::way_open(&saved.world,&saved.content,up)&&places::way_open(&saved.floors[0].world,&saved.content,up));}
    let before=corpus(1);
    let gate=saved.content.edges.iter().find(|edge|matches!(edge.opens,a2_content::Opens::Fallen(boss) if boss==saved.content.floors[0].boss.unwrap())).unwrap();
    assert!(!places::way_open(before,&saved.content,gate),"in a run where the boss stands the way up is closed");
}

#[test]
fn a_place_has_a_sheet_of_what_lives_there_who_hunted_and_died_there_and_how_dangerous_it_is_taken_to_be() {
    let (saved,html)=climb();let content=&saved.content;
    let entries=templates(html);
    for (tab,world,reached) in [("floor-1",&saved.floors[0].world,1u8),("floor-2",&saved.world,2)] {
        let figures=places::figures(world,content);
        let serves=|key:&str|entries.iter().filter(|(known,tabs,_)|*known==key&&tabs.as_ref().is_none_or(|tabs|tabs.contains(&tab))).count();
        let living=world.players.iter().filter(|player|player.is_alive()).count();
        let (mut hunted,mut died,mut believed)=(0,0,0);
        for floor in content.floors.iter().filter(|floor|floor.number<=reached) {
            for place in &floor.locations {
                let def=&content.locations[place.index()];let held=&figures[place.index()];
                let sheet=entry_in(html,tab,&Ref::Location(*place).key());
                assert!(sheet.contains(&format!("<dd>{} of {} players</dd>",held.visitors,world.players.len()))&&sheet.contains(&format!("<dd>{}</dd>",held.here.len())),"{tab}: {}",def.name);
                assert_eq!(sheet.contains("<dt>What lives here</dt>"),def.encounter_table.is_some());
                // Who hunted there most: the first five, in order, with their hunts.
                match sheet.split("<dt>Who hunted here most (").nth(1) {
                    Some(rest)=>{
                        assert!(rest.starts_with(&format!("{} hunts by ",grouped(u64::from(held.hunts)))));
                        let listed=rest.split("</dd>").next().unwrap();
                        assert_eq!(opened(listed),held.hunters.iter().take(5).map(|(player,_,_)|Ref::Player(*player).key()).collect::<Vec<_>>());
                        assert!(listed.contains(&format!("{} hunts, {} fights won",held.hunters[0].1,held.hunters[0].2)));
                        hunted+=1;
                    },
                    None=>assert!(held.hunters.is_empty()),
                }
                // Who died there, each opening their death.
                match sheet.split(&format!("<dt>Died here ({})",held.fell.len())).nth(1) {
                    Some(rest)=>{assert_eq!(opened(rest.split("</dd>").next().unwrap()),held.fell.iter().take(8).map(|(player,_,_)|Ref::Death(*player).key()).collect::<Vec<_>>());died+=1;},
                    None=>assert!(held.fell.is_empty(),"{tab}: {} lists its dead",def.name),
                }
                // How dangerous it is taken to be against how dangerous it is, for ground that has a danger.
                if let Some(actual)=held.actual.filter(|_|!def.safe) {
                    let said=unlinked(sheet);
                    if held.believed.is_empty() {assert!(said.contains(&format!("None of the {living} living hold a belief of its danger; it is level {actual}.")));}
                    else {
                        assert!(said.contains(&format!("{} of the {living} living hold a belief of its danger: from level {} to level {}",held.believed.len(),held.believed[0],held.believed[held.believed.len()-1]))&&said.contains(&format!("It is level {actual}; {} take it for less.",held.underrate())),"{said}");
                        assert_eq!(sheet.matches("class=\"danger-bar\" data-actual").count(),1,"the level it is is marked once");
                        believed+=1;
                    }
                } else {assert!(!sheet.contains("class=\"tl-plot danger\""));}
                for key in opened(sheet) {assert_eq!(serves(key),1,"{tab}: {key} opens one entry of this tab");}
            }
        }
        assert!(hunted>0&&died>0&&believed>0,"{tab}: places were hunted in, died in and judged");
    }
}

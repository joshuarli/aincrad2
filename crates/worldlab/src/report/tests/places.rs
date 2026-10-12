//! Where it happened: the floors as maps and a sheet for every place.
use super::*;
use a2_analysis::places;

fn opened(fragment:&str)->Vec<&str> {fragment.split("data-ref=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect()}
/// The maps of a story panel, by floor.
fn maps<'a>(story:&'a str,anchor:&str)->Vec<(u8,&'a str)> {
    let section=story.split(&format!("<section id=\"{anchor}\" class=\"places\">")).nth(1).expect("the places section").split("</section>").next().unwrap();
    section.split("<svg class=\"tl-plot map\" data-floor=\"").skip(1).map(|rest|{let (number,drawn)=rest.split_once('"').unwrap();(number.parse().unwrap(),drawn)}).collect()
}

#[test]
fn each_floor_reached_is_a_map_of_its_places_with_who_is_there_and_where_the_dead_fell() {
    let (saved,html)=climb();let content=&saved.content;
    for (tab,world,reached) in [("floor-1",&saved.floors[0].world,1u8),("floor-2",&saved.world,2)] {
        let (guide,story)=tab_panels(html,tab);
        let anchor=format!("{tab}/places");
        assert!(guide.contains(&format!("<li><a href=\"#{anchor}\" data-chapter=\"{anchor}\">Floors</a></li>")));
        let drawn=maps(story,&anchor);
        assert_eq!(drawn.iter().map(|(floor,_)|*floor).collect::<Vec<_>>(),vec![reached],"{tab} draws only its current floor");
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
        }
    }
    // The way up from floor 1 is closed until its boss falls, and open in the tab that stands after the fall.
    let chamber=saved.content.bosses[0].location;
    let up=saved.content.edges.iter().find(|edge|edge.from==chamber||edge.to==chamber).filter(|edge|matches!(edge.opens,a2_content::Opens::Fallen(_)));
    if let Some(up)=up {assert!(places::way_open(&saved.world,&saved.content,up)&&places::way_open(&saved.floors[0].world,&saved.content,up));}
    // A day in, the boss still stands: the corpus has gone on past its fall.
    let mut before=crate::test_support::told_world(crate::test_support::content(),&battle().0,1);before.run_until(SimTime(1440));
    let gate=saved.content.edges.iter().find(|edge|matches!(edge.opens,a2_content::Opens::Fallen(boss) if boss==saved.content.floors[0].boss.unwrap())).unwrap();
    assert!(!places::way_open(&before,&saved.content,gate),"in a run where the boss stands the way up is closed");
}

/// The floor tab embeds the map as it is given: a figure of the floor's places and its legend.
#[test]
fn a_floors_map_is_a_figure_of_its_places_under_its_legend_and_a_floor_without_places_has_none() {
    let (saved,_)=climb();let ctx=context(&saved);
    let floor=&saved.content.floors[0];
    let map=ctx.floor_map(floor);
    assert!(map.starts_with("<figure class=\"figure mapfig\">")&&map.trim_end().ends_with("</figure>"),"{map}");
    assert_eq!(map.matches("class=\"tl-mark map-place\"").count(),places::layout(&saved.content,floor).spots.len());
    let legend=map.split("<figcaption class=\"legend\">").nth(1).expect("a legend under the drawing");
    for ground in ["haven","field","labyrinth","boss"] {assert!(legend.contains(&format!("<i data-ground=\"{ground}\"")),"{ground}");}
    let mut bare=floor.clone();bare.locations.clear();
    assert_eq!(ctx.floor_map(&bare),"");
}

#[test]
fn a_place_has_a_sheet_of_what_lives_there_who_hunted_and_died_there_and_how_dangerous_it_is_taken_to_be() {
    let (saved,html)=climb();let content=&saved.content;
    let entries=templates(html);
    // A sheet is told once, as of the end of the run, so it is read against that world and not against an earlier tab's.
    for (tab,world,reached) in [("floor-2",&saved.world,2u8)] {
        let figures=places::figures(world,content);
        let serves=|key:&str|entries.iter().filter(|(known,tabs,_)|*known==key&&tabs.as_ref().is_none_or(|tabs|tabs.contains(&tab))).count();
        let living=world.players.iter().filter(|player|player.is_alive()).count();
        let (mut hunted,mut died,mut believed)=(0,0,0);
        for floor in content.floors.iter().filter(|floor|floor.number<=reached) {
            for place in &floor.locations {
                let def=&content.locations[place.index()];let held=&figures[place.index()];
                // A place no one has been to is a line of the index of such places, with no visitors to count.
                if held.visitors==0&&held.here.is_empty()&&held.fell.is_empty()&&held.outings.is_empty()&&held.hunts==0 {
                    assert!(sheet_in(html,&Ref::Location(*place).key()).contains(" data-parent=\"index-places\""),"{tab}: {}",def.name);
                    continue;
                }
                let sheet=entry_in(html,tab,&Ref::Location(*place).key());
                assert!(sheet.contains(&format!("<dd>{} of {}</dd>",held.visitors,world.players.len()))&&sheet.contains(&format!("<dd>{}</dd>",held.here.len())),"{tab}: {}",def.name);
                assert_eq!(sheet.contains("data-section=\"creatures\""),def.encounter_table.is_some());
                // Who hunted there most: the first five, in order, with their hunts.
                match super::section_of(sheet,"hunters") {
                    Some(rest)=>{
                        assert!(super::lead_of(sheet,"hunters").unwrap().ends_with(&format!("hunted here {} times in all",grouped(u64::from(held.hunts)))));
                        assert_eq!(opened(rest),held.hunters.iter().take(5).map(|(player,_,_)|Ref::Player(*player).key()).collect::<Vec<_>>());
                        assert!(rest.contains(&format!("{}, {} won",super::super::works::plural(held.hunters[0].1,"hunt","hunts"),super::super::works::plural(held.hunters[0].2,"fight","fights"))));
                        hunted+=1;
                    },
                    None=>assert!(held.hunters.is_empty()),
                }
                // Who died there, each opening their death: in the row below the drawing of routes through the place, or in the drawing itself when it has room for all of them.
                let drawn=sheet.contains("class=\"route place-routes\"");
                match super::section_of(sheet,"died") {
                    Some(rest)=>{assert_eq!(opened(rest),held.fell.iter().take(super::super::presentation::LIST_ROWS).map(|(player,_,_)|Ref::Death(*player).key()).collect::<Vec<_>>());died+=1;},
                    None if drawn&&held.fell.len()<=6=>{
                        let routes=sheet.split("class=\"route place-routes\"").nth(1).unwrap().split("</figure>").next().unwrap();
                        for (player,_,_) in &held.fell {assert!(routes.contains(&format!("data-ref=\"{}\" data-kind=\"death\"",Ref::Death(*player).key())),"{tab}: {} draws the death of {}",def.name,player.0);}
                        died+=1;
                    },
                    None=>assert!(held.fell.is_empty(),"{tab}: {} lists its dead",def.name),
                }
                // How dangerous it is taken to be against how dangerous it is, for ground that has a danger.
                if let Some(actual)=held.actual.filter(|_|!def.safe) {
                    let said=unlinked(sheet);
                    if held.believed.is_empty() {assert!(said.contains(&format!("Nobody holds a belief of its danger; it is level {actual}.")));}
                    else {
                        assert!(said.contains(&format!("{} of the {living} living believe it is between level {} and level {}",held.believed.len(),held.believed[0],held.believed[held.believed.len()-1]))&&said.contains(&format!("it is level {actual}, and {} take it for less.",held.underrate())),"{said}");
                        assert_eq!(sheet.matches("class=\"danger-bar\" data-actual").count(),1,"the level it is is marked once");
                        believed+=1;
                    }
                } else {assert!(!sheet.contains("class=\"tl-plot danger\""));}
                for key in opened(sheet) {assert!(opens_one_entry(serves(key),key),"{tab}: {key} opens one entry of this tab");}
            }
        }
        assert!(hunted>0&&died>0&&believed>0,"{tab}: places were hunted in, died in and judged");
    }
}

#[test]
fn a_places_sheet_draws_every_recorded_outing_through_it_as_worn_routes_and_marks_where_the_dead_fell() {
    use a2_base::ids::ExpeditionId;
    use a2_sim::expedition::{Detail,Ending,Expedition,Tally,Band};
    let mut saved=super::expedition::raided();
    let (town,room)=(saved.content.population.start,saved.content.bosses[0].location);
    // A second, lighter outing walks the same way, so the way is worn by two.
    let lone=Expedition {nerve:Vec::new(),id:ExpeditionId(1),started:SimTime(5000),ended:Some(SimTime(5100)),origin:town,deepest:room,depth:saved.world.depth_of(room),leader:PlayerId(3),purpose:None,company:Band::Alone,members:vec![PlayerId(3)],lost:Vec::new(),
        ending:Ending::Home,tally:Tally::default(),significance:50,detail:Some(Box::new(Detail {nerve:Vec::new(),path:vec![(SimTime(5040),room),(SimTime(5100),town)],log:Vec::new(),unlogged:0}))};
    saved.world.expeditions.push(lone);saved.world.expedition_count=2;
    // Someone who never went with either of them fell in the room.
    let death=event(&mut saved,"death",vec![PlayerId(4)],5200);saved.world.chronicle[death.index()].location=room;
    saved.world.players[4].life=a2_sim::state::Life::Dead {at:SimTime(5200),event:death};
    let ctx=context(&saved);
    let figures=ctx.place_figures();
    assert_eq!(figures[room.index()].outings,vec![ExpeditionId(0),ExpeditionId(1)]);
    let drawn=sheet(&ctx,Ref::Location(room));
    let route=super::section_of(&drawn,"routes").expect("the room's sheet draws the routes through it").split("<figure class=\"route place-routes\">").nth(1).expect("a drawing of routes").split("</figure>").next().unwrap();
    // The one way between the town and the room was walked four times, and opens the weightier outing.
    assert_eq!(route.matches("class=\"place-route\"").count(),2,"one stroke in the drawing and one in its legend: {route}");
    let way=route.split("<a class=\"tl-mark\" data-ref=\"x0\" data-kind=\"expedition\" data-note=\"").nth(1).expect("the way opens the weightiest outing that walked it").split("</a>").next().unwrap();
    assert!(way.contains("walked 4 times")&&way.contains("stroke-width=\"10\""),"the busiest way is the thickest: {way}");
    // The boss fought there opens its kept fight; the dead opens their death; the town and the room are the two stops.
    assert!(route.contains("data-ref=\"e0\" data-kind=\"battle\" data-result=\"won\"")&&route.contains("<circle class=\"tl-boss\""),"{route}");
    assert!(route.contains("data-ref=\"d4\" data-kind=\"death\"")&&route.contains("<rect class=\"tl-death\""),"{route}");
    assert_eq!(route.matches("class=\"route-stop\"").count()+route.matches("class=\"tl-mark route-stop\"").count(),2);
    assert!(route.contains("<g class=\"route-stop\" data-here data-ground=\"boss\">"),"the place itself is marked, not linked: {route}");
    // What the drawing says, the facts below it do not say again.
    assert!(drawn.contains("<dt>Visited by</dt>")&&!drawn.contains("data-section=\"died\""),"the death is in the drawing");
    // A place nobody went through, and safe ground, are told as before.
    let quiet=saved.content.locations.iter().find(|place|!place.safe&&place.id!=room&&figures[place.id.index()].outings.is_empty()).expect("a place no outing reached").id;
    for place in [quiet,town] {assert!(!sheet(&ctx,Ref::Location(place)).contains("place-routes"));}
}

/// A place with several vendors says so once, as a count, in the heading of what is kept there.
#[test]
fn a_place_with_several_vendors_names_them_once_as_a_count() {
    let saved=fixture();let ctx=context(&saved);
    let (place,vendors)=saved.content.locations.iter().map(|place|(place.id,saved.content.vendors.iter().filter(|vendor|vendor.location==place.id).count())).max_by_key(|(_,count)|*count).unwrap();
    assert!(vendors>=2,"the shipped pack has a place with several vendors");
    let drawn=sheet(&ctx,Ref::Location(place));
    let heading=format!("Here are {vendors} vendors");
    assert!(drawn.contains(&heading)&&!drawn.contains("a vendor, a vendor"),"{}",drawn.split("data-section=\"kept\"").nth(1).unwrap_or(&drawn).chars().take(300).collect::<String>());
}

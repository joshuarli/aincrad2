//! Where it happened: the floors as maps and a sheet for every place.
use super::*;
use a2_analysis::places;

fn opened(fragment:&str)->Vec<&str> {fragment.split("data-ref=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect()}
/// The maps drawn on the front page of a story panel, by floor.
fn maps(story:&str)->Vec<(u8,&str)> {
    let front=story.split("<div class=\"destinations\"").next().unwrap();
    front.split("<svg class=\"tl-plot map\" data-floor=\"").skip(1).map(|rest|{let (number,drawn)=rest.split_once('"').unwrap();(number.parse().unwrap(),drawn.split("</figure>").next().unwrap())}).collect()
}

#[test]
fn each_floor_reached_is_a_map_of_its_places_with_who_is_there_and_where_the_dead_fell() {
    let (saved,html)=climb();let content=&saved.content;
    for (tab,world,reached) in [("floor-1",&saved.floors[0].world,1u8),("floor-2",&saved.world,2)] {
        let (guide,story)=tab_panels(html,tab);
        assert!(!guide.contains("section-places")&&!guide.contains("This floor"),"a floor's places are its map, not a destination of the guide");
        let drawn=maps(story);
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
                assert!(!mark.contains("class=\"map-dagger\""),"{mark}");
                for (player,at,_) in &held.fell {assert!(map.contains(&format!("<a class=\"tl-mark\" data-ref=\"{}\" data-kind=\"death\" data-note=\"Died here on day {}\"><text class=\"map-dagger\"",Ref::Death(*player).key(),at.day())),"a dagger for each who died there");}
                here+=held.here.len();fell+=held.fell.len();
            }
            assert_eq!(map.matches("class=\"map-dagger\"").count(),fell,"{tab}: floor {number} has one dagger for each of its dead");
            let plural=super::super::works::plural;
            assert!(map.contains(&format!("aria-label=\"Floor {number}: {} in {}, {} here\"",plural(here as i64,"person","people"),plural(layout.spots.len() as i64,"place","places"),plural(fell as i64,"death","deaths"))));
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
fn a_place_has_a_sheet_of_what_lives_there_and_who_hunted_and_died_there() {
    let (saved,html)=climb();let content=&saved.content;
    let entries=templates(html);
    // A sheet is told once, as of the end of the run, so it is read against that world and not against an earlier tab's.
    for (tab,world,reached) in [("floor-2",&saved.world,2u8)] {
        let figures=places::figures(world,content);
        let serves=|key:&str|entries.iter().filter(|(known,tabs,_)|*known==key&&tabs.as_ref().is_none_or(|tabs|tabs.contains(&tab))).count();
                let (mut hunted,mut died,mut believed)=(0,0,0);
        for floor in content.floors.iter().filter(|floor|floor.number<=reached) {
            for place in &floor.locations {
                let def=&content.locations[place.index()];let held=&figures[place.index()];
                // A place no one has been to is a name in the index of such places, with no visitors to count.
                if held.visitors==0&&held.here.is_empty()&&held.fell.is_empty()&&held.outings.is_empty()&&held.hunts==0 {
                    assert!(sheet_in(html,&Ref::Location(*place).key()).contains(" data-only=\"tip\""),"{tab}: {}",def.name);
                    continue;
                }
                let sheet=entry_in(html,tab,&Ref::Location(*place).key());
                assert!(sheet.contains(&format!("<dd>{} of {}</dd>",held.visitors,world.players.len())),"{tab}: {}",def.name);
                // What was hunted there is one figure, the hunts and by how many.
                assert_eq!(sheet.contains("<dt>Hunts</dt>"),held.hunts>0,"{tab}: {}",def.name);
                assert_eq!(sheet.contains("data-section=\"creatures\""),def.encounter_table.is_some());
                // Who hunted there: one dot a person, and the busiest named, three at most.
                match super::section_of(sheet,"hunters") {
                    Some(rest)=>{
                        assert!(sheet.contains(&format!("<dd>{}, by {}</dd>",grouped(u64::from(held.hunts)),super::super::works::plural(i64::try_from(held.hunters.len()).unwrap(),"person","people"))));
                        let top=held.hunters[0].1;
                        assert_eq!(opened(rest),held.hunters.iter().filter(|(_,hunts)|*hunts==top).take(3).map(|(player,_)|Ref::Player(*player).key()).collect::<Vec<_>>());
                        assert_eq!(rest.matches("<i></i>").count(),held.hunters.len(),"one dot a person: {rest}");
                        // Past four distinct totals the top ones are one row, "N or more hunts"; the busiest is still named below it.
                        let mut totals:Vec<u32>=held.hunters.iter().map(|(_,hunts)|*hunts).collect();
                        totals.sort_unstable();totals.dedup();
                        if totals.len()>4 {assert!(rest.contains(&format!("{} or more hunts",totals[3])),"{rest}");}
                        else {assert!(rest.contains(&super::super::works::plural(top,"hunt","hunts")),"{rest}");}
                        // A hunt is a fight won, so a row never counts wins apart from hunts.
                        assert!(!rest.contains(" won"),"{rest}");
                        hunted+=1;
                    },
                    None=>assert!(held.hunters.is_empty()),
                }
                // Who died there stands on the day they fell, over the day strip, named and opening their own sheet.
                match super::section_of(sheet,"days") {
                    Some(strip)=>{
                        let fell:Vec<String>=held.fell.iter().map(|(player,_,_)|Ref::Player(*player).key()).collect();
                        assert!(opened(strip).iter().all(|key|fell.contains(&key.to_string())),"{tab}: {} names only those who fell there",def.name);
                        assert_eq!(opened(strip).is_empty(),held.fell.is_empty(),"{tab}: {} names its dead",def.name);
                        if !held.fell.is_empty() {died+=1;}
                    },
                    None=>assert!(held.fell.is_empty()&&held.hunts==0,"{tab}: {} draws its days and its dead",def.name),
                }
                // How dangerous it is taken to be is not drawn: it is the belief of the living, not of the place.
                assert!(!sheet.contains("danger-bar"),"{tab}: {}",def.name);
                if !held.believed.is_empty()&&held.actual.is_some_and(|_|!def.safe) {believed+=1;}
                for key in opened(sheet) {assert!(opens_one_entry(serves(key),key),"{tab}: {key} opens one entry of this tab");}
            }
        }
        assert!(hunted>0&&died>0&&believed>0,"{tab}: places were hunted in, died in and judged");
    }
}

#[test]
fn a_places_sheet_draws_the_way_the_recorded_outings_went_through_it_and_marks_where_the_dead_fell() {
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
    let route=super::section_of(&drawn,"routes").expect("the room's sheet draws the way through it").split("<div class=\"trail\">").nth(1).expect("a strip of the way").split("</figure>").next().unwrap();
    // The town and the room are the two stops: the town opens and the room, the place itself, is the accent.
    assert_eq!(route.matches("<div class=\"stop").count(),2,"{route}");
    assert!(route.contains(&format!("data-ref=\"{}\" data-kind=\"location\"",Ref::Location(town).key()))&&route.contains("<div class=\"stop here\">"),"{route}");
    assert!(route.contains("The way of the 2 outings through here."),"{route}");
    // The one who fell there stands on their day over the strip of days, and the facts say who has been.
    let days=super::section_of(&drawn,"days").expect("the room's days are drawn");
    assert!(days.contains("data-ref=\"p4\"")&&days.contains("†")&&drawn.contains("<dt>Visited by</dt>"),"{drawn}");
    // A place nobody went through, and safe ground, are told as before.
    let quiet=saved.content.locations.iter().find(|place|!place.safe&&place.id!=room&&figures[place.id.index()].outings.is_empty()).expect("a place no outing reached").id;
    for place in [quiet,town] {assert!(super::section_of(&sheet(&ctx,Ref::Location(place)),"routes").is_none());}
}

/// A place with several vendors says so once, as a count, in the heading of what is kept there.
#[test]
fn a_place_with_several_vendors_names_them_once_as_a_count() {
    let mut saved=fixture();
    let (place,vendors)=saved.content.locations.iter().map(|place|(place.id,saved.content.vendors.iter().filter(|vendor|vendor.location==place.id).count())).max_by_key(|(_,count)|*count).unwrap();
    // Someone is there: a place nobody has been to is only its description.
    saved.world.players[0].body.location=place;
    let ctx=context(&saved);
    assert!(vendors>=2,"the shipped pack has a place with several vendors");
    let drawn=sheet(&ctx,Ref::Location(place));
    let heading=format!("Here are {vendors} vendors");
    assert!(drawn.contains(&heading)&&!drawn.contains("a vendor, a vendor"),"{}",drawn.split("data-section=\"kept\"").nth(1).unwrap_or(&drawn).chars().take(300).collect::<String>());
}

/// A broken promise is told as a meeting at a named place, so it is among that place's events and
/// not those of the place where the breaker happened to be when the word was recorded broken.
#[test]
fn a_broken_promise_is_told_at_the_place_the_meeting_was_to_be() {
    use a2_protocol::{Proposal,Window};
    use a2_base::ids::CommitmentId;
    use a2_sim::state::{Commitment,CPhase};
    let mut saved=fixture();
    let town=saved.content.population.start;
    let away=saved.content.locations.iter().find(|place|place.id!=town&&!place.safe).expect("a place away from the town").id;
    saved.world.standing.commitments.push(Commitment {receipt:None,id:CommitmentId(0),created:SimTime(100),created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Meet {at:town,window:Window {start:SimTime(200),end:SimTime(300)}},window:Window {start:SimTime(200),end:SimTime(300)},location:Some(town),obligations:Vec::new(),phase:CPhase::Closed,via:None});
    let broke=event(&mut saved,"commitment-broken",vec![PlayerId(0),PlayerId(1)],300);
    saved.world.chronicle[broke.index()].commitment=Some(CommitmentId(0));
    saved.world.chronicle[broke.index()].location=away;
    let ctx=context(&saved);
    assert!(ctx.events_at(town).iter().any(|event|event.id==broke),"told at the meeting place");
    assert!(ctx.events_at(away).iter().all(|event|event.id!=broke),"not where the breaker stood");
}

/// A count of one reads as one: a floor with a single death says "1 death here".
#[test]
fn a_floor_map_with_one_death_says_one_death() {
    let mut saved=fixture();
    let floor=saved.content.floors[0].clone();
    let town=saved.content.population.start;
    let death=event(&mut saved,"death",vec![PlayerId(4)],5200);saved.world.chronicle[death.index()].location=town;
    saved.world.players[4].life=a2_sim::state::Life::Dead {at:SimTime(5200),event:death};
    let map=context(&saved).floor_map(&floor);
    assert!(map.contains(", 1 death here\""),"{map}");
}

/// Gates that leave one place toward floors that follow one another are said once, as a run of floors; a shut gate is not
/// run together with an open one, and a floor that does not follow stands alone.
#[test]
fn gates_from_one_place_to_floors_in_a_run_are_one_label() {
    let (place,other)=(a2_base::ids::LocationId(3),a2_base::ids::LocationId(4));
    let said=|text:&str|text.to_owned();
    let merged=super::super::places::merged_gates(vec![
        (place,true,5,said("to five")),(place,true,3,said("to three")),(place,true,4,said("to four")),
        (place,false,1,said("to one")),(place,false,1,said("to one")),(other,false,1,said("from the other")),
        (place,true,7,said("to seven")),
    ]);
    let words:Vec<_>=merged.iter().map(|(place,closed,label,_)|(place.index(),*closed,label.as_str())).collect();
    assert_eq!(words,vec![(3,false,"floor 1"),(3,true,"floors 3 to 5"),(3,true,"floor 7"),(4,false,"floor 1")]);
    assert_eq!(merged[0].3,"to one","one way said twice is said once");
    assert_eq!(merged[1].3,"to three; to four; to five");
}

/// An unfinished floor's own map draws the road from where the floor is entered to its boss's room in ink, along ways that
/// exist and are no secret; a floor that has fallen draws none.
#[test]
fn an_unfinished_floors_tab_map_draws_the_road_to_its_boss_in_ink() {
    let (saved,_)=climb();let mut saved=saved.clone();
    let floor=saved.content.floors[1].clone();let floor=&floor;
    let stairs:Vec<_>=saved.content.labyrinth(floor.number).expect("the floor has a labyrinth").levels.iter().map(|level|level.stair).collect();
    assert!(!stairs.iter().any(|way|saved.world.players.iter().any(|player|player.map.has_way(*way))),"nobody has found the way up yet");
    assert!(context(&saved).road_to_boss(floor,&places::layout(&saved.content,floor)).is_empty(),"so no road is drawn");
    // Different people find a stretch each: the road is what they know between them.
    for (at,way) in stairs.into_iter().enumerate() {saved.world.players[at%2].map.draw(way,true);}
    let ctx=context(&saved);let content=&saved.content;
    let layout=places::layout(content,floor);
    let road=ctx.road_to_boss(floor,&layout);
    let room=layout.spots.iter().map(|spot|spot.place).find(|place|content.locations[place.index()].kind==a2_content::LocationKind::Boss).expect("a floor has a boss room");
    assert!(road.iter().any(|(from,to)|*from==room||*to==room),"the road ends at the boss's room");
    for (from,to) in &road {
        let way=content.edges.iter().find(|edge|(edge.from==*from&&edge.to==*to)||(edge.from==*to&&edge.to==*from)).expect("the road runs along ways");
        assert!(!way.hidden||saved.world.players.iter().any(|player|player.map.has_way(way.id)),"and along none that nobody has found");
    }
    // Walked back from the room, the road reaches a place the floor below arrives at.
    let mut at=room;let mut seen=std::collections::BTreeSet::from([room]);
    while let Some((_,next))=road.iter().find(|(from,to)|*from==at&&!seen.contains(to)) {at=*next;seen.insert(at);}
    let entered=content.edges.iter().any(|edge|(edge.from==at||edge.to==at)&&a2_analysis::floors::of_location(content,if edge.from==at {edge.to} else {edge.from}).is_some_and(|other|other.number<floor.number));
    assert!(entered,"the road starts where the floor is entered");
    let cleared=a2_analysis::floors::clears(&saved.world,content).iter().any(|clear|clear.floor==floor.number);
    assert_eq!(ctx.floor_map(floor).contains("data-road"),!cleared,"only a floor whose boss still stands draws the road");
}

//! The threads of the history: the hour a stage is told at and the title a chapter is given.
use super::*;
use a2_analysis::notability::Reckoning;
use a2_base::ids::{ExpeditionId,PlayerId};

/// The minute a clock reading falls on, on a day: the world's clock starts at 18:00.
fn at(day:u32,hour:u32,minute:u32)->SimTime {SimTime(day*1440+hour*60+minute-a2_base::time::T0_MINUTE_OF_DAY)}

/// A run with nothing recorded but the events given, each of a kind by name, with its people and when it came; all on one outing, so that they are one story.
fn recorded(events:&[(&str,&[u32],SimTime)])->SavedRun {
    let mut saved=fixture();
    saved.world.time=at(40,0,0);
    for (kind,actors,time) in events {
        let id=EventId(u32::try_from(saved.world.chronicle.len()).unwrap());
        let kind=saved.content.chronicle_kinds.iter().find(|known|known.name==*kind).unwrap().id;
        let location=saved.content.population.start;
        saved.world.chronicle.push(ChronicleEvent {id,time:*time,kind,actors:actors.iter().map(|who|PlayerId(*who)).collect(),location,reasons:vec![],item:None,commitment:None,value:0,expedition:Some(ExpeditionId(0)),fact:None,second:None});
    }
    saved
}
fn chaptered(saved:&SavedRun)->Vec<Chapter> {
    let tab=tabs(saved).pop().unwrap();
    let reckoning=Reckoning::new(&saved.world,&saved.content);
    super::super::threads::chapters(&tab,&reckoning,Vec::new())
}
fn name(saved:&SavedRun,who:u32)->String {a2_analysis::history::player_name(&saved.world,&saved.content,PlayerId(who)).to_owned()}
/// What a chapter says, with the links its tokens stand for put back as the names they link.
fn plainly(saved:&SavedRun,text:&str)->String {
    let mut out=text.to_owned();
    for who in 0..6 {out=out.replace(&ptok(PlayerId(who)),&name(saved,who));}
    out
}
fn thread_chapters(told:&[Chapter])->Vec<&Chapter> {
    told.iter().filter(|chapter|chapter.paragraphs.first().is_some_and(|first|first.text.starts_with("It began on day"))).collect()
}

#[test]
fn a_stage_is_told_at_the_hour_the_clock_showed_when_it_happened() {
    let saved=recorded(&[("death",&[1],at(27,6,54)),("death",&[2],at(27,11,6))]);
    let told=chaptered(&saved);
    let found=thread_chapters(&told);
    assert_eq!(found.len(),1,"two deaths on one outing are one story");
    let stages:Vec<String>=found[0].paragraphs.iter().map(|paragraph|plainly(&saved,&paragraph.text)).filter(|text|text.starts_with("Day ")).collect();
    let dawn=stages.iter().find(|text|text.contains(&name(&saved,1))).expect("the first death is a stage");
    let morning=stages.iter().find(|text|text.contains(&name(&saved,2))).expect("the second death is a stage");
    assert!(dawn.starts_with("Day 27, at dawn:"),"06:54 is dawn, not the six hours later the raw minutes say: {dawn}");
    assert!(morning.starts_with("Day 27, in the morning:"),"11:06 is morning, not dusk: {morning}");
}

#[test]
fn a_chapter_is_titled_for_who_the_lead_event_is_about_and_not_for_who_is_named_most() {
    // Player 3 is named in four events and player 1 dies in the only death: the chapter is about the death.
    let saved=recorded(&[("death",&[1],at(27,6,54)),("saved",&[1,3],at(27,6,30)),("saved",&[2,3],at(27,5,30)),("saved",&[4,3],at(27,5,0))]);
    let told=chaptered(&saved);
    let found=thread_chapters(&told);
    assert_eq!(found.len(),1);
    assert_eq!(plainly(&saved,&found[0].title),format!("The death of {}",name(&saved,1)));
}

#[test]
fn a_chapter_holding_two_deaths_is_titled_for_both_of_the_dead() {
    let saved=recorded(&[("death",&[1],at(27,6,54)),("death",&[2],at(27,11,6)),("saved",&[3,1],at(27,6,30))]);
    let told=chaptered(&saved);
    let found=thread_chapters(&told);
    assert_eq!(found.len(),1);
    let title=plainly(&saved,&found[0].title);
    assert!(title.contains(&name(&saved,1))&&title.contains(&name(&saved,2)),"{title}");
    assert!(!title.contains(&name(&saved,3)),"the one who survived is not in the title: {title}");
}

/// Everything the chapters of a run say, one paragraph to a line.
fn everything_said(saved:&SavedRun)->Vec<String> {
    let tab=tabs(saved).pop().unwrap();
    let scores=a2_analysis::notability::scores(&saved.world,&saved.content);
    chapters(&tab,&scores).into_iter().flat_map(|chapter|chapter.paragraphs.into_iter().map(|paragraph|plainly(saved,&paragraph.text))).collect()
}

#[test]
fn the_records_count_deaths_in_the_singular_and_the_plural_and_group_a_purse_in_thousands() {
    let mut saved=recorded(&[("death",&[1],at(3,9,0)),("buy",&[2],at(3,10,0))]);
    for player in &mut saved.world.players {player.wallet=100;}
    saved.world.players[2].wallet=22957;
    let said=everything_said(&saved);
    assert!(said.iter().any(|text|text.starts_with("By day 3, the chronicle had recorded 1 death. ")),"{said:?}");
    assert!(said.iter().any(|text|text.contains("with 22,957 ")),"a purse is grouped like every other sum on the page: {said:?}");
    let mut saved=recorded(&[("death",&[1],at(3,9,0)),("death",&[2],at(3,10,0))]);
    for player in &mut saved.world.players {player.wallet=100;}
    assert!(everything_said(&saved).iter().any(|text|text.starts_with("By day 3, the chronicle had recorded 2 deaths. ")));
}

fn stages_of(saved:&SavedRun)->Vec<String> {
    let told=chaptered(saved);
    let found=thread_chapters(&told);
    assert_eq!(found.len(),1,"the events of one outing are one story");
    found[0].paragraphs.iter().map(|paragraph|plainly(saved,&paragraph.text)).filter(|text|text.starts_with("Day ")).collect()
}

#[test]
fn how_often_a_thing_happened_counts_every_time_and_not_only_those_that_made_the_cut() {
    // Eleven events and ten stages: the three that say the same thing are counted whether or not the tenth is among them.
    let mut events=vec![("death",vec![0],at(5,9,0)),("death",vec![1],at(5,9,5)),("death",vec![2],at(5,9,10)),("death",vec![3],at(5,9,15)),("death",vec![4],at(5,9,20)),("death",vec![5],at(5,9,25)),("saved",vec![0,1],at(5,9,30)),("saved",vec![2,3],at(5,9,35))];
    for minute in [40,45,50] {events.push(("friend-added",vec![4,5],at(5,9,minute)));}
    let events:Vec<(&str,&[u32],SimTime)>=events.iter().map(|(kind,who,time)|(*kind,who.as_slice(),*time)).collect();
    let saved=recorded(&events);
    let stages=stages_of(&saved);
    let friendship=stages.iter().find(|text|text.contains("became friends")).expect("the friendship is told");
    assert!(friendship.contains("It happened three times."),"{friendship}");
}

#[test]
fn a_surprise_by_the_floor_boss_says_its_phase_and_three_phases_are_three_things() {
    let mut saved=recorded(&[("death",&[1],at(5,9,0)),("boss-surprise",&[1,2],at(5,9,10)),("boss-surprise",&[1,2],at(5,9,20)),("boss-surprise",&[1,2],at(5,9,30))]);
    let surprises:Vec<usize>=saved.world.chronicle.iter().enumerate().filter(|(_,event)|saved.content.chronicle_kinds[event.kind.index()].name=="boss-surprise").map(|(at,_)|at).collect();
    for (phase,at) in surprises.into_iter().enumerate() {saved.world.chronicle[at].value=i32::try_from(phase+1).unwrap();}
    let stages=stages_of(&saved);
    for phase in 1..=3 {assert_eq!(stages.iter().filter(|text|text.contains(&format!("phase {phase},"))).count(),1,"phase {phase} is told once: {stages:?}");}
    assert!(stages.iter().all(|text|!text.contains("It happened")),"three phases are not one thing said again: {stages:?}");
}

#[test]
fn a_section_offers_each_chip_once_and_an_outing_it_told_in_its_own_words_is_not_offered_again() {
    let saved=super::expedition::raided();
    let ctx=context(&saved);
    let outing=ExpeditionId(0);
    let chip=format!("data-ref=\"{}\"",Ref::Expedition(outing).key());
    let on_it:Vec<EventId>=saved.world.chronicle.iter().filter(|event|event.expedition==Some(outing)).map(|event|event.id).collect();
    assert!(on_it.len()>=3,"the raid's own events rest on it");
    let mut shown=Shown::default();
    let offered:Vec<String>=on_it.iter().map(|event|ctx.chips(&[*event],&mut shown)).collect();
    assert!(offered[0].contains(&chip),"the first line to rest on the outing offers it");
    assert_eq!(offered.iter().map(|chips|chips.matches("data-ref=").count()).sum::<usize>(),2,"the outing and its fight are each offered once, however many lines rest on them: {offered:?}");
    let mut told=Shown::default();
    told.told_outing(outing);
    assert!(!ctx.chips(&on_it,&mut told).contains(&chip),"an outing told in the section's own words is not offered beside it");
}

#[test]
fn a_thing_is_told_in_all_of_its_sentences_and_a_sentence_is_ended_only_outside_a_quotation() {
    // An accusation by the accused's own spouse is told as a quotation with a full stop inside; a death carries its second sentence.
    let mut saved=recorded(&[("death",&[5],at(5,9,0)),("affair-accused",&[0,1,2],at(5,9,10)),("affair-accused",&[1,2,3],at(5,9,20)),("affair-accused",&[2,3,4],at(5,9,30))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(0),second_spouse:PlayerId(1),began:SimTime(0),ended:None});
    let stages=stages_of(&saved);
    let quoted=stages.iter().find(|text|text.contains("with it: \"You and")).expect("an accusation by a spouse is told in the wording with a quotation");
    assert!(quoted.ends_with("I know.\""),"{quoted}");
    let death=stages.iter().find(|text|text.contains(" died in ")).expect("the death is told");
    assert!(death.contains("In this death game there is no respawn, only another name for the Monument of Life"),"{death}");
    let first=super::super::threads::first_sentence;
    assert_eq!(first("Tolbana is quiet. Its bakers rise early."),"Tolbana is quiet.");
    assert_eq!(first("The baker whistled back, \"A child whistles. Another answers.\" Then it was quiet."),"The baker whistled back, \"A child whistles. Another answers.\"");
    assert_eq!(first("They said \u{201c}Wait. Please.\u{201d} and left. Later."),"They said \u{201c}Wait. Please.\u{201d} and left.");
    assert_eq!(first("No full stop at the end"),"No full stop at the end");
}

#[test]
fn someone_recorded_twice_in_a_list_of_people_is_named_once() {
    let saved=fixture();
    let ctx=context(&saved);
    let said=bare(&ctx.people(&[PlayerId(0),PlayerId(2),PlayerId(3),PlayerId(2)]));
    assert_eq!(said,format!("{}, {} and {}",name(&saved,0),name(&saved,2),name(&saved,3)));
}

#[test]
fn two_chapters_under_one_title_are_told_apart_by_place_and_then_by_the_day_they_began() {
    // Two stories of the same person's broken promise: on one outing at the start, on another elsewhere on day 9.
    let mut saved=recorded(&[("commitment-broken",&[1,3],at(5,9,0)),("friend-added",&[3,4],at(5,9,10)),("commitment-broken",&[1,3],at(9,9,0)),("friend-added",&[3,4],at(9,9,10))]);
    let elsewhere=saved.content.locations.iter().find(|place|place.id!=saved.content.population.start&&!place.safe).unwrap().id;
    for later in 2..4 {saved.world.chronicle[later].expedition=Some(ExpeditionId(1));saved.world.chronicle[later].location=elsewhere;}
    let said=name(&saved,1);
    let titles=|saved:&SavedRun|{
        let tab=tabs(saved).pop().unwrap();
        let scores=a2_analysis::notability::scores(&saved.world,&saved.content);
        chapters(&tab,&scores).into_iter().map(|chapter|chapter.title).filter(|title|title.contains(&said)).collect::<Vec<_>>()
    };
    let place=|id:a2_base::ids::LocationId|saved.content.locations[id.index()].name.clone();
    let told=titles(&saved);
    assert_eq!(told.len(),2,"{told:?}");
    assert!(told.contains(&format!("{said} and a broken promise at {}",place(saved.content.population.start)))&&told.contains(&format!("{said} and a broken promise at {}",place(elsewhere))),"{told:?}");
    // Set in one place, the day is what tells them apart.
    for later in 2..4 {saved.world.chronicle[later].location=saved.content.population.start;}
    let told=titles(&saved);
    let start=place(saved.content.population.start);
    assert!(told.contains(&format!("{said} and a broken promise at {start}, from day 5"))&&told.contains(&format!("{said} and a broken promise at {start}, from day 9")),"{told:?}");
}

/// What a fragment says with every tag taken away.
fn bare(html:&str)->String {
    let (mut out,mut inside)=(String::new(),false);
    for letter in html.chars() {match letter {'<'=>inside=true,'>'=>inside=false,_ if !inside=>out.push(letter),_=>{}}}
    out.replace("&#39;","'").replace("&amp;","&").replace("&quot;","\"")
}

/// Player 1 dies on day 5, and everyone named in `grief` mourns them, each as often as they are named.
fn mourned(grief:&[u32])->SavedRun {
    let mut saved=recorded(&[("death",&[1],at(5,9,0))]);
    let death=EventId(0);
    saved.world.players[1].life=a2_sim::state::Life::Dead {at:at(5,9,0),event:death};
    let kind=saved.content.chronicle_kinds.iter().find(|known|known.name=="grief").unwrap().id;
    for (count,mourner) in grief.iter().enumerate() {
        let id=EventId(u32::try_from(saved.world.chronicle.len()).unwrap());
        saved.world.chronicle.push(ChronicleEvent {id,time:at(5,10,u32::try_from(count).unwrap()),kind,actors:vec![PlayerId(*mourner),PlayerId(1)],location:saved.content.population.start,reasons:vec![],item:None,commitment:None,value:0,expedition:None,fact:None,second:None});
    }
    saved
}
fn sheet_of(saved:&SavedRun)->String {sheet(&context(saved),Ref::Death(PlayerId(1)))}

#[test]
fn a_death_names_three_of_its_mourners_once_each_and_counts_the_rest_the_same_on_the_sheet_and_the_monument() {
    // Five people mourned, some of them in more than one event: the same five however often they are recorded.
    let saved=mourned(&[0,2,2,3,0,4,5,5,2]);
    let ctx=context(&saved);
    let (first,second,third)=(name(&saved,0),name(&saved,2),name(&saved,3));
    let said=format!("{first}, {second}, {third} and two others mourned them.");
    let sheet=bare(&sheet(&ctx,Ref::Death(PlayerId(1))));
    assert!(sheet.contains(&said),"{sheet}");
    let monument=bare(&ctx.monument_section("monument",crate::report::Scope::WHOLE));
    assert!(monument.contains(&said),"{monument}");
    // With four it is three and one other; with three it is all three.
    let four=mourned(&[0,2,3,4,0]);
    assert!(bare(&sheet_of(&four)).contains(&format!("{}, {}, {} and one other mourned them.",name(&four,0),name(&four,2),name(&four,3))));
    let three=mourned(&[0,2,3,2]);
    assert!(bare(&sheet_of(&three)).contains(&format!("{}, {} and {} mourned them.",name(&three,0),name(&three,2),name(&three,3))));
}

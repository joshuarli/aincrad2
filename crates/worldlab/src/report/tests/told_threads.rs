//! The stories of the history: a death told once with the hour it happened at, the title a card is given, what a card folds, and the
//! counts that every surface and every tab shares.
use super::*;
use a2_base::ids::{ExpeditionId,PlayerId};

/// The minute a clock reading falls on, on a day: the world's clock starts at 18:00.
fn at(day:u32,hour:u32,minute:u32)->SimTime {SimTime(day*1440+hour*60+minute-a2_base::time::T0_MINUTE_OF_DAY)}

/// A run with nothing recorded but the events given, each of a kind by name, with its people and when it came; all on one outing, so that
/// they are one story. A person whose death is recorded is dead, as the world has it.
fn recorded(events:&[(&str,&[u32],SimTime)])->SavedRun {
    let mut saved=fixture();
    saved.world.time=at(40,0,0);
    for (kind,actors,time) in events {
        let id=EventId(u32::try_from(saved.world.chronicle.len()).unwrap());
        let kind=saved.content.chronicle_kinds.iter().find(|known|known.name==*kind).unwrap().id;
        let location=saved.content.population.start;
        saved.world.chronicle.push(ChronicleEvent {id,time:*time,kind,actors:actors.iter().map(|who|PlayerId(*who)).collect(),location,reasons:vec![],item:None,commitment:None,value:0,expedition:Some(ExpeditionId(0)),fact:None,second:None});
        if saved.content.chronicle_kinds[kind.index()].name=="death" {saved.world.players[actors[0] as usize].life=a2_sim::state::Life::Dead {at:*time,event:id};}
    }
    saved
}
fn chaptered(saved:&SavedRun)->Vec<Chapter> {
    let tab=tabs(saved).pop().unwrap();
    super::super::threads::chapters(&tab,Vec::new()).0
}
fn name(saved:&SavedRun,who:u32)->String {a2_analysis::history::player_name(&saved.world,&saved.content,PlayerId(who)).to_owned()}
/// What a chapter says, with the links its tokens stand for put back as the names they link.
fn plainly(saved:&SavedRun,text:&str)->String {
    let mut out=text.to_owned();
    for who in 0..6 {out=out.replace(&ptok(PlayerId(who)),&name(saved,who));}
    for place in &saved.content.locations {out=out.replace(&ltok(place.id),&place.name);}
    // A link under the words a sentence gives it reads as those words.
    let mut plain=String::new();let mut token=false;
    for part in out.split('\0') {
        if token {plain.push_str(part.split_once(':').map_or("",|(_,label)|label));} else {plain.push_str(part);}
        token=!token;
    }
    plain
}
/// Every line of a chapter, the ones behind a count too.
fn lines(saved:&SavedRun,chapter:&Chapter)->Vec<String> {
    fn walk(saved:&SavedRun,paragraph:&ChapterParagraph,into:&mut Vec<String>) {
        into.push(plainly(saved,&format!("{}{}",paragraph.label.map_or(String::new(),|label|format!("{label} ")),paragraph.text)));
        for line in &paragraph.more {walk(saved,line,into);}
    }
    let mut out=Vec::new();
    for paragraph in &chapter.paragraphs {walk(saved,paragraph,&mut out);}
    out
}
/// The chapters of the stories, not the overview, front page, meanwhile or records.
fn cards(told:&[Chapter])->Vec<&Chapter> {
    told.iter().filter(|chapter|!["The front page","Meanwhile"].contains(&chapter.title.as_str())).collect()
}
fn card_of<'t>(told:&'t [Chapter],saved:&SavedRun,who:u32)->&'t Chapter {
    let named=name(saved,who);
    cards(told).into_iter().find(|chapter|plainly(saved,&chapter.title).contains(&named)).unwrap_or_else(||panic!("no card for {named}: {:?}",told.iter().map(|chapter|&chapter.title).collect::<Vec<_>>()))
}

#[test]
fn a_death_is_told_at_the_clock_it_happened_at_and_a_death_is_one_card() {
    let saved=recorded(&[("death",&[1],at(27,6,54)),("death",&[2],at(27,11,6))]);
    let told=chaptered(&saved);
    for (who,clock) in [(1,"06:54"),(2,"11:06")] {
        let said=lines(&saved,card_of(&told,&saved,who));
        assert!(said[0].contains(&format!("at {clock} on day 27")),"06:54 is 06:54, not the six hours later the raw minutes say: {}",said[0]);
        assert_eq!(said.iter().filter(|line|line.contains(" fell to ")||line.contains(" died ")).count(),1,"the death is said once in its card: {said:?}");
    }
}

#[test]
fn a_card_is_titled_for_who_its_turning_point_is_about_and_not_for_who_is_named_most() {
    // Player 3 is named in four events and player 1 dies in the only death: the card is about the death.
    let saved=recorded(&[("death",&[1],at(27,6,54)),("saved",&[1,3],at(27,6,30)),("saved",&[2,3],at(27,5,30)),("saved",&[4,3],at(27,5,0))]);
    let told=chaptered(&saved);
    assert!(cards(&told).iter().any(|chapter|plainly(&saved,&chapter.title)==format!("The death of {}",name(&saved,1))),"{:?}",told.iter().map(|chapter|&chapter.title).collect::<Vec<_>>());
}

#[test]
fn two_who_die_in_one_scene_are_one_card_titled_for_both_of_the_dead() {
    let saved=recorded(&[("death",&[1],at(27,6,54)),("death",&[2],at(27,7,20)),("saved",&[3,1],at(27,6,30))]);
    let told=chaptered(&saved);
    let found:Vec<&Chapter>=cards(&told).into_iter().filter(|chapter|chapter.title.contains("deaths")).collect();
    assert_eq!(found.len(),1,"{:?}",told.iter().map(|chapter|&chapter.title).collect::<Vec<_>>());
    let title=plainly(&saved,&found[0].title);
    assert!(title.contains(&name(&saved,1))&&title.contains(&name(&saved,2)),"{title}");
    assert!(!title.contains(&name(&saved,3)),"the one who survived is not in the title: {title}");
}

#[test]
fn how_often_a_thing_happened_counts_every_time_and_says_when() {
    let saved=recorded(&[("boss-attempt",&[0,1],at(5,9,30)),("saved",&[4,5],at(5,9,40)),("saved",&[4,5],at(5,9,45)),("saved",&[4,5],at(5,9,50))]);
    let told=chaptered(&saved);
    let said:Vec<String>=cards(&told).into_iter().flat_map(|chapter|lines(&saved,chapter)).collect();
    let friendship=said.iter().find(|text|text.contains(" saved ")).expect("the rescue is told");
    assert!(friendship.contains("It happened three times, on day 5."),"{friendship}");
}

#[test]
fn the_phases_of_a_boss_are_one_line_that_says_it_changed_form_three_times() {
    let mut saved=recorded(&[("boss-attempt",&[1,2],at(5,9,0)),("boss-surprise",&[1,2],at(5,9,10)),("boss-surprise",&[1,2],at(5,9,20)),("boss-surprise",&[1,2],at(5,9,30))]);
    let surprises:Vec<usize>=saved.world.chronicle.iter().enumerate().filter(|(_,event)|saved.content.chronicle_kinds[event.kind.index()].name=="boss-surprise").map(|(at,_)|at).collect();
    for (phase,at) in surprises.into_iter().enumerate() {saved.world.chronicle[at].value=i32::try_from(phase+1).unwrap();}
    let told=chaptered(&saved);
    let said:Vec<String>=cards(&told).into_iter().flat_map(|chapter|lines(&saved,chapter)).collect();
    let changed:Vec<&String>=said.iter().filter(|text|text.contains("changed form")).collect();
    assert_eq!(changed.len(),1,"the three phases are one line: {said:?}");
    assert!(changed[0].contains("changed form three times")&&!changed[0].contains("among them"),"{changed:?}");
    assert!(said.iter().all(|text|!text.contains("bared a new blade")&&!text.contains("It happened")),"three phases are not one thing said again: {said:?}");
}

#[test]
fn a_death_names_the_phases_the_lord_went_through_once_in_how_it_went() {
    let mut saved=recorded(&[("death",&[1],at(5,9,0)),("boss-surprise",&[1,2],at(5,9,0)),("boss-surprise",&[1,2],at(5,9,0)),("boss-surprise",&[1,2],at(5,9,0))]);
    for phase in 1..=3 {saved.world.chronicle[phase].value=i32::try_from(phase).unwrap();}
    let told=chaptered(&saved);
    let said=lines(&saved,card_of(&told,&saved,1));
    let how=said.iter().find(|line|line.starts_with("How ")).expect("a card says how the fight went");
    assert!(how.contains("three times"),"{how}");
    assert_eq!(said.iter().filter(|line|line.contains("bared a new blade")).count(),0,"the phases are the card's, not three lines of the scene: {said:?}");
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
    // An accusation by the accused's own spouse is told as a quotation with a full stop inside.
    let mut saved=recorded(&[("affair-accused",&[0,1,2],at(5,9,10)),("affair-accused",&[1,2,3],at(5,9,20)),("affair-accused",&[2,3,4],at(5,9,30))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(0),second_spouse:PlayerId(1),began:SimTime(0),ended:None});
    let told=chaptered(&saved);
    let said:Vec<String>=cards(&told).into_iter().flat_map(|chapter|lines(&saved,chapter)).collect();
    let quoted=said.iter().find(|text|text.contains("with it: \"You and")).expect("an accusation by a spouse is told in the wording with a quotation");
    assert!(quoted.ends_with("I know.\""),"{quoted}");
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
fn two_cards_under_one_title_are_told_apart_by_place_and_then_by_the_day_they_began() {
    // Two stories of the same person's broken promise: on one outing at the start, on another elsewhere on day 9.
    let mut saved=recorded(&[("commitment-broken",&[1,3],at(5,9,0)),("saved",&[3,4],at(5,9,10)),("commitment-broken",&[1,3],at(9,9,0)),("saved",&[3,4],at(9,9,10))]);
    let elsewhere=saved.content.locations.iter().find(|place|place.id!=saved.content.population.start&&!place.safe).unwrap().id;
    for later in 2..4 {saved.world.chronicle[later].expedition=Some(ExpeditionId(1));saved.world.chronicle[later].location=elsewhere;}
    let said=name(&saved,1);
    let titles=|saved:&SavedRun|chaptered(saved).into_iter().map(|chapter|chapter.title).filter(|title|title.contains(&said)).collect::<Vec<_>>();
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
    let kind=saved.content.chronicle_kinds.iter().find(|known|known.name=="grief").unwrap().id;
    for (count,mourner) in grief.iter().enumerate() {
        let id=EventId(u32::try_from(saved.world.chronicle.len()).unwrap());
        saved.world.chronicle.push(ChronicleEvent {id,time:at(5,10,u32::try_from(count).unwrap()),kind,actors:vec![PlayerId(*mourner),PlayerId(1)],location:saved.content.population.start,reasons:vec![],item:None,commitment:None,value:0,expedition:None,fact:None,second:None});
    }
    saved
}
fn sheet_of(saved:&SavedRun)->String {sheet(&context(saved),Ref::Death(PlayerId(1)))}

#[test]
fn a_death_counts_its_mourners_once_each_the_same_on_the_sheet_the_monument_and_the_card() {
    // Five people mourned, some of them in more than one event: the same five however often they are recorded.
    let saved=mourned(&[0,2,2,3,0,4,5,5,2]);
    let ctx=context(&saved);
    let sheet=bare(&sheet(&ctx,Ref::Death(PlayerId(1))));
    assert!(sheet.contains("five people mourned"),"{sheet}");
    let monument=bare(&ctx.monument_section("monument",crate::report::Scope::WHOLE));
    assert!(monument.contains("Five people mourned them by day 8"),"{monument}");
    let told=chaptered(&saved);
    let card=lines(&saved,card_of(&told,&saved,1));
    assert!(card.iter().any(|line|line.starts_with("Grief five people mourned")),"{card:?}");
    // Past three, a death names the closest few and counts the rest: there is no wall of names.
    assert!(!sheet.contains("who mourned"),"{sheet}");
    // With three it is their names.
    let three=mourned(&[0,2,3,2]);
    let said=bare(&sheet_of(&three));
    assert!(said.contains(&format!("{}, {} and {} mourned",name(&three,0),name(&three,2),name(&three,3))),"{said}");

}

#[test]
fn the_records_open_with_the_one_fact_that_sets_the_stretch_apart_and_count_the_rest_without_naming_them() {
    let said=|saved:&SavedRun|{
        let tab=tabs(saved).pop().unwrap();
        let scores=a2_analysis::notability::scores(&saved.world,&saved.content);
        chapters(&tab,&scores).into_iter().find(|chapter|chapter.title=="Records").map(|chapter|chapter.paragraphs.into_iter().map(|paragraph|plainly(saved,&paragraph.text)).collect::<Vec<_>>()).unwrap_or_default()
    };
    let one=recorded(&[("death",&[1],at(3,9,0))]);
    assert!(said(&one).iter().any(|text|text.starts_with("The first recorded death was ")),"{:?}",said(&one));
    let two=recorded(&[("death",&[1],at(8,9,0)),("death",&[2],at(9,9,0))]);
    let records=said(&two);
    assert!(records.iter().any(|text|text.starts_with("Nobody died for ")),"{records:?}");
    assert!(records.iter().any(|text|text=="One other died in this stretch; each has a row on the Monument."),"{records:?}");
    assert!(records.iter().all(|text|!text.contains("different places")&&!text.contains("purchases")),"a statistic that tells no story is not told: {records:?}");
}

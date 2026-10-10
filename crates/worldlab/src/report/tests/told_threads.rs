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

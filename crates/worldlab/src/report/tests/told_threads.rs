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
/// Every line of a chapter.
fn lines(saved:&SavedRun,chapter:&Chapter)->Vec<String> {
    chapter.paragraphs.iter().map(|paragraph|plainly(saved,&format!("{}{}",paragraph.label.map_or(String::new(),|label|format!("{label} ")),paragraph.text))).collect()
}
/// The chapters of the stories, not the overview, front page, meanwhile or records.
fn cards(told:&[Chapter])->Vec<&Chapter> {
    told.iter().filter(|chapter|!["The front page","Meanwhile","Also this stretch"].contains(&chapter.title.as_str())).collect()
}
fn card_of<'t>(told:&'t [Chapter],saved:&SavedRun,who:u32)->&'t Chapter {
    let named=name(saved,who);
    cards(told).into_iter().find(|chapter|plainly(saved,&chapter.title).contains(&named)).unwrap_or_else(||panic!("no card for {named}: {:?}",told.iter().map(|chapter|&chapter.title).collect::<Vec<_>>()))
}

#[test]
fn guild_story_history_names_the_bound_guild() {
    let mut saved=recorded(&[("guild-aim-set",&[1,2],at(86,9,0)),("guild-pact-made",&[3,4],at(90,9,0))]);
    saved.world.time=at(100,0,0);
    saved.world.groups.push(a2_sim::guilds::Group {
        id:a2_base::ids::GroupId(0),name:a2_base::ids::GroupNameId(0),name_serial:0,founded:SimTime::ZERO,dissolved:None,
        leader:None,members:Vec::new(),purse:0,address:saved.content.population.start,
        loot_due:Vec::new(),store:Vec::new(),ledger:Vec::new(),dues:saved.content.bands.dues,loot:saved.content.bands.loot,last_dues_week:0,guild:Default::default(),
    });
    for event in saved.world.chronicle.iter_mut() {event.value=0;event.second=Some(0);}
    recognise_again(&mut saved);
    let pattern=u16::try_from(saved.story.definition.patterns.iter().position(|pattern|pattern.name=="guild-aim-then-pact").unwrap()).unwrap();
    let matched=saved.recognised.matches.iter().find(|matched|matched.pattern==pattern).expect("the aim and pact share their guild");
    let teller=a2_analysis::stories::Teller {program:&saved.story_program,world:&saved.world,content:&saved.content};
    let history=saved.story_program.history(pattern).iter().map(|line|teller.say(matched,&line.pieces,&[]).text).collect::<Vec<_>>().join(" ");
    let guild=saved.world.groups[0].title(&saved.content.bands);
    assert!(history.contains(&guild),"{history}");
    let report=super::super::prose::measure(&saved,true);
    assert!(!report.hits.keys().any(|(lint,_,_)|lint=="an unnamed guild"),"{:?}",report.hits.iter().filter(|((lint,_,_),_)|lint=="an unnamed guild").collect::<Vec<_>>());
}

#[test]
fn refusal_thread_title_says_the_recorded_event() {
    let mut saved=recorded(&[("commitment-refused",&[1,3],at(5,9,0)),("saved",&[1,4],at(5,9,10))]);
    let refused=saved.content.chronicle_kinds.iter().find(|kind|kind.name=="commitment-refused").unwrap().id;
    saved.content.chronicle_kinds[refused.index()].significance=5000;
    let told=chaptered(&saved);
    let titles:Vec<String>=cards(&told).into_iter().map(|chapter|plainly(&saved,&chapter.title)).collect();
    let title=titles.iter().find(|title|title.contains(&name(&saved,1))).unwrap_or_else(||panic!("the refusal has a titled card: {titles:?}"));
    assert!(title.contains("turns down an offer"),"{title}");
    let report=super::super::prose::measure(&saved,true);
    assert!(!report.hits.keys().any(|(lint,_,surface)|lint=="'a promise' without terms"&&surface=="front page"),"{:?}",report.hits.iter().filter(|((lint,_,surface),_)|lint=="'a promise' without terms"&&surface=="front page").collect::<Vec<_>>());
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
    assert!(cards(&told).iter().any(|chapter|plainly(&saved,&chapter.title)==format!("The loss of {}",name(&saved,1))),"{:?}",told.iter().map(|chapter|&chapter.title).collect::<Vec<_>>());
}

#[test]
fn two_who_die_in_one_scene_are_one_card_titled_for_both_of_the_dead() {
    let saved=recorded(&[("death",&[1],at(27,6,54)),("death",&[2],at(27,7,20)),("saved",&[3,1],at(27,6,30))]);
    let told=chaptered(&saved);
    let found:Vec<&Chapter>=cards(&told).into_iter().filter(|chapter|{let title=plainly(&saved,&chapter.title);title.starts_with("The loss of ")&&title.contains(&name(&saved,1))&&title.contains(&name(&saved,2))}).collect();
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
    assert_eq!(offered.iter().map(|chips|chips.matches("data-ref=").count()).sum::<usize>(),1,"the outing is offered once, however many lines rest on it, and its fight is not offered beside it: {offered:?}");
}

#[test]
fn a_thing_is_told_in_all_of_its_sentences_and_a_sentence_is_ended_only_outside_a_quotation() {
    // An accusation by the accused's own spouse is told as a quotation with a full stop inside.
    let mut saved=recorded(&[("affair-accused",&[0,1,2],at(5,9,10)),("affair-accused",&[1,2,3],at(5,9,20)),("affair-accused",&[2,3,4],at(5,9,30))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(0),second_spouse:PlayerId(1),began:SimTime(0),ended:None});
    let told=chaptered(&saved);
    let said:Vec<String>=cards(&told).into_iter().flat_map(|chapter|lines(&saved,chapter)).collect();
    let quoted=said.iter().find(|text|text.contains("to their face: \"You and")).expect("an accusation by a spouse is told in the wording with a quotation");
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
    // The sheet states the count as a fact and names the closest few in the line under it.
    assert!(sheet.contains("Mourned by5")&&sheet.contains("among the 5."),"{sheet}");
    let monument=bare(&ctx.monument_section("monument",crate::report::Scope::WHOLE));
    assert!(monument.contains("5 mourned"),"{monument}");
    let told=chaptered(&saved);
    let card=lines(&saved,card_of(&told,&saved,1));
    assert!(card.iter().any(|line|line.starts_with("Grief five people mourned")),"{card:?}");
    // Past three, a death names the closest few and counts the rest: there is no wall of names.
    assert!(!sheet.contains("who mourned")&&sheet.matches("Mourned by ").count()==1,"{sheet}");
    // With three it is their names.
    let three=mourned(&[0,2,3,2]);
    let said=bare(&sheet_of(&three));
    assert!(said.contains(&format!("Mourned by {}, {} and {}.",name(&three,0),name(&three,2),name(&three,3))),"{said}");

}

/// A loss is the dead's own chapter: who fell and how, then each answer under its label, and grief drawn as a share of everyone.
#[test]
fn a_loss_is_labelled_lines_and_its_grief_is_a_bar_of_everyone() {
    let saved=mourned(&[0,2,2,3,0,4,5,5,2]);
    let html=render(&saved);
    let loss=html.split("class=\"read read-chapter read-loss\">").nth(1).expect("a death is a loss chapter").split("</section>").next().unwrap();
    assert!(loss.contains("<span class=\"k\">Grief</span>"),"{loss}");
    let share=5*100/saved.world.players.len();
    assert!(loss.contains(&format!("class=\"qbar\" style=\"--share: {share}\"")),"five of {} people mourned: {loss}",saved.world.players.len());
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
    assert!(records.iter().any(|text|text=="One other followed; each has a row on the Monument."),"{records:?}");
    assert!(records.iter().all(|text|!text.contains("different places")&&!text.contains("purchases")),"a statistic that tells no story is not told: {records:?}");
}

/// A boss that is no floor's, which the pack of one floor has none of.
fn with_a_field_boss(saved:&mut SavedRun)->a2_base::ids::BossId {
    let id=a2_base::ids::BossId(u16::try_from(saved.content.bosses.len()).unwrap());
    let mut boss=saved.content.bosses[0].clone();boss.id=id;boss.name="Bullbous Bow".into();boss.field=true;saved.content.bosses.push(boss);
    let kept=saved.world.bosses[0].clone();saved.world.bosses.push(kept);
    let own=saved.content.bosses[id.index()].clone();std::sync::Arc::make_mut(&mut saved.world.content).bosses.push(own);
    id
}

#[test]
fn a_fall_is_told_from_the_fight_and_not_from_the_list_of_those_who_went_in() {
    // The first led and fell, the second struck the last blow, the third ran.
    let mut saved=recorded(&[("boss-attempt",&[1,2,3],at(5,9,0)),("death",&[1],at(5,9,20)),("flight",&[3],at(5,9,25)),("last-attack",&[2],at(5,9,30)),("boss-cleared",&[1,2,3],at(5,9,31))]);
    let field=with_a_field_boss(&mut saved);
    for event in saved.world.chronicle.iter_mut().filter(|event|event.id.0>=3) {event.value=i32::from(field.0);}
    let told=chaptered(&saved);
    let front=told.iter().find(|chapter|chapter.title=="The front page").expect("a fall makes a front page");
    let said=lines(&saved,front);
    let fall=said.iter().find(|line|line.contains("struck the last blow")).unwrap_or_else(||panic!("the fall is told: {said:?}"));
    let (striker,leader,runner)=(name(&saved,2),name(&saved,1),name(&saved,3));
    assert!(fall.starts_with(&format!("{striker} struck the last blow")),"{fall}");
    assert!(fall.contains(&format!("in the company {leader} led"))&&fall.contains(&format!("{leader} fell in the room"))&&fall.contains(&format!("{runner} ran")),"{fall}");
    assert!(!fall.contains("stood beside")&&!fall.contains("Nobody was lost"),"the one who ran did not stand beside anyone, and a life was lost: {fall}");
}

#[test]
fn a_field_boss_is_not_the_floors_lord_and_one_person_alone_is_no_company() {
    let mut saved=recorded(&[("boss-attempt",&[1],at(5,9,0)),("last-attack",&[1],at(5,9,30)),("boss-cleared",&[1],at(5,9,31))]);
    let field=with_a_field_boss(&mut saved);
    for event in saved.world.chronicle.iter_mut() {event.value=i32::from(field.0);}
    let told=chaptered(&saved);
    let front=told.iter().find(|chapter|chapter.title=="The front page").expect("a fall makes a front page");
    let said=lines(&saved,front);
    let fall=said.iter().find(|line|line.contains("alone")).unwrap_or_else(||panic!("the lone fall is told: {said:?}"));
    assert!(!fall.contains("company")&&!fall.contains("Nobody was lost"),"one person alone is no company, and nobody else was there to lose: {fall}");
    for chapter in &told {assert!(!chapter.title.contains("floor's lord"),"a field boss is not the lord of the floor: {}",chapter.title);}
}

#[test]
fn a_floors_first_fall_leads_the_front_page_over_a_later_one() {
    // Floor 1 fell on day 5 and floor 2 on day 9; a field boss fell after them, which the newest-first order would have put first.
    let (mut saved,first,second)=two_floors();saved.floors=vec![first,second];
    let field=with_a_field_boss(&mut saved);
    saved.world.time=SimTime(9*1440+120);
    let fell=event(&mut saved,"boss-cleared",vec![PlayerId(4)],9*1440+60);
    saved.world.chronicle[fell.index()].value=i32::from(field.0);
    let told=super::super::threads::chapters(&tabs(&saved).pop().unwrap(),Vec::new()).0;
    let front=lines(&saved,told.iter().find(|chapter|chapter.title=="The front page").expect("falls make a front page"));
    let fall_at=|words:&str|front.iter().position(|line|line.contains(words)).unwrap_or_else(||panic!("{words} is on the front page: {front:?}"));
    let (lower,upper,other)=(fall_at(&name(&saved,1)),fall_at("Taurus Throne"),fall_at(&name(&saved,4)));
    assert!(lower<upper&&upper<other,"each floor's first fall leads the fall of a lord that is no floor's, though it came last: {front:?}");
}

#[test]
fn a_run_of_breaks_is_one_thing_in_the_scenes_count_and_a_death_names_its_spouse_and_counts_who_mourned() {
    let mut saved=recorded(&[("wedding",&[1,2],at(3,9,0)),("death",&[1],at(5,9,0)),("death",&[4],at(5,9,0)),("widowed",&[2,1],at(5,9,1)),
        ("grief",&[3,1],at(5,9,2)),("grief",&[4,1],at(5,9,2)),("grief",&[5,1],at(5,9,3)),("grief",&[2,1],at(5,9,4)),("grief",&[0,1],at(5,9,5)),
        ("broke",&[2],at(5,9,10)),("broke",&[2],at(5,9,20)),("broke",&[2],at(5,9,30))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(1),second_spouse:PlayerId(2),began:at(3,9,0),ended:None});
    // A break that nothing followed from is bookkeeping unless the pack stakes something on it, as the real pack does.
    let broke=saved.content.chronicle_kinds.iter().find(|kind|kind.name=="broke").unwrap().id;
    std::sync::Arc::make_mut(&mut saved.world.telling).words.stakes[broke.index()]=350;
    let breaks:Vec<usize>=saved.world.chronicle.iter().enumerate().filter(|(_,event)|saved.content.chronicle_kinds[event.kind.index()].name=="broke").map(|(at,_)|at).collect();
    for (value,at) in breaks.into_iter().enumerate() {saved.world.chronicle[at].value=i32::try_from(value).unwrap();saved.world.chronicle[at].second=Some(0);}
    let told=chaptered(&saved);
    let said=lines(&saved,card_of(&told,&saved,1));
    let spouse=name(&saved,2);
    assert!(said[0].contains(&format!("They married {spouse} on day 3")),"a recent marriage names the spouse and wedding day: {}",said[0]);
    let grief=said.iter().find(|line|line.starts_with("Grief")).expect("the card tells who grieved");
    assert!(grief.contains("four people mourned")&&grief.contains(&format!("{spouse}, their spouse since day 3")),"the one who died in the same minute did not mourn, and the widow comes first: {grief}");
    // The rest of the scene is a count and not a list: three breaks of one nerve are one thing recorded there, and no line of them is told.
    assert!(said.iter().all(|line|!line.contains(" broke under ")),"the rest of the scene is counted, not listed: {said:?}");
    assert!(said.iter().any(|line|line=="One other thing recorded in that scene"),"three breaks of one nerve are one thing: {said:?}");
}

#[test]
fn a_death_that_cites_its_fight_is_told_as_a_death_by_what_killed_them_and_not_as_the_fight() {
    let mut saved=recorded(&[("fight-fought",&[1,2],at(5,9,0)),("death",&[1],at(5,9,5))]);
    let fight=saved.world.chronicle[0].id;
    saved.world.chronicle[1].reasons=vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(fight),weight:100}];
    let told=chaptered(&saved);
    let said=lines(&saved,card_of(&told,&saved,1));
    let monster=&saved.content.monsters[0].name;
    let article=if a2_base::prose::takes_an(monster) {"an"} else {"a"};
    assert!(said[0].starts_with(&format!("{} fell to {article} {monster} in ",name(&saved,1)))&&said[0].contains("at 09:05 on day 5"),"{}",said[0]);
    assert!(!said[0].contains(" fought "),"the fight a death cites says where it was fought and not what killed them: {}",said[0]);
}

#[test]
/// A march that broke up is one with no fight at the boss, whether or not it set out, so it is
/// said to have broken up before going in and never to have not set out.
fn marches_mustered_on_one_boss_are_one_line_that_says_how_many_broke_up_and_which_took_it() {
    use a2_analysis::ties::{RaidCompany,RaidOutcome};
    use a2_base::ids::{BossId,RaidId};
    let saved=fixture();
    let here=saved.content.population.start;
    let march=|raid:u32,day:u32,leader:u32,outcome:RaidOutcome|RaidCompany {raid:RaidId(raid),boss:BossId(0),leader:PlayerId(leader),mustered:vec![PlayerId(leader),PlayerId(5)],formed:at(day,9,0),muster:EventId(raid),place:here,calls_before:0,left:Vec::new(),fights:Vec::new(),outcome};
    let ctx=context(&saved);
    assert!(ctx.groups.set(crate::report::ties::Groups {companies:Vec::new(),households:Vec::new(),raids:vec![march(0,3,1,RaidOutcome::BrokeUp),march(1,5,2,RaidOutcome::BrokeUp),march(2,8,3,RaidOutcome::Cleared(at(8,12,0)))]}).is_ok());
    let said=unlinked(&ctx.groups_section("groups",crate::report::Scope::WHOLE));
    let boss=&saved.content.bosses[0].name;
    assert!(said.contains(boss.as_str())&&said.contains("days 3–8"),"{said}");
    assert!(said.contains(&format!("3 marches, two broke up before going in; {}&#39;s took it",name(&saved,3)))||said.contains(&format!("3 marches, two broke up before going in; {}'s took it",name(&saved,3))),"{said}");
    assert_eq!(said.matches("broke up before going in").count(),1,"three marches are not three lines: {said}");
    assert!(!said.contains("set out"),"{said}");
}

#[test]
fn walking_away_from_a_party_is_said_once_for_each_who_did_and_not_at_all_of_an_outing_of_one() {
    let saved=recorded(&[("party-left",&[1],at(5,9,0)),("party-left",&[1],at(5,10,0)),("party-left",&[2],at(5,11,0)),("death",&[3],at(5,12,0))]);
    let events:Vec<&ChronicleEvent>=saved.world.chronicle.iter().collect();
    let said=|members:usize|super::super::expedition::walking_away_once(events.clone(),&saved.content,members).iter().map(|event|saved.content.chronicle_kinds[event.kind.index()].name.clone()).collect::<Vec<_>>();
    assert_eq!(said(1),["death"],"one person alone had no party to walk away from");
    assert_eq!(said(2),["party-left","party-left","death"],"each who left once, however often");
}

/// The pages a run gives the scene of an accusation and the death of the one accused the next day, told by the story pack's own card.
fn accused_then_lost()->SavedRun {
    let mut saved=recorded(&[("affair-accused",&[1,2,3],at(38,9,0)),("death",&[2],at(39,6,0))]);
    recognise_again(&mut saved);
    saved
}

#[test]
fn a_scene_the_story_pack_tells_is_a_chapter_of_its_own_and_the_death_in_it_keeps_its_card() {
    let saved=accused_then_lost();
    let told=chaptered(&saved);
    let titles:Vec<String>=told.iter().map(|chapter|plainly(&saved,&chapter.title)).collect();
    let (accuser,accused)=(name(&saved,1),name(&saved,2));
    let story=told.iter().find(|chapter|plainly(&saved,&chapter.title)==format!("{accuser}'s charge against {accused}, and the loss that followed")).unwrap_or_else(||panic!("the scene is a chapter: {titles:?}"));
    let said=lines(&saved,story);
    assert!(said.iter().any(|line|line.contains(&format!("{accuser} accused {accused} of an affair with {}",name(&saved,3)))&&line.contains(&format!("lost {accused} the next day"))),"{said:?}");
    // The death keeps its own card, and the story links to it and does not tell the death again.
    assert!(titles.iter().any(|title|*title==format!("The loss of {accused}")),"{titles:?}");
    assert_eq!(said.iter().filter(|line|line.contains(" killed ")||line.contains(" fell to ")).count(),0,"{said:?}");
    assert!(story.paragraphs.iter().any(|paragraph|paragraph.text.contains("\0H")),"the lead links to the death's card: {:?}",story.paragraphs.iter().map(|paragraph|&paragraph.text).collect::<Vec<_>>());
}

#[test]
fn the_front_page_leads_with_a_card_of_the_story_pack_and_links_to_its_chapter() {
    let saved=accused_then_lost();
    let tab=tabs(&saved).pop().unwrap();
    let told=super::super::threads::chapters(&tab,Vec::new()).0;
    let front=told.iter().find(|chapter|chapter.title=="The front page").expect("a front page");
    let first=plainly(&saved,&front.paragraphs.iter().find(|paragraph|paragraph.text.contains("charge against")).expect("the card leads").text);
    assert!(first.starts_with(&format!("{} accused {}",name(&saved,1),name(&saved,2))),"{first}");
    assert!(first.contains("More:"),"{first}");
}

#[test]
fn a_fact_about_the_people_in_a_story_is_background_and_never_offered_as_the_reason_why() {
    let mut saved=recorded(&[("wedding",&[1,2],at(30,9,0)),("affair-accused",&[1,2,3],at(38,9,0)),("death",&[2],at(39,6,0))]);
    // A wedding records the promise it kept.
    saved.world.chronicle[0].commitment=Some(a2_base::ids::CommitmentId(0));
    recognise_again(&mut saved);
    let told=chaptered(&saved);
    let (accuser,accused)=(name(&saved,1),name(&saved,2));
    let story=told.iter().find(|chapter|plainly(&saved,&chapter.title)==format!("{accuser}'s charge against {accused}, and the loss that followed")).expect("the scene is a chapter");
    let said=lines(&saved,story);
    assert!(said.iter().any(|line|*line==format!("Background {accuser} and {accused} had been married since day 30.")),"{said:?}");
    assert!(!said.iter().any(|line|line.starts_with("Why ")&&line.contains("married since")),"{said:?}");
}
/// A march on the floor's lord that a leader led and fell in, another struck the last blow of and a third ran from; the clear cites the door.
fn a_lord_felled_by_another_than_the_one_who_led()->SavedRun {
    let mut saved=recorded(&[("boss-attempt",&[1,2,3],at(5,9,0)),("death",&[1],at(5,9,20)),("flight",&[3],at(5,9,25)),("last-attack",&[2],at(5,9,30)),("boss-cleared",&[1,2,3],at(5,9,31))]);
    // The clear stands on the door that was stepped through, which is what makes the march a story of the story pack.
    saved.world.chronicle[4].reasons=vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(EventId(0)),weight:100}];
    // The run ends in the minute the floor falls, which is where a run stored at a floor's completion stands.
    saved.world.time=saved.world.chronicle[4].time;
    // The last blow takes a piece from the lord.
    saved.world.chronicle[3].item=saved.world.players[0].weapon;
    recognise_again(&mut saved);
    saved
}

#[test]
fn a_march_whose_leader_fell_is_told_from_the_one_who_struck_the_last_blow_on_every_surface() {
    let saved=a_lord_felled_by_another_than_the_one_who_led();
    let told=chaptered(&saved);
    let (leader,striker,runner)=(name(&saved,1),name(&saved,2),name(&saved,3));
    let march=told.iter().find(|chapter|plainly(&saved,&chapter.title)==format!("{leader}'s march on Illfang the Kobold Lord")).unwrap_or_else(||panic!("the march is a chapter: {:?}",told.iter().map(|chapter|&chapter.title).collect::<Vec<_>>()));
    let front=told.iter().find(|chapter|chapter.title=="The front page").expect("a fall makes a front page");
    for chapter in [march,front] {
        let said=lines(&saved,chapter);
        assert!(said.iter().all(|line|!line.contains(&format!("{leader} brought down"))),"the leader did not bring it down: {said:?}");
        let credit=said.iter().find(|line|line.contains("brought down")).unwrap_or_else(||panic!("the fall is told: {said:?}"));
        assert!(credit.starts_with(&format!("{striker} struck the last blow")),"{credit}");
        assert!(credit.contains(&format!("{leader} fell in the room"))&&credit.contains(&format!("{runner} ran")),"who led, who died and who ran are said apart from who struck: {credit}");
    }
    // The kill is told once and first: the spoils and the fall are not lines of their own after it.
    let said=lines(&saved,march);
    assert_eq!(said.iter().filter(|line|line.contains("last blow")).count(),1,"{said:?}");
}

#[test]
fn a_death_is_told_once_where_a_story_holds_it_and_its_widowing_is_not_a_second_telling() {
    let mut saved=recorded(&[("affair-accused",&[1,2,3],at(38,9,0)),("death",&[2],at(39,6,0)),("widowed",&[1,2],at(39,6,1))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(1),second_spouse:PlayerId(2),began:at(30,9,0),ended:None});
    saved.world.chronicle[2].reasons=vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(EventId(1)),weight:100}];
    recognise_again(&mut saved);
    // The story as a run tells it when the accused's death has no chapter of its own (a run tells only its few best deaths in full).
    let tab=tabs(&saved).pop().unwrap();
    let ranked=super::super::story_cards::ranked(&tab);
    let card=ranked.placed.iter().map(|placed|&placed.card).find(|card|card.storylet=="accused-then-lost").expect("the story is recognised");
    let story=super::super::story_cards::chapter(&tab,card,"The charge".into(),&hashbrown::HashMap::new());
    let said=lines(&saved,&story);
    assert!(said.iter().any(|line|line.contains(" killed ")||line.contains(" fell to ")||line.contains(" died ")),"the story holds the death: {said:?}");
    assert!(said.iter().all(|line|!line.contains("widowed")),"the loss is told by the lead and the death, not a third time: {said:?}");
}

#[test]
fn the_gazette_tells_what_befell_the_same_two_on_the_day_after_as_one_item_with_the_first() {
    // A pair married one day and the next one of them broke the vow with someone else: one item of the town, the second told after the first.
    let mut saved=recorded(&[("wedding",&[1,2],at(38,9,0)),("fidelity-breached",&[1,3],at(39,9,0)),("fidelity-breached",&[4,5],at(40,10,0))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(1),second_spouse:PlayerId(2),began:at(38,9,0),ended:None});
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(1),first_spouse:PlayerId(4),second_spouse:PlayerId(0),began:at(20,9,0),ended:None});
    saved.world.chronicle[2].value=1;
    saved.world.time=at(41,0,0);
    let tab=tabs(&saved).pop().unwrap();
    let nothing_told=super::super::threads::Claimed {events:Default::default()};
    let gazette=super::super::threads::gazette(&tab,&nothing_told).expect("the last days held talk");
    let said=lines(&saved,&gazette);
    let (spouse,other)=(name(&saved,2),name(&saved,5));
    let first=said.iter().find(|line|line.contains(&format!("married"))).unwrap_or_else(||panic!("the wedding is told: {said:?}"));
    assert!(first.contains(&format!("The next day, {} was unfaithful to {spouse}",name(&saved,1))),"the breach follows the wedding of the same two: {first}");
    let strangers=said.iter().find(|line|line.contains(&other)).unwrap_or_else(||panic!("the other breach is told: {said:?}"));
    assert!(!strangers.contains("The next day"),"a breach by people who were not just married is another item: {strangers}");
}

#[test]
fn the_gazette_does_not_make_a_pair_of_a_company_and_two_of_its_members() {
    // Five mustered for a raid on one day, and on the next two of them, who are married, one broke the vow: no pair's item.
    let mut saved=recorded(&[("raid-formed",&[1,2,3,4,5],at(38,9,0)),("fidelity-breached",&[1,3],at(39,9,0))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(1),second_spouse:PlayerId(2),began:at(30,9,0),ended:None});
    saved.world.time=at(41,0,0);
    let tab=tabs(&saved).pop().unwrap();
    let nothing_told=super::super::threads::Claimed {events:Default::default()};
    let said=lines(&saved,&super::super::threads::gazette(&tab,&nothing_told).expect("the last days held talk"));
    assert!(said.iter().all(|line|!line.contains("The next day")),"a muster of five is not one of a pair: {said:?}");
    assert!(said.iter().any(|line|line.contains("was unfaithful to")),"the breach is told on its own day: {said:?}");
}

#[test]
fn what_the_death_cites_as_how_it_came_is_not_counted_again_among_the_other_things_of_the_scene() {
    // The trap that killed them is the way they died; the death's own line says it.
    let mut saved=recorded(&[("trap-sprung",&[1],at(5,9,0)),("death",&[1],at(5,9,0)),("near-death",&[1],at(5,9,10))]);
    saved.world.chronicle[1].reasons=vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(EventId(0)),weight:100}];
    let told=chaptered(&saved);
    let grave=told.iter().find(|chapter|plainly(&saved,&chapter.title)==format!("The loss of {}",name(&saved,1))).expect("a death is a chapter");
    let said=lines(&saved,grave);
    let trap=said.iter().filter(|line|line.contains("did not see the")).count();
    assert_eq!(trap,1,"the trap is the death, told once: {said:?}");
    assert!(said.iter().any(|line|line.starts_with("One other thing")),"the trap is not counted among the other things the scene holds, the near-death is: {said:?}");
}

#[test]
fn the_front_page_tells_an_affair_once_when_both_spouses_broke_the_vow_and_leaves_out_thefts_nobody_answered() {
    // Persons 1 and 2 are married and each broke the vow with person 3, days apart; person 4 stole twice and was never named for it.
    let mut saved=recorded(&[("fidelity-breached",&[1,3],at(20,9,0)),("fidelity-breached",&[2,3],at(22,9,0)),("stole",&[4],at(3,9,0)),("stole",&[4],at(4,9,0)),("nerve-strained",&[4],at(4,9,5))]);
    saved.world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(1),second_spouse:PlayerId(2),began:at(10,9,0),ended:None});
    let told=chaptered(&saved);
    let front=told.iter().find(|chapter|chapter.title=="The front page").expect("an affair makes a front page");
    let said=lines(&saved,front);
    let (first,second,lover)=(name(&saved,1),name(&saved,2),name(&saved,3));
    let both:Vec<&String>=said.iter().filter(|line|line.contains("each unfaithful to the other")).collect();
    assert_eq!(both.len(),1,"one affair, one telling: {said:?}");
    assert!(both[0].contains(&first)&&both[0].contains(&second)&&both[0].contains(&format!("both with {lover}")),"{}",both[0]);
    assert!(said.iter().all(|line|!line.contains("was unfaithful to")&&!line.contains("stole")),"neither half of the affair nor an unanswered theft is a line of its own: {said:?}");
}

/// A story whose every event the lead story also rests on adds nothing to "Also told": the same event is
/// not offered twice on the front page.
#[test]
fn a_story_resting_only_on_the_leads_events_is_not_also_told() {
    let chapter=|title:&str,evidence:&[u32]|Chapter {title:title.into(),paragraphs:vec![ChapterParagraph {text:String::new(),evidence:evidence.iter().map(|id|EventId(*id)).collect(),claimless:true,label:None}],headline:None,heads:Vec::new(),table:false};
    let lead=chapter("The charge and the loss that followed",&[1,2,3]);
    assert!(super::super::front::restates(&lead,&chapter("The charge",&[1,2])),"a part of the lead");
    assert!(!super::super::front::restates(&lead,&chapter("Another affair",&[2,9])),"one event the lead lacks");
    assert!(!super::super::front::restates(&lead,&chapter("A chapter of no events",&[])),"nothing to compare");
}

/// A dated row of the front page marks its day on the same days the strip above it draws: the mark stands at its day's share of
/// the 56 units, a story over several days is drawn as the span, and a row with no day has no mark.
#[test]
fn a_front_pages_day_strip_marks_the_day_on_the_strips_own_days() {
    use super::super::front::{strip,Mark};
    let attr=|value:&minijinja::Value,name:&str|value.get_attr(name).expect("a strip is a map").to_string();
    let find=strip(Mark::Find,23,23,30);
    assert_eq!((attr(&find,"x"),attr(&find,"said"),attr(&find,"kind")),("42.9".into(),"day 23".into(),"find".into()),"day 23 of 30 stands at 42.9 of 56");
    assert!(find.get_attr("from").unwrap().is_none(),"one day is a mark and no span");
    let story=strip(Mark::Story,8,11,30);
    assert_eq!((attr(&story,"from"),attr(&story,"x"),attr(&story,"said")),("14.9".into(),"20.5".into(),"days 8\u{2013}11".into()),"a span runs from its first day to its last");
    assert!(strip(Mark::Loss,0,0,30).is_none(),"a row that rests on no day has no strip");
    assert_eq!(attr(&strip(Mark::Find,40,40,30),"x"),"56.0","a day past the strip's days stands at its end");
}

/// A loss on the front page is a name alone and what took them under it: the headline's leading person is split from the rest.
#[test]
fn a_losss_headline_splits_into_the_person_and_what_took_them() {
    let (name,rest)=super::super::front::name_and_rest("\0P7\0 fell to \0M3\0 in \0L4\0.").expect("a headline opens with a person");
    assert_eq!((name,rest),("\0P7\0"," fell to \0M3\0 in \0L4\0."));
    assert!(super::super::front::name_and_rest("Nobody fell.").is_none());
}

/// The world's front page lays the days out once under the facts, before the story; its dead are a memorial of names alone and
/// its finds lead with the largest and the first of their kind.
#[test]
fn the_world_front_page_draws_its_days_before_its_stories_and_its_dead_as_names() {
    let (saved,html)=climb();
    let (_,story)=tab_panels(html,"world");
    let main=story.split("<main class=\"front\">").nth(1).expect("a front page").split("</main>").next().unwrap();
    let strip=main.find("class=\"timeline compact\"").expect("the days are drawn on the front page");
    let lead=main.find("<article class=\"lead\">").expect("a lead story");
    assert!(strip<lead,"the days come under the facts and before the story");
    let drawn=&main[strip..lead];
    assert!(!drawn.contains(">Deaths<")&&!drawn.contains("Notable events")&&!drawn.contains("Notable works"),"the strip's deaths are daggers over its fights and its finds one lane");
    assert!(drawn.contains("tl-dagger")==!saved.world.players.iter().all(|player|player.is_alive()),"a dagger for the dead, where there are dead");
    assert!(!main.contains("class=\"flow-part\""),"the flow of col is the economy's, not the front page's");
    let columns=main.split("class=\"cols front-cols\"").nth(1).expect("two columns under the lead");
    let lost=columns.split("<section class=\"section memorial\">").nth(1);
    let fell=saved.world.players.iter().filter(|player|!player.is_alive()).count();
    assert_eq!(lost.is_some(),fell>0,"a memorial where someone fell");
    if let Some(lost)=lost {
        let lost=lost.split("</section>").next().unwrap();
        assert_eq!(lost.matches("class=\"row dated\"").count(),fell.min(5),"each of the fallen is a row, up to five");
        assert!(lost.matches("class=\"dagger\"").count()==fell.min(5),"each row's strip is marked with a dagger");
    }
    let noting=columns.split("<h2>Worth noting</h2>").nth(1).map(|rest|rest.split("</section>").next().unwrap());
    if let Some(noting)=noting {
        // The largest lead, then the first of their kind, then the rest.
        let tags:Vec<&str>=noting.split("<span class=\"tag\">").skip(1).map(|rest|rest.split('<').next().unwrap()).collect();
        let rank=|tag:&&str|match *tag {"largest"=>0,_=>1};
        assert!(tags.windows(2).all(|pair|rank(&pair[0])<=rank(&pair[1])),"{tags:?}");
    }
}

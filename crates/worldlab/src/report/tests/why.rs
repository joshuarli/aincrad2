//! Why it happened: the why behind a line, and the sheet of a death.
use super::*;
use a2_analysis::why::{self,Decisions};
use a2_sim::state::Life;

/// A bounded native sample containing a death on an outing the run still holds, with the
/// decisions its page links to kept and traced from the first minute. Survival in the
/// first eight days is valid, and so is a first death at home.
pub(super) fn reasoned()->&'static (SavedRun,String) {
    static RUN:std::sync::OnceLock<(SavedRun,String)>=std::sync::OnceLock::new();
    RUN.get_or_init(||{
        let content=crate::test_support::content();let (pack,text)=battle();
        let mut world=corpus(4).clone();
        let none=Decisions::new(world.players.len(),&[]);
        let died_out=|world:&World|world.players.iter().any(|player|why::death_story(world,content,&none,player.id).is_some_and(|story|story.fight.and_then(|fight|world.expedition_of_fight(fight)).or_else(||world.expedition_of_event(story.event)).is_some()));
        for day in 9..=60 {
            if died_out(&world) {break;}
            world.run_until(SimTime(day*1440));
        }
        assert!(died_out(&world),"the bounded death-story fixture needs a death on an outing the run holds");
        let meta=RunMeta {format:RUN_FORMAT,seed:4,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:u32::try_from(world.players.len()).unwrap(),day_cap:world.time.day(),end_reason:"running".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
        let content=world.content.as_ref().clone();let (story,story_program,recognised)=story_runtime(&content,&world);
        let floors=floors_completed(&world,4);
        let mut saved=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta,content,battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors};
        let wants=crate::decisions::wanted(&saved);
        let traced=crate::decisions::trace(crate::test_support::told_world(&saved.content,pack,4),&wants,&[],saved.world.time).unwrap();
        saved.decisions=crate::decisions::within_cap(traced).unwrap();
        let html=render(&saved);
        (saved,html)
    })
}
fn opened(fragment:&str)->Vec<&str> {fragment.split("data-ref=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect()}

#[test]
fn the_decisions_a_page_links_to_are_kept_and_are_the_same_however_the_days_are_replayed() {
    let (saved,_)=reasoned();
    let wants=crate::decisions::wanted(saved);
    let dead=saved.world.players.iter().filter(|player|!player.is_alive()).count();
    assert!(dead>0&&wants.len()>dead&&!saved.decisions.is_empty()&&saved.decisions.len()<=crate::decisions::CAP,"dead {dead} wants {} decisions {} cap {}",wants.len(),saved.decisions.len(),crate::decisions::CAP);
    assert_eq!(&wants[..dead],&why::want_deaths(&saved.world)[..],"what led to each death is wanted first");
    assert!(saved.decisions.iter().all(|decision|wants.iter().any(|want|want.player==decision.player&&decision.time>=want.from&&decision.time<=want.to)),"nothing is kept that nothing links to");
    // Replayed in two runs of days from a stored state, as a saved run is, the same decisions come out.
    let (content,pack)=(crate::test_support::content(),&battle().0);
    let mut first=crate::test_support::told_world(content,pack,4);first.run_until(SimTime(3*1440));
    let stored=World::restore(&saved.content,pack,&first.snapshot()).unwrap();
    let mut halves=crate::decisions::trace(crate::test_support::told_world(&saved.content,pack,4),&wants,&[],SimTime(3*1440)).unwrap();
    halves.extend(crate::decisions::trace(stored,&wants,&[],saved.world.time).unwrap());
    assert_eq!(crate::decisions::within_cap(halves).unwrap(),saved.decisions);
}

#[test]
fn a_line_of_a_life_story_opens_what_its_person_was_choosing_between() {
    let (saved,html)=reasoned();let world=&saved.world;let content=&saved.content;let ctx=context(saved);
    let decisions=Decisions::new(world.players.len(),&saved.decisions);
    // The whys a life story opens, and the whys of the decisions the run kept for the half day before each death.
    let mut opened:Vec<(PlayerId,&a2_sim::state::ChronicleEvent,String,bool)>=Vec::new();
    for player in &world.players {
        let sheet=sheet_in(html,&Ref::Player(player.id).key());
        let Some(story)=section_of(sheet,"story") else {continue;};
        for key in story.split("<a class=\"why\" data-ref=\"").skip(1).map(|rest|rest.split('"').next().unwrap()) {
            // A death's line opens the death; any other the why of an event its person did.
            if key==Ref::Death(player.id).key() {assert!(!player.is_alive());continue;}
            let event=&world.chronicle[key[1..].parse::<usize>().unwrap()];
            assert!(key.starts_with('y')&&event.actors.first()==Some(&player.id)&&!event.reasons.is_empty());
            opened.push((player.id,event,sheet_in(html,key).to_owned(),true));
        }
    }
    for event in world.chronicle.iter().filter(|event|decisions.behind(content,event).is_some()&&ctx.speaks(event.id)).take(60) {
        let who=why::decision_maker(content,event).expect("only a decided event has a decision behind it");
        opened.push((who,event,sheet(&ctx,Ref::Why(event.id)),false));
    }
    let (mut whys,mut decided,mut scored)=(0,0,0);
    for (player,event,why,linked) in &opened {
        whys+=usize::from(*linked);
        // Reasons are told for what the person decided; for anything else the sheet shows what the event followed from.
        if content.chronicle_kinds[event.kind.index()].schema.decided_by.is_some() {assert!(why.contains("data-section=\"reasons\""));decided+=1;}
        else {assert!(!why.contains("data-section=\"reasons\"")&&(why.contains("data-section=\"came\"")||why.contains("data-section=\"followed\"")),"{why}");}
        let Some(decision)=decisions.behind(content,event) else {assert!(!why.contains("not kept"),"no sheet apologises for a choice it cannot show");continue;};
        assert!(why::decision_maker(content,event)==Some(*player),"only a decision of theirs has a decision behind it");
        scored+=1;
        if decision.options.is_empty() {continue;}
        // Each scored course is a dot on its own line of the drawing, the chosen one marked; the terms behind each are the reasons' figures.
        let choice=why.split("data-section=\"choice\"").nth(1).expect("the choice is told");
        if decision.options.len()>=2 {
            let drawn:Vec<&str>=choice.split("<g class=\"score-row\"").skip(1).collect();
            assert_eq!(drawn.len(),decision.options.len());
            for (row,option) in drawn.iter().zip(&decision.options) {
                let name=escape(&content.methods[usize::from(option.id)].says);
                assert!(row.contains(&format!("<title>{name}: scored {}",option.utility)),"{row}");
                assert_eq!(row.split("</g>").next().unwrap().contains("data-chosen"),decision.method.is_some_and(|method|method.0==option.id));
            }
        }
        assert!(!why.contains("<table"),"the scores are not a table");
        if let (Some((margin,_)),Some(_))=(decision.margin(),decision.runner_up()) {
            let other=escape(&content.methods[usize::from(decision.runner_up().unwrap().id)].says);
            // The prose says it in words, and every scored course is a dot.
            assert!(unlinked(why).contains(&if margin>=0 {format!("the next best, to {other}")} else {format!("To {other} looked a little better")}),"{}",unlinked(why));
            assert_eq!(why.matches("<g class=\"score-row\"").count(),decision.options.len());
        }
        assert_eq!(why.matches("data-section=\"beliefs\"").count(),usize::from(!decision.beliefs.is_empty()),"the beliefs it rested on are told where it rested on any");
    }
    // A person's sheet tells a life in rows with no why link beside them, so every why here is one the tab speaks of.
    assert!(decided>0&&scored>0&&scored*10>=decided*8,"the {decided} decided whys of {whys} opened from stories and the kept decisions: {scored} scored");
}

#[test]
fn every_death_has_a_sheet_that_walks_back_from_the_last_blow() {
    let (saved,html)=reasoned();let world=&saved.world;let ctx=context(saved);
    let decisions=Decisions::new(world.players.len(),&saved.decisions);
    let (mut chained,mut outings)=(0,0);
    for player in world.players.iter().filter(|player|!player.is_alive()) {
        let key=Ref::Death(player.id).key();
        let Life::Dead {at,..}=player.life else {unreachable!()};
        // The person's own sheet opens on it, and so does the square of the day on the run's timeline.
        assert!(entry_in(html,"world",&Ref::Player(player.id).key()).contains(&format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"death\" data-gone=\"true\">Day {}</a>",at.day())));
        assert!(html.contains(&format!("<a class=\"tl-mark\" data-ref=\"{key}\" data-kind=\"death\"><rect class=\"tl-death\"")));
        let sheet=sheet_in(html,&key);
        let story=why::death_story(world,&saved.content,&decisions,player.id).unwrap();
        let place=escape(&proper_name(&saved.content.locations[story.place.index()].name));
        assert!(sheet.contains(&format!("data-eyebrow=\"Death · day {}\"",at.day())));
        assert!(unlinked(sheet).contains(&format!(" on day {}",at.day()))&&unlinked(sheet).contains(&place),"{}",unlinked(sheet));
        assert_eq!(sheet.matches("<p class=\"verdict\"").count(),usize::from(story.underrated())+story.wrong.iter().filter(|wrong|wrong.key.kind!=saved.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).unwrap()||wrong.key.a!=u32::from(story.place.0)).count(),"what it came of is said plainly, once");
        assert_eq!(sheet.contains("This death followed from a false belief."),story.underrated());
        let chain=sheet.split("data-section=\"steps\"").nth(1).unwrap().split("</section>").next().unwrap();
        // A step with nothing to say is not written: the danger believed is told only of a place that has a level to be wrong about.
        let danger_told=story.danger.believed.is_some()&&story.danger.actual.is_some_and(|actual|actual>0&&story.danger.believed!=Some(actual));
        for step in ["Companions","Carried","Why there"] {assert!(chain.contains(&format!("<span class=\"detail\">{step}</span>")),"{step}");}
        assert_eq!(chain.contains("<span class=\"detail\">Danger believed</span>"),danger_told);
        // Only the tab's budget gives a fight a sheet, and the chain names and links only a fight that has one.
        if let Some(fight)=story.fight {
            let target=Ref::Fight(fight);let key=target.key();let admitted=ctx.has_sheet(target);
            assert_eq!(has_entry(html,"world",&key),admitted,"the fight's sheet follows the tab's budget");
            assert_eq!(opened(chain).contains(&key.as_str()),admitted,"an admitted fight opens its sheet; an omitted fight has no dangling link");
            // A step with nothing to offer is not written: a fight the tab gave no sheet is neither named nor linked in the chain.
            if admitted {assert!(unlinked(chain).contains(&ctx.label(target)),"an admitted fight is named in the chain");}
            else {assert!(!chain.contains(&format!("data-ref=\"{key}\"")),"an omitted fight carries no reference in the chain");}
        }
        let outing=story.fight.and_then(|fight|world.expedition_of_fight(fight)).or_else(||world.expedition_of_event(story.event)).map(|outing|Ref::Expedition(outing.id).key()).filter(|key|has_entry(html,"world",key));
        assert_eq!(opened(chain).into_iter().find(|key|key.starts_with('x')),outing.as_deref(),"the outing they died on is linked where the run holds it and the tab gives it a sheet, and nowhere else");
        outings+=usize::from(outing.is_some());
        for (other,_) in &story.with {assert!(opened(chain).contains(&Ref::Player(*other).key().as_str()),"whoever was with them is named");}
        assert_eq!(chain.contains("Nobody: they were alone."),story.with.is_empty());
        // The last decisions, one row each with its margin, and the first close call said in words.
        if story.chain.is_empty() {assert!(sheet.contains("No decision of theirs falls in the half day before"));continue;}
        chained+=1;
        // The scoring is not on the death's sheet: the choice is one sentence, and the ledger is the sheet its link opens.
        let weighed=story.chain.iter().filter(|decision|decision.method.is_some()&&!decision.options.is_empty()).count();
        // The one who died is named in the sentence of their last choice as the dead are everywhere: as a mention, not as plain text.
        if weighed>0 {assert!(sheet.contains(&format!("{}</a> had ",escape(&ctx.label(Ref::Player(player.id))))),"{}",unlinked(sheet));}
        assert!(!sheet.contains("as they were scored")&&!sheet.contains("Close calls")&&!sheet.contains("The scores")&&!sheet.contains("<table"),"{sheet}");
        assert_eq!(sheet.contains("<span class=\"detail\">The choice</span>"),weighed>0||story.close.is_some(),"a death whose last decisions weighed something tells the choice in a sentence");
        assert!(sheet.matches("<g class=\"tick\"").count()==story.chain.len()&&sheet.contains("in the half day before the death."),"the half day before is one strip with a tick for each decision");
        assert_eq!(sheet.contains("The first time another course came close"),story.close.is_some());
        assert!(!sheet.contains("None of their last decisions was a close call"));
    }
    assert!(chained>0,"some of the dead decided something in their last half day");
    assert!(outings>0,"some of the dead died on an outing the run still holds");
    for key in templates(html).iter().filter(|(key,_,_)|key.starts_with('d')&&key[1..].chars().all(|digit|digit.is_ascii_digit())).map(|(key,_,body)|(key,opened(body))).flat_map(|(_,keys)|keys) {
        assert!(html.contains(&format!("<template data-sheet=\"{key}\"")),"{key} is opened from a death and has an entry");
    }
}

#[test]
fn a_why_with_no_chain_to_list_is_a_line_under_its_statement_and_one_with_a_chain_is_a_sheet() {
    let (saved,_)=reasoned();let ctx=context(saved);
    let mut line=None;let mut sheeted=None;
    for event in saved.world.chronicle.iter().filter(|event|!event.actors.is_empty()&&ctx.speaks(event.id)) {
        if ctx.why_has_sheet(event.id) {sheeted.get_or_insert(event.id);} else if line.is_none()&&ctx.why_mention(event.id).contains("why-line") {line=Some(event.id);}
        if line.is_some()&&sheeted.is_some() {break;}
    }
    let (line,sheeted)=(line.expect("some why is only a line"),sheeted.expect("some why has a chain or a ledger"));
    // A line is words under the statement, and opens no sheet.
    assert!(ctx.mention(Ref::Why(line)).is_empty(),"a why that is a line has no sheet to open");
    let said=ctx.why_mention(line);
    assert!(said.starts_with("<span class=\"why-line\">")&&!said.contains("data-ref=\"y"),"{said}");
    // A sheet is the link the statement ends on.
    assert!(ctx.why_mention(sheeted).contains(&format!("data-ref=\"{}\"",Ref::Why(sheeted).key())));
    let library=ctx.library();
    assert!(library.contains(&format!("data-sheet=\"{}\"",Ref::Why(sheeted).key())));
    assert!(!library.contains(&format!("data-sheet=\"{}\"",Ref::Why(line).key())));
}

#[test]
fn a_run_saved_without_its_decisions_tells_the_reasons_and_says_what_was_not_kept() {
    let (kept,_)=reasoned();
    let saved=SavedRun {decisions:Vec::new(),..kept.clone()};
    let ctx=context(&saved);
    let dead=saved.world.players.iter().find(|player|!player.is_alive()).unwrap();
    let death=sheet(&ctx,Ref::Death(dead.id));
    // The apology is on the sheets that are partial for it, once each, and nowhere else.
    assert!(death.matches("saved without the scoring").count()==1&&death.contains("data-section=\"steps\"")&&!death.contains("as they were scored"));
    let decided=|event:&&a2_sim::state::ChronicleEvent|saved.content.chronicle_kinds[event.kind.index()].schema.decided_by.is_some()&&!event.reasons.is_empty()&&!event.actors.is_empty();
    let event=saved.world.chronicle.iter().find(|event|decided(event)&&ctx.why_has_sheet(event.id)).unwrap();
    let told=sheet(&ctx,Ref::Why(event.id));
    assert!(told.matches("saved without the scoring").count()==1&&told.contains("data-section=\"reasons\"")&&!told.contains("The choice"));
    // What nobody decided has no motive to apologise for: its digest and what it followed from are told instead.
    let other=saved.world.chronicle.iter().find(|event|!decided(event)&&!event.actors.is_empty()&&ctx.why_has_sheet(event.id)&&event.reasons.iter().any(|reason|matches!(reason.reference,a2_protocol::ReasonRef::Event(_)))).unwrap();
    let told=sheet(&ctx,Ref::Why(other.id));
    assert!(!told.contains("saved without the scoring")&&!told.contains("data-section=\"reasons\"")&&told.contains("data-section=\"came\""),"{told}");
    // An event with nothing to say beyond where and when is offered no why at all.
    let silent=saved.world.chronicle.iter().find(|event|!event.actors.is_empty()&&!ctx.speaks(event.id)).expect("some event has nothing to say");
    assert!(ctx.mention(Ref::Why(silent.id)).is_empty(),"a why that says nothing is not linked");
    // No tab's front page carries the notice, and no why link is worded as "Reasons".
    let page=render(&saved);
    let fronts:Vec<&str>=page.split("<main class=\"front\">").skip(1).map(|front|front.split("</main>").next().unwrap()).collect();
    assert!(!fronts.is_empty(),"every tab has a front page");
    assert!(fronts.iter().all(|front|!front.contains("saved without the scoring")),"the notice belongs to the sheets that are partial");
    assert!(!page.contains("data-tip=\"Reasons\""));
}

#[test]
fn a_death_is_told_as_an_obituary_with_what_followed_and_the_monument_lists_every_death_in_order() {
    let (saved,_)=reasoned();
    let ctx=context(saved);
    let dead:Vec<_>=saved.world.players.iter().filter(|player|!player.is_alive()).collect();
    assert!(!dead.is_empty(),"the corpus holds a death");
    for player in &dead {
        let death=sheet(&ctx,Ref::Death(player.id));
        // What they are remembered for is a turn of their life that is no part of its end, and a life with none says nothing.
        assert_eq!(death.contains("<p class=\"obituary\">"),death.contains("remembered for this"),"{death}");
        assert!(!death.contains("Little is told of them"));
        // Who was with them is a step of how it came to this: a lone death says nobody was, and the others say what each did.
        assert!(death.contains("<span class=\"detail\">Companions</span>"),"and who was with them");
    }
    let monument=ctx.monument_section("monument",crate::report::Scope::WHOLE);
    assert!(monument.contains("The Monument"));
    let mut seen=0;
    for player in &dead {assert!(monument.contains(&format!("data-ref=\"{}\"",Ref::Death(player.id).key())),"every death is on the monument");seen+=1;}
    assert_eq!(seen,dead.len());
    let days:Vec<u32>=monument.split("Day ").skip(1).filter_map(|rest|rest.split(|letter:char|!letter.is_ascii_digit()).next()?.parse().ok()).collect();
    assert!(days.windows(2).all(|pair|pair[0]<=pair[1]),"in the order they came: {days:?}");
}

/// What killed someone is one reading, the death's own, and every surface that tells it names that cause: the life, the Monument, the
/// chapter's card and the sheet. A trap earlier in the same outing is not what a fight later killed them.
#[test]
fn the_life_the_monument_and_the_sheet_name_the_one_cause_of_a_death() {
    let (saved,_)=reasoned();
    let (world,content)=(&saved.world,&saved.content);
    let ctx=context(saved);
    let monument=unlinked(&ctx.monument_section("monument",crate::report::Scope::WHOLE));
    let mut checked=0;
    for player in world.players.iter().filter(|player|!player.is_alive()) {
        let cause=why::death_cause(world,content,player.id).expect("the dead have a cause");
        // The words a surface would use for it, in lower case.
        let words:Vec<String>=match cause {
            why::DeathCause::Monster(monster)=>vec![content.monsters[monster.index()].name.to_lowercase()],
            why::DeathCause::Boss(boss)=>vec![content.bosses[boss.index()].name.to_lowercase()],
            why::DeathCause::Event(event)=>match content.chronicle_kinds[world.chronicle[event.index()].kind.index()].name.as_str() {
                "trap-sprung"=>vec!["trap".into(),"pit".into(),"wire".into(),"snare".into(),"dart".into()],
                "bled-out"=>vec!["bled".into(),"bleeding".into()],
                "died-of-infection"=>vec!["wound".into(),"infection".into()],
                _=>continue,
            },
            why::DeathCause::Unnamed=>continue,
        };
        let says=|text:&str|{let text=text.to_lowercase();words.iter().any(|word|text.contains(word.as_str()))};
        let Life::Dead {event,..}=player.life else {unreachable!()};
        let life=ctx.biographies.lines(player.id).iter().find(|line|line.evidence.first()==Some(&event)).map(|line|line.text.clone());
        let name=ctx.label(Ref::Player(player.id));
        let row=monument.split("Day ").find(|row|row.contains(&format!("{name} fell to")));
        let card=unlinked(&rich(&ctx,&ctx.run().cards[&player.id].headline));
        let sheet=unlinked(&sheet(&ctx,Ref::Death(player.id)));
        // The life may be told by the story program in its own words, and a Monument row is the card's headline.
        if let Some(life)=life.filter(|life|life.contains("Fell to")||life.contains("killed")||life.contains("Died in")||life.contains("Bled out")) {assert!(says(&life),"the life of {name} names the cause: {life}");}
        assert!(says(&sheet.to_lowercase()),"the sheet of {name} names the cause: {sheet}");
        assert!(row.is_none_or(|row|says(row)),"the Monument names the cause of {name}: {row:?}");
        assert!(says(&card),"the card names the cause of {name}: {card}");
        checked+=1;
    }
    assert!(checked>0,"the corpus holds a death with a cause the surfaces name");
}

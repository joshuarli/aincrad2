//! The history told as stories. A tab tells the stories of its stretch as cards: a header with the days, the place and the people,
//! the turn first, then a few dated lines and the rest as a count; a death is told once, by the same card on every surface. A
//! front page links to the cards rather than retelling them, "Meanwhile" holds what no card took, and a gazette tells the last days.
//! A surface that comes later never tells again what an earlier one claimed: it links to it.
use std::collections::{BTreeMap,BTreeSet};
use hashbrown::{HashMap,HashSet};
use a2_analysis::episodes::{self,told_order,Beat,BeatKind,Role,Shape,Subject,Thread};
use a2_analysis::history;
use a2_base::calibration::storytelling as tuning;
use a2_base::ids::{EventId,LocationId,PlayerId};
use a2_content::LocationKind;
use a2_content::runtime::ChronicleName;
use super::told::{exactly,roster,said,say,surprise_said};
use super::{htok,ltok,ptok,story_cards,vtok,ytok,Chapter,ChapterParagraph,Tab};

/// How many stories a tab is told through at most.
pub(super) const THREADS:usize=tuning::STORIES_SHOWN;
const HEADLINES:usize=10;
const PEOPLE:usize=5;
/// How many lines of the front page no card of its own stands behind: the headlines that link to nothing and the people the day was about.
/// What is left over is not claimed, and is told in the meantime.
const OTHERS_IN_THE_NEWS:usize=5;
/// How many single events are told beyond the stories: the best of what is left, so that the chapter is the length of a screen.
const MEANWHILE:usize=8;
/// How many of the latest falls of a floor's lord are the banner of the front page.
const FALLS_ON_THE_FRONT:usize=4;
/// How many days from the end of the stretch the gazette tells, and how many things a town's day is.
const GAZETTE_DAYS:u32=7;
const A_TOWNS_DAY:usize=2;
/// How many towns a day of the gazette tells of: those with the most worth telling.
const TOWNS_A_DAY:usize=3;
/// Kinds of event that are bookkeeping about a person and never news.
const NOT_NEWS:[&str;2]=["trait-drift","misinformed"];
/// A kind that has happened more than this many times for every person is everyday, and no news.
const EVERYDAY_TIMES_A_PERSON:usize=2;
/// How many events a line asks chips of: the most notable of what it folds.
const CHIPPED:usize=8;
/// How many marks a run of breaks names before it says how many other kinds there were.

fn fill(tab:&Tab,name:&str,values:&[(&str,String)])->String {say(&tab.saved.world.telling,name,values)}

/// The first sentence of some text: up to the first full stop, question mark or exclamation mark that ends a sentence outside
/// quotation marks, with the closing quotation mark that follows it. Text with no such end is one sentence.
#[cfg(test)]
pub(super) fn first_sentence(text:&str)->&str {
    let (mut inside,mut ended)=(false,false);
    for (at,letter) in text.char_indices() {
        match letter {
            // A straight quotation mark opens and closes by turns; the curly ones say which they are.
            '"'=>inside=!inside,
            '\u{201c}'=>inside=true,
            '\u{201d}'=>inside=false,
            '.'|'!'|'?'=>ended=true,
            // A closing quotation that is followed by more of the same sentence ("Wait." and left.) does not end it.
            _ if letter.is_whitespace()&&ended&&!inside&&text[at..].trim_start().chars().next().is_none_or(|next|!next.is_lowercase())=>return &text[..at],
            _ if matches!(letter,'\''|'\u{2019}')=>{}
            _=>ended=false,
        }
    }
    text
}

/// The hour of the clock at a moment of the world, as a time of day. The world's clock does not start at midnight,
/// so the hour is read from the clock and never from the minutes since the world began.
fn hour_words(time:a2_base::SimTime)->&'static str {
    match time.minute_of_day()/60 {0..=4=>"in the small hours",5..=7=>"at dawn",8..=11=>"in the morning",12..=13=>"at midday",14..=16=>"in the afternoon",17..=19=>"at dusk",_=>"at night"}
}

/// Which of a story's events a tab tells: those recorded by the minute the tab stands at, after the stretch began.
fn told_here(tab:&Tab,id:EventId)->bool {
    tab.saved.world.chronicle.get(id.index()).is_some_and(|event|event.id==id&&tab.tells(event.time))
}

/// A beat as a tab tells it: only the events of the tab's stretch, counted and spanned as such.
fn clip(tab:&Tab,beat:&Beat)->Option<Beat> {
    let world=&tab.saved.world;
    if beat.events.iter().all(|id|told_here(tab,*id)) {return Some(beat.clone());}
    let events:Vec<EventId>=beat.events.iter().copied().filter(|id|told_here(tab,*id)).collect();
    if events.is_empty() {return None;}
    let event=|id:EventId|&world.chronicle[id.index()];
    let score=|id:EventId|tab.told.reckoning.parts(id.index()).total();
    let lead=events.iter().copied().max_by_key(|id|(score(*id),std::cmp::Reverse(*id))).expect("some event is left");
    let mut roster:Vec<PlayerId>=match beat.varies {
        Some(place)=>events.iter().filter_map(|id|event(*id).actors.get(usize::from(place)).copied()).collect(),
        None=>events.iter().flat_map(|id|event(*id).actors.iter().copied()).collect(),
    };
    roster.sort_unstable();roster.dedup();
    let kind=if events.len()==1 {BeatKind::Single} else {beat.kind};
    let span=(events.iter().map(|id|event(*id).time).min().expect("some"),events.iter().map(|id|event(*id).time).max().expect("some"));
    Some(Beat {kind,lead,lead_kind:event(lead).kind,events,roster,first_actor:event(lead).actors.first().copied(),span,score:score(lead),story:beat.story.filter(|_|false),..beat.clone()})
}

/// The days of some events as a phrase: "on day 22 and day 26" for a few, "from day 2 to day 18" for many.
fn days_said(tab:&Tab,events:&[EventId])->String {
    let world=&tab.saved.world;
    let days:BTreeSet<u32>=events.iter().map(|id|world.chronicle[id.index()].time.day()).collect();
    let (first,last)=(*days.iter().next().expect("some day"),*days.iter().next_back().expect("some day"));
    if first==last {return fill(tab,"beat-day",&[("{day}",first.to_string())]);}
    if days.len()<=3 {
        let listed:Vec<String>=days.iter().map(|day|day.to_string()).collect();
        let (head,tail)=listed.split_at(listed.len()-1);
        return fill(tab,"beat-days",&[("{days}",if head.is_empty() {tail[0].clone()} else {format!("{} and {}",head.join(", "),tail[0])})]);
    }
    fill(tab,"beat-days-span",&[("{first}",first.to_string()),("{last}",last.to_string())])
}

/// How long after the first something happened again, said as a person would: "an hour later", "three hours later", "the next day".
fn later_words(tab:&Tab,minutes:u32)->String {
    let word=|name:&str,n:u32|fill(tab,name,&[("{n}",a2_base::prose::number_word(n as usize))]);
    match minutes {
        0..=1=>fill(tab,"later-minute",&[]),
        2..=59=>word("later-minutes",minutes),
        60..=119=>fill(tab,"later-hour",&[]),
        120..=1439=>word("later-hours",minutes/60),
        1440..=2879=>fill(tab,"later-day",&[]),
        _=>word("later-days",minutes/1440),
    }
}

/// How many distinct moments some events fall on: one thing recorded from each side is one moment.
fn moments(tab:&Tab,events:&[EventId])->usize {
    let world=&tab.saved.world;
    events.iter().map(|id|world.chronicle[id.index()].time).collect::<BTreeSet<_>>().len()
}

/// The words of the value some events record in one slot that comes up most often, the first met first among equals, and how many
/// kinds of value there were in all.
fn commonest_said(values:impl Iterator<Item=Option<String>>)->Option<(String,usize)> {
    let mut counted:Vec<(String,usize)>=Vec::new();
    for said in values.flatten().filter(|said|!said.is_empty()) {
        match counted.iter_mut().find(|(known,_)|*known==said) {Some((_,count))=>*count+=1,None=>counted.push((said,1))}
    }
    let kinds=counted.len();
    // `max_by_key` keeps the last of equals, so the list is reversed to keep the first met.
    counted.into_iter().rev().max_by_key(|(_,count)|*count).map(|(said,_)|(said,kinds))
}

/// A run of breaks (or holds) of one person's nerve, told as one: how often, when, what tipped them most and what it left most often,
/// with what else it left counted and not listed. A run that all came of one trouble says so; one that did not says which was the worst.
fn nerve_run(tab:&Tab,beat:&Beat,held:bool)->String {
    use a2_content::ChronicleDomain;
    let world=&tab.saved.world;
    let recorded:Vec<&a2_sim::state::ChronicleEvent>=beat.events.iter().map(|id|&world.chronicle[id.index()]).collect();
    let said=|domain:ChronicleDomain,raw:Option<i32>|raw.and_then(|raw|world.domain_words(domain,raw));
    let (entry,entry_kinds)=commonest_said(recorded.iter().map(|event|said(ChronicleDomain::NerveEntry,Some(event.value)))).expect("a nerve event records what it left");
    let (strain,strain_kinds)=commonest_said(recorded.iter().map(|event|said(ChronicleDomain::StressCause,event.second))).expect("a nerve event records its strain");
    let rest=match entry_kinds-1 {
        0=>String::new(),
        1=>fill(tab,"nerve-also-one",&[]),
        more=>fill(tab,"nerve-also-many",&[("{count}",a2_base::prose::number_word(more))]),
    };
    let values=[("{who}",ptok(beat.first_actor.expect("a nerve event names who it is of"))),("{times}",exactly(&tab.saved.world.telling,moments(tab,&beat.events))),("{when}",days_said(tab,&beat.events)),("{strain}",strain),("{entry}",entry),("{rest}",rest)];
    let name=match (held,strain_kinds>1) {(false,false)=>"beat-series-broke",(false,true)=>"beat-series-broke-mixed",(true,false)=>"beat-series-held",(true,true)=>"beat-series-held-mixed"};
    fill(tab,name,&values)
}

/// What a beat says: its lead event in the chronicle's words, with what makes it more than that event said about the rest.
fn beat_text(tab:&Tab,beat:&Beat,stories:&dyn Fn(usize)->Option<String>)->String {format!("{}{}",beat_words(tab,beat,stories),ytok(beat.lead))}
fn beat_words(tab:&Tab,beat:&Beat,stories:&dyn Fn(usize)->Option<String>)->String {
    let saved=&tab.saved;let world=&saved.world;
    let lead=&world.chronicle[beat.lead.index()];
    let sentence=said(saved,lead);
    let named=saved.content.runtime.chronicle_name(lead.kind);
    if named==Some(ChronicleName::BossSurprise)&&matches!(beat.kind,BeatKind::Single|BeatKind::Series|BeatKind::Repeat) {
        return surprise_said(saved,&beat.events.iter().map(|id|&world.chronicle[id.index()]).collect::<Vec<_>>());
    }
    match beat.kind {
        BeatKind::Single|BeatKind::Mirror=>sentence,
        BeatKind::Repeat=>{
            // Once more is said as what it is: the same again, and how long after.
            let times:std::collections::BTreeSet<a2_base::SimTime>=beat.events.iter().map(|id|world.chronicle[id.index()].time).collect();
            if let [first,second]=times.iter().copied().collect::<Vec<_>>()[..] {
                fill(tab,"thread-again",&[("{text}",sentence),("{later}",later_words(tab,second.0-first.0))])
            } else {
                fill(tab,"thread-repeat",&[("{text}",sentence),("{times}",exactly(&tab.saved.world.telling,times.len())),("{when}",days_said(tab,&beat.events))])
            }
        },
        BeatKind::Crowd=>{
            let place=usize::from(beat.varies.expect("a crowd has a place that varies"));
            let leader=lead.actors[place];
            let mut people=vec![leader];
            people.extend(beat.roster.iter().copied().filter(|who|*who!=leader));
            let all=roster(&world.telling,people.len(),|at|ptok(people[at]));
            let mine=ptok(leader);
            if sentence.contains(&mine) {sentence.replacen(&mine,&all,1)} else {fill(tab,"beat-crowd-also",&[("{text}",sentence),("{people}",all)])}
        },
        BeatKind::Series=>match named {
            Some(ChronicleName::Broke) if moments(tab,&beat.events)>1=>nerve_run(tab,beat,false),
            Some(ChronicleName::Held) if moments(tab,&beat.events)>1=>nerve_run(tab,beat,true),
            // Several records of one moment are the one thing, not a series.
            _ if moments(tab,&beat.events)<=1=>sentence,
            _=>fill(tab,"beat-series",&[("{text}",sentence),("{times}",a2_base::prose::number_word(moments(tab,&beat.events))),("{when}",days_said(tab,&beat.events))]),
        },
        BeatKind::Story=>beat.story.and_then(stories).unwrap_or(sentence),
    }
}

/// A line of a card: the day it stands on is said by the first line that stands on it and not again, since a day is said once in
/// the gutter however many lines follow it.
fn dated(tab:&Tab,beat:&Beat,text:String,seen:&mut BTreeSet<u32>)->String {
    let day=beat.span.0.day();
    if !seen.insert(day) {return text;}
    // What put something at risk is told at the hour it happened.
    let timed=beat.events.len()==1&&tab.saved.world.telling.stakes(beat.lead_kind)>0;
    if timed {fill(tab,"thread-stage-timed",&[("{day}",day.to_string()),("{when}",hour_words(beat.span.0).to_owned()),("{sentence}",text)])}
    else {fill(tab,"thread-stage",&[("{day}",day.to_string()),("{sentence}",text)])}
}

/// A story the tab tells, with its lines as the tab tells them.
struct Told1 {index:usize,beats:Vec<Beat>}

/// The stories a tab is told through, best first: every death of the stretch's best few, and the best of the rest, no family of
/// them more than twice. Only what a tab's stretch holds counts toward a story's lines.
fn choose(tab:&Tab,covered:&HashSet<EventId>,room:usize)->Vec<Told1> {
    let told=&tab.told;
    let mut deaths:Vec<Told1>=Vec::new();
    let mut others:Vec<Told1>=Vec::new();
    for (index,thread) in told.episodes.threads.iter().enumerate() {
        if told.titles[index].is_empty()||!told_here(tab,thread.turning) {continue;}
        // A scene a card tells is the card's; a death keeps its own card.
        if covered.contains(&thread.turning)&&!matches!(thread.shape,Shape::Death {..}) {continue;}
        let beats:Vec<Beat>=thread.beats.iter().filter_map(|beat|clip(tab,beat)).collect();
        let wanted=matches!(thread.shape,Shape::Death {..})||beats.len()>=2;
        if !wanted {continue;}
        let one=Told1 {index,beats};
        if matches!(thread.shape,Shape::Death {..}) {deaths.push(one);} else {others.push(one);}
    }
    let score=|one:&Told1|(std::cmp::Reverse(told.episodes.threads[one.index].score),told.episodes.threads[one.index].turning);
    deaths.sort_by_key(score);deaths.truncate(tuning::DEATHS_IN_FULL);
    others.sort_by_key(score);
    let mut families=HashMap::<u32,usize>::new();
    let mut chosen=deaths;
    for one in others {
        if chosen.len()>=room {break;}
        let thread=&told.episodes.threads[one.index];
        let kind=tab.saved.world.chronicle[thread.turning.index()].kind;
        let family=told.rules.family_of(kind);
        let count=families.entry(family).or_default();
        if *count>=tuning::STORIES_A_FAMILY {continue;}
        *count+=1;
        chosen.push(one);
    }
    chosen.sort_by_key(score);
    chosen
}

/// The events the cards of a tab tell, with the card of each (by its place among the cards).
fn claims(tab:&Tab,cards:&[Told1])->HashMap<EventId,usize> {
    let mut claimed=HashMap::new();
    for (at,one) in cards.iter().enumerate() {
        for beat in &one.beats {for id in &beat.events {claimed.entry(*id).or_insert(at);}}
        // A death claims everything that followed it, whether or not the tab's stretch holds it.
        for dead in match &tab.told.episodes.threads[one.index].shape {Shape::Death {dead}=>dead.as_slice(),_=>&[]} {
            if let Some(card)=tab.told.cards.get(dead) {for id in &card.told {claimed.entry(*id).or_insert(at);}}
        }
    }
    claimed
}

pub(super) struct Story {pub(super) text:String,pub(super) evidence:Vec<EventId>,pub(super) weight:i64}

/// A recognised story's words, when the beat rests on one.
fn story_words(tab:&Tab,hit:usize)->Option<String> {tab.told.hits.get(hit).map(|found|found.text.clone()).filter(|text|!text.is_empty())}

/// What a thread's turning point says: the beat that holds it, with a recognised story's words when the beat stands for one.
fn turning_words(tab:&Tab,thread:&Thread)->String {
    match thread.beats.iter().find(|beat|beat.events.contains(&thread.turning)).and_then(|beat|clip(tab,beat)) {
        Some(beat)=>beat_text(tab,&beat,&|hit|story_words(tab,hit)),
        None=>said(&tab.saved,&tab.saved.world.chronicle[thread.turning.index()]),
    }
}

/// Whether a thread's turning point is a piece of a recognised story that no card took in whole. The story is told as itself, in
/// the meantime; its pieces are not headlines of their own.
fn left_to_a_story(tab:&Tab,thread:&Thread)->bool {
    let held=thread.beats.iter().find(|beat|beat.events.contains(&thread.turning));
    !held.is_some_and(|beat|beat.kind==BeatKind::Story)&&tab.told.hits.iter().any(|hit|hit.evidence.contains(&thread.turning))
}

/// One card of a tab, as a chapter.
fn card(tab:&Tab,one:&Told1,absorbed:&mut Vec<Vec<EventId>>)->Chapter {
    let saved=&tab.saved;let world=&saved.world;
    let told=&tab.told;
    let thread=&told.episodes.threads[one.index];
    let mut chapter=Chapter::new(told.titles[one.index].clone());
    let story_text=|hit:usize|told.hits.get(hit).map(|found|found.text.clone()).filter(|text|!text.is_empty());
    let mut note_story=|beat:&Beat| if let Some(hit)=beat.story {if let Some(matched)=told.hits.get(hit) {absorbed.push(matched.evidence.clone());}};
    if let Shape::Death {dead}=&thread.shape {
        death_paragraphs(tab,one,dead,&mut chapter);
        return chapter;
    }
    // The header: the place, the days of what is shown and the people. Dates are claimed only for lines the card shows.
    // The turn first, then what is about the story's own people, then the rest by worth: a scene holds what happened around its people too.
    let about=|beat:&Beat|match thread.subject {
        Subject::Person(who)=>beat.roster.contains(&who),
        Subject::Pair(first,second)=>beat.roster.contains(&first)||beat.roster.contains(&second),
        Subject::Place(_)|Subject::Band(_)=>true,
    };
    let rank=|beat:&Beat|(std::cmp::Reverse(beat.events.contains(&thread.turning)),std::cmp::Reverse(about(beat)),std::cmp::Reverse(beat.score),beat.lead);
    // The last blow is told with the fall it ended, and is not a line of its own.
    let told_with_the_fall:HashSet<EventId>=told.falls.iter().filter(|fall|one.beats.iter().any(|beat|beat.events.contains(&fall.event))).filter_map(|fall|fall.struck.map(|(_,id)|id)).collect();
    let mut ranked:Vec<&Beat>=one.beats.iter().filter(|beat|!beat.events.iter().all(|id|told_with_the_fall.contains(id))).collect();
    ranked.sort_by_key(|beat|rank(beat));
    let shown_count=(tuning::BEATS_SHOWN+1).min(ranked.len());
    let (shown,hidden)=ranked.split_at(shown_count);
    let mut shown:Vec<&Beat>=shown.to_vec();
    shown.sort_by_key(|beat|told_order(beat));
    // The turn leads, whatever phase it stands in.
    let turn_at=shown.iter().position(|beat|beat.events.contains(&thread.turning)).unwrap_or(0);
    let turn=shown.remove(turn_at);
    let first_day=shown.iter().map(|beat|beat.span.0).chain([turn.span.0]).min().expect("the turn is shown").day();
    let last_day=shown.iter().map(|beat|beat.span.1).chain([turn.span.1]).max().expect("the turn is shown").day();
    let turning=&world.chronicle[turn.lead.index()];
    let place=match a2_analysis::floors::of_location(&saved.content,turning.location).map(|floor|floor.number) {
        Some(floor)=>fill(tab,"thread-where",&[("{place}",ltok(turning.location)),("{floor}",floor.to_string())]),
        None=>fill(tab,"thread-where-bare",&[("{place}",ltok(turning.location))]),
    };
    let when=if first_day==last_day {fill(tab,"thread-days-one",&[("{day}",first_day.to_string())])} else {fill(tab,"thread-days",&[("{first}",first_day.to_string()),("{last}",last_day.to_string())])};
    let cast:Vec<PlayerId>=thread.cast.clone();
    chapter.add(fill(tab,"thread-meta",&[("{where}",place),("{when}",when),("{cast}",roster(&world.telling,cast.len(),|at|ptok(cast[at])))]),[thread.turning]);
    let mut seen=BTreeSet::new();
    note_story(turn);
    chapter.add(beat_text(tab,turn,&story_text),turn.events.iter().copied().take(CHIPPED));
    seen.insert(turn.span.0.day());
    for beat in &shown {
        note_story(beat);
        let text=beat_text(tab,beat,&story_text);
        chapter.add(dated(tab,beat,text,&mut seen),beat.events.iter().copied().take(CHIPPED));
    }
    // The rest of the story is one sentence that counts it: a card that lists every line is a chapter nobody reads, and what it leaves out is
    // not claimed, so it is told where it belongs.
    if !hidden.is_empty() {
        let summary=fill(tab,if hidden.len()==1 {"thread-more-one"} else {"thread-more"},&[("{count}",a2_base::prose::number_word(hidden.len()))]);
        chapter.paragraphs.push(ChapterParagraph {text:summary,evidence:Vec::new(),claimless:true,label:None});
    }
    chapter
}

/// The card of a death: the headline once, why, how, what was left, who grieved and what changed, and everything else of the scene
/// as a count.
fn death_paragraphs(tab:&Tab,one:&Told1,dead:&[PlayerId],chapter:&mut Chapter) {
    let told=&tab.told;
    let rules=&told.rules;
    let cards:Vec<&super::deaths::DeathCard>=dead.iter().filter_map(|who|told.cards.get(who)).collect();
    let line=|text:String,label:Option<&'static str>,evidence:Vec<EventId>|ChapterParagraph {text,evidence,claimless:false,label};
    for card in &cards {
        chapter.paragraphs.push(line(card.headline.clone(),None,card.headline_events.clone()));
        // The motive of the decision that sent them leads, where its digest speaks and the tab's world has recorded the decision; a misjudged place follows as a why of its own. A death with
        // neither has no why row: its own digest would only say again what the headline does.
        let why:Vec<String>=card.decision.filter(|decision|tab.saved.world.chronicle.get(decision.index()).is_some()).map(vtok).into_iter().chain(card.why.clone()).collect();
        if !why.is_empty() {
            let evidence=card.decision.into_iter().chain(card.headline_events.first().copied()).collect();
            chapter.paragraphs.push(line(why.join(" "),Some("Why"),evidence));
        }
    }
    // The fight is one, however many fell in it.
    if let Some(how)=cards.iter().find_map(|card|card.how.clone()) {chapter.paragraphs.push(line(how,Some("How"),cards.iter().map(|card|card.headline_events[0]).collect()));}
    for card in &cards {
        if let Some(cost)=&card.cost {chapter.paragraphs.push(line(cost.clone(),Some("Cost"),card.cost_events.clone()));}
        if let Some(grief)=&card.grief {chapter.paragraphs.push(line(grief.clone(),Some("Grief"),card.grief_events.clone()));}
        if let Some(change)=&card.change {chapter.paragraphs.push(line(change.clone(),Some("Change"),card.change_events.clone()));}
    }
    let covered:HashSet<EventId>=cards.iter().flat_map(|card|card.told.iter().chain(card.headline_events.iter()).copied()).collect();
    let place=tab.saved.world.chronicle[tab.told.episodes.threads[one.index].turning.index()].location;
    // The events each of the dead's deaths cites as its reasons.
    let events_that_killed:HashSet<EventId>=dead.iter().filter_map(|who|match tab.saved.world.players[who.index()].life {
        a2_sim::state::Life::Dead {event,..}=>tab.saved.world.chronicle.get(event.index()).filter(|recorded|recorded.id==event),
        a2_sim::state::Life::Alive=>None,
    }).flat_map(|death|death.reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(cited)=>Some(cited),_=>None})).collect();
    let rest:Vec<&Beat>=one.beats.iter().filter(|beat|{
        let rule=&rules.kinds[beat.lead_kind.index()];
        // What else happened there; the doings of the mourners elsewhere are theirs.
        let name=tab.saved.content.runtime.chronicle_name(beat.lead_kind);
        // A lost fight of someone who is the only one who died in it is the death told again, and "company" would be false of one person.
        let the_death_again=name==Some(ChronicleName::FightCollapse)&&beat.roster.iter().all(|who|dead.contains(who));
        // What the death itself cites as how it came (the trap that killed them) is the death told again, in the same words.
        let how_they_died=beat.events.iter().all(|id|{
            let event=&tab.saved.world.chronicle[id.index()];
            matches!(event.actors.as_slice(),[who] if dead.contains(who))&&events_that_killed.contains(id)
        });
        beat.place==place&&!matches!(rule.role,Role::Death|Role::Aftermath)&&!beat.events.iter().all(|id|covered.contains(id))&&name!=Some(ChronicleName::BossSurprise)&&!the_death_again&&!how_they_died
    }).collect();
    if rest.is_empty() {return;}
    let summary=say(&tab.saved.world.telling,if rest.len()==1 {"death-more-one"} else {"death-more"},&[("{count}",rest.len().to_string())]);
    chapter.paragraphs.push(ChapterParagraph {text:summary,evidence:Vec::new(),claimless:true,label:None});
}

/// What the cards and the front page of a tab have told, which a later surface links to and does not tell again.
pub(super) struct Claimed {pub(super) events:HashSet<EventId>}

/// How many chapters the cards of the story pack may take: the tab tells at most `THREADS` stories, and the deaths it tells in full keep their places.
pub(super) fn chapter_room(tab:&Tab)->usize {
    let told=&tab.told;
    let deaths=told.episodes.threads.iter().enumerate().filter(|(index,thread)|matches!(thread.shape,Shape::Death {..})&&!told.titles[*index].is_empty()&&told_here(tab,thread.turning)).count().min(tuning::DEATHS_IN_FULL);
    THREADS.saturating_sub(deaths)
}

/// The chapters a tab tells after its overview: the front page, the stories, what else was said in the meantime. The overview
/// stands first, so the first of them is the second chapter. Says too what they have told, and the recognised stories the cards took in
/// are not among the `stories` they leave to "Meanwhile".
pub(super) fn chapters(tab:&Tab,stories:Vec<Story>)->(Vec<Chapter>,Claimed) {
    let told=&tab.told;
    // The cards of the story pack that are chapters come first. A thread whose turning point a card tells is that card's, and a death
    // keeps its own card, which the story links to rather than tells again.
    let ranked=story_cards::ranked(tab);
    let wide=story_cards::chaptered(&ranked,chapter_room(tab));
    let told_by_chapters=story_cards::events(&wide);
    let covered=story_cards::covered(&ranked);
    let cards=choose(tab,&covered,THREADS.saturating_sub(wide.len()));
    let mut claimed=claims(tab,&cards);
    let story_titles=story_cards::titles(tab,&wide);
    let thread_claims:HashMap<EventId,usize>=claimed.clone();
    for id in &told_by_chapters {claimed.entry(*id).or_insert(usize::MAX-2);}
    let leads=story_cards::leads(tab,&ranked,&wide,&story_titles);
    let mut absorbed=Vec::new();
    let made:Vec<Chapter>=cards.iter().map(|one|card(tab,one,&mut absorbed)).collect();
    let mut out=Vec::new();
    // The front page links its cards from the third chapter on, the overview and the front page standing before them.
    if let Some(front)=front_page(tab,&cards,&mut claimed,&made,&leads,&covered,2+wide.len()) {out.push(front);}
    // A death a story's chapter has in it is linked to the death's own chapter, which stands after the stories' chapters.
    let after_stories=1+out.len()+wide.len();
    let dead_cards:HashMap<EventId,(usize,String)>={
        let mut dead=HashMap::new();
        for (at,one) in cards.iter().enumerate().filter(|(_,one)|matches!(told.episodes.threads[one.index].shape,Shape::Death {..})) {
            for (id,claimant) in &thread_claims {if *claimant==at {dead.insert(*id,(after_stories+at,told.titles[one.index].clone()));}}
        }
        dead
    };
    out.extend(wide.iter().zip(&story_titles).map(|(card,title)|story_cards::chapter(tab,card,title.clone(),&dead_cards)));
    out.extend(made);
    // Meanwhile: the best of what no card or headline took and the recognised stories none of the cards took in, best first. A story
    // that is told replaces the lines it rests on, and the same thing recorded again and again is one line with how often.
    let mut meanwhile=Chapter::new(story_cards::also_title(tab));
    struct Candidate {worth:i64,text:String,evidence:Vec<EventId>,story:bool,events:Vec<EventId>,beat:Option<Beat>}
    let mut candidates:Vec<Candidate>=stories.into_iter().filter(|story|!absorbed.contains(&story.evidence)&&story.evidence.iter().all(|id|!claimed.contains_key(id)))
        .map(|story|Candidate {worth:story.weight,text:story.text,evidence:story.evidence.iter().copied().take(CHIPPED).collect(),story:true,events:story.evidence,beat:None}).collect();
    // Everything a recognised story rests on, so that a beat is asked once whether any of its events is among them.
    let rests_on_a_story:HashSet<EventId>=told.hits.iter().flat_map(|hit|hit.evidence.iter().copied()).collect();
    for (index,thread) in told.episodes.threads.iter().enumerate() {
        if cards.iter().any(|one|one.index==index)||!told_here(tab,thread.turning)||matches!(thread.shape,Shape::Death {..})||covered.contains(&thread.turning) {continue;}
        let in_a_story=|beat:&Beat|beat.kind!=BeatKind::Story&&beat.events.iter().any(|id|rests_on_a_story.contains(id));
        let untold=thread.beats.iter().filter(|beat|!in_a_story(beat)).filter_map(|beat|clip(tab,beat))
            .filter(|beat|beat.events.iter().all(|id|!claimed.contains_key(id)&&!covered.contains(id))&&!matches!(told.rules.kinds[beat.lead_kind.index()].role,Role::Aftermath))
            .max_by_key(|beat|(beat.score,std::cmp::Reverse(beat.lead)));
        let Some(beat)=untold else {continue;};
        candidates.push(Candidate {worth:thread.score,text:beat_text(tab,&beat,&|hit|story_words(tab,hit)),evidence:beat.events.iter().copied().take(CHIPPED).collect(),story:false,events:beat.events.clone(),beat:Some(beat)});
    }
    candidates.sort_by_key(|candidate|(std::cmp::Reverse(candidate.worth),candidate.text.clone()));
    let mut lines:Vec<(String,Vec<EventId>,Option<Beat>,usize)>=Vec::new();
    for candidate in candidates {
        if candidate.events.iter().any(|id|claimed.contains_key(id)) {continue;}
        // The same sentence again is the same line, counted.
        if let Some(known) = lines.iter_mut().find(|(text,..)|*text==candidate.text) {
            known.1.extend(candidate.evidence.iter().copied().take(CHIPPED.saturating_sub(known.1.len())));known.3+=1;
            for id in &candidate.events {claimed.insert(*id,usize::MAX-1);}
            continue;
        }
        if lines.len()>=MEANWHILE {continue;}
        if candidate.story {for id in &candidate.events {claimed.insert(*id,usize::MAX-1);}}
        else if let Some(beat)=&candidate.beat {for id in &beat.events {claimed.insert(*id,usize::MAX-1);}}
        lines.push((candidate.text,candidate.evidence,candidate.beat,1));
    }
    for (text,evidence,beat,times) in lines {
        let text=match &beat {
            Some(beat)=>{
                let text=if times>1 {fill(tab,"thread-repeat",&[("{text}",text),("{times}",exactly(&tab.saved.world.telling,times)),("{when}",days_said(tab,&evidence))])} else {text};
                dated(tab,beat,text,&mut BTreeSet::new())
            },
            None=>text,
        };
        meanwhile.add(text,evidence);
    }
    if !meanwhile.paragraphs.is_empty() {out.push(meanwhile);}
    (out,Claimed {events:claimed.keys().copied().collect()})
}

/// The affair a broken vow was: the marriage it broke and the lover it was with. The two spouses of one marriage who were each
/// unfaithful with the same lover record two events of one affair, one from each side.
fn affair_of(content:&a2_content::Content,event:&a2_sim::state::ChronicleEvent)->Option<(i32,PlayerId)> {
    if content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::FidelityBreached) {return None;}
    event.actors.get(1).map(|lover|(event.value,*lover))
}

/// Whether a story is thefts and nothing more of the matter of theft: nobody was caught, accused, posted or paid a bounty for any of
/// them. What the thief felt afterwards is no answer.
fn thefts_nobody_answered(tab:&Tab,thread:&Thread)->bool {
    let content=&tab.saved.content;
    matches!(thread.shape,Shape::Theft {..})&&thread.beats.iter()
        .filter(|beat|matches!(tab.told.rules.kinds[beat.lead_kind.index()].role,Role::Theft))
        .all(|beat|matches!(content.runtime.chronicle_name(beat.lead_kind),Some(ChronicleName::Stole|ChronicleName::Robbed)))
}

/// The front page: the banner of a floor's fall with its cost, the best of the stories as a line each with a link to its card, and the
/// people the day was about by what has not been told yet.
fn front_page(tab:&Tab,cards:&[Told1],claimed:&mut HashMap<EventId,usize>,made:&[Chapter],leads:&[story_cards::Lead],covered:&HashSet<EventId>,base:usize)->Option<Chapter> {
    let saved=&tab.saved;let (world,content)=(&saved.world,&saved.content);
    let told=&tab.told;
    let event=|id:EventId|&world.chronicle[id.index()];
    let mut front=Chapter::new(fill(tab,"front-title",&[]));
    // The cards of the story pack that lead come first; the thread cards stand after the chapters of those, which `base` counts.
    let mut lines:Vec<(String,Vec<EventId>)>=Vec::new();
    let mut taken:HashSet<EventId>=covered.clone();
    let mut led=vec![false;leads.len()];
    // The banner: the falls of the stretch, a floor's first fall before any other lord's, then the latest of the rest. Each is told from the
    // fight: who struck the last blow, who fell, who ran and who stood to the end.
    let falls:Vec<&episodes::Fall>=told.falls.iter().filter(|fall|tab.tells(fall.time)).collect();
    let mut first_of_floor:Vec<&episodes::Fall>=Vec::new();
    for fall in &falls {
        if let Some(floor)=a2_analysis::floors::of_boss(content,fall.boss) {
            if first_of_floor.iter().all(|known|a2_analysis::floors::of_boss(content,known.boss).map(|other|other.number)!=Some(floor.number)) {first_of_floor.push(fall);}
        }
    }
    first_of_floor.sort_by_key(|fall|(fall.time,fall.event));
    let mut others:Vec<&episodes::Fall>=falls.iter().copied().filter(|fall|first_of_floor.iter().all(|known|known.event!=fall.event)).collect();
    others.sort_by_key(|fall|std::cmp::Reverse((fall.time,fall.event)));
    let pinned:Vec<&episodes::Fall>=first_of_floor.into_iter().chain(others).take(FALLS_ON_THE_FRONT).collect();
    for fall in pinned {
        // A fall a card tells is told by the card.
        if let Some(at)=leads.iter().position(|lead|lead.events.contains(&fall.event)) {
            if !led[at] {led[at]=true;lines.push((leads[at].text.clone(),leads[at].evidence.clone()));}
            continue;
        }
        let mut evidence=vec![fall.event];
        evidence.extend(fall.struck.map(|(_,id)|id));
        evidence.extend(fall.fell.iter().filter_map(|(who,_)|told.cards.get(who)).map(|card|card.headline_events[0]));
        lines.push((super::told::fall_said(saved,fall),evidence));
        taken.insert(fall.event);
    }
    // The cards of tier A that tell no fall come next.
    for (at,lead) in leads.iter().enumerate().filter(|(_,lead)|lead.tier_a) {
        if !led[at] {led[at]=true;lines.push((lead.text.clone(),lead.evidence.clone()));}
    }
    // The stories, best first, no family of event more than twice on the whole page. A story with a card is linked to it. Thefts nobody
    // answered are no headline, and an affair is told once however many of its spouses broke the vow.
    let mut families=HashMap::<String,usize>::new();
    let mut told_affairs=BTreeSet::<(i32,PlayerId)>::new();
    let mut unlinked=0usize;
    let mut ranked:Vec<(i64,usize)>=Vec::new();
    for (index,thread) in told.episodes.threads.iter().enumerate() {
        if !told_here(tab,thread.turning)||matches!(thread.shape,Shape::Death {..})||thefts_nobody_answered(tab,thread) {continue;}
        ranked.push((thread.score,index));
    }
    ranked.sort_by_key(|(worth,index)|(std::cmp::Reverse(*worth),*index));
    // The telling pack's family of the kind, or the kind itself.
    let family_of=|kind:a2_base::ids::ChronicleKindId|{let known=world.telling.family(kind);if known.is_empty() {content.chronicle_kinds[kind.index()].name.clone()} else {known.to_owned()}};
    // What an affair says when both spouses broke the vow with the same lover: the other's story is this one's, and is not told again.
    let affair_words=|thread:&Thread,key:(i32,PlayerId)|->Option<(String,EventId)> {
        let first=event(thread.turning).actors.first().copied()?;
        let other=ranked.iter().map(|(_,index)|&told.episodes.threads[*index]).find(|other|{
            let turning=event(other.turning);
            affair_of(content,turning)==Some(key)&&turning.actors.first().is_some_and(|who|*who!=first)
        })?;
        let second=event(other.turning).actors.first().copied()?;
        Some((fill(tab,"front-affair-both",&[("{first}",ptok(first)),("{second}",ptok(second)),("{lover}",ptok(key.1))]),other.turning))
    };
    for (_,index) in ranked.iter().copied() {
        if lines.len()>=HEADLINES {break;}
        let thread=&told.episodes.threads[index];
        let turning=event(thread.turning);
        if taken.contains(&thread.turning)||world.telling.stakes(turning.kind)<tuning::HEADLINE_STAKES||left_to_a_story(tab,thread)||matches!(told.rules.kinds[turning.kind.index()].role,Role::Aftermath) {continue;}
        let affair=affair_of(content,turning);
        if affair.is_some_and(|key|told_affairs.contains(&key)) {continue;}
        let count=families.entry(family_of(turning.kind)).or_default();
        if *count>=tuning::STORIES_A_FAMILY {continue;}
        let card=cards.iter().position(|one|one.index==index);
        if card.is_none()&&unlinked>=OTHERS_IN_THE_NEWS {continue;}
        let both=affair.and_then(|key|affair_words(thread,key));
        let words=both.as_ref().map_or_else(||turning_words(tab,thread),|(said,_)|said.clone());
        if lines.iter().any(|(text,_)|text.starts_with(&words)) {continue;}
        let text=match card {
            Some(at)=>fill(tab,"front-linked",&[("{sentence}",words),("{link}",htok(base+at,&made[at].title))]),
            None=>words,
        };
        *count+=1;
        if card.is_none() {unlinked+=1;}
        taken.insert(thread.turning);
        told_affairs.extend(affair);
        let mut evidence=vec![thread.turning];
        evidence.extend(both.map(|(_,other)|other));
        lines.push((text,evidence));
    }
    // The people: the next stories down, one for each person, told by the turn of each; the living are the cast and the dead are on the
    // Monument. The families of the stories above count here too.
    let mut people:Vec<(PlayerId,Vec<EventId>,String)>=Vec::new();
    for (_,index) in &ranked {
        if people.len()>=PEOPLE||unlinked+people.len()>=OTHERS_IN_THE_NEWS {break;}
        let thread=&told.episodes.threads[*index];
        let turning=event(thread.turning);
        let Some(who)=turning.actors.first().copied() else {continue;};
        if taken.contains(&thread.turning)||claimed.contains_key(&thread.turning)||world.telling.stakes(turning.kind)<tuning::HEADLINE_STAKES||left_to_a_story(tab,thread)||!world.players[who.index()].is_alive()||people.iter().any(|(known,..)|*known==who) {continue;}
        if matches!(told.rules.kinds[turning.kind.index()].role,Role::Aftermath|Role::Death) {continue;}
        let affair=affair_of(content,turning);
        if affair.is_some_and(|key|told_affairs.contains(&key)) {continue;}
        let both=affair.and_then(|key|affair_words(thread,key));
        let words=both.as_ref().map_or_else(||turning_words(tab,thread),|(said,_)|said.clone());
        if lines.iter().any(|(text,_)|text.starts_with(&words))||people.iter().any(|(_,_,known)|*known==words) {continue;}
        let count=families.entry(family_of(turning.kind)).or_default();
        if *count>=tuning::STORIES_A_FAMILY {continue;}
        *count+=1;
        told_affairs.extend(affair);
        let mut evidence=vec![thread.turning];
        evidence.extend(both.map(|(_,other)|other));
        people.push((who,evidence,words));
    }
    if lines.is_empty()&&people.is_empty() {return None;}
    if !lines.is_empty() {
        front.paragraphs.push(ChapterParagraph {text:fill(tab,"front-headlines",&[]),evidence:Vec::new(),claimless:true,label:None});
        for (text,evidence) in &lines {
            front.add(text.clone(),evidence.iter().copied().take(CHIPPED));
            for id in evidence {claimed.entry(*id).or_insert(usize::MAX);}
        }
    }
    if !people.is_empty() {
        front.paragraphs.push(ChapterParagraph {text:fill(tab,"front-people",&[]),evidence:Vec::new(),claimless:true,label:None});
        for (_,deeds,words) in people {
            front.add(words,deeds.iter().copied());
            for deed in deeds {claimed.entry(deed).or_insert(usize::MAX);}
        }
    }
    Some(front)
}

/// A gazette: for each of the last days of the stretch, what anyone in each town would have been talking about, but for what a
/// card or the front page has told.
pub(super) fn gazette(tab:&Tab,claimed:&Claimed)->Option<Chapter> {
    let saved=&tab.saved;let (world,content)=(&saved.world,&saved.content);
    let reckoning=&tab.told.reckoning;
    let end=world.chronicle.iter().rev().find(|event|tab.tells(event.time)).map(|event|event.time.day())?;
    let from=end.saturating_sub(GAZETTE_DAYS-1);
    let mut days=BTreeMap::<(u32,LocationId),Vec<(i64,EventId)>>::new();
    // Everyday kinds (a turning away, a consultation of a guild's stores) are not news; and the same thing
    // happening again to the same people is told where it first happened, not each day it goes on.
    let mut times=vec![0usize;content.chronicle_kinds.len()];
    for recorded in &world.chronicle {times[recorded.kind.index()]+=1;}
    let everyday=|kind:a2_base::ids::ChronicleKindId|times[kind.index()]>EVERYDAY_TIMES_A_PERSON*world.players.len()&&world.telling.stakes(kind)==0;
    // What can be news, newest first: what the rest of the pass leaves out for what it is, and not for having happened before.
    let may_be_news:Vec<usize>=world.chronicle.iter().enumerate().rev().take_while(|(_,recorded)|recorded.time.day()>=from)
        .filter(|(_,recorded)|tab.tells(recorded.time)&&content.locations[recorded.location.index()].kind==LocationKind::Town&&!everyday(recorded.kind)&&!NOT_NEWS.contains(&content.chronicle_kinds[recorded.kind.index()].name.as_str()))
        .map(|(at,_)|at).collect();
    // Whether the same thing happened to the same people before is asked of the kinds that can be news only, which are few of the chronicle.
    let mut asked=vec![false;content.chronicle_kinds.len()];
    let mut candidate=vec![false;world.chronicle.len()];
    for at in &may_be_news {asked[world.chronicle[*at].kind.index()]=true;candidate[*at]=true;}
    let mut told_before=HashSet::<(a2_base::ids::ChronicleKindId,Vec<PlayerId>)>::new();
    let mut repeats=vec![false;world.chronicle.len()];
    for (at,recorded) in world.chronicle.iter().enumerate().filter(|(_,recorded)|asked[recorded.kind.index()]) {
        let mut who=recorded.actors.clone();who.sort_unstable();
        let first=told_before.insert((recorded.kind,who));
        repeats[at]=candidate[at]&&!first;
    }
    for at in may_be_news {
        let recorded=&world.chronicle[at];
        if repeats[at] {continue;}
        let rule=&tab.told.rules.kinds[recorded.kind.index()];
        if rule.bookkeeping||matches!(rule.role,Role::Aftermath)||claimed.events.contains(&recorded.id) {continue;}
        let worth=reckoning.parts(at).total();
        if worth>0 {days.entry((recorded.time.day(),recorded.location)).or_default().push((worth,recorded.id));}
    }
    let mut chapter=Chapter::new(fill(tab,"gazette-title",&[]));
    // Of each day, only the towns with the most to tell.
    let mut best=HashMap::<u32,Vec<(i64,LocationId)>>::new();
    for ((day,town),things) in &days {best.entry(*day).or_default().push((things.iter().map(|(worth,_)|*worth).max().unwrap_or(0),*town));}
    for towns in best.values_mut() {towns.sort_by_key(|(worth,town)|(std::cmp::Reverse(*worth),*town));towns.truncate(TOWNS_A_DAY);}
    let days:BTreeMap<_,_>=days.into_iter().filter(|((day,town),_)|best[day].iter().any(|(_,kept)|kept==town)).collect();
    // The things each town's day tells, before they are worded.
    let mut rows:Vec<(u32,LocationId,Vec<EventId>)>=Vec::new();
    for ((day,town),mut things) in days {
        things.sort_by_key(|(worth,id)|(std::cmp::Reverse(*worth),*id));
        // One of each kind of thing in a town's day, so that it is not three of the same.
        // The same goes for a family of kinds: a gift given and the same gift welcomed are one thing.
        let mut kinds=Vec::new();things.retain(|(_,id)|{
            let kind=world.chronicle[id.index()].kind;
            let family=world.telling.family(kind);
            let key=if family.is_empty() {content.chronicle_kinds[kind.index()].name.clone()} else {family.to_owned()};
            if kinds.contains(&key) {false} else {kinds.push(key);true}
        });
        things.truncate(A_TOWNS_DAY);
        rows.push((day,town,things.into_iter().map(|(_,id)|id).collect()));
    }
    // What befell the same two people in a town on the day after is the same item: it is told after what came first, not as an
    // item of its own on another row. Only things done by a few people are of a pair: a company's muster or a roll of those who stayed
    // on shares two names with half the town.
    const A_PAIRS_PEOPLE:usize=3;
    let people_of=|id:EventId|{
        let recorded=&world.chronicle[id.index()];
        let mut people:Vec<PlayerId>=recorded.actors.clone();
        // A broken vow is also the spouse's.
        if let (Some((bond,_)),Some(unfaithful))=(affair_of(content,recorded),recorded.actors.first()) {
            if let Some(spouse)=usize::try_from(bond).ok().and_then(|bond|world.marriages.get(bond)).and_then(|marriage|marriage.other(*unfaithful)) {people.push(spouse);}
        }
        people.sort_unstable();people.dedup();people
    };
    let same_pair=|a:EventId,b:EventId|{
        let (a,b)=(people_of(a),people_of(b));
        a.len()<=A_PAIRS_PEOPLE&&b.len()<=A_PAIRS_PEOPLE&&a.iter().filter(|who|b.contains(who)).count()>=2
    };
    let mut next_day:Vec<Vec<EventId>>=vec![Vec::new();rows.len()];
    for at in 1..rows.len() {
        let (day,town)=(rows[at].0,rows[at].1);
        let mut kept=Vec::new();
        for id in std::mem::take(&mut rows[at].2) {
            let first=(0..at).rev().take_while(|before|rows[*before].0+1>=day).find(|before|{
                rows[*before].0+1==day&&rows[*before].1==town&&rows[*before].2.iter().any(|earlier|same_pair(*earlier,id))
            });
            match first {Some(before)=>next_day[before].push(id),None=>kept.push(id)}
        }
        rows[at].2=kept;
    }
    for ((day,town,things),next) in rows.into_iter().zip(next_day) {
        if things.is_empty() {continue;}
        // The paragraph is headed by its town, so no sentence of it says "in" or "at" that town again.
        let told=|id:&EventId|history::without_place(&said(saved,&world.chronicle[id.index()]),&ltok(town));
        let mut sentences:Vec<String>=things.iter().map(told).collect();
        sentences.extend(next.iter().map(|id|fill(tab,"gazette-next-day",&[("{sentence}",told(id))])));
        chapter.add(fill(tab,"gazette-day",&[("{day}",day.to_string()),("{town}",ltok(town)),("{sentences}",sentences.join(" "))]),things.iter().chain(&next).copied());
    }
    (!chapter.paragraphs.is_empty()).then_some(chapter)
}

/// One event in the chronicle's words with its people and place as links.
pub(super) fn said_event(tab:&Tab,event:&a2_sim::state::ChronicleEvent)->String {said(&tab.saved,event)}

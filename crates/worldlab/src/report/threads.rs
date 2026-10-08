//! The history told as threads: the most notable connected stories of a stretch, each told
//! through time with its cast; a front page of the ten things most told and the people they
//! were about; what else was said in the meantime; and a gazette of the last days of the stretch.
use hashbrown::HashMap;
use a2_analysis::{history,notability::Reckoning,threads};
use a2_base::ids::{EventId,LocationId,PlayerId};
use a2_content::LocationKind;
use a2_sim::state::ChronicleEvent;
use super::{ltok,names,ptok,Chapter,Tab};

/// How many threads a floor is told through, how many headlines the front page has and how many people it names.
pub(super) const THREADS:usize=8;
const HEADLINES:usize=10;
const PEOPLE:usize=12;
/// How many single events are told beyond the threads, and how many stories of the story program a thread takes in.
const MEANWHILE:usize=12;
const STORIES_A_THREAD:usize=3;
/// How many days from the end of the stretch the gazette tells, and how many things a town's day is.
const GAZETTE_DAYS:u32=7;
const A_TOWNS_DAY:usize=3;

/// One telling-pack template with its tokens put in.
fn fill(tab:&Tab,name:&str,values:&[(&str,String)])->String {
    let mut text=tab.saved.world.telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text.clone();
    for (token,value) in values {text=text.replace(token,value);}
    text
}

/// An event in the chronicle's words, its people and place put as tokens a page turns into links.
fn said(tab:&Tab,event:&ChronicleEvent)->String {
    let saved=&tab.saved;let (world,content)=(&saved.world,&saved.content);
    // A thread tells each thing in its first sentence; the chronicle's second sentence is a refrain.
    let full=history::sentence(world,event,&[]);
    let mut text=full.split_once(". ").map_or(full.clone(),|(first,_)|format!("{first}."));
    let mut named:Vec<(String,String)>=event.actors.iter().map(|id|(history::player_name(world,content,*id).to_owned(),ptok(*id))).collect();
    named.push((content.locations[event.location.index()].name.clone(),ltok(event.location)));
    named.sort_by_key(|(name,_)|std::cmp::Reverse(name.len()));named.dedup_by(|a,b|a.0==b.0);
    for (name,token) in named {if !name.is_empty() {text=text.replace(&name,&token);}}
    text
}

fn staged(tab:&Tab,event:&ChronicleEvent)->String {
    fill(tab,"thread-stage",&[("{day}",event.time.day().to_string()),("{sentence}",said(tab,event))])
}

/// A story of the story program, with the events it rests on.
pub(super) struct Story {pub(super) text:String,pub(super) evidence:Vec<EventId>}

pub(super) fn chapters(tab:&Tab,reckoning:&Reckoning,stories:Vec<Story>)->Vec<Chapter> {
    let saved=&tab.saved;let (world,content)=(&saved.world,&saved.content);
    let found=threads::threads(world,content,reckoning,|time|tab.tells(time),THREADS);
    let event=|id:EventId|&world.chronicle[id.index()];
    let score=|id:EventId|reckoning.parts(id.index()).total();
    let mut taken=vec![false;stories.len()];
    let mut out=Vec::new();
    // The front page: the ten most notable things, then the people they were about.
    let mut front=Chapter::new(fill(tab,"front-title",&[]));
    let mut headlines:Vec<EventId>=found.threads.iter().map(|thread|thread.lead).chain(found.loose.iter().copied()).collect();
    headlines.sort_by_key(|id|(std::cmp::Reverse(score(*id)),*id));
    // No kind of event is more than two of the ten: a front page of ten deaths is not ten stories.
    let mut seen=HashMap::<a2_base::ids::ChronicleKindId,usize>::new();
    headlines.retain(|id|{let count=seen.entry(event(*id).kind).or_default();*count+=1;*count<=2});
    headlines.truncate(HEADLINES);
    if !headlines.is_empty() {
        front.add(fill(tab,"front-headlines",&[]),headlines.iter().copied());
        for id in &headlines {front.add(staged(tab,event(*id)),[*id]);}
        // The people: whoever appears first in the most notable events, with the deed that sets them apart.
        let mut weight=HashMap::<PlayerId,(i64,EventId)>::new();
        for thread in &found.threads {for id in &thread.events {if let Some(who)=event(*id).actors.first() {let held=weight.entry(*who).or_insert((0,*id));if score(*id)>held.0 {*held=(score(*id),*id);}}}}
        for id in &found.loose {if let Some(who)=event(*id).actors.first() {let held=weight.entry(*who).or_insert((0,*id));if score(*id)>held.0 {*held=(score(*id),*id);}}}
        let mut people:Vec<(PlayerId,(i64,EventId))>=weight.into_iter().collect();
        // The living are the cast; the dead are on the Monument. No kind of deed names more than two of them.
        people.retain(|(who,_)|world.players[who.index()].is_alive());
        people.sort_by_key(|(who,(total,_))|(std::cmp::Reverse(*total),*who));
        let mut kinds=HashMap::<a2_base::ids::ChronicleKindId,usize>::new();
        people.retain(|(_,(_,deed))|{let count=kinds.entry(event(*deed).kind).or_default();*count+=1;*count<=2});
        people.truncate(PEOPLE);
        front.add(fill(tab,"front-people",&[]),people.iter().map(|(_,(_,deed))|*deed));
        for (who,(_,deed)) in people {front.add(fill(tab,"front-person",&[("{who}",ptok(who)),("{sentence}",said(tab,event(deed)))]),[deed]);}
        out.push(front);
    }
    for thread in &found.threads {
        let lead=event(thread.lead);
        let kind=&content.chronicle_kinds[lead.kind.index()].name;
        let title_name=format!("thread-title-{kind}");
        let title_name=if saved.world.telling.template(&title_name).is_some() {title_name} else {"thread-title-other".to_owned()};
        let who=history::player_name(world,content,thread.cast[0]).to_owned();
        let mut chapter=Chapter::new(fill(tab,&title_name,&[("{who}",who)]));
        let (first,last)=(event(thread.events[0]).time.day(),event(*thread.events.last().expect("a thread has events")).time.day());
        chapter.add(fill(tab,"thread-open",&[("{first}",first.to_string()),("{last}",last.to_string()),("{cast}",names(saved,&thread.cast))]),thread.events.iter().copied().take(threads::STAGES));
        // The stages: its most notable events in the order they happened, with the stories of the story program that rest on it.
        let mut ranked:Vec<EventId>=thread.events.clone();ranked.sort_by_key(|id|(std::cmp::Reverse(score(*id)),*id));ranked.truncate(threads::STAGES);
        // The same thing said again and again is said once, with how often.
        let mut once:Vec<(String,Vec<EventId>)>=Vec::new();
        for id in &ranked {
            let sentence=said(tab,event(*id));
            match once.iter_mut().find(|(known,_)|*known==sentence) {Some((_,ids))=>ids.push(*id),None=>once.push((sentence,vec![*id]))}
        }
        let mut items:Vec<(a2_base::SimTime,EventId,String,Vec<EventId>)>=once.into_iter().map(|(sentence,mut ids)|{
            ids.sort_unstable();
            let first=event(ids[0]);
            let mut text=fill(tab,"thread-stage",&[("{day}",first.time.day().to_string()),("{sentence}",sentence)]);
            if ids.len()>1 {text=fill(tab,"thread-repeat",&[("{text}",text.clone()),("{times}",history::times_word(world,ids.len()))]);}
            (first.time,ids[0],text,ids)
        }).collect();
        let mut attached=0;
        for (at,story) in stories.iter().enumerate() {
            if taken[at]||attached>=STORIES_A_THREAD||!story.evidence.iter().any(|id|thread.events.contains(id)) {continue;}
            taken[at]=true;attached+=1;
            let time=story.evidence.iter().map(|id|event(*id).time).min().expect("a story rests on events");
            items.push((time,story.evidence[0],story.text.clone(),story.evidence.clone()));
        }
        items.sort_by_key(|(time,id,_,_)|(*time,*id));
        for (_,_,text,evidence) in items {chapter.add(text,evidence);}
        chapter.add(fill(tab,"thread-close",&[("{day}",last.to_string())]),thread.events.last().copied());
        out.push(chapter);
    }
    // Meanwhile: single notable events no thread holds, and stories none of them took in.
    let mut meanwhile=Chapter::new(fill(tab,"meanwhile-title",&[]));
    let mut room=MEANWHILE;
    for (at,story) in stories.iter().enumerate() {if !taken[at]&&room>0 {meanwhile.add(story.text.clone(),story.evidence.clone());room-=1;}}
    let mut singles:Vec<EventId>=found.loose.iter().copied().filter(|id|!headlines.contains(id)).take(room).collect();
    singles.sort_unstable();
    for id in singles {meanwhile.add(staged(tab,event(id)),[id]);}
    if !meanwhile.paragraphs.is_empty() {out.push(meanwhile);}
    out
}

/// A gazette: for each of the last days of the stretch, what anyone in each town would have been talking about.
pub(super) fn gazette(tab:&Tab,reckoning:&Reckoning)->Option<Chapter> {
    let saved=&tab.saved;let (world,content)=(&saved.world,&saved.content);
    let end=world.chronicle.iter().rev().find(|event|tab.tells(event.time)).map(|event|event.time.day())?;
    let from=end.saturating_sub(GAZETTE_DAYS-1);
    let mut days=std::collections::BTreeMap::<(u32,LocationId),Vec<(i64,EventId)>>::new();
    for (at,recorded) in world.chronicle.iter().enumerate().rev().take_while(|(_,recorded)|recorded.time.day()>=from) {
        if !tab.tells(recorded.time)||content.locations[recorded.location.index()].kind!=LocationKind::Town {continue;}
        let worth=reckoning.parts(at).total();
        if worth>0 {days.entry((recorded.time.day(),recorded.location)).or_default().push((worth,recorded.id));}
    }
    let mut chapter=Chapter::new(fill(tab,"gazette-title",&[]));
    for ((day,town),mut things) in days {
        things.sort_by_key(|(worth,id)|(std::cmp::Reverse(*worth),*id));
        // One of each kind of thing in a town's day, so that it is not three of the same.
        let mut kinds=Vec::new();things.retain(|(_,id)|{let kind=world.chronicle[id.index()].kind;if kinds.contains(&kind) {false} else {kinds.push(kind);true}});
        things.truncate(A_TOWNS_DAY);
        let sentences:Vec<String>=things.iter().map(|(_,id)|said(tab,&world.chronicle[id.index()])).collect();
        chapter.add(fill(tab,"gazette-day",&[("{day}",day.to_string()),("{town}",ltok(town)),("{sentences}",sentences.join(" "))]),things.iter().map(|(_,id)|*id));
    }
    (!chapter.paragraphs.is_empty()).then_some(chapter)
}

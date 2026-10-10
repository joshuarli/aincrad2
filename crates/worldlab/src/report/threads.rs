//! The history told as threads: the most notable connected stories of a stretch, each told
//! through time with its cast; a front page of the ten things most told and the people they
//! were about; what else was said in the meantime; and a gazette of the last days of the stretch.
use hashbrown::{HashMap,HashSet};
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
/// How many of the latest falls of a floor's lord lead the front page.
const FALLS_ON_THE_FRONT:usize=2;
const STORIES_A_THREAD:usize=3;
/// How many days from the end of the stretch the gazette tells, and how many things a town's day is.
const GAZETTE_DAYS:u32=7;
const A_TOWNS_DAY:usize=2;
/// How many towns a day of the gazette tells of: those with the most worth telling.
const TOWNS_A_DAY:usize=3;
/// Kinds of event that are bookkeeping about a person and never news.
const NOT_NEWS:[&str;2]=["trait-drift","misinformed"];
/// A kind that has happened more than this many times for every person is everyday, and no news.
const EVERYDAY_TIMES_A_PERSON:usize=2;

/// One telling-pack template with its tokens put in.
fn say(telling:&a2_content::telling::TellingPack,name:&str,values:&[(&str,String)])->String {
    let mut text=telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text.clone();
    for (token,value) in values {text=text.replace(token,value);}
    text
}
fn fill(tab:&Tab,name:&str,values:&[(&str,String)])->String {say(&tab.saved.world.telling,name,values)}

/// An event in the chronicle's words, its people and place put as tokens a page turns into links.
fn said(tab:&Tab,event:&ChronicleEvent)->String {
    let saved=&tab.saved;let (world,content)=(&saved.world,&saved.content);
    // The whole of what the chronicle says: it is never cut at a full stop, since what follows may be what a quoted person
    // goes on to say, or the point of the thing.
    let mut text=history::sentence(world,event,&[]);
    let mut named:Vec<(String,String)>=event.actors.iter().map(|id|(history::player_name(world,content,*id).to_owned(),ptok(*id))).collect();
    named.push((content.locations[event.location.index()].name.clone(),ltok(event.location)));
    named.sort_by_key(|(name,_)|std::cmp::Reverse(name.len()));named.dedup_by(|a,b|a.0==b.0);
    for (name,token) in named {if !name.is_empty() {text=text.replace(&name,&token);}}
    text
}

/// The first sentence of some text: up to the first full stop, question mark or exclamation mark that ends a sentence outside
/// quotation marks, with the closing quotation mark that follows it. Text with no such end is one sentence.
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

fn staged(tab:&Tab,event:&ChronicleEvent)->String {
    fill(tab,"thread-stage",&[("{day}",event.time.day().to_string()),("{sentence}",said(tab,event))])
}

/// The people an event is about in one of its roles: the role's own place among the event's actors, and for a group every place from there on.
fn in_role(content:&a2_content::Content,event:&ChronicleEvent,role:&str)->Vec<PlayerId> {
    let schema=&content.chronicle_kinds[event.kind.index()].schema;
    let Some(at)=schema.roles.iter().position(|known|known.name==role) else {return Vec::new();};
    match schema.roles[at].value_type {
        a2_content::ChronicleValueType::Group{..}=>event.actors.get(at..).unwrap_or_default().to_vec(),
        _=>event.actors.get(at).copied().into_iter().collect(),
    }
}

/// The roles a title template names, in the order it names them.
fn title_roles(text:&str)->Vec<&str> {
    text.split('{').skip(1).filter_map(|rest|rest.split_once('}').map(|(role,_)|role)).collect()
}

/// A chapter's title. It is about whoever its lead event is about, in the roles the kind's title template names; a
/// thread that holds several of that kind (two who died on one march) names them all. Which tab a chapter is on
/// never changes it, since it rests on the lead event alone and not on who is named most.
fn title(tab:&Tab,thread:&threads::Thread)->String {
    let saved=&tab.saved;let (world,content)=(&saved.world,&saved.content);
    let lead=&world.chronicle[thread.lead.index()];
    let title_name=format!("thread-title-{}",content.chronicle_kinds[lead.kind.index()].name);
    let named=|ids:&[PlayerId]|ids.iter().map(|id|history::player_name(world,content,*id).to_owned()).collect::<Vec<_>>();
    // A kind without a title of its own is told of the first person its event names.
    let Some(own)=world.telling.template(&title_name) else {
        return fill(tab,"thread-title-other",&[("{who}",named(&[lead.actors.first().copied().unwrap_or(thread.cast[0])]).remove(0))]);
    };
    let roles=title_roles(&own.text);
    let several=format!("{title_name}-many");
    let mut name=title_name;
    let mut values:Vec<(String,String)>=Vec::new();
    for role in &roles {
        let mut people=in_role(content,lead,role);
        // Where the title is of one role and the pack has a title for several, every one of that kind's people in the thread is named.
        if roles.len()==1&&world.telling.template(&several).is_some() {
            for id in &thread.events {
                let event=&world.chronicle[id.index()];
                if event.kind==lead.kind {for who in in_role(content,event,role) {if !people.contains(&who) {people.push(who);}}}
            }
            if people.len()>1 {name=several.clone();}
        }
        values.push((format!("{{{role}}}"),if people.is_empty() {"nobody".to_owned()} else {roster(&world.telling,people.len(),|at|named(&people[at..=at]).remove(0))}));
    }
    let values:Vec<(&str,String)>=values.iter().map(|(token,said)|(token.as_str(),said.clone())).collect();
    fill(tab,&name,&values)
}

/// Chapters that would be listed under one title are told apart: first by the place their story is set in, then, where that
/// is the same too, by the day it began. A title that is its chapter's alone is left as it is.
pub(super) fn tell_apart(tab:&Tab,chapters:&mut [Chapter]) {
    let content=&tab.saved.content;
    for (name,suffix) in [("chapter-title-at",true),("chapter-title-from",false)] {
        let titles:Vec<String>=chapters.iter().map(|chapter|chapter.title.clone()).collect();
        for chapter in chapters.iter_mut() {
            let Some((place,day))=chapter.set else {continue};
            if titles.iter().filter(|title|**title==chapter.title).count()<2 {continue;}
            let values=if suffix {("{place}",content.locations[place.index()].name.clone())} else {("{day}",day.to_string())};
            chapter.title=fill(tab,name,&[("{title}",chapter.title.clone()),values]);
        }
    }
}

/// How many names a roster shows before it says how many more there are.
const ROSTER_SHOWN:usize=3;

/// A list of names in a sentence: all of them up to three, and for more the first three and how many others there are.
/// Whoever calls it has already taken out a name that appears twice. `name` says the one at a place of the roster, and is asked only for those that are shown.
pub(super) fn roster(telling:&a2_content::telling::TellingPack,count:usize,name:impl Fn(usize)->String)->String {
    let items:Vec<String>=(0..count.min(ROSTER_SHOWN)).map(name).collect();
    if count<=ROSTER_SHOWN {
        return match items.as_slice() {[]=>String::new(),[one]=>one.clone(),_=>format!("{} and {}",items[..items.len()-1].join(", "),items[items.len()-1])};
    }
    let more=count-ROSTER_SHOWN;
    let others=if more==1 {say(telling,"roster-one-other",&[])} else {say(telling,"roster-others",&[("{count}",a2_base::prose::number_word(more))])};
    say(telling,"roster-more",&[("{shown}",items.join(", ")),("{others}",others)])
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
    // The fall of a floor's lord is the biggest news a world has: the latest of them lead the page.
    let mut falls:Vec<EventId>=world.chronicle.iter().filter(|recorded|tab.tells(recorded.time)&&content.chronicle_kinds[recorded.kind.index()].name=="boss-cleared").map(|recorded|recorded.id).collect();
    let pinned=falls.split_off(falls.len().saturating_sub(FALLS_ON_THE_FRONT));
    headlines.retain(|id|!pinned.contains(id));
    headlines.splice(0..0,pinned);
    // No family of event is more than two of the ten (a kind of no family counts as its own): a front page of
    // ten rescues is not ten stories.
    let mut seen=HashMap::<String,usize>::new();
    headlines.retain(|id|{
        let kind=event(*id).kind;
        let family=world.telling.family(kind);
        let count=seen.entry(if family.is_empty() {content.chronicle_kinds[kind.index()].name.clone()} else {family.to_owned()}).or_default();
        *count+=1;*count<=2
    });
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
    let mut lead_places=HashSet::<LocationId>::new();
    for thread in &found.threads {
        let lead=event(thread.lead);
        let mut chapter=Chapter::new(title(tab,thread));
        let (first,last)=(event(thread.events[0]).time.day(),event(*thread.events.last().expect("a thread has events")).time.day());
        chapter.set=Some((lead.location,first));
        let place=match a2_analysis::floors::of_location(content,lead.location).map(|floor|floor.number) {
            Some(floor)=>fill(tab,"thread-where",&[("{place}",ltok(lead.location)),("{floor}",floor.to_string())]),
            None=>fill(tab,"thread-where-bare",&[("{place}",ltok(lead.location))]),
        };
        chapter.add(fill(tab,"thread-open",&[("{first}",first.to_string()),("{last}",last.to_string()),("{where}",place),("{cast}",names(saved,&thread.cast))]),thread.events.iter().copied().take(threads::STAGES));
        // What the place is like, the first time a thread is set in it.
        if lead_places.insert(lead.location) {
            if let Some((_,says))=saved.codex.lore.places.iter().find(|(known,_)|*known==lead.location) {
                chapter.add(fill(tab,"thread-place",&[("{says}",first_sentence(says).to_owned())]),[thread.lead]);
            }
        }
        // The same thing said again and again is said once, with how often: every event of the thread is counted
        // before the stages are chosen, so that how often does not depend on how many of them made the cut.
        let mut once:Vec<(String,Vec<EventId>)>=Vec::new();
        for id in &thread.events {
            let sentence=said(tab,event(*id));
            match once.iter_mut().find(|(known,_)|*known==sentence) {Some((_,ids))=>ids.push(*id),None=>once.push((sentence,vec![*id]))}
        }
        // The stages: its most notable things in the order they happened, with the stories of the story program that rest on it.
        let best=|ids:&[EventId]|ids.iter().map(|id|score(*id)).max().unwrap_or(0);
        once.sort_by_key(|(_,ids)|(std::cmp::Reverse(best(ids)),ids[0]));once.truncate(threads::STAGES);
        let mut items:Vec<(a2_base::SimTime,EventId,String,Vec<EventId>)>=once.into_iter().map(|(sentence,mut ids)|{
            ids.sort_unstable();
            let first=event(ids[0]);
            // What put something at risk is told at the hour it happened.
            let timed=world.telling.stakes(first.kind)>0;
            let mut text=if timed {fill(tab,"thread-stage-timed",&[("{day}",first.time.day().to_string()),("{when}",hour_words(first.time).to_owned()),("{sentence}",sentence)])} else {fill(tab,"thread-stage",&[("{day}",first.time.day().to_string()),("{sentence}",sentence)])};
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
    // Everyday kinds (a turning away, a consultation of a guild's stores) are not news; and the same thing
    // happening again to the same people is told where it first happened, not each day it goes on.
    let mut times=vec![0usize;content.chronicle_kinds.len()];
    for recorded in &world.chronicle {times[recorded.kind.index()]+=1;}
    let everyday=|kind:a2_base::ids::ChronicleKindId|times[kind.index()]>EVERYDAY_TIMES_A_PERSON*world.players.len()&&world.telling.stakes(kind)==0;
    let mut told_before=HashSet::<(a2_base::ids::ChronicleKindId,Vec<PlayerId>)>::new();
    let mut repeats=vec![false;world.chronicle.len()];
    for (at,recorded) in world.chronicle.iter().enumerate() {
        let mut who=recorded.actors.clone();who.sort_unstable();
        repeats[at]=!told_before.insert((recorded.kind,who));
    }
    for (at,recorded) in world.chronicle.iter().enumerate().rev().take_while(|(_,recorded)|recorded.time.day()>=from) {
        if !tab.tells(recorded.time)||content.locations[recorded.location.index()].kind!=LocationKind::Town||repeats[at]||everyday(recorded.kind)||NOT_NEWS.contains(&content.chronicle_kinds[recorded.kind.index()].name.as_str()) {continue;}
        let worth=reckoning.parts(at).total();
        if worth>0 {days.entry((recorded.time.day(),recorded.location)).or_default().push((worth,recorded.id));}
    }
    let mut chapter=Chapter::new(fill(tab,"gazette-title",&[]));
    // Of each day, only the towns with the most to tell.
    let mut best=HashMap::<u32,Vec<(i64,LocationId)>>::new();
    for ((day,town),things) in &days {best.entry(*day).or_default().push((things.iter().map(|(worth,_)|*worth).max().unwrap_or(0),*town));}
    for towns in best.values_mut() {towns.sort_by_key(|(worth,town)|(std::cmp::Reverse(*worth),*town));towns.truncate(TOWNS_A_DAY);}
    let days:std::collections::BTreeMap<_,_>=days.into_iter().filter(|((day,town),_)|best[day].iter().any(|(_,kept)|kept==town)).collect();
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
        // The paragraph is headed by its town, so no sentence of it says "in" or "at" that town again.
        let sentences:Vec<String>=things.iter().map(|(_,id)|said(tab,&world.chronicle[id.index()]).replace(&format!(" in {}",ltok(town)),"").replace(&format!(" at {}",ltok(town)),"").replace(",,",",").replace(" ,",",")).collect();
        chapter.add(fill(tab,"gazette-day",&[("{day}",day.to_string()),("{town}",ltok(town)),("{sentences}",sentences.join(" "))]),things.iter().map(|(_,id)|*id));
    }
    (!chapter.paragraphs.is_empty()).then_some(chapter)
}

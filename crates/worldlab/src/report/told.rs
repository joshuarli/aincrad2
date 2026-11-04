//! What the whole run holds of its stories, grouped once from the final world: the one reckoning, the scenes and threads, the
//! deaths and how each is told. Every tab slices this by its stretch, so a story is scored, shaped, titled and counted the same
//! on all of them.
use std::collections::BTreeMap;
use std::fmt::Write;
use a2_analysis::episodes::{self,Death,Episodes,Rules,Shape,StoryHit,Thread,EDGE_NAMES};
use a2_analysis::{history,notability::Reckoning};
use a2_base::ids::PlayerId;
use a2_sim::state::ChronicleEvent;
use crate::storage::SavedRun;
use super::deaths::{self,DeathCard};
use super::{btok,ktok,ltok,ptok};

pub(in crate::report) struct Told {
    pub(in crate::report) reckoning:std::sync::Arc<Reckoning>,
    pub(in crate::report) rules:Rules,
    pub(in crate::report) episodes:Episodes,
    /// Every death of the run, in the order they came.
    pub(in crate::report) deaths:Vec<Death>,
    /// Every boss that fell, in the order they did, as the fight records how.
    pub(in crate::report) falls:Vec<episodes::Fall>,
    /// How each death is told, by who died: the same words on every surface and every tab.
    pub(in crate::report) cards:BTreeMap<PlayerId,DeathCard>,
    /// The title of each thread worth a chapter, by the thread's place among the run's; empty for one that is not. No two are alike.
    pub(in crate::report) titles:Vec<String>,
    /// The recognised stories an episode could absorb, in the order the episodes were given them, with the lines the story program
    /// says of each, said from the final world so that every tab says them alike.
    pub(in crate::report) hits:Vec<Hit>,
}

/// A recognised story: what it rests on and what is said of it.
pub(in crate::report) struct Hit {pub(in crate::report) evidence:Vec<a2_base::ids::EventId>,pub(in crate::report) text:String}

impl Told {
    pub(in crate::report) fn new(saved:&SavedRun)->Self {
        let (world,content)=(&saved.world,&saved.content);
        let reckoning=std::sync::Arc::clone(&a2_analysis::frozen::memo(world,||std::sync::Arc::new(Reckoning::new(world,content))));
        let matches:Vec<a2_story::StoryMatch>=saved.recognised.matches.iter().filter(|matched|!matched.repeat).cloned().collect();
        let hits:Vec<StoryHit>=matches.iter().map(|matched|StoryHit {evidence:&matched.evidence}).collect();
        let teller=a2_analysis::stories::Teller {program:&saved.story_program,world,content};
        let texts:Vec<Hit>=matches.iter().map(|matched|Hit {
            evidence:matched.evidence.clone(),
            text:saved.story_program.history(matched.pattern).iter().map(|line|super::tokens(&teller.say(matched,&line.pieces,&[]))).collect::<Vec<_>>().join(" "),
        }).collect();
        let rules=episodes::rules_of(world,content,&reckoning,&hits);
        let (events,quiet)=episodes::events_of(world,&reckoning,&rules);
        let episodes=episodes::build(&events,&quiet,&hits,&rules);
        let deaths=episodes::deaths_of(world,content);
        let falls=episodes::falls_of(world,content);
        let cards=deaths.iter().map(|death|(death.dead,deaths::card(saved,death))).collect();
        let titles=titles(saved,&episodes);
        Self {reckoning,rules,episodes,deaths,falls,cards,titles,hits:texts}
    }
}

/// One telling-pack template with its tokens put in.
pub(in crate::report) fn say(telling:&a2_content::telling::TellingPack,name:&str,values:&[(&str,String)])->String {
    let text=telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text.clone();
    fill(text,values)
}
/// `text` with each token put where it stands. A template cannot know the sound of the word filled in after
/// its "a", so the article takes the sound of the word that follows it.
pub(in crate::report) fn fill(mut text:String,values:&[(&str,String)])->String {
    for (token,value) in values {
        let (mut out,mut rest)=(String::new(),text.as_str());
        while let Some(at)=rest.find(token) {
            out.push_str(&a2_base::prose::agree_trailing(&rest[..at],&super::works::spoken(value)));
            out.push_str(value);rest=&rest[at+token.len()..];
        }
        out.push_str(rest);text=out;
    }
    text
}

/// A counting template with its tokens put in: its `many` wording unless the count is one, and `{count}` the figure with its digits grouped.
pub(in crate::report) fn say_counted(telling:&a2_content::telling::TellingPack,name:&str,count:u64,values:&[(&str,String)])->String {
    let template=telling.template(name).unwrap_or_else(||panic!("missing template {name}"));
    let mut text=if count==1 {&template.text} else {template.many.as_ref().unwrap_or(&template.text)}.replace("{count}",&super::grouped(count));
    for (token,value) in values {text=text.replace(token,value);}
    text
}

/// An event in the chronicle's words, its people and place put as tokens a page turns into links. Nothing is guessed in the
/// sentence: a cause the record does not hold is not put into it.
pub(in crate::report) fn said(saved:&SavedRun,event:&ChronicleEvent)->String {
    let (world,content)=(&saved.world,&saved.content);
    // The clear of a boss names everyone who went in; who struck the last blow, who fell and who ran is what the fight records.
    if let Some(fall)=episodes::fall_at(world,content,event.id.index()) {return fall_said(saved,&fall);}
    // The whole of what the chronicle says: it is never cut at a full stop, since what follows may be what a quoted person
    // goes on to say, or the point of the thing.
    let mut text=history::recorded_sentence(world,event,&[]);
    let mut named:Vec<(String,String)>=event.actors.iter().map(|id|(history::player_name(world,content,*id).to_owned(),ptok(*id))).collect();
    named.push((content.locations[event.location.index()].name.clone(),ltok(event.location)));
    named.sort_by_key(|(name,_)|std::cmp::Reverse(name.len()));named.dedup_by(|a,b|a.0==b.0);
    for (name,token) in named {if !name.is_empty() {text=text.replace(&name,&token);}}
    text
}

/// How often something happened, said exactly: "once", "twice", "5 times".
pub(in crate::report) fn exactly(telling:&a2_content::telling::TellingPack,count:usize)->String {
    match count {1=>say(telling,"times-once",&[]),2=>say(telling,"times-twice",&[]),_=>say(telling,"times-many",&[("{n}",a2_base::prose::number_word(count))])}
}

/// A lord changing its fighting form, told once for however many phases it showed: who was caught out and whether they knew. The events
/// are the surprises of one fight, in order; one lone raider is not "among them".
pub(in crate::report) fn surprise_said(saved:&SavedRun,events:&[&ChronicleEvent])->String {
    let (world,content)=(&saved.world,&saved.content);
    let telling=&world.telling;
    let mut raiders:Vec<PlayerId>=events.iter().flat_map(|event|event.actors.iter().copied()).collect();
    raiders.sort_unstable();raiders.dedup();
    let boss=content.bosses.iter().find(|boss|boss.location==events[0].location).map_or_else(||say(telling,"surprise-the-lord",&[]),|boss|btok(boss.id));
    let people=roster(telling,raiders.len(),|at|ptok(raiders[at]));
    // A confidence of nothing is no confidence: the plan was a fact to learn, and nobody had.
    let wrong=events.iter().any(|event|event.second.is_some_and(|confidence|confidence!=0));
    let unplanned=events.iter().all(|event|event.fact.is_none());
    let name=match (events.len()==1,wrong,unplanned) {
        (true,true,_)=>"surprise-wrong-one",(false,true,_)=>"surprise-wrong-many",
        (true,false,true)=>"surprise-bare-one",(false,false,true)=>"surprise-bare-many",
        (true,false,false)=>"surprise-unknown-one",(false,false,false)=>"surprise-unknown-many",
    };
    say(telling,name,&[("{raiders}",people),("{boss}",boss),("{phase}",events[0].value.to_string()),("{times}",exactly(telling,events.len()))])
}

/// How a boss fell, told from the fight: who struck the last blow, then who fell in the room, who ran and who stood to the end.
pub(in crate::report) fn fall_said(saved:&SavedRun,fall:&episodes::Fall)->String {
    let (world,content)=(&saved.world,&saved.content);
    let telling=&world.telling;
    let people=|who:&[PlayerId]|roster(telling,who.len(),|at|ptok(who[at]));
    let (boss,place)=(btok(fall.boss),ltok(fall.place));
    let opening=match (fall.struck.map(|(striker,_)|striker),fall.company.len()) {
        (_,1) if fall.reward.is_some()=>say(telling,"fall-alone-took",&[("{who}",ptok(fall.leader)),("{boss}",boss),("{loc}",place),("{piece}",fall.reward.map_or_else(String::new,|piece|ktok(piece,&content.items[piece.index()].name)))]),
        (_,1)=>say(telling,"fall-alone",&[("{who}",ptok(fall.leader)),("{boss}",boss),("{loc}",place)]),
        (Some(striker),_) if striker==fall.leader=>say(telling,"fall-led-struck",&[("{leader}",ptok(fall.leader)),("{boss}",boss),("{loc}",place)]),
        (Some(striker),_)=>say(telling,"fall-struck",&[("{striker}",ptok(striker)),("{leader}",ptok(fall.leader)),("{boss}",boss),("{loc}",place)]),
        (None,_)=>say(telling,"fall-led",&[("{leader}",ptok(fall.leader)),("{boss}",boss),("{loc}",place)]),
    };
    let fell:Vec<PlayerId>=fall.fell.iter().map(|(who,_)|*who).collect();
    let mut after=Vec::new();
    // The opening has named whoever led, and leading and not falling or running is standing to the end: only the others are told.
    let stood:Vec<PlayerId>=fall.stood.iter().copied().filter(|who|*who!=fall.leader).collect();
    if !stood.is_empty() {after.push(say(telling,"fall-stood",&[("{names}",people(&stood))]));}
    if !fell.is_empty() {
        let widow=if let [only]=fell.as_slice() {episodes::widow_of(world,content,*only)} else {None};
        after.push(match widow {
            Some(spouse)=>say(telling,"fall-fell-wed",&[("{names}",people(&fell)),("{spouse}",ptok(spouse.who)),("{day}",spouse.married.day().to_string())]),
            None=>say(telling,"fall-fell",&[("{names}",people(&fell))]),
        });
    }
    if !fall.ran.is_empty() {after.push(say(telling,"fall-ran",&[("{names}",people(&fall.ran))]));}
    if let (Some((striker,_)),Some(piece),true)=(fall.struck,fall.reward,fall.company.len()>1) {after.push(say(telling,"fall-took",&[("{striker}",ptok(striker)),("{piece}",ktok(piece,&content.items[piece.index()].name))]));}
    let mut text=opening;
    if !after.is_empty() {text.push(' ');text.push_str(&say(telling,"fall-after",&[("{parts}",after.join("; "))]));}
    // Nobody was lost is news of a company; for one person alone it only says again that they came out.
    if fell.is_empty()&&fall.company.len()>1 {text.push(' ');text.push_str(&say(telling,"front-banner-free",&[]));}
    text
}

/// A time of day as a clock reads it: "06:54".
pub(in crate::report) fn clock(time:a2_base::SimTime)->String {let minute=time.minute_of_day();format!("{:02}:{:02}",minute/60,minute%60)}

/// How many names a roster shows before it says how many more there are.
pub(in crate::report) const ROSTER_SHOWN:usize=a2_base::calibration::storytelling::ROSTER_SHOWN;

/// A list of names in a sentence: all of them up to three, and for more the first three and how many others there are.
/// Whoever calls it has already taken out a name that appears twice. `name` says the one at a place of the roster, and is asked only for those that are shown.
pub(in crate::report) fn roster(telling:&a2_content::telling::TellingPack,count:usize,name:impl Fn(usize)->String)->String {
    let items:Vec<String>=(0..count.min(ROSTER_SHOWN)).map(name).collect();
    if count<=ROSTER_SHOWN {
        return super::list_and(telling,&items);
    }
    let more=count-ROSTER_SHOWN;
    let others=if more==1 {say(telling,"roster-one-other",&[])} else {say(telling,"roster-others",&[("{count}",a2_base::prose::number_word(more))])};
    say(telling,"roster-more",&[("{shown}",items.join(", ")),("{others}",others)])
}

/// The roles a title template names, in the order it names them.
fn title_roles(text:&str)->Vec<&str> {
    text.split('{').skip(1).filter_map(|rest|rest.split_once('}').map(|(role,_)|role)).collect()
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

/// Whether a thread is told in a chapter of its own when its tab comes to it: a death, or a story of more than one line.
pub(in crate::report) fn tellable(thread:&Thread)->bool {matches!(thread.shape,Shape::Death {..})||thread.beats.len()>=2}

/// The title a march or a fall on a boss is told under, from what the boss is and how many went in: the lord of a floor is the
/// one whose fall opens the next floor, a field boss only bars its own ground, and one person is no company. The most specific
/// title the pack has is taken, and the kind's own where it has none of these.
fn boss_title(saved:&SavedRun,turning:&ChronicleEvent)->Option<String> {
    use a2_content::runtime::ChronicleName;
    let (world,content)=(&saved.world,&saved.content);
    let kind=content.runtime.chronicle_name(turning.kind)?;
    if !matches!(kind,ChronicleName::BossCleared|ChronicleName::BossAttempt) {return None;}
    let field=content.bosses.get(usize::try_from(turning.value).ok()?)?.field;
    let alone=turning.actors.len()==1;
    let base=format!("thread-title-{}",content.chronicle_kinds[turning.kind.index()].name);
    [(field,alone),(field,false),(false,alone)].into_iter().filter(|(field,alone)|*field||*alone)
        .map(|(field,alone)|format!("{base}{}{}",if field {"-field"} else {""},if alone {"-alone"} else {""}))
        .find(|name|world.telling.template(name).is_some())
}

/// A thread's title before any two are told apart. It names the people of the role its turning point is about, in the words of the
/// pack's title for that kind of event; a death names everyone who died in the scene.
fn base_title(saved:&SavedRun,thread:&Thread)->String {
    let (world,content)=(&saved.world,&saved.content);
    let telling=&world.telling;
    let named=|id:PlayerId|history::player_name(world,content,id).to_owned();
    if let Shape::Death {dead}=&thread.shape {
        return say(telling,if dead.len()>1 {"thread-title-death-many"} else {"thread-title-death"},&[("{who}",roster(telling,dead.len(),|at|named(dead[at])))]);
    }
    let turning=&world.chronicle[thread.turning.index()];
    let title_name=boss_title(saved,turning).unwrap_or_else(||format!("thread-title-{}",content.chronicle_kinds[turning.kind.index()].name));
    // A kind without a title of its own is told of the first person its event names.
    let Some(own)=telling.template(&title_name) else {
        return say(telling,"thread-title-other",&[("{who}",turning.actors.first().map_or_else(||"nobody".to_owned(),|id|named(*id)))]);
    };
    let values:Vec<(String,String)>=title_roles(&own.text).into_iter().map(|role| {
        let people=in_role(content,turning,role);
        (format!("{{{role}}}"),if people.is_empty() {"nobody".to_owned()} else {roster(telling,people.len(),|at|named(people[at]))})
    }).collect();
    let values:Vec<(&str,String)>=values.iter().map(|(token,said)|(token.as_str(),said.clone())).collect();
    say(telling,&title_name,&values)
}

/// The title of every thread worth a chapter. Threads that would be listed under one title are told apart for the whole run, so the
/// same story has the same title on every tab: first by the place it is set in, then by the day it began, and where even those
/// agree by their order.
fn titles(saved:&SavedRun,found:&Episodes)->Vec<String> {
    let (world,content)=(&saved.world,&saved.content);
    let mut titles:Vec<String>=found.threads.iter().map(|thread|if tellable(thread) {base_title(saved,thread)} else {String::new()}).collect();
    for pass in 0..3 {
        let before=titles.clone();
        let mut counted:BTreeMap<String,usize>=BTreeMap::new();
        // How many threads each title stands over, counted once for the pass.
        let mut standing_over=std::collections::HashMap::<&str,usize>::new();
        for title in &before {*standing_over.entry(title.as_str()).or_default()+=1;}
        for (at,thread) in found.threads.iter().enumerate() {
            if before[at].is_empty() {continue;}
            if standing_over[before[at].as_str()]<2 {continue;}
            let turning=&world.chronicle[thread.turning.index()];
            titles[at]=match pass {
                0=>say(&world.telling,"chapter-title-at",&[("{title}",before[at].clone()),("{place}",content.locations[turning.location.index()].name.clone())]),
                1=>say(&world.telling,"chapter-title-from",&[("{title}",before[at].clone()),("{day}",thread.span.0.day().to_string())]),
                _=>{let nth=counted.entry(before[at].clone()).or_default();*nth+=1;say(&world.telling,"chapter-title-nth",&[("{title}",before[at].clone()),("{nth}",nth.to_string())])},
            };
        }
    }
    titles
}

/// What the grouping made of a run, for whoever judges it: the sizes, what each kind records of its causes, how much rested on the
/// edges that bridge a gap in the record, and the largest scenes and best stories.
pub fn diagnose(saved:&SavedRun,top:usize)->String {
    let started=std::time::Instant::now();
    let told=Told::new(saved);
    let (world,content)=(&saved.world,&saved.content);
    let found=&told.episodes;
    let mut out=String::new();
    let quiet:u32=found.measure.kinds.iter().map(|kind|kind.quiet).sum();
    writeln!(out,"chronicle events {}: told {}, bookkeeping {}, scenes {}, threads {}, deaths {}; grouping took {} ms",world.chronicle.len(),found.measure.events,quiet,found.episodes.len(),found.threads.len(),told.deaths.len(),started.elapsed().as_millis()).expect("string write");
    writeln!(out,"\nedges that made a union (the last bridges a gap in the record):").expect("string write");
    for (name,count) in EDGE_NAMES.iter().zip(found.measure.joined) {writeln!(out,"  {count:>8}  {name}").expect("string write");}
    writeln!(out,"  {:>8}  events that were alone until a bridging edge joined them",found.measure.rescued).expect("string write");
    writeln!(out,"\ncause coverage by kind (the told kinds with the most events): events, share that name a cause, share some later event names as its cause, rescued by a bridge, bookkeeping of the kind").expect("string write");
    let mut kinds:Vec<usize>=(0..found.measure.kinds.len()).filter(|at|found.measure.kinds[*at].events>0).collect();
    kinds.sort_by_key(|at|(std::cmp::Reverse(found.measure.kinds[*at].events),*at));
    let share=|part:u32,whole:u32|if whole==0 {"-".to_owned()} else {format!("{}%",u64::from(part)*100/u64::from(whole))};
    // The kinds that play a part in a story are always listed, however few: they are the ones whose gaps the bridges fill.
    let playing:Vec<usize>=(0..found.measure.kinds.len()).filter(|at|found.measure.kinds[*at].events>0&&!matches!(told.rules.kinds[*at].role,episodes::Role::Plain)).collect();
    let shown:Vec<usize>=kinds.iter().copied().take(top.max(30)).chain(playing.into_iter().filter(|at|!kinds.iter().take(top.max(30)).any(|known|known==at))).collect();
    for at in shown {
        let kind=&found.measure.kinds[at];
        writeln!(out,"  {:<28} {:>8} events  caused {:>4}  causing {:>4}  rescued {:>4}  quiet {:>7}",content.chronicle_kinds[at].name,kind.events,share(kind.caused,kind.events),share(kind.causing,kind.events),share(kind.rescued,kind.events),kind.quiet).expect("string write");
    }
    let mut biggest:Vec<usize>=(0..found.episodes.len()).collect();
    biggest.sort_by_key(|at|(std::cmp::Reverse(found.episodes[*at].events),*at));
    writeln!(out,"\nthe largest scenes:").expect("string write");
    for at in biggest.into_iter().take(top) {
        let scene=&found.episodes[at];
        let turning=&world.chronicle[scene.turning.index()];
        writeln!(out,"  events {:>6}, beats {:>3}, {:?}, days {}-{}: {}",scene.events,scene.beats.len(),scene.shape,scene.span.0.day(),scene.span.1.day(),history::sentence(world,turning,&[])).expect("string write");
        let mut held=BTreeMap::<&str,usize>::new();
        for beat in &scene.beats {*held.entry(&content.chronicle_kinds[beat.lead_kind.index()].name).or_default()+=beat.events.len();}
        let mut held:Vec<(&str,usize)>=held.into_iter().collect();held.sort_by_key(|(name,count)|(std::cmp::Reverse(*count),*name));
        writeln!(out,"         of: {}",held.iter().take(8).map(|(name,count)|format!("{name} {count}")).collect::<Vec<_>>().join(", ")).expect("string write");
    }
    let mut best:Vec<usize>=(0..found.threads.len()).collect();
    best.sort_by_key(|at|(std::cmp::Reverse(found.threads[*at].score),*at));
    writeln!(out,"\nthe best stories:").expect("string write");
    for at in best.into_iter().take(top) {
        let thread=&found.threads[at];
        let turning=&world.chronicle[thread.turning.index()];
        writeln!(out,"  score {:>6}, scenes {}, beats {:>3}, {:?}, {:?}, days {}-{}: {}",thread.score,thread.episodes.len(),thread.beats.len(),thread.subject,thread.shape,thread.span.0.day(),thread.span.1.day(),history::sentence(world,turning,&[])).expect("string write");
        writeln!(out,"         titled: {}",told.titles[at]).expect("string write");
    }
    writeln!(out,"\ndeaths in the run {}; scenes shaped as a death {}",told.deaths.len(),found.episodes.iter().filter(|scene|matches!(scene.shape,episodes::Shape::Death {..})).count()).expect("string write");
    for death in &told.deaths {
        let name=history::player_name(world,content,death.dead);
        writeln!(out,"  {name}: mourners {}, wakes kept {}, counted to day {}; named witness {:?}; boss phases {}",death.mourners.len(),death.wakes.len(),death.counted_to,death.witness.map(|witness|(history::player_name(world,content,witness.who),witness.stood_over)),death.surprises.len()).expect("string write");
    }
    out
}

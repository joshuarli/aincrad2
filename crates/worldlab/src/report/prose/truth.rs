//! A sentence against the record. Every check here finds the event a printed line tells and asks
//! the chronicle whether the line is true of it: the hour it states, the person its title is
//! about, how often it says a thing happened, how many mourned, who stood beside whom.
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use hashbrown::HashMap;
use a2_analysis::history;
use a2_base::ids::PlayerId;
use a2_base::time::MINUTES_PER_DAY;
use a2_sim::state::{ChronicleEvent,Life};
use a2_content::Content;
use a2_sim::World;
use super::super::Tab;
use super::html::Block;
use super::surfaces::{Rendered,Surface};
use super::table::{Cell,Examples,Report,Row};
use super::text::{self,Names};

/// The hour ranges the chapters' clock words stand for. A stated `hh:mm` is held to the minute.
const CLOCK_WORDS:&[(&str,std::ops::RangeInclusive<u32>)]=&[
    ("in the small hours",0..=4),("at dawn",5..=7),("in the morning",8..=11),("at midday",12..=13),
    ("in the afternoon",14..=16),("at dusk",17..=19),("at night",20..=23),
];

/// What a comeback says of the nerve it found.
const NERVE_FOUND:&str="found their nerve again";

/// The chronicle of one tab as the checks look things up in it.
struct Record<'a> {
    key:&'a str,
    world:&'a World,
    content:&'a Content,
    names:&'a Names,
    reckoning:a2_analysis::notability::Reckoning,
    scores:Vec<i64>,
    /// The chronicle's first slot of each day, ending with its length.
    days:Vec<usize>,
    first_sentences:RefCell<HashMap<usize,String>>,
}

impl<'a> Record<'a> {
    fn new(key:&'a str,world:&'a World,content:&'a Content,names:&'a Names)->Self {
        let mut days=Vec::<usize>::new();
        for (at,event) in world.chronicle.iter().enumerate() {
            let day=event.time.day() as usize;
            while days.len()<=day {days.push(at);}
        }
        days.push(world.chronicle.len());
        let reckoning=a2_analysis::notability::Reckoning::new(world,content);
        Self {key,world,content,names,scores:reckoning.scores(),reckoning,days,first_sentences:RefCell::default()}
    }
    fn event(&self,at:usize)->&ChronicleEvent {&self.world.chronicle[at]}
    fn kind(&self,event:&ChronicleEvent)->&str {&self.content.chronicle_kinds[event.kind.index()].name}
    fn on_day(&self,day:u32)->std::ops::Range<usize> {
        let day=day as usize;
        let start=self.days.get(day).copied().unwrap_or(self.world.chronicle.len());
        let end=self.days.get(day+1).copied().unwrap_or(self.world.chronicle.len());
        start..end.max(start)
    }
    /// The first sentence of an event in the chronicle's words, which is how a stage tells it.
    fn first_sentence(&self,at:usize)->String {
        self.first_sentences.borrow_mut().entry(at).or_insert_with(|| {
            let world=&self.world;
            let full=history::sentence(world,&world.chronicle[at],&[]);
            full.split_once(". ").map_or(full.clone(),|(first,_)|format!("{first}."))
        }).clone()
    }
    /// The events of `day` that a printed line `body` tells: one of the people it names took part
    /// in the event, and the line begins with the event's sentence.
    fn locate(&self,day:u32,body:&str)->Vec<usize> {
        let named=self.names.in_line(body);
        if named.is_empty() {return Vec::new();}
        self.on_day(day).filter(|at|self.event(*at).actors.iter().any(|actor|named.contains(actor))).filter(|at|body.starts_with(&self.first_sentence(*at))).collect()
    }
}

/// The thread chapters of a tab, with the events each line of one tells.
struct Located<'r> {surface:&'r Surface,lines:Vec<(&'r Block,u32,Vec<usize>)>}

fn locate_chapters<'r>(record:&Record,rendered:&'r Rendered)->Vec<Located<'r>> {
    rendered.surfaces.iter().filter(|surface|surface.tab==record.key&&surface.group=="thread").map(|surface| {
        let lines=surface.blocks.iter().filter(|block|block.tag=="p").filter_map(|block|{
            let (day,_,body)=text::dated(&block.text)?;
            Some((block,day,record.locate(day,body)))
        }).collect();
        Located {surface,lines}
    }).collect()
}

fn clock_ok(phrase:&str,minute:u32)->Option<bool> {
    let clock=phrase.strip_prefix("at ").unwrap_or(phrase);
    if let Some((hour,rest))=clock.split_once(':')&&let (Ok(hour),Ok(minutes))=(hour.trim().parse::<u32>(),rest.trim().parse::<u32>()) {return Some(hour*60+minutes==minute);}
    CLOCK_WORDS.iter().find(|(word,_)|*word==phrase).map(|(_,hours)|hours.contains(&(minute/60)))
}

/// The hour a thread's stage line states against the minute of its event.
fn clocks(record:&Record,located:&[Located],examples:&mut Examples,unknown:&mut usize)->(usize,usize) {
    let (mut checked,mut wrong)=(0,0);
    for chapter in located {
        for (block,day,events) in &chapter.lines {
            let Some((_,Some(clock),_))=text::dated(&block.text) else {continue;};
            if events.is_empty() {continue;}
            let verdicts:Vec<Option<bool>>=events.iter().map(|at|clock_ok(clock,record.event(*at).time.minute_of_day())).collect();
            if verdicts.iter().all(Option::is_none) {*unknown+=1;continue;}
            checked+=1;
            if !verdicts.contains(&Some(true)) {
                wrong+=1;
                examples.add(||format!("day {day} says {clock:?} but the record has {:02}:{:02}: {}",record.event(events[0]).time.minute_of_day()/60,record.event(events[0]).time.minute_of_day()%60,block.text));
            }
        }
    }
    (wrong,checked)
}

/// The kind of event and the person a chapter's title names, read back through the telling pack's titles.
fn title_subject<'t>(record:&Record,title:&'t str)->Option<(String,&'t str)> {
    let world=&record.world;
    let mut found=None::<(String,&str)>;
    for template in &world.telling.words.templates {
        let Some(kind)=template.name.strip_prefix("thread-title-") else {continue;};
        let Some((before,after))=template.text.split_once("{who}") else {continue;};
        if title.len()>before.len()+after.len()&&title.starts_with(before)&&title.ends_with(after) {
            let who=&title[before.len()..title.len()-after.len()];
            // The most specific title wins: "other" is the one that fits everything.
            if found.is_none()||kind!="other" {found=Some((kind.to_owned(),who));}
        }
    }
    found
}

/// Whether a chapter's title is about the person its lead event is about.
/// The lead of a chapter is the turning point of the story it tells where the grouping names one, and else its most notable line.
fn titles(record:&Record,located:&[Located],turning:&HashMap<String,usize>,examples:&mut Examples)->(usize,usize) {
    let (mut checked,mut wrong)=(0,0);
    for chapter in located {
        let events:BTreeSet<usize>=chapter.lines.iter().flat_map(|(_,_,events)|events.iter().copied()).collect();
        let Some(lead)=turning.get(&chapter.surface.name).copied().or_else(||events.iter().copied().max_by_key(|at|(record.scores[*at],std::cmp::Reverse(*at)))) else {continue;};
        let Some((_,who))=title_subject(record,&chapter.surface.name) else {continue;};
        let Some(subject)=record.event(lead).actors.first().copied() else {continue;};
        checked+=1;
        if !record.names.names(who,subject) {
            wrong+=1;
            examples.add(||format!("{:?} over a chapter led by {:?} ({}), about {}",chapter.surface.name,record.kind(record.event(lead)),record.names.name_of(subject).unwrap_or("?"),record.names.name_of(subject).unwrap_or("?")));
        }
    }
    (wrong,checked)
}

/// What a line says of how often: "It happened twice." / "It happened several times."
fn happened_times(body:&str)->Option<(&str,&str)> {
    let at=body.rfind(" It happened ")?;
    let said=body[at+" It happened ".len()..].strip_suffix('.')?;
    // The count is what comes before the clause that says when.
    Some((&body[..at],said.split_once(", ").map_or(said,|(count,_)|count)))
}

/// "It happened N times" against the events of the thread that tell the same sentence.
fn repeats(record:&Record,located:&[Located],threads:&[Vec<a2_base::ids::EventId>],examples:&mut Examples)->(usize,usize) {
    let world=&record.world;
    let (mut checked,mut wrong)=(0,0);
    for chapter in located {
        for (block,day,events) in &chapter.lines {
            let Some((_,_,body))=text::dated(&block.text) else {continue;};
            let Some((sentence,said))=happened_times(body) else {continue;};
            // A line is located by day, people and words, so it may be any of several events that read alike: it is right if it is right of
            // the story of one of them.
            let counts:Vec<usize>=events.iter().filter_map(|at|{
                let id=record.event(*at).id;
                threads.iter().find(|thread|thread.contains(&id)).map(|thread|thread.iter().filter(|member|sentence==record.first_sentence(member.index())).count())
            }).collect();
            let Some(first)=counts.first().copied() else {continue;};
            checked+=1;
            if !counts.iter().any(|members|said==history::times_word(world,*members)) {
                wrong+=1;
                let expected=history::times_word(world,first);
                examples.add(||format!("day {day}: says {said:?}, the thread holds {first} such events ({expected:?}): {}",block.text));
            }
        }
    }
    (wrong,checked)
}

/// Two chapters of one tab that carry one title, and one story titled differently in two tabs.
fn title_clashes(records:&[Record],rendered:&Rendered,examples:&mut Examples)->(usize,usize,usize,usize) {
    let (mut chapters,mut doubled)=(0,0);
    let mut by_lead=BTreeMap::<(u32,u32),Vec<(String,String)>>::new();
    for record in records {
        let located=locate_chapters(record,rendered);
        let mut seen=BTreeSet::new();
        for chapter in &located {
            chapters+=1;
            if !seen.insert(chapter.surface.name.clone()) {doubled+=1;examples.add(||format!("{}: {:?} twice",record.key,chapter.surface.name));}
            let events:BTreeSet<usize>=chapter.lines.iter().flat_map(|(_,_,events)|events.iter().copied()).collect();
            if let Some(lead)=events.iter().copied().max_by_key(|at|(record.scores[*at],std::cmp::Reverse(*at))) {
                let event=record.event(lead);
                by_lead.entry((event.id.0,event.time.0)).or_default().push((record.key.to_owned(),chapter.surface.name.clone()));
            }
        }
    }
    let (mut stories,mut unequal)=(0,0);
    for (lead,titles) in &by_lead {
        if titles.len()<2 {continue;}
        stories+=1;
        if titles.iter().any(|(_,title)|*title!=titles[0].1) {
            unequal+=1;
            examples.add(||format!("event {}: {}",lead.0,titles.iter().map(|(tab,title)|format!("{tab} {title:?}")).collect::<Vec<_>>().join(" / ")));
        }
    }
    (doubled,chapters,unequal,stories)
}

/// How many names a roster before "mourned" holds: those it links, and any "and N others".
fn roster(block:&Block,until:&str,not:&str)->Option<usize> {
    let end=block.text.find(until)?;
    let head=&block.text[..end];
    let mut cursor=0;let mut listed=0;
    for link in block.links.iter().filter(|link|link.target!=not&&link.target.starts_with('p')&&link.target[1..].bytes().all(|digit|digit.is_ascii_digit())) {
        let Some(at)=head[cursor..].find(&link.label) else {continue;};
        cursor+=at+link.label.len();listed+=1;
    }
    let others=head.rfind(" others").and_then(|at|{
        let before=head[..at].rsplit(' ').next()?;
        before.parse::<usize>().ok().or_else(||(0..=12).find(|count|a2_base::prose::number_word(*count)==before.to_lowercase()))
    }).unwrap_or(0);
    Some(listed+others)
}

/// The mourners each source gives for each death.
fn mourners(record:&Record,rendered:&Rendered,counts:&mut BTreeMap<PlayerId,BTreeSet<(usize,String)>>,longest:&mut usize) {
    let world=&record.world;
    for surface in &rendered.surfaces {
        if surface.group=="monument"&&surface.tab==record.key {
            for block in &surface.blocks {
                for player in world.players.iter().filter(|player|matches!(player.life,Life::Dead {..})) {
                    let Some(name)=record.names.name_of(player.id) else {continue;};
                    if !block.text.starts_with(&format!("{name} died")) {continue;}
                    let count=roster(block,"mourned",&format!("p{}",player.id.0)).unwrap_or(0);
                    *longest=(*longest).max(count);
                    counts.entry(player.id).or_default().insert((count,format!("Monument of {}",record.key)));
                }
            }
        }
        if surface.group=="death sheet"&&surface.served.iter().any(|served|served==record.key) {
            let Some(id)=surface.name.strip_prefix('d').and_then(|id|id.parse::<u32>().ok()).map(PlayerId) else {continue;};
            for block in surface.blocks.iter().filter(|block|block.under=="Afterwards") {
                if let Some(count)=roster(block,"mourned",&format!("p{}",id.0)) {
                    *longest=(*longest).max(count);
                    counts.entry(id).or_default().insert((count,format!("death sheet in {}",record.key)));
                }
            }
        }
    }
}

/// A line about a level reached and a death on one breath.
fn level_then_death(rendered:&Rendered,examples:&mut Examples)->(usize,usize) {
    let (mut checked,mut wrong)=(0,0);
    for surface in rendered.surfaces.iter().filter(|surface|surface.voice==super::surfaces::Voice::Told) {
        for block in &surface.blocks {
            for line in std::iter::once(block.text.as_str()).chain(block.marked.split(['\u{1}','\u{2}'])) {
                if !line.contains("new level") {continue;}
                checked+=1;
                if line.contains("died") {wrong+=1;examples.add(||line.to_owned());}
            }
        }
    }
    (wrong,checked)
}

/// A boss-clear line against who was alive when the boss fell, and whether the company was more than one.
fn boss_clear_lines(record:&Record,rendered:&Rendered,beside:&mut Examples,company:&mut Examples)->((usize,usize),(usize,usize)) {
    let world=&record.world;
    let (mut beside_checked,mut beside_wrong,mut company_checked,mut company_wrong)=(0,0,0,0);
    for surface in rendered.surfaces.iter().filter(|surface|surface.tab==record.key&&matches!(surface.group,"front page"|"thread"|"meanwhile"|"records"|"gazette")) {
        for block in surface.blocks.iter().filter(|block|block.text.contains("led the company")) {
            let Some((day,_,body))=text::dated(&block.text) else {continue;};
            let alone=body.contains("nobody stood beside");
            company_checked+=1;
            if alone {company_wrong+=1;company.add(||block.text.clone());}
            let Some(begin)=body.find("; ") else {continue;};
            let Some(end)=body.find(" stood beside") else {continue;};
            if end<begin {continue;}
            // The boss fell at the minute of the clear of that day.
            let fell=record.on_day(day).map(|at|record.event(at)).filter(|event|record.kind(event)=="boss-cleared").map(|event|event.time).min();
            let Some(fell)=fell else {continue;};
            for who in record.names.in_line(&body[begin..end]) {
                beside_checked+=1;
                if let Life::Dead {at,..}=world.players[who.index()].life&&at<=fell {
                    beside_wrong+=1;
                    beside.add(||format!("{} died on day {} before the boss fell on day {day}: {}",record.names.name_of(who).unwrap_or("?"),at.day(),block.text));
                }
            }
        }
    }
    ((beside_wrong,beside_checked),(company_wrong,company_checked))
}


/// Every line of a tab that names who brought a boss down, against who struck its last blow. A lord that fell to a company is
/// credited to the one the fight records as striking last, never to the leader who led it, fell in it or ran from it, wherever the
/// credit is given: the front page, a chapter, the records or the gazette.
fn boss_credit(record:&Record,rendered:&Rendered,examples:&mut Examples)->(usize,usize) {
    let (world,content)=(record.world,record.content);
    // The wrong credit of each fall in which the leader did not strike the last blow, and the boss it is for.
    let wrong_credits:Vec<(String,String)>=(0..world.chronicle.len()).filter_map(|at| {
        let fall=a2_analysis::episodes::fall_at(world,content,at)?;
        let (striker,_)=fall.struck?;
        if striker==fall.leader||fall.company.len()<2 {return None;}
        Some((format!("{} brought down {}",record.names.name_of(fall.leader)?,content.bosses[fall.boss.index()].name),content.bosses[fall.boss.index()].name.clone()))
    }).collect();
    let (mut checked,mut wrong)=(0,0);
    for surface in rendered.surfaces.iter().filter(|surface|surface.tab==record.key&&matches!(surface.group,"masthead"|"front page"|"thread"|"meanwhile"|"records"|"gazette")) {
        for block in &surface.blocks {
            for line in std::iter::once(block.text.as_str()).chain(block.marked.split(['\u{1}','\u{2}'])) {
                if !wrong_credits.iter().any(|(_,boss)|line.contains(&format!("brought down {boss}"))) {continue;}
                checked+=1;
                if wrong_credits.iter().any(|(credit,_)|line.contains(credit.as_str())) {wrong+=1;examples.add(||line.to_owned());}
            }
        }
    }
    (wrong,checked)
}

/// What the chronicle's own sentences claim, held to the chronicle: the sentence of a boss clear
/// names who stood beside the leader, the sentence of a grief names who stood over the dead, and
/// the sentence of a comeback says a nerve was found again. These are true or false whichever
/// surface tells them, so they are checked on every event and not only on the lines a page chose.
struct Claims {
    beside:(usize,usize),company:(usize,usize),over:(usize,usize),nerve:(usize,usize),
    beside_examples:Examples,company_examples:Examples,over_examples:Examples,nerve_examples:Examples,
}

fn chronicle_claims(record:&Record)->Claims {
    let (world,content)=(record.world,record.content);
    let kind=|name:&str|content.chronicle_kinds.iter().find(|known|known.name==name).map(|known|known.id);
    let (cleared,grief,mended,death)=(kind("boss-cleared"),kind("grief"),kind("nerve-mended"),kind("death"));
    let mut claims=Claims {beside:(0,0),company:(0,0),over:(0,0),nerve:(0,0),beside_examples:Examples::default(),company_examples:Examples::default(),over_examples:Examples::default(),nerve_examples:Examples::default()};
    // Only a kind that has a wording saying so can claim it, which keeps the reading to a few kinds.
    let words=&world.telling.words;
    let claims_nerve:Vec<bool>=(0..content.chronicle_kinds.len()).map(|kind|words.sentences.get(kind).is_some_and(|sentence|sentence.contains(NERVE_FOUND))).collect();
    let mut died=HashMap::<PlayerId,(a2_base::SimTime,a2_base::ids::LocationId)>::new();
    let mut mended_on=BTreeSet::<(PlayerId,u32)>::new();
    for event in &world.chronicle {
        if Some(event.kind)==death {if let Some(who)=event.actors.first() {died.entry(*who).or_insert((event.time,event.location));}}
        if Some(event.kind)==mended {if let Some(who)=event.actors.first() {mended_on.insert((*who,event.time.day()));}}
    }
    for (at,event) in world.chronicle.iter().enumerate() {
        if Some(event.kind)==cleared {
            claims.company.1+=1;
            if event.actors.len()<2 {claims.company.0+=1;claims.company_examples.add(||record.first_sentence(at));}
            for raider in event.actors.iter().skip(1) {
                claims.beside.1+=1;
                if let Life::Dead {at: gone,..}=world.players[raider.index()].life&&gone<=event.time {
                    claims.beside.0+=1;
                    claims.beside_examples.add(||format!("{} died on day {} before the boss fell on day {}: {}",record.names.name_of(*raider).unwrap_or("?"),gone.day(),event.time.day(),record.first_sentence(at)));
                }
            }
        }
        if Some(event.kind)==grief {
            let sentence=record.first_sentence(at);
            if sentence.contains(" stood over ")&&let [_,deceased,..]=event.actors[..] {
                claims.over.1+=1;
                let there=died.get(&deceased).is_some_and(|(time,place)|*place==event.location&&time.0.abs_diff(event.time.0)<MINUTES_PER_DAY);
                if !there {claims.over.0+=1;claims.over_examples.add(||format!("{} (the death of {} was {})",sentence,record.names.name_of(deceased).unwrap_or("?"),died.get(&deceased).map_or("not recorded".to_owned(),|(time,place)|format!("on day {} in {}",time.day(),content.locations[place.index()].name))));}
            }
        }
        if Some(event.kind)!=mended&&claims_nerve[event.kind.index()] {
            let sentence=record.first_sentence(at);
            if sentence.contains(NERVE_FOUND) {
                claims.nerve.1+=1;
                let backed=event.actors.first().is_some_and(|who|mended_on.contains(&(*who,event.time.day())));
                if !backed {claims.nerve.0+=1;claims.nerve_examples.add(||sentence);}
            }
        }
    }
    claims
}

/// Every day in which a block is dated: its gutter or its own stage prefix.
fn block_day(block:&Block)->Option<u32> {
    text::dated(&block.text).map(|(day,..)|day).or_else(||block.gutter.strip_prefix("Day ").and_then(|day|day.trim().parse().ok()))
}

/// "stood over" a person who was not there: the grief event must be where and when the death was.
fn stood_over(record:&Record,rendered:&Rendered,examples:&mut Examples)->(usize,usize) {
    let world=&record.world;
    let (mut checked,mut wrong)=(0,0);
    for surface in rendered.surfaces.iter().filter(|surface|surface.tab==record.key) {
        for block in &surface.blocks {
            let Some((before,after))=block.text.split_once(" stood over ") else {continue;};
            let Some(day)=block_day(block) else {continue;};
            let (mourners,dead)=(record.names.in_line(before.rsplit(": ").next().unwrap_or(before)),record.names.in_line(after));
            let (Some(&mourner),Some(&deceased))=(mourners.last(),dead.first()) else {continue;};
            let Some(death)=world.chronicle.iter().rev().find(|event|record.kind(event)=="death"&&event.actors.first()==Some(&deceased)) else {continue;};
            let grief=record.on_day(day).map(|at|record.event(at)).find(|event|record.kind(event)=="grief"&&event.actors.contains(&mourner)&&event.actors.contains(&deceased));
            let Some(grief)=grief else {continue;};
            checked+=1;
            let there=grief.location==death.location&&grief.time.0.abs_diff(death.time.0)<MINUTES_PER_DAY;
            if !there {
                wrong+=1;
                examples.add(||format!("{} \"stood over\" {} on day {day}, in {}; the death was on day {} in {}: {}",record.names.name_of(mourner).unwrap_or("?"),record.names.name_of(deceased).unwrap_or("?"),record.content.locations[grief.location.index()].name,death.time.day(),record.content.locations[death.location.index()].name,block.text));
            }
        }
    }
    (wrong,checked)
}

/// A comeback told as finding their nerve again, against the record of nerve mended.
fn comebacks(record:&Record,rendered:&Rendered,examples:&mut Examples)->(usize,usize) {
    let (mut checked,mut wrong)=(0,0);
    for surface in rendered.surfaces.iter().filter(|surface|surface.tab==record.key) {
        for block in &surface.blocks {
            if !(block.text.contains("after it had gone against them")&&block.text.contains("found their nerve again")) {continue;}
            let Some(day)=block_day(block) else {continue;};
            let who=record.names.in_line(&block.text);
            let Some(&first)=who.first() else {continue;};
            checked+=1;
            let mended=record.on_day(day).map(|at|record.event(at)).any(|event|record.kind(event)=="nerve-mended"&&event.actors.first()==Some(&first));
            if !mended {wrong+=1;examples.add(||block.text.clone());}
        }
    }
    (wrong,checked)
}

/// What a death was of, as the words of a surface would claim it.
#[derive(Clone,Debug,PartialEq,Eq)]
enum Cause {Creature(String),Boss(String),Trap,Bleeding,Infection}

/// What the record says every death was of, by the one reading all tellers of a death share.
fn recorded_cause(world:&World,content:&Content,who:PlayerId)->Option<Cause> {
    use a2_analysis::why::DeathCause;
    Some(match a2_analysis::why::death_cause(world,content,who)? {
        DeathCause::Monster(monster)=>Cause::Creature(content.monsters[monster.index()].name.to_lowercase()),
        DeathCause::Boss(boss)=>Cause::Boss(content.bosses[boss.index()].name.to_lowercase()),
        DeathCause::Event(cause)=>match record_kind(world,content,cause)? {"trap-sprung"=>Cause::Trap,"bled-out"=>Cause::Bleeding,"died-of-infection"=>Cause::Infection,_=>return None},
        DeathCause::Unnamed=>return None,
    })
}
fn record_kind<'a>(world:&World,content:&'a Content,event:a2_base::ids::EventId)->Option<&'a str> {
    world.chronicle.get(event.index()).filter(|known|known.id==event).map(|known|content.chronicle_kinds[known.kind.index()].name.as_str())
}

/// The causes of death a line claims, each with where in the line it is said.
fn claimed_causes(content:&Content,line:&str)->Vec<(usize,Cause)> {
    let lower=line.to_lowercase();
    let mut claims=Vec::new();
    for (phrase,cause) in [("trap nobody saw",Cause::Trap),("bled out in",Cause::Bleeding),("wound nobody treated",Cause::Infection)] {
        if let Some(at)=lower.find(phrase) {claims.push((at,cause));}
    }
    let named=content.monsters.iter().map(|monster|(&monster.name,false)).chain(content.bosses.iter().map(|boss|(&boss.name,true)));
    for (name,boss) in named {
        let name=name.to_lowercase();
        let cause=if boss {Cause::Boss(name.clone())} else {Cause::Creature(name.clone())};
        // A cause is claimed once in a line, by the first of the ways of saying it that the line uses.
        let found=["fell to a ","fell to an ","fell to ","killed by a ","killed by an ","killed by "].iter().find_map(|lead|lower.find(&format!("{lead}{name}")))
            .or_else(||lower.find(&format!("{name} killed them")));
        if let Some(at)=found {claims.push((at,cause));}
    }
    claims
}

/// Every surface that says what killed someone, held to the one reading of the death: the life, the Monument, the chapter and the
/// death sheet name the same cause, and none names a trap, a wound or a creature the death does not cite.
fn death_causes(world:&World,content:&Content,rendered:&Rendered,names:&Names,examples:&mut Examples)->(usize,usize) {
    let (mut checked,mut wrong)=(0,0);
    let dead:BTreeMap<PlayerId,Option<Cause>>=world.players.iter().filter(|player|matches!(player.life,Life::Dead {..})).map(|player|(player.id,recorded_cause(world,content,player.id))).collect();
    for surface in &rendered.surfaces {
        // A sheet of one person says its claims of them; any other surface names the person before the claim.
        let owner=match surface.group {
            "player sheet"|"death sheet"=>surface.name.get(1..).and_then(|id|id.parse::<u32>().ok()).map(PlayerId),
            _=>None,
        };
        for block in &surface.blocks {
            for (at,claim) in claimed_causes(content,&block.text) {
                let subject=owner.or_else(||names.in_line(&block.text[..at.min(block.text.len())]).last().copied());
                let Some(subject)=subject else {continue;};
                let Some(recorded)=dead.get(&subject) else {continue;};
                checked+=1;
                if recorded.as_ref()!=Some(&claim) {
                    wrong+=1;
                    examples.add(||format!("{} says {claim:?}, the death records {recorded:?}: {}",names.name_of(subject).unwrap_or("?"),block.text));
                }
            }
        }
    }
    (wrong,checked)
}

pub fn measure(tabs:&[Tab],rendered:&Rendered,names:&Names,report:&mut Report) {
    let records:Vec<Record>=tabs.iter().map(|tab|Record::new(&tab.key,&tab.saved.world,&tab.saved.content,names)).collect();
    let tab_of:BTreeMap<&str,&Tab>=tabs.iter().map(|tab|(tab.key.as_str(),tab)).collect();
    let mut rows=BTreeMap::<&'static str,Row>::new();
    let spec=[
        ("clock-words","a stage line's clock word against the minute of its event","0 wrong","P0.1"),
        ("chapter-title-subject","a chapter's title against the person its lead event is about","0 wrong","P0.1"),
        ("happened-n-times","'It happened N times' against the events of the thread that say it","0 wrong","P0.2"),
        ("level-then-death","a level 'reached' and a death in one line","0","P0.8"),
        ("stood-beside-the-living","'stood beside' a boss-clear leader: only those alive when the boss fell","0 wrong","P0.8"),
        ("company-of-two","'company' only for two or more (never 'nobody stood beside them')","0 wrong","P0.8"),
        ("boss-credit-is-the-last-blow","'brought down' a boss: credited to the one who struck its last blow, never to a leader who did not","0 wrong","P0.8"),
        ("stood-over-present","'stood over' someone only where and when they died","0 wrong","P0.8"),
        ("comeback-nerve","a comeback that 'found their nerve again' only with nerve mended on record","0 wrong","P0.8"),
        ("titles-unique-in-tab","chapter titles that repeat inside one tab","0","P0.3"),
        ("titles-equal-across-tabs","one story under different titles in different tabs","0","P0.1"),
        ("death-cause-agrees","what a life, the Monument, a chapter or a death sheet says killed someone against the cause the death cites","0 wrong","P3"),
    ];
    for (id,measure,target,_) in spec {rows.insert(id,Row::new(id,measure,target));}
    let fix=|id:&str|spec.iter().find(|(known,..)|*known==id).map(|(_,_,_,fix)|*fix).expect("a known measure");
    let mut examples=BTreeMap::<&'static str,Examples>::new();
    let mut totals=BTreeMap::<&'static str,usize>::new();
    let mut unknown_clock=0;
    let mut mourner_counts=BTreeMap::<PlayerId,BTreeSet<(usize,String)>>::new();
    let mut longest=0;
    for record in &records {
        let tab=record.key.to_owned();
        let located=locate_chapters(record,rendered);
        let told_tab=&tab_of[&record.key];
        // The events of every story the tab tells.
        let thread_events:Vec<Vec<a2_base::ids::EventId>>=told_tab.told.episodes.threads.iter().filter(|thread|told_tab.tells(thread.turning_time)).map(|thread|{
            let mut all:Vec<a2_base::ids::EventId>=thread.beats.iter().flat_map(|beat|beat.events.iter().copied()).filter(|id|id.index()<record.world.chronicle.len()).collect();all.sort_unstable();all
        }).collect();
        let mut put=|id:&'static str,(wrong,checked):(usize,usize)| {
            *totals.entry(id).or_default()+=wrong;
            let row=rows.get_mut(id).expect("a known measure");
            row.values.push((tab.clone(),Cell::of(wrong,checked)));
        };
        put("clock-words",clocks(record,&located,examples.entry("clock-words").or_default(),&mut unknown_clock));
        let turning:HashMap<String,usize>=told_tab.told.titles.iter().zip(&told_tab.told.episodes.threads).filter(|(title,_)|!title.is_empty()).map(|(title,thread)|(title.clone(),thread.turning.index())).collect();
        put("chapter-title-subject",titles(record,&located,&turning,examples.entry("chapter-title-subject").or_default()));
        put("happened-n-times",repeats(record,&located,&thread_events,examples.entry("happened-n-times").or_default()));
        let (beside,company)={
            let (mut beside_examples,mut company_examples)=(Examples::default(),Examples::default());
            let found=boss_clear_lines(record,rendered,&mut beside_examples,&mut company_examples);
            for line in beside_examples.first {examples.entry("stood-beside-the-living").or_default().add(||line);}
            for line in company_examples.first {examples.entry("company-of-two").or_default().add(||line);}
            found
        };
        put("stood-beside-the-living",beside);
        put("company-of-two",company);
        put("boss-credit-is-the-last-blow",boss_credit(record,rendered,examples.entry("boss-credit-is-the-last-blow").or_default()));
        put("stood-over-present",stood_over(record,rendered,examples.entry("stood-over-present").or_default()));
        put("comeback-nerve",comebacks(record,rendered,examples.entry("comeback-nerve").or_default()));
        mourners(record,rendered,&mut mourner_counts,&mut longest);
    }
    if let Some(record)=records.iter().find(|record|record.key=="world") {
        let claims=chronicle_claims(record);
        let mut put=|id:&'static str,(wrong,checked):(usize,usize),found:Examples| {
            *totals.entry(id).or_default()+=wrong;
            rows.get_mut(id).expect("a known measure").values.push(("chronicle".to_owned(),Cell::of(wrong,checked)));
            for line in found.first {examples.entry(id).or_default().add(||line);}
        };
        put("stood-beside-the-living",claims.beside,claims.beside_examples);
        put("company-of-two",claims.company,claims.company_examples);
        put("stood-over-present",claims.over,claims.over_examples);
        put("comeback-nerve",claims.nerve,claims.nerve_examples);
    }
    let (level_wrong,level_checked)=level_then_death(rendered,examples.entry("level-then-death").or_default());
    rows.get_mut("level-then-death").expect("a known measure").values.push(("all".into(),Cell::of(level_wrong,level_checked)));
    *totals.entry("level-then-death").or_default()+=level_wrong;
    if let Some(record)=records.first() {
        let (wrong,checked)=death_causes(record.world,record.content,rendered,names,examples.entry("death-cause-agrees").or_default());
        rows.get_mut("death-cause-agrees").expect("a known measure").values.push(("all".into(),Cell::of(wrong,checked)));
        *totals.entry("death-cause-agrees").or_default()+=wrong;
    }
    let (doubled,chapters,unequal,stories)=title_clashes(&records,rendered,examples.entry("titles-unique-in-tab").or_default());
    rows.get_mut("titles-unique-in-tab").expect("a known measure").values.push(("all".into(),Cell::of(doubled,chapters)));
    rows.get_mut("titles-equal-across-tabs").expect("a known measure").values.push(("all".into(),Cell::of(unequal,stories)));
    *totals.entry("titles-unique-in-tab").or_default()+=doubled;*totals.entry("titles-equal-across-tabs").or_default()+=unequal;
    for (id,row) in rows {
        let wrong=totals.get(id).copied().unwrap_or(0);
        let shown=examples.remove(id).unwrap_or_default();
        if shown.count>0 {report.notes.push(format!("{} - {} found; first {}:\n{}",row.measure,shown.count,shown.first.len(),shown.first.iter().map(|line|format!("  {line}")).collect::<Vec<_>>().join("\n")));}
        report.rows.push(row.gate(wrong==0,fix(id)));
    }
    // One death told with different numbers of mourners by different places.
    let disagreeing=mourner_counts.iter().filter(|(_,counts)|counts.iter().map(|(count,_)|*count).collect::<BTreeSet<_>>().len()>1).count();
    let mut row=Row::new("mourner-counts-agree","deaths whose mourners are counted differently by the Monument, the death sheet or another tab","0").value("all",Cell::of(disagreeing,mourner_counts.len()));
    if let Some((who,counts))=mourner_counts.iter().find(|(_,counts)|counts.iter().map(|(count,_)|*count).collect::<BTreeSet<_>>().len()>1) {
        report.notes.push(format!("mourner counts for {}: {}",names.name_of(*who).unwrap_or("?"),counts.iter().map(|(count,source)|format!("{count} ({source})")).collect::<Vec<_>>().join(", ")));
    }
    row=row.gate(disagreeing==0,"P0.3");
    report.rows.push(row);
    report.rows.push(Row::new("longest-mourner-roster","the longest roster of names one place lists before 'mourned'","at most 4 names then 'N others'").value("all",Cell::count(longest)).gate(longest<=4,"P0.3"));
    if unknown_clock>0 {report.notes.push(format!("{unknown_clock} stage lines state a clock phrase this measure has no hours for; add it to its table")); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{SimTime,ids::{EventId,LocationId}};
    use super::super::surfaces::{TabNames,Voice};

    struct Fixture {content:Content,world:World,names:Names}

    /// A world of six people on the shipped first floor with an empty chronicle, which a test fills with the events it needs.
    fn fixture()->Fixture {
        let first=crate::test_support::first_floor();
        let mut content=first.content.clone();content.population.count=6;content.population.cast=false;
        let mut world=crate::test_support::told_world(&content,&first.battle,1);
        world.chronicle.clear();
        let names=Names::from_world(&world,&content);
        Fixture {content,world,names}
    }
    impl Fixture {
        fn name(&self,who:u32)->String {self.names.name_of(PlayerId(who)).expect("a person").to_owned()}
        /// The minute of a day at a clock time: the world starts at six in the evening.
        fn at(day:u32,hour:u32,minute:u32)->SimTime {
            (0..).map(|time|SimTime(time)).find(|time|time.day()==day&&time.minute_of_day()==hour*60+minute).expect("a minute of the day")
        }
        fn push(&mut self,kind:&str,time:SimTime,actors:&[u32],place:u16)->usize {
            let kind=self.content.chronicle_kinds.iter().find(|known|known.name==kind).unwrap_or_else(||panic!("the shipped pack has {kind}")).id;
            let id=EventId(u32::try_from(self.world.chronicle.len()).expect("a count fits"));
            self.world.chronicle.push(ChronicleEvent {id,time,kind,actors:actors.iter().map(|who|PlayerId(*who)).collect(),location:LocationId(place),reasons:Vec::new(),item:None,commitment:None,fact:None,value:0,second:None,expedition:None});
            self.world.chronicle.len()-1
        }
        fn first(&self,at:usize)->String {
            let full=history::sentence(&self.world,&self.world.chronicle[at],&[]);
            full.split_once(". ").map_or(full.clone(),|(first,_)|format!("{first}."))
        }
        fn die(&mut self,who:u32,at:SimTime,event:usize) {self.world.players[who as usize].life=Life::Dead {at,event:EventId(u32::try_from(event).expect("a count fits"))};}
    }

    fn surface(tab:&str,group:&'static str,name:&str,lines:&[String])->Surface {
        Surface {tab:tab.into(),served:vec![tab.into()],group,name:name.into(),voice:Voice::Told,blocks:lines.iter().map(|line|Block {tag:"p".into(),text:line.clone(),..Block::default()}).collect(),chapter:None,head:None}
    }
    fn rendered(surfaces:Vec<Surface>)->Rendered {
        Rendered {surfaces,tabs:vec![TabNames {key:"world".into()}]}
    }

    #[test]
    fn a_clock_word_must_fit_the_minute_the_event_happened() {
        let mut f=fixture();
        let death=f.push("death",Fixture::at(3,6,54),&[1],0);
        let said=f.first(death);
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let mut check=|clock:&str|{
            let page=rendered(vec![surface("world","thread","The death of someone",&[format!("Day 3, {clock}: {said}")])]);
            let located=locate_chapters(&record,&page);
            let (mut examples,mut unknown)=(Examples::default(),0);
            (clocks(&record,&located,&mut examples,&mut unknown),unknown)
        };
        assert_eq!(check("at dawn"),((0,1),0),"06:54 is dawn");
        assert_eq!(check("at midday"),((1,1),0),"midday is the hour the raw minute count would say, six hours off");
        assert_eq!(check("at 06:54"),((0,1),0));
        assert_eq!(check("at 18:54"),((1,1),0));
        assert_eq!(check("under a strange moon"),((0,0),1),"a phrase with no hours is counted apart, not judged");
    }

    #[test]
    fn a_title_must_name_the_person_the_lead_event_is_about() {
        let mut f=fixture();
        let death=f.push("death",Fixture::at(3,6,54),&[1],0);
        let line=format!("Day 3, at dawn: {}",f.first(death));
        let (right,wrong)=(format!("The loss of {}",f.name(1)),format!("The loss of {}",f.name(2)));
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let check=|title:&str|{
            let page=rendered(vec![surface("world","thread",title,&[line.clone()])]);
            titles(&record,&locate_chapters(&record,&page),&HashMap::new(),&mut Examples::default())
        };
        assert_eq!(check(&right),(0,1));
        assert_eq!(check(&wrong),(1,1),"a bystander is not who the chapter is about");
    }

    #[test]
    fn it_happened_n_times_must_equal_the_events_of_the_thread_that_say_it() {
        let mut f=fixture();
        // A kind words itself by the event's place in the chronicle, in one of a few wordings; the events that
        // share one are the ones that say the same thing.
        let all:Vec<usize>=(0..16).map(|_|f.push("death",Fixture::at(3,6,54),&[1],0)).collect();
        let mut wordings=BTreeMap::<String,Vec<usize>>::new();
        for at in all {wordings.entry(f.first(at)).or_default().push(at);}
        let (said,mut events)=wordings.into_iter().max_by_key(|(_,events)|events.len()).expect("a wording");
        assert!(events.len()>=3,"sixteen events share some wording three times");
        events.truncate(3);
        let ids:Vec<EventId>=events.iter().map(|at|f.world.chronicle[*at].id).collect();
        let three=history::times_word(&f.world,3);let two=history::times_word(&f.world,2);
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let check=|times:&str|{
            let page=rendered(vec![surface("world","thread","The death of someone",&[format!("Day 3: {said} It happened {times}.")])]);
            repeats(&record,&locate_chapters(&record,&page),&[ids.clone()],&mut Examples::default())
        };
        assert_eq!(check(&three),(0,1));
        assert_eq!(check(&two),(1,1),"two events were told while the thread holds three");
    }

    #[test]
    fn only_the_living_stand_beside_the_leader_and_a_company_is_more_than_one() {
        let mut f=fixture();
        let fell=Fixture::at(5,12,0);
        let cleared=f.push("boss-cleared",fell,&[0,1,2],0);
        f.die(1,SimTime(fell.0-60),cleared);
        let (leader,dead,alive)=(f.name(0),f.name(1),f.name(2));
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let check=|line:String|{
            let page=rendered(vec![surface("world","front page","The front page",&[line])]);
            let (mut beside,mut company)=(Examples::default(),Examples::default());
            boss_clear_lines(&record,&page,&mut beside,&mut company)
        };
        assert_eq!(check(format!("Day 5: {leader} led the company that brought down the boss at somewhere; {dead} and {alive} stood beside them.")),((1,2),(0,1)),"one of the two was already dead");
        assert_eq!(check(format!("Day 5: {leader} led the company that brought down the boss at somewhere; {alive} stood beside them.")),((0,1),(0,1)));
        assert_eq!(check(format!("Day 5: {leader} led the company that brought down the boss at somewhere; nobody stood beside them.")),((0,0),(1,1)),"one person is not a company");
    }

    #[test]
    fn a_boss_is_credited_to_the_one_who_struck_its_last_blow_and_not_to_the_leader() {
        let mut f=fixture();
        f.push("boss-attempt",Fixture::at(5,11,0),&[0,1,2],0);
        f.push("last-attack",Fixture::at(5,11,50),&[1],0);
        f.push("boss-cleared",Fixture::at(5,11,51),&[0,1,2],0);
        let (leader,striker,boss)=(f.name(0),f.name(1),f.content.bosses[0].name.clone());
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let check=|line:String|{
            let page=rendered(vec![surface("world","front page","The front page",&[line])]);
            boss_credit(&record,&page,&mut Examples::default())
        };
        assert_eq!(check(format!("{leader} brought down {boss} at Illfang's Chamber.")),(1,1),"the leader did not strike last");
        assert_eq!(check(format!("{striker} struck the last blow and brought down {boss} at Illfang's Chamber, in the company {leader} led.")),(0,1));
        assert_eq!(check(format!("{leader} fell at Illfang's Chamber.")),(0,0),"a line that credits nobody is not read");
    }

    #[test]
    fn standing_over_the_dead_needs_to_be_where_and_when_they_died() {
        let mut f=fixture();
        let death=f.push("death",Fixture::at(4,9,0),&[1],0);
        f.die(1,Fixture::at(4,9,0),death);
        f.push("grief",Fixture::at(4,9,5),&[2,1],0);
        f.push("grief",Fixture::at(7,9,5),&[3,1],1);
        let (near,far,dead)=(f.name(2),f.name(3),f.name(1));
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let check=|day:u32,who:&str|{
            let page=rendered(vec![surface("world","gazette","Gazette",&[format!("Day {day}, Somewhere: {who} stood over {dead}, and for a while said nothing.")])]);
            stood_over(&record,&page,&mut Examples::default())
        };
        assert_eq!(check(4,&near),(0,1),"the same place, the same morning");
        assert_eq!(check(7,&far),(1,1),"three days later and in another town");
    }

    #[test]
    fn a_comeback_may_find_its_nerve_again_only_where_nerve_was_mended() {
        let mut f=fixture();
        f.push("nerve-mended",Fixture::at(6,10,0),&[2],0);
        let (mended,other)=(f.name(2),f.name(3));
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let check=|who:&str|{
            let page=rendered(vec![surface("world","thread","The matter of someone",&[format!("Day 6: {who} won the fight at Somewhere after it had gone against them, and found their nerve again.")])]);
            comebacks(&record,&page,&mut Examples::default())
        };
        assert_eq!(check(&mended),(0,1));
        assert_eq!(check(&other),(1,1),"nobody's nerve was recorded mended");
        let page=rendered(vec![surface("world","thread","The matter of someone",&[format!("Day 6: {mended} won the fight at Somewhere after it had gone against them.")])]);
        assert_eq!(comebacks(&record,&page,&mut Examples::default()),(0,0),"a comeback that claims no nerve claims nothing");
    }

    #[test]
    fn a_level_and_a_death_on_one_breath_are_found() {
        let page=rendered(vec![surface("world","thread","The death of someone",&["Day 27: Lind reached a new level on day 27 and died on day 27.".into(),"Day 27: Kibaou reached a new level.".into(),"Day 27: Lind died.".into()])]);
        assert_eq!(level_then_death(&page,&mut Examples::default()),(1,2));
    }

    #[test]
    fn two_chapters_of_one_title_and_one_story_under_two_titles_are_found() {
        let mut f=fixture();
        let a=f.push("death",Fixture::at(3,6,54),&[1],0);
        let b=f.push("death",Fixture::at(4,6,54),&[2],0);
        let (first,second)=(format!("Day 3: {}",f.first(a)),format!("Day 4: {}",f.first(b)));
        let title=format!("The loss of {}",f.name(1));
        let names=f.names;
        let world=Record::new("world",&f.world,&f.content,&names);
        let floor=Record::new("floor-1",&f.world,&f.content,&names);
        let doubled=rendered(vec![surface("world","thread",&title,&[first.clone()]),surface("world","thread",&title,&[second.clone()])]);
        assert_eq!(title_clashes(&[world],&doubled,&mut Examples::default()),(1,2,0,0));
        let world=Record::new("world",&f.world,&f.content,&names);
        let two_tabs=rendered(vec![surface("world","thread",&title,&[first.clone()]),surface("floor-1","thread","The matter of someone",&[first])]);
        assert_eq!(title_clashes(&[world,floor],&two_tabs,&mut Examples::default()),(0,2,1,1),"one story, two titles");
    }

    #[test]
    fn the_chronicles_own_sentences_are_held_to_the_chronicle() {
        let mut f=fixture();
        // A boss falls to a leader and two others, one of whom was already dead; another falls to a leader alone.
        let fell=Fixture::at(5,12,0);
        let cleared=f.push("boss-cleared",fell,&[0,1,2],0);
        f.die(1,SimTime(fell.0-60),cleared);
        f.push("boss-cleared",Fixture::at(6,12,0),&[3],0);
        // A grief told as standing over the dead: once where they died, once three days and a town away.
        let death=f.push("death",Fixture::at(4,9,0),&[4],0);
        f.die(4,Fixture::at(4,9,0),death);
        // A kind words itself by the event's place in the chronicle, so two of each are told.
        let mut griefs=Vec::new();
        for _ in 0..2 {griefs.push((true,f.push("grief",Fixture::at(4,9,5),&[5,4],0)));}
        for _ in 0..2 {griefs.push((false,f.push("grief",Fixture::at(7,9,5),&[5,4],1)));}
        let near_wordings=griefs.iter().filter(|(near,at)|*near&&f.first(*at).contains(" stood over ")).count();
        let far_wordings=griefs.iter().filter(|(near,at)|!*near&&f.first(*at).contains(" stood over ")).count();
        assert!(near_wordings>0&&far_wordings==0,"the wording that stands over the dead is chosen only where the mourner was at the death");
        // A comeback that finds its nerve again, with nerve mended for one of two comebacks.
        f.push("fight-comeback",Fixture::at(8,10,0),&[2],0);
        f.push("nerve-mended",Fixture::at(8,10,1),&[2],0);
        f.push("fight-comeback",Fixture::at(9,10,0),&[3],0);
        let names=f.names;
        let record=Record::new("world",&f.world,&f.content,&names);
        let claims=chronicle_claims(&record);
        assert_eq!(claims.beside,(1,2),"one of the two who stood beside was dead before the boss fell");
        assert_eq!(claims.company,(1,2),"a boss that fell to one person fell to no company");
        assert_eq!(claims.over,(far_wordings,near_wordings+far_wordings),"standing over is false only where the death was elsewhere");
        assert_eq!(claims.nerve,(0,0),"a comeback says nothing of nerve, whether or not nerve was mended");
    }

    #[test]
    fn a_roster_counts_those_it_links_and_those_it_counts_and_not_the_dead() {
        let link=|target:&str,label:&str|super::super::html::Link {target:target.into(),label:label.into(),in_chip:false,..Default::default()};
        let block=|text:&str,links:Vec<super::super::html::Link>|Block {tag:"p".into(),text:text.into(),links,..Block::default()};
        let row=block("Dale died in West Field. Dynamm, Issin and Klein mourned them.",vec![link("p1","Dale"),link("l4","West Field"),link("p2","Dynamm"),link("p3","Issin"),link("p4","Klein")]);
        assert_eq!(roster(&row,"mourned","p1"),Some(3));
        let capped=block("Dynamm, Issin and 20 others mourned them.",vec![link("p2","Dynamm"),link("p3","Issin")]);
        assert_eq!(roster(&capped,"mourned","p1"),Some(22));
        let worded=block("Dynamm, Issin and twelve others mourned them.",vec![link("p2","Dynamm"),link("p3","Issin")]);
        assert_eq!(roster(&worded,"mourned","p1"),Some(14));
        assert_eq!(roster(&block("Nobody came.",Vec::new()),"mourned","p1"),None);
    }
    /// Every surface that says what killed someone is held to the cause the death cites, not to a trap earlier in the same outing.
    #[test]
    fn a_surface_naming_a_cause_the_death_does_not_cite_is_found() {
        use a2_protocol::{Reason,ReasonRef};
        let mut f=fixture();
        let trap=f.push("trap-sprung",Fixture::at(3,6,40),&[1],0);
        let fought=f.push("fight-fought",Fixture::at(3,6,50),&[1,2],0);
        let (trap_id,fought_id)=(f.world.chronicle[trap].id,f.world.chronicle[fought].id);
        f.world.chronicle[fought].reasons.push(Reason {reference:ReasonRef::Event(trap_id),weight:100});
        let death=f.push("death",Fixture::at(3,6,54),&[1],0);
        f.world.chronicle[death].reasons.push(Reason {reference:ReasonRef::Event(fought_id),weight:100});
        f.die(1,Fixture::at(3,6,54),death);
        let monster=f.content.monsters[0].name.clone();
        let dead=f.name(1);
        let page=rendered(vec![
            surface("library","player sheet","p1",&[format!("Day 3 · A {monster} killed them in West Field.")]),
            surface("world","monument","monument",&[format!("{dead} fell to a {monster} in West Field at 06:54 on day 3.")]),
            surface("library","player sheet","p1",&["Day 3 · Died in West Field of a trap nobody saw.".to_owned()]),
        ]);
        let names=f.names;
        let mut examples=Examples::default();
        assert_eq!(death_causes(&f.world,&f.content,&page,&names,&mut examples),(1,3),"the life that names the trap is the one wrong of three: {:?}",examples.first);
    }

}

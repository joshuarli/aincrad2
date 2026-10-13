//! What a tab says to be read: the stories listed against the days they covered, the gazette told a day at a time, and the small
//! forms the day strips of the Monument and of the small wonders share. Each is built from what the page already holds.
use minijinja::{context,Value};
use a2_base::SimTime;
use a2_base::time::{MINUTES_PER_DAY,T0_MINUTE_OF_DAY};
use a2_base::ids::{EventId,LocationId,PlayerId};
use a2_content::runtime::ChronicleName;
use super::assets::html;
use super::sheets::{Ctx,Ref};
use super::{escape,rich_in,Chapter,Shown,Tab};

/// The days a figure of one tab is laid out over, from the first day the tab tells to the last day of its world. A mark is placed by the
/// days since the first, so that a floor's tab, which starts late in the run, fills its strip as the world's tab does.
pub(super) struct Axis {first:u32,last:u32}

impl Axis {
    pub(super) fn new(since:Option<SimTime>,end:SimTime)->Self {
        let first=since.map_or(0,|time|time.day());
        Self {first,last:end.day().max(first+1)}
    }
    /// The days a tab's stretch covers, for a section builder that has its context and the start of its scope.
    pub(super) fn of(ctx:&Ctx,since:Option<SimTime>)->Self {Self::new(since,ctx.saved.world.time)}
    pub(super) fn span(&self)->u32 {self.last-self.first}
    /// How many days of the stretch lie between its first day and `day`, which is not before it.
    pub(super) fn from_first(&self,day:u32)->u32 {day.saturating_sub(self.first)}
    /// A moment as days from the first day, in hundredths, as the markup says them. The run's clock starts part way through day 0, so
    /// a moment's day is read from the clock and a day is counted from its midnight.
    pub(super) fn at(&self,time:SimTime)->String {
        let hundredths=(u64::from(time.0)+u64::from(T0_MINUTE_OF_DAY))*100/u64::from(MINUTES_PER_DAY);
        let first=u64::from(self.first)*100;
        let hundredths=hundredths.saturating_sub(first).min(u64::from(self.span())*100);
        format!("{}.{:02}",hundredths/100,hundredths%100)
    }
    /// The numbered days under a strip: every `step` days from the first multiple of it, as day numbers with their place on the strip.
    /// `most` is the number of labels the strip has room for.
    pub(super) fn ticks(&self,most:u32)->Vec<Value> {
        let step=[1u32,2,5,10,20,50,100,200,500].into_iter().find(|step|self.span().div_ceil(*step)<=most).unwrap_or(1000);
        let mut at=self.first.div_ceil(step)*step;
        let mut ticks=Vec::new();
        while at<=self.last {
            ticks.push(context! {day=>at,at=>at-self.first});
            at+=step;
        }
        ticks
    }
}

/// How a span of days is placed on a strip: where it begins and where it ends, in days from the first, the end half a day on where it is
/// a single day, so that it draws as a mark.
fn extent(axis:&Axis,first:u32,last:u32)->(String,String) {
    let begin=axis.from_first(first);
    let end=axis.from_first(last);
    (begin.to_string(),if end>begin {end.to_string()} else {format!("{begin}.5")})
}

impl Ctx<'_> {
    /// The stories of a tab as rows: its title, the days it covered as a bar on the tab's days, and the place most of it was at.
    pub(super) fn stories_rows(&self,tab:&Tab,chapters:&[Chapter],order:&[usize],link:&dyn Fn(usize)->Option<String>)->Value {
        let axis=Axis::of(self,tab.since.map(|fall|fall.time));
        let rows:Vec<Value>=order.iter().filter_map(|&index|{
            let anchor=link(index)?;
            let chapter=&chapters[index];
            let (place,first,last)=self.span_of(chapter);
            let (begin,end)=extent(&axis,first,last);
            Some(context! {title=>chapter.title.clone(),anchor,begin,end,place=>place.map(|place|super::assets::html(self.mention(Ref::Location(place))))})
        }).collect();
        context! {rows,span=>axis.span(),ticks=>axis.ticks(3)}
    }

    /// The gazette's towns as days, the latest first: each day holds the towns that had something told, in the order the rows came.
    /// `rows` come day by day, each town in its order, as the day, the town's markup and its sentences.
    pub(super) fn gazette_days(&self,rows:Vec<(Value,LocationId,u32)>)->Vec<Value> {
        let mut days:Vec<(u32,Vec<Value>)>=Vec::new();
        for (row,_,day) in rows {
            match days.last_mut() {
                Some((last,towns)) if *last==day=>towns.push(row),
                _=>days.push((day,vec![row])),
            }
        }
        days.into_iter().rev().map(|(day,towns)|context! {day,towns}).collect()
    }
}

/// Which stories a tab lists and in what order: the front page first, then the rest in the order the tab tells them.
pub(super) fn listed(front_page:Option<usize>,stories:&[usize])->Vec<usize> {front_page.into_iter().chain(stories.iter().copied()).collect()}

/// Removes the token that offers a line's why, which a chapter's sheet does not carry as a mark of its own.
fn without_why(text:&str)->String {
    let mut out=String::with_capacity(text.len());
    for (at,part) in text.split('\0').enumerate() {
        match at%2 {
            0=>out.push_str(part),
            _ if part.starts_with('Y')=>{},
            _=>{out.push('\0');out.push_str(part);out.push('\0');},
        }
    }
    out
}

/// A line and the chapter it points on to: the front page ends the line of a story with "More: {chapter}.".
fn split_more(text:&str)->(String,Option<String>) {
    if let Some(at)=text.rfind(" More: \0H") {
        let token=&text[at+" More: ".len()..];
        if let Some(token)=token.strip_suffix('.').filter(|token|token.ends_with('\0')&&token.matches('\0').count()==2) {
            return (text[..at].to_owned(),Some(token.to_owned()));
        }
    }
    (text.to_owned(),None)
}

/// The tokens of a text that name something of one kind (`P` a person, `D` a death sheet, `C` a way of life), with their words.
fn tokens_of<'t>(text:&'t str,kind:char)->impl Iterator<Item=(u32,Option<&'t str>)>+'t {
    text.split('\0').skip(1).step_by(2).filter_map(move |token|{
        let rest=token.strip_prefix(kind)?;
        let (id,label)=match rest.split_once(':') {Some((id,label))=>(id,Some(label)),None=>(rest,None)};
        Some((id.parse().ok()?,label))
    })
}

/// The day a line says of itself ("Day 25: ", "Day 25, at night: ") and what is left of it, where it says one.
fn said_day(text:&str)->(Option<u32>,&str) {
    let Some(rest)=text.strip_prefix("Day ") else {return (None,text);};
    let digits=rest.chars().take_while(char::is_ascii_digit).count();
    let Ok(day)=rest[..digits].parse::<u32>() else {return (None,text);};
    let after=&rest[digits..];
    let tail=after.strip_prefix(": ").or_else(||after.strip_prefix(", ").and_then(|tail|tail.split_once(": ")).filter(|(when,_)|!when.contains('\0')).map(|(_,tail)|tail));
    match tail {Some(tail)=>(Some(day),tail),None=>(None,text)}
}

fn capital(text:&str)->String {
    let mut letters=text.chars();
    letters.next().map_or_else(String::new,|first|first.to_uppercase().chain(letters).collect())
}

/// How the lines of "Also this stretch" are grouped: what kind of thing each says.
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum Kind {Dealings,NewWay,Bands,Other}

impl Ctx<'_> {
    fn event_of(&self,id:EventId)->Option<&a2_sim::state::ChronicleEvent> {self.saved.world.chronicle.get(id.index()).filter(|event|event.id==id)}
    /// Whether any event of some evidence is one of the named kinds of the pack's chronicle.
    fn evidence_named(&self,evidence:&[EventId],names:&[ChronicleName])->bool {
        evidence.iter().filter_map(|id|self.event_of(*id)).any(|event|self.saved.content.runtime.chronicle_name(event.kind).is_some_and(|name|names.contains(&name)))
    }
    /// What kind of thing a line of "Also this stretch" tells, from the events it rests on.
    fn kind_of_line(&self,evidence:&[EventId])->Kind {
        let world=&self.saved.world;
        let Some(first)=evidence.iter().find_map(|id|self.event_of(*id)) else {return Kind::Other;};
        let named=self.saved.content.runtime.chronicle_name(first.kind);
        let family=world.telling.family(first.kind);
        match named {
            Some(ChronicleName::CareerChange) if first.time.day()==0=>Kind::NewWay,
            Some(ChronicleName::Stole|ChronicleName::Robbed)=>Kind::Dealings,
            _ if matches!(family,"love"|"rescue")=>Kind::Dealings,
            _ if self.saved.content.chronicle_kinds[first.kind.index()].name=="guild-registered"=>Kind::Bands,
            _=>Kind::Other,
        }
    }
    /// The stress a line says a person's rose to, where it rests on the event that records it.
    fn stress_of(&self,evidence:&[EventId])->Option<i32> {
        evidence.iter().filter_map(|id|self.event_of(*id)).find(|event|self.saved.content.chronicle_kinds[event.kind.index()].name=="nerve-strained").map(|event|event.value)
    }
    /// How many of the world's people mourned someone, as a share of all of them.
    fn mourning_share(&self,who:PlayerId)->Option<usize> {
        let mourners=self.run().cards.get(&who)?.mourners;
        let people=self.saved.world.players.len().max(1);
        Some((mourners*100/people).min(100))
    }

    /// A chapter as the template draws it, in the form its lines call for.
    pub(super) fn chapter_value(&self,tab:&Tab,index:usize,chapter:&Chapter,chapters:&[Chapter],link:&dyn Fn(usize)->Option<String>)->Value {
        let anchor=tab.anchor(index);
        let title=chapter.title.clone();
        if chapter.table {
            if let Some(rows)=super::gazette_rows(self,chapter,link) {
                let days=rows.iter().map(|row|row.2).collect::<std::collections::BTreeSet<_>>().len();
                let towns=rows.iter().map(|row|row.1).collect::<std::collections::BTreeSet<_>>().len();
                let headline=chapter.headline.clone().unwrap_or_else(||super::told_template(tab,"sheet-gazette-lede",&[("{days}",super::told_counted(tab,"sheet-gazette-days",days,&[])),("{towns}",super::told_counted(tab,"sheet-gazette-towns",towns,&[]))]));
                return context! {anchor,title,form=>"gazette",headline,days=>self.gazette_days(rows)};
            }
        }
        let telling=&tab.saved.world.telling;
        if telling.template("front-title").is_some_and(|template|template.text==chapter.title) {return self.front_chapter(tab,anchor,chapter,chapters,link);}
        if super::story_cards::also_title(tab)==chapter.title {return self.also_chapter(anchor,chapter,link);}
        match chapter.paragraphs.first().and_then(|first|meta_of(&first.text)) {
            Some(meta)=>return self.story_chapter(anchor,chapter,meta,link),
            None if chapter.paragraphs.iter().any(|paragraph|paragraph.label.is_some())=>return self.loss_chapter(anchor,chapter,link),
            None=>{}
        }
        self.plain_chapter(anchor,chapter,link)
    }

    /// A chapter told paragraph by paragraph, as a record of a stretch is.
    fn plain_chapter(&self,anchor:String,chapter:&Chapter,link:&dyn Fn(usize)->Option<String>)->Value {
        let mut shown=Shown::default();
        let paragraphs:Vec<_>=chapter.paragraphs.iter().enumerate().map(|(at,paragraph)|html(chapter.heads.iter().find(|(head,_)|*head==at).map_or(String::new(),|(_,head)|format!("<h3>{}</h3>",escape(head)))+&super::paragraph_html(self,paragraph,&mut shown,link))).collect();
        context! {anchor,title=>chapter.title.clone(),form=>"plain",headline=>chapter.headline.clone(),paragraphs}
    }

    /// The front page: the stories told first, each with the chapter that tells it whole, then others in the news.
    fn front_chapter(&self,tab:&Tab,anchor:String,chapter:&Chapter,chapters:&[Chapter],link:&dyn Fn(usize)->Option<String>)->Value {
        let mut shown=Shown::default();
        let (mut lede,mut leads,mut news)=(None,Vec::new(),Vec::new());
        for paragraph in &chapter.paragraphs {
            let text=without_why(&paragraph.text);
            // The two lines that introduce what follows say what the sheet's own headings say.
            if paragraph.evidence.is_empty()&&text.ends_with(':') {
                if lede.is_none()&&leads.is_empty()&&news.is_empty() {lede=Some(rich_in(self,&format!("{}.",text.trim_end_matches(':')),link));}
                continue;
            }
            let chips=self.chips(&paragraph.evidence,&mut shown);
            match split_more(&text) {
                (said,Some(more))=>leads.push(context! {said=>html(rich_in(self,&said,link)),more=>html(rich_in(self,&more,link)),tags=>html(chips)}),
                (said,None)=>news.push(context! {said=>html(rich_in(self,&said,link)),tags=>html(chips)}),
            }
        }
        let rest=chapters.iter().position(|other|other.title==super::story_cards::also_title(tab)).and_then(link);
        context! {anchor,title=>chapter.title.clone(),form=>"front",lede=>lede.map(html),leads,news,rest}
    }

    /// A story's chapter: where, when and who as facts; the lead; its dated lines; then each reason and cost under its own heading.
    fn story_chapter(&self,anchor:String,chapter:&Chapter,meta:Meta,link:&dyn Fn(usize)->Option<String>)->Value {
        let mut shown=Shown::default();
        let raid=chapter.paragraphs.iter().any(|paragraph|self.evidence_named(&paragraph.evidence,&[ChronicleName::RaidAnnounced,ChronicleName::RaidFormed,ChronicleName::BossAttempt,ChronicleName::BossCleared]));
        let mut facts=vec![
            context! {label=>"Where",value=>html(format!("{}{}",rich_in(self,&meta.place,link),meta.floor.map_or(String::new(),|floor|format!(" <span class=\"detail\">floor {floor}</span>"))))},
            context! {label=>"When",value=>html(escape(&capital(&meta.when)))},
        ];
        if !meta.cast.is_empty() {facts.push(context! {label=>if raid {"Led by"} else {"Who"},value=>html(rich_in(self,&meta.cast,link))});}
        let mut paragraphs=chapter.paragraphs.iter().skip(1);
        let mut lede=None;
        let mut more=None;
        let mut tags=String::new();
        if let Some(lead)=paragraphs.next() {
            let (said,pointer)=split_more(&without_why(&lead.text));
            lede=Some(html(rich_in(self,&said,link)));
            more=pointer.map(|token|html(rich_in(self,&token,link)));
            tags=self.chips(&lead.evidence,&mut shown);
        }
        let mut beats=Vec::new();
        let mut sections:Vec<(String,Vec<Value>)>=Vec::new();
        let mut rest=None;
        for paragraph in paragraphs {
            let text=without_why(&paragraph.text);
            match paragraph.label {
                Some(label)=>{
                    let stress=self.stress_of(&paragraph.evidence);
                    let said=html(rich_in(self,&text,link)+&self.chips(&paragraph.evidence,&mut shown));
                    let line=context! {said,stress};
                    match sections.last_mut() {Some((known,lines)) if known==label=>lines.push(line),_=>sections.push((label.to_owned(),vec![line]))}
                },
                None if paragraph.evidence.is_empty()=>rest=Some(html(rich_in(self,&text,link))),
                None=>{
                    let (day,said)=said_day(&text);
                    beats.push(context! {day,said=>html(rich_in(self,said,link)+&self.chips(&paragraph.evidence,&mut shown))});
                },
            }
        }
        let sections:Vec<Value>=sections.into_iter().map(|(label,lines)|context! {label,lines}).collect();
        context! {anchor,title=>chapter.title.clone(),form=>"story",facts,lede,tags=>html(tags),more,beats,sections,rest}
    }

    /// A loss: who fell and how, then why, how, what it cost and who grieved, each a labelled line.
    fn loss_chapter(&self,anchor:String,chapter:&Chapter,link:&dyn Fn(usize)->Option<String>)->Value {
        let mut shown=Shown::default();
        let (mut ledes,mut tags,mut lines,mut more)=(Vec::new(),String::new(),Vec::<(String,Vec<Value>)>::new(),None);
        let dead=chapter.paragraphs.first().and_then(|first|tokens_of(&first.text,'P').next()).map(|(id,_)|PlayerId(id));
        for paragraph in &chapter.paragraphs {
            let text=without_why(&paragraph.text);
            match paragraph.label {
                Some(label)=>{
                    // How many mourned, drawn as a share of everyone.
                    let mourned=if label=="Grief" {tokens_of(&text,'D').next().and_then(|(id,_)|self.mourning_share(PlayerId(id)))} else {None};
                    let chips=self.chips(&paragraph.evidence,&mut shown);
                    let line=context! {said=>html(rich_in(self,&text,link)),chips=>html(chips),mourned};
                    match lines.last_mut() {Some((known,block)) if known==label=>block.push(line),_=>lines.push((label.to_owned(),vec![line]))}
                },
                None if paragraph.evidence.is_empty()=>{
                    // What else the scene holds is the death sheet's.
                    let said=format!("and {}",text.chars().next().map_or(String::new(),|first|first.to_lowercase().chain(text.chars().skip(1)).collect()));
                    more=Some(html(match dead {Some(who)=>self.mention_as(Ref::Death(who),&said),None=>escape(&said)}));
                },
                None=>{
                    ledes.push(html(rich_in(self,&text,link)));
                    tags.push_str(&self.chips(&paragraph.evidence,&mut shown));
                },
            }
        }
        let lines:Vec<Value>=lines.into_iter().map(|(label,block)|context! {label,block}).collect();
        context! {anchor,title=>chapter.title.clone(),form=>"loss",ledes,tags=>html(tags),lines,more}
    }

    /// What else was told of the stretch, grouped by what each line is: dealings, new ways of life, bands, and the rest.
    fn also_chapter(&self,anchor:String,chapter:&Chapter,link:&dyn Fn(usize)->Option<String>)->Value {
        let mut shown=Shown::default();
        let mut groups:std::collections::BTreeMap<Kind,Vec<(Option<u32>,Value)>>=std::collections::BTreeMap::new();
        // Day 0's choices of a way of life: who chose each, in the order the ways were first met.
        let mut ways:Vec<(String,Vec<String>)>=Vec::new();
        for paragraph in &chapter.paragraphs {
            let text=without_why(&paragraph.text);
            if text.is_empty() {continue;}
            let kind=self.kind_of_line(&paragraph.evidence);
            let (own_day,said)=said_day(&text);
            let day=own_day.or_else(||paragraph.evidence.iter().find_map(|id|self.event_of(*id)).map(|event|event.time.day()));
            if kind==Kind::NewWay {
                if let Some((subject,rest))=said.split_once(" took up a new way to survive, ") {
                    // The way is what the sentence says it was, up to its end.
                    let way=rest.split(['.',':']).next().unwrap_or(rest).trim();
                    if !way.is_empty()&&!way.contains('\0') {
                        let who=rich_in(self,subject,link);
                        match ways.iter_mut().find(|(known,_)|known==way) {Some((_,names))=>names.push(who),None=>ways.push((way.to_owned(),vec![who]))}
                        continue;
                    }
                }
            }
            let kind=if kind==Kind::NewWay {Kind::Other} else {kind};
            let chips=self.chips(&paragraph.evidence,&mut shown);
            groups.entry(kind).or_default().push((day,context! {said=>html(rich_in(self,said,link)+&chips),day}));
        }
        let heads=[(Kind::Dealings,"Thefts, accusations and rescues"),(Kind::Bands,"Bands registered"),(Kind::Other,"Also told")];
        let mut out:Vec<Value>=Vec::new();
        for (kind,head) in heads {
            if kind==Kind::Bands&&!ways.is_empty() {
                out.push(context! {title=>"Day 0, a new way to survive",ways=>ways.iter().map(|(way,names)|context! {way=>capital(way),names=>names.iter().cloned().map(html).collect::<Vec<_>>()}).collect::<Vec<_>>()});
                ways.clear();
            }
            if let Some(mut rows)=groups.remove(&kind) {
                // In the order the days came; a line with no day of its own last.
                rows.sort_by_key(|(day,_)|day.unwrap_or(u32::MAX));
                out.push(context! {title=>head,rows=>rows.into_iter().map(|(_,row)|row).collect::<Vec<_>>()});
            }
        }
        if !ways.is_empty() {out.push(context! {title=>"Day 0, a new way to survive",ways=>ways.iter().map(|(way,names)|context! {way=>capital(way),names=>names.iter().cloned().map(html).collect::<Vec<_>>()}).collect::<Vec<_>>()});}
        context! {anchor,title=>chapter.title.clone(),form=>"also",groups=>out}
    }
}

/// What the header line of a story's card says: where, when and who it is about.
struct Meta {place:String,floor:Option<String>,when:String,cast:String}

/// The header line of a card ("{place}, floor {n} · days {a} to {b} · {people}"), when a paragraph is one.
fn meta_of(text:&str)->Option<Meta> {
    let mut parts=text.splitn(3," · ");
    let (place,when,cast)=(parts.next()?,parts.next()?,parts.next()?);
    if !place.starts_with("\0L")||!(when.starts_with("day ")||when.starts_with("days ")) {return None;}
    let (place,floor)=match place.split_once(", floor ") {Some((place,floor))=>(place,Some(floor.to_owned())),None=>(place,None)};
    Some(Meta {place:place.to_owned(),floor,when:when.to_owned(),cast:cast.to_owned()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strip_numbers_its_days_in_steps_that_fit() {
        let axis=Axis {first:0,last:30};
        let days=|most|axis.ticks(most).iter().map(|tick|tick.get_attr("day").expect("a tick has a day").to_string()).collect::<Vec<_>>();
        assert_eq!(days(3),["0","10","20","30"]);
        assert_eq!(days(6),["0","5","10","15","20","25","30"]);
    }

    #[test]
    fn a_front_line_gives_up_the_chapter_it_points_to() {
        let (said,more)=split_more("\0P1\0 took the floor. More: \0H3:Asuna's march\0.");
        assert_eq!(said,"\0P1\0 took the floor.");
        assert_eq!(more.as_deref(),Some("\0H3:Asuna's march\0"));
        assert_eq!(split_more("A line with no pointer."),("A line with no pointer.".to_owned(),None));
    }

    #[test]
    fn a_line_says_its_own_day_once() {
        assert_eq!(said_day("Day 25: \0P1\0 left."),(Some(25),"\0P1\0 left."));
        assert_eq!(said_day("Day 25, at night: \0P1\0 left."),(Some(25),"\0P1\0 left."));
        assert_eq!(said_day("\0P1\0 left on day 25."),(None,"\0P1\0 left on day 25."));
        assert_eq!(said_day("Day 0\0P1\0 left."),(None,"Day 0\0P1\0 left."));
    }

    #[test]
    fn a_cards_header_line_is_where_when_and_who() {
        let meta=meta_of("\0L9\0, floor 1 · days 5 to 18 · \0P2\0").expect("a header line");
        assert_eq!((meta.place.as_str(),meta.floor.as_deref(),meta.when.as_str(),meta.cast.as_str()),("\0L9\0",Some("1"),"days 5 to 18","\0P2\0"));
        assert!(meta_of("\0P1\0 took the floor · day 4 · nobody").is_none(),"a line that only holds the separator is not a header");
    }

    #[test]
    fn a_why_is_not_carried_as_a_mark_of_its_own() {
        assert_eq!(without_why("\0P1\0 took it.\0Y77\0"),"\0P1\0 took it.");
    }

    #[test]
    fn a_floor_strip_counts_its_days_from_its_first() {
        let axis=Axis {first:20,last:30};
        let ticks=axis.ticks(3);
        assert_eq!(ticks[0].get_attr("day").expect("day").to_string(),"20");
        assert_eq!(ticks[0].get_attr("at").expect("at").to_string(),"0");
        assert_eq!(extent(&axis,22,22),("2".to_owned(),"2.5".to_owned()));
        assert_eq!(extent(&axis,22,26),("2".to_owned(),"6".to_owned()));
    }
}

//! Why it happened: a sheet behind a line of a life story that says what its person was
//! choosing between, and a sheet for every death that walks back from the last blow.
//! `a2_analysis::why` finds the decision and the chain; this words them. What a person
//! was choosing between is told from the decisions kept beside the run; where one was not
//! kept the sheet tells the reasons the event itself records and says so.
use minijinja::{context,Value};
use super::assets::html;
use std::fmt::Write;
use a2_analysis::biography::BiographyLine;
use a2_analysis::why::{self,Believed,Decision,Did};
use a2_base::{SimTime,ids::{ConsiderationId,EventId,PlayerId}};
use a2_content::{ConsiderationArgument,runtime::ChronicleName};
use a2_protocol::{Action,ReasonRef};
use a2_sim::state::{ChronicleEvent,Life};
use super::codex::Term;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::{capital,detail_row,plural};
use super::{escape,proper_name};

/// A minute as a reader finds it on a day: "day 12, 14:30".
fn clock(time:SimTime)->String {let minute=time.minute_of_day();format!("day {}, {:02}:{:02}",time.day(),minute/60,minute%60)}
/// A minute as prose places it: "on the evening of day 12".
fn when_said(time:SimTime)->String {
    let part=match time.minute_of_day()/60 {0..=5=>"before dawn on",6..=11=>"on the morning of",12..=17=>"on the afternoon of",_=>"on the evening of"};
    format!("{part} day {}",time.day())
}
/// The stretch of a day a minute falls in, said of the day it is told on: "that evening".
fn part_of_day(time:SimTime)->&'static str {match time.minute_of_day()/60 {0..=5=>"before dawn that day",6..=11=>"that morning",12..=17=>"that afternoon",_=>"that evening"}}
/// How much of the half day a stay or a plan fills, in tenths of a percent, for its name to be written inside its bar.
const NAME_FROM_TENTHS:i64=140;
/// How long before a death its strip begins: the half day its chain of decisions covers.
const LAST_MINUTES:u32=720;
/// How many events a why's sheet lists as what the event came of and as what came of it: the nearest causes and the most notable effects.
const CAUSES_LISTED:usize=3;
/// How many events of what a why came of and what came of it make it worth a sheet of its own. A why with fewer is told in a line
/// under the statement it explains, where its causes are the lines around it.
const CHAIN_FOR_A_SHEET:usize=3;
/// How many heirs a death's strip of facts names; the rest were left less.
const HEIRS_LISTED:usize=3;
/// How many of the beliefs a decision rested on a sheet lists before it says how many more there were.
const BELIEFS_LISTED:usize=5;
/// A signed figure of a score: "+420", "−35".
fn signed(value:i32)->String {if value<0 {format!("−{}",value.unsigned_abs())} else {format!("+{value}")}}
/// What someone set out to do, in a word or two, from the name of the action.
fn action_said(ctx:&Ctx,action:&Action)->String {
    if let Action::Travel {to}=action {return format!("travel to {}",ctx.mention(Ref::Location(*to)));}
    let name=format!("{action:?}");
    let name=name.split(|letter:char|!letter.is_alphanumeric()).next().unwrap_or_default();
    let mut said=String::new();
    for letter in name.chars() {if letter.is_uppercase()&&!said.is_empty() {said.push(' ');}said.extend(letter.to_lowercase());}
    said
}

/// The decision after position `last` of a chain, which ends the plan that position was in.
fn plans_next<'a>(chain:&[&'a Decision],last:usize)->Option<&'a Decision> {chain.get(last+1).copied()}

/// Whether a row that tells an event has a why to open: someone did it. What the sheet says depends on what is
/// recorded, and where nothing is it says so.
pub(super) fn explains(_world:&a2_sim::World,event:&ChronicleEvent)->bool {!event.actors.is_empty()}
/// Whether the record holds anything to say why an event happened: reasons the event carries, whether the
/// evidence of an act or the causes it followed from.
pub(super) fn has_account(event:&ChronicleEvent)->bool {!event.actors.is_empty()&&!event.reasons.is_empty()}
/// Whether an event is a decision of someone's, scored among their courses and chosen: only
/// then do its recorded reasons say why it was done.
pub(super) fn is_decision(content:&a2_content::Content,event:&ChronicleEvent)->bool {content.chronicle_kinds[event.kind.index()].schema.decided_by.is_some()}

/// The event a line of a life story opens a why on: the first of its evidence that its
/// person did and that records reasons.
pub(super) fn line_event(world:&a2_sim::World,player:PlayerId,line:&BiographyLine)->Option<EventId> {
    line.evidence.iter().copied().find(|id|world.chronicle.get(id.index()).is_some_and(|event|event.actors.first()==Some(&player)&&has_account(event)))
}

impl<'a> Ctx<'a> {
    pub(super) fn event(&self,id:EventId)->&'a ChronicleEvent {&self.saved.world.chronicle[id.index()]}
    /// A consideration in the pack's words for it; one that reads a trait opens the trait.
    fn consideration(&self,id:ConsiderationId)->String {
        let def=&self.saved.content.considerations[id.index()];
        match def.argument {Some(ConsiderationArgument::Trait(held))=>self.mention_as(Term::Trait(held),&def.says),_=>escape(&def.says)}
    }
    /// A method in the pack's words for it: what follows "chose to".
    fn method(&self,id:u16)->String {escape(&self.saved.content.methods[usize::from(id)].says)}
    /// Where a belief came from.
    fn source_said(&self,believed:&Believed)->String {
        let when=believed.learned.map_or(String::new(),|learned|format!(" on day {}",learned.day()));
        match (believed.told_by,believed.read,believed.learned) {
            (Some(by),_,_)=>format!("{}'s word{when}{}",self.mention(Ref::Player(by)),if believed.hops>1 {format!(", at {} removes from whoever saw it",believed.hops)} else {String::new()}),
            (None,true,_)=>self.say_plain("why-row-read-in-a-book",&[("{when}",(when).to_string())]),
            (None,false,Some(_))=>self.say_plain("why-row-their-own-eyes",&[("{when}",(when).to_string())]),
            (None,false,None)=>"no longer held when it was acted on".into(),
        }
    }
    /// One belief a decision rested on: what it was of, what was believed, whether that was so, and whose word it was.
    fn believed_said(&self,believed:&Believed)->Value {
        context! {
            fact=>html(self.fact_said(believed.key)),value=>html(self.fact_value(believed.key,believed.value)),source=>html(self.source_said(believed)),
            so=>match (believed.wrong(),believed.truth) {(Some(true),Some(_))=>"false",(Some(false),_)=>"true",_=>"unknown"},
            truth=>html(believed.truth.map_or(String::new(),|truth|self.fact_value(believed.key,truth))),
        }
    }
    /// The courses a decision scored as one scale: each a dot set by its score between the worst kept and the best, the chosen one
    /// in the accent, with the claim they stand under (how many were open, how many are shown, how far apart the top two were).
    fn score_scale(&self,decision:&Decision)->Option<Value> {
        // One course has nothing to be set beside.
        if decision.options.len()<2 {return None;}
        let chosen=decision.method.map(|method|method.0);
        let (low,high)=decision.options.iter().fold((i32::MAX,i32::MIN),|(low,high),option|(low.min(option.utility),high.max(option.utility)));
        let open=usize::from(decision.open);
        let apart=decision.options[0].utility.abs_diff(decision.options[1].utility);
        let opened=capital(&a2_base::prose::number_word(open));
        let heading=if open<=decision.options.len() {
            format!("{opened} courses were open, as they scored them, the top two {apart} apart")
        } else {
            format!("{opened} courses were open; the {} best as they scored them, the top two {apart} apart",a2_base::prose::number_word(decision.options.len()))
        };
        let at=|utility:i32|if high==low {500} else {a2_base::fixed::mul_div(i64::from(utility)-i64::from(low),1000,i64::from(high)-i64::from(low))};
        Some(context! {
            heading,
            rows=>decision.options.iter().map(|option|{let tenths=at(option.utility);context! {name=>html(self.method(option.id)),score=>option.utility,at=>format!("{}.{}",tenths/10,tenths%10),chosen=>chosen==Some(option.id),shut=>!option.allowed}}).collect::<Vec<_>>(),
        })
    }
    /// The half day before a death as two lanes on one clock: where they were, a bar for each stay tinted by its ground and named where it
    /// is wide enough, and what they chose, a bar for each plan from the first decision that took it up to the next plan's, the close call
    /// in the accent. A plan that has a why opens it. The lanes end at the death.
    fn death_strip(&self,story:&why::DeathStory)->String {
        let saved=self.saved;let (end,start)=(story.at.0,story.at.0.saturating_sub(LAST_MINUTES));
        let span=i64::from((end-start).max(1));
        // Tenths of a percent along the lanes, said as a percentage.
        let at=|minute:u32|{let tenths=a2_base::fixed::mul_div(i64::from(minute.clamp(start,end)-start),1000,span);format!("{}.{}",tenths/10,tenths%10)};
        let share=|from:u32,to:u32|a2_base::fixed::mul_div(i64::from(to.clamp(start,end))-i64::from(from.clamp(start,end)),1000,span);
        let hours=|time:SimTime|format!("{:02}:{:02}",time.minute_of_day()/60,time.minute_of_day()%60);
        let stays:Vec<_>=self.stays(story.player).iter().filter(|stay|stay.to.0>start&&stay.from.0<end).map(|stay|{
            let (from,to)=(stay.from.0.max(start),stay.to.0.min(end));
            let name=self.label(Ref::Location(stay.place));
            context! {
                key=>self.key(Ref::Location(stay.place)),ground=>super::timeline::ground(saved.content.locations[stay.place.index()].kind),
                left=>at(from),wide=>format!("{}.{}",share(from,to).max(1)/10,share(from,to).max(1)%10),named=>share(from,to)>=NAME_FROM_TENTHS,
                reveal=>format!("{name} · {} to {}",hours(SimTime(from)),hours(SimTime(to))),name,
            }
        }).collect();
        // A plan runs from its first decision to the first of the next plan's, and the last to the death.
        let mut plans:Vec<(usize,usize)>=Vec::new();
        for (index,decision) in story.chain.iter().enumerate() {
            match plans.last() {Some((first,_)) if story.chain[*first].method==decision.method=>plans.last_mut().expect("a plan is open").1=index,_=>plans.push((index,index))}
        }
        let last_plan=plans.len().saturating_sub(1);
        let plans:Vec<_>=plans.iter().enumerate().map(|(at_plan,(first,last))|{
            let from=story.chain[*first].time.0;
            let to=plans_next(&story.chain,*last).map_or(end,|next|next.time.0);
            let close=story.close.is_some_and(|close|(*first..=*last).contains(&close));
            // Where the plan's why can be opened: the close call's own decision, and for the plan they died under, the one that sent them.
            let why=if close {story.close.map(|close|story.chain[close])} else {None}.and_then(|decision|self.decision_event(decision)).and_then(|event|self.why_ref(event))
                .or_else(||if at_plan==last_plan {story.pursuing.and_then(|(_,taken)|self.why_ref(taken)).or_else(||self.decision_event(story.chain[*last]).and_then(|event|self.why_ref(event)))} else {None});
            let method=story.chain[*first].method.map_or_else(||"nothing".to_owned(),|method|self.method(method.0));
            context! {
                left=>at(from),wide=>format!("{}.{}",share(from,to).max(1)/10,share(from,to).max(1)%10),close,named=>share(from,to)>=NAME_FROM_TENTHS,
                said=>html(method.clone()),why=>html(why.map_or_else(String::new,|why|self.mention(why))),
                reveal=>format!("day {}, {} to {} · chose to {}",story.chain[*first].time.day(),hours(SimTime(from)),hours(SimTime(to)),method),
            }
        }).collect();
        let axis=[(0,hours(SimTime(start))),(50,hours(SimTime(start+(end-start)/2))),(100,format!("{} †",hours(SimTime(end))))];
        self.assets.render("death-strip.html",context! {
            stays,plans,axis=>axis.iter().map(|(left,said)|context! {left=>*left,said,last=>*left==100}).collect::<Vec<_>>(),
        })
    }
    /// How close the chosen course was to the next best, in a sentence, where the decision weighed more than one.
    fn how_close(&self,decision:&Decision)->Option<String> {
        let (margin,close)=decision.margin()?;
        let other=decision.runner_up()?;
        Some(match (margin>=0,close) {
            (true,false)=>self.say_plain("why-row-it-was-a-clear-choice",&[("{id}",self.method(other.id))]),
            (true,true)=>self.say_plain("why-row-it-was-a-close-call",&[("{id}",self.method(other.id))]),
            (false,_)=>self.say_plain("why-row-to-looked-a-little-better",&[("{id}",self.method(other.id)),("{up}",(if decision.held.is_some_and(|held|held.protected) {", and this one had only just been taken up"} else {""}).to_string())]),
        })
    }
    /// What a kept decision rested on, the beliefs each said true or false where that is known.
    fn beliefs_said(&self,decision:&Decision)->String {
        if decision.beliefs.is_empty() {return String::new();}
        let rest=decision.beliefs.len().saturating_sub(BELIEFS_LISTED);
        self.assets.render("decision.html",context! {
            beliefs=>decision.beliefs.iter().take(BELIEFS_LISTED).map(|believed|self.believed_said(believed)).collect::<Vec<_>>(),
            more_beliefs=>if rest>0 {Some(self.say_counted("sheet-more-unlisted",rest,&[]))} else {None},
        })
    }
    /// One recorded reason as a clause, as markup or as plain words for a tooltip. A belief is
    /// told with what was believed where the decision it rested on was kept, and otherwise
    /// only as something they went by: the event does not hold the value.
    fn reason_clause(&self,reason:&a2_protocol::Reason,decision:Option<&Decision>,plain:bool)->String {
        let content=&self.saved.content;
        let say=|name:&str,values:&[(&str,String)]|if plain {self.say_plain(name,values)} else {self.say_html(name,values)};
        let person=|id:PlayerId|if plain {self.label(Ref::Player(id))} else {self.mention(Ref::Player(id))};
        match &reason.reference {
            ReasonRef::Consideration {id,..}=>say(&format!("reason-{}{}",content.considerations[id.index()].name,if reason.weight<0 {"-against"} else {""}),&[]),
            ReasonRef::Belief(fact)=>{
                let key=a2_sim::state::FactKey::from(fact);
                let about=if plain {self.fact_name(key)} else {self.fact_said(key)};
                match decision.and_then(|decision|decision.beliefs.iter().find(|believed|believed.key==key)) {
                    Some(believed)=>say("reason-belief",&[("{fact}",about),("{value}",if plain {self.fact_value_name(key,believed.value)} else {self.fact_value(key,believed.value)})]),
                    None=>say("reason-belief-held",&[("{fact}",about)]),
                }
            },
            ReasonRef::Memory {about,..}=>say("reason-memory",&[("{other}",person(*about))]),
            ReasonRef::Commitment(promise)=>say("reason-commitment",&[("{day}",self.saved.world.standing.commitments[promise.index()].created.day().to_string())]),
            ReasonRef::Event(cause)=>{
                let cause=self.event(*cause);
                // The plan a decision was made under is the event that recorded taking it up.
                if content.runtime.chronicle_name(cause.kind)==Some(ChronicleName::IntentionChange) {return say("reason-plan",&[("{day}",cause.time.day().to_string())]);}
                let told=if plain {a2_analysis::history::sentence(&self.saved.world,cause,&[])} else {self.told_event(cause)};
                say("reason-event",&[("{day}",cause.time.day().to_string()),("{cause}",told.trim_end_matches('.').to_owned())])
            },
            ReasonRef::Trait(kind)=>{let held=content.traits[kind.index()].name.to_lowercase();say("reason-trait",&[("{trait}",if plain {held} else {escape(&held)})])},
            ReasonRef::Appeal(by)=>say("reason-appeal",&[("{other}",person(*by))]),
            ReasonRef::ExpectedAnswer {of,..}=>say("reason-expected-answer",&[("{other}",person(*of))]),
            ReasonRef::Condition(kind)=>{let held=content.conditions[kind.index()].title.to_lowercase();say("reason-condition",&[("{condition}",if plain {held} else {escape(&held)})])},
            ReasonRef::Impression {impression,about}=>{let says=content.impressions[impression.index()].says.clone();say("reason-impression",&[("{other}",person(*about)),("{impression}",if plain {says} else {escape(&says)})])},
        }
    }
    /// The reasons an event records, in one sentence: what counted for it, then what counted
    /// against. Only a decision's reasons are told: on any other event they are the reasons
    /// of whatever its person was doing then, and say nothing of why this happened.
    fn reasons_said(&self,event:&ChronicleEvent,decision:Option<&Decision>)->String {
        if event.reasons.is_empty()||!is_decision(&self.saved.content,event) {return String::new();}
        let (mut counted_for,mut counted_against)=(Vec::new(),Vec::new());
        let mut figures=Vec::new();
        for reason in &event.reasons {
            if matches!(reason.reference,ReasonRef::Consideration {..}) {figures.push(signed(reason.weight));}
            let said=self.reason_clause(reason,decision,false);
            if reason.weight<0 {counted_against.push(said);} else {counted_for.push(said);}
        }
        let join=|parts:&[String]|match parts {[]=>String::new(),[one]=>one.clone(),[first,second]=>format!("{first} and {second}"),_=>format!("{} and {}",parts[..parts.len()-1].join(", "),parts[parts.len()-1])};
        let sentence=match (counted_for.is_empty(),counted_against.is_empty()) {
            (false,true)=>self.say_html("reasons-for",&[("{for}",join(&counted_for))]),
            (true,false)=>self.say_html("reasons-against",&[("{against}",join(&counted_against))]),
            _=>self.say_html("reasons-both",&[("{for}",join(&counted_for)),("{against}",join(&counted_against))]),
        };
        self.assets.render("reasons.html",context! {sentence=>html(sentence),figures})
    }
    /// The motive digest of an event, read once however many surfaces tell it.
    pub(super) fn digest(&self,event:&a2_sim::state::ChronicleEvent)->std::rc::Rc<a2_analysis::motive::Digest> {
        if let Some(known)=self.digests.borrow().get(&event.id) {return known.clone();}
        let digest=std::rc::Rc::new(self.motive().digest(event));
        self.digests.borrow_mut().insert(event.id,digest.clone());
        digest
    }
    /// Whether the digest of an event has anything to say, which is what makes a row worth a why link.
    pub(super) fn speaks(&self,event:EventId)->bool {
        if let Some(known)=self.speaks.borrow().get(&event) {return *known;}
        let told=self.event(event);
        let speaks=!told.actors.is_empty()&&self.digest(told).speaks();
        self.speaks.borrow_mut().insert(event,speaks);
        speaks
    }
    /// The event a kept decision was made for: the first thing its person is recorded deciding once it was made, within the reach
    /// of a decision, where the record holds one.
    fn decision_event(&self,decision:&Decision)->Option<EventId> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let from=usize::try_from(decision.recorded).expect("a chronicle position fits");
        world.chronicle.get(from..)?.iter().take_while(|event|event.time.0<=decision.time.0+LAST_MINUTES)
            .find(|event|event.actors.first()==Some(&decision.player)&&is_decision(content,event)&&self.decisions.behind(content,event).is_some_and(|behind|behind.time==decision.time&&behind.recorded==decision.recorded))
            .map(|event|event.id)
    }
    /// Whether the why of an event is worth a sheet of its own: it weighed scored courses or recorded reasons, or it has a chain of
    /// causes and effects to list. Any other why is a line under the statement.
    pub(super) fn why_has_sheet(&self,event:EventId)->bool {
        if let Some(known)=self.why_sheets.borrow().get(&event) {return *known;}
        let told=self.event(event);
        let has=self.speaks(event)&&{
            let content=&self.saved.content;
            let decided=is_decision(content,told);
            let weighed=decided&&(!told.reasons.is_empty()||self.decisions.behind(content,told).is_some_and(|decision|!decision.options.is_empty()||!decision.beliefs.is_empty()));
            weighed||{
                let motive=self.motive();
                motive.came_about(told).len().min(CAUSES_LISTED)+motive.what_followed(told,CAUSES_LISTED).len()>=CHAIN_FOR_A_SHEET
            }
        };
        self.why_sheets.borrow_mut().insert(event,has);
        has
    }
    /// The digests of this run's events.
    pub(super) fn motive(&self)->a2_analysis::motive::Motive<'a,'_> {
        let saved=self.saved;
        a2_analysis::motive::Motive::new(&saved.world,&self.decisions,self.ties(),self.notability(),self.cause_index.get_or_init(||self.cause_parts.map_or_else(||a2_analysis::motive::CauseIndex::new(&saved.world),|parts|a2_analysis::motive::CauseIndex::over(&saved.world,parts))))
    }
    /// A list of events told, one row each with its day at the right, for what a sheet's event came of and what came of it.
    fn chain_said(&self,events:&[&ChronicleEvent])->String {
        let rows=events.iter().map(|event|(format!("Day\u{a0}{}",event.time.day()),self.told_event(event),())).collect();
        super::works::fold_alike(rows).into_iter().map(|(day,told,())|detail_row(&told,&day)).collect()
    }
    /// What an event that was no decision does record, where nothing records why it was done:
    /// where and when it happened, and each earlier event or promise it followed from.
    fn recorded_said(&self,event:&ChronicleEvent)->String {
        let join=|parts:&[String]|match parts {[one]=>one.clone(),[first,second]=>format!("{first} and {second}"),_=>format!("{} and {}",parts[..parts.len()-1].join(", "),parts[parts.len()-1])};
        let mut recorded=vec![self.say_html("why-recorded-where",&[("{place}",self.mention(Ref::Location(event.location))),("{when}",clock(event.time))])];
        let causes:Vec<String>=event.reasons.iter().filter_map(|reason|match &reason.reference {
            ReasonRef::Event(cause)=>Some(format!("{}{}",self.told_event(self.event(*cause)).trim_end_matches('.'),match self.why_ref(*cause) {Some(why)=>format!(" {}",self.mention(why)),None=>String::new()})),
            _=>None,
        }).collect();
        if !causes.is_empty() {recorded.push(self.say_html("why-recorded-caused",&[("{causes}",join(&causes))]));}
        for reason in &event.reasons {
            if let ReasonRef::Commitment(promise)=&reason.reference {recorded.push(self.say_html("why-recorded-promise",&[("{day}",self.saved.world.standing.commitments[promise.index()].created.day().to_string())]));}
        }
        self.say_html("why-unrecorded",&[("{recorded}",join(&recorded))])
    }
    /// The one place the page decides whether to offer the why of an event: only when its digest speaks. Every link to a why,
    /// whatever draws it, asks here.
    pub(super) fn why_ref(&self,event:EventId)->Option<Ref> {self.why_has_sheet(event).then_some(Ref::Why(event))}
    /// What follows a statement to say why: the link to its why where that is a sheet, and where it is not, the digest's word on what
    /// drove them as a line of its own. Nothing where the record names no motive.
    pub(super) fn why_mention(&self,event:EventId)->String {
        if let Some(why)=self.why_ref(event) {return self.mention(why);}
        if !self.speaks(event) {return String::new();}
        let digest=self.digest(self.event(event));
        digest.lines.iter().find(|line|line.slot==a2_analysis::motive::Slot::Want).map_or_else(String::new,|line|self.assets.render_inline("inline-why.html",&[("said",&self.told(&line.told.text,&line.told.mentions))]))
    }
    /// The why after a line of the chronicle, where someone did what it tells and their reasons were recorded.
    pub(super) fn why_of(&self,event:&ChronicleEvent)->String {
        let link=self.why_mention(event.id);
        if link.is_empty() {link} else {format!(" {link}")}
    }
    pub(super) fn why_sheet(&self,id:EventId)->Entry {
        let event=self.event(id);let saved=self.saved;
        // The claim is the title: what was done, in plain words.
        let claim=a2_analysis::history::sentence(&saved.world,event,&[]);
        let claim=claim.trim_end_matches('.').to_owned();
        // Only what a person decided has a decision behind it; anything else shows what it followed from.
        let decided=is_decision(&saved.content,event);
        let decision=if decided {self.decisions.behind(&saved.content,event)} else {None};
        let motive=self.motive();
        let digest=self.digest(event);
        let came=motive.came_about(event);
        // The tooltip is the digest's first word on why: what drove them, or else what began it.
        let tip=digest.lines.iter().find(|line|line.slot==a2_analysis::motive::Slot::Want).or(digest.lines.first()).map_or_else(String::new,|line|line.told.text.clone());
        // A run saved without its decisions' scoring is partial in the sheets of decisions, and says so there.
        let unscored=decided&&saved.decisions.is_empty();
        // The way of life and the goal they acted under are the first two steps of a chain that ends in the plan they chose that evening.
        // They are told without the person, who is the sheet's.
        let who=event.actors.first().copied();
        let steps_of=|name:ChronicleName|came.iter().find(|cause|saved.content.runtime.chronicle_name(cause.kind)==Some(name)).copied();
        let (life,goal)=(steps_of(ChronicleName::CareerChange),steps_of(ChronicleName::GoalAdopted));
        let without_person=|cause:&ChronicleEvent|{
            let told=self.told_event(cause);
            let told=who.map_or(told.clone(),|who|told.strip_prefix(&self.mention(Ref::Player(who))).map_or(told.clone(),|rest|rest.trim_start().to_owned()));
            capital(&told)
        };
        let mut chain=Vec::new();
        if let Some(cause)=life {chain.push(context! {label=>"Way of life",said=>html(without_person(cause)),bold=>false});}
        if let Some(cause)=goal {chain.push(context! {label=>"Goal",said=>html(without_person(cause)),bold=>false});}
        let plan=decision.and_then(|decision|decision.method).filter(|_|!chain.is_empty()||decision.is_some_and(|decision|decision.options.len()>=2));
        if let Some(method)=plan {
            // The plan is dated by the evening or day it was chosen on, in relation to the day it was acted on.
            let when=decision.map_or_else(String::new,|decision|if decision.time.day()==event.time.day() {format!(", {}",part_of_day(decision.time))} else {format!(", day {}",decision.time.day())});
            chain.push(context! {label=>format!("Plan{when}"),said=>html(capital(&self.method(method.0))),bold=>true});
        }
        // What came before, but for what the chain says.
        let consumed:Vec<EventId>=[life,goal].into_iter().flatten().map(|cause|cause.id).collect();
        let rest_came:Vec<&ChronicleEvent>=came.iter().copied().take(CAUSES_LISTED).filter(|cause|!consumed.contains(&cause.id)).collect();
        let mut sections=Vec::new();
        let (before,after)=(self.chain_said(&rest_came),self.chain_said(&motive.what_followed(event,CAUSES_LISTED)));
        if !before.is_empty() {sections.push(context! {key=>"came",lead=>"What came before",body=>html(before)});}
        if !after.is_empty() {sections.push(context! {key=>"followed",lead=>"What followed",body=>html(after)});}
        // The kind label's last word: whether the record holds what is said or it was worked out again from a replay.
        let worked_out=digest.lines.iter().any(|line|line.provenance==a2_analysis::motive::Provenance::WorkedOut);
        let lines:Vec<String>=digest.lines.iter().map(|line|self.told(&line.told.text,&line.told.mentions)).chain(decision.and_then(|decision|self.how_close(decision)).map(|close|escape(&close))).collect();
        let body=self.assets.render("why-sheet.html",context! {
            lede=>html(lines.join(" ")),chain,scale=>decision.and_then(|decision|self.score_scale(decision)),sections,
            beliefs=>html(decision.map_or_else(String::new,|decision|self.beliefs_said(decision))),
            reasons=>html(self.reasons_said(event,decision)),recorded=>html(if digest.lines.is_empty() {self.recorded_said(event)} else {String::new()}),
            unscored=>if unscored {Some(self.say_plain("reasons-unscored",&[]))} else {None},
        });
        let eyebrow=format!("{} · {}",self.say_plain("why-row-why-day",&[("{day}",(event.time.day()).to_string())]),if worked_out {"worked out again"} else {"recorded"});
        let subject=event.actors.first().filter(|actor|!saved.world.players[actor.index()].is_alive());
        Entry {kind:"why",eyebrow,title:escape(&claim),tip,body,attrs:subject.map_or_else(String::new,|_|self.data("gone","true"))}
    }

    pub(super) fn death_sheet(&self,id:PlayerId)->Entry {
        let saved=self.saved;let world=&saved.world;let player=&world.players[id.index()];
        let story=why::death_story(world,&saved.content,&self.decisions,id).expect("a death sheet is of someone who died");
        let death=self.run().deaths.iter().find(|death|death.dead==id).expect("the run tells the death of everyone who died");
        let name=self.label(Ref::Player(id));let place=self.mention(Ref::Location(story.place));
        // What happened and what they are remembered for are one paragraph, which does not begin on a name the sheet is already titled by.
        let headline=&self.run().cards[&id].headline;
        let who_first=super::ptok(id);
        let headline=match headline.strip_prefix(&who_first) {
            Some(rest)=>capital(rest.trim_start()),
            None=>headline.clone(),
        };
        let lede=super::rich(self,&headline);
        // Said plainly: whether the death followed from something false, and whose word it was.
        let danger=&story.danger;
        let key=saved.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).map(|kind|a2_sim::state::FactKey {kind,a:u32::from(story.place.0),b:0});
        let level=|value:i32|key.map_or_else(||value.to_string(),|key|self.fact_value(key,value));
        let whose=match (danger.told_by,danger.read) {(Some(by),_)=>format!("{}'s word",self.mention(Ref::Player(by))),(None,true)=>"a book's word".into(),(None,false)=>"their own reading".into()};
        let learned=danger.learned.map_or(String::new(),|learned|self.say_plain("why-row-held-since-day",&[("{day}",(learned.day()).to_string())]));
        let verdict=|untrue:bool,said:String|context! {false=>untrue,said=>html(said)};
        // A belief that was right, or none held, is nothing to say of a death; only one that was false is.
        let verdicts:Vec<_>=match (danger.believed,danger.actual) {
            (Some(believed),Some(actual)) if believed<actual=>vec![verdict(true,self.say_plain("why-row-this-death-followed-from-a",&[("{name}",(name).to_string()),("{place}",(place).to_string()),("{believed}",(level(believed)).to_string()),("{actual}",(level(actual)).to_string()),("{whose}",(whose).to_string()),("{learned}",(learned).to_string())]))],
            _=>Vec::new(),
        };
        let also_wrong:Vec<_>=story.wrong.iter().filter(|wrong|Some(wrong.key)!=key).map(|wrong|self.believed_said(wrong)).collect();
        let obituary=html(self.obituary(&story).unwrap_or_default());
        // What was left and who grieved are a strip of facts: how many mourned and kept wakes, and for each heir the things they were left,
        // as the things themselves, and whoever was left their place.
        let mut facts=Facts::default();
        if !death.mourners.is_empty() {facts=facts.add("Mourned by",death.mourners.len());}
        if !death.wakes.is_empty() {facts=facts.add("Wakes kept",death.wakes.len());}
        let mut by_heir:Vec<(PlayerId,Vec<a2_base::ids::ItemId>)>=Vec::new();
        for (heir,item,_) in &death.heirs {
            match by_heir.iter_mut().find(|(known,_)|known==heir) {Some((_,items))=>items.push(*item),None=>by_heir.push((*heir,vec![*item]))}
        }
        for (heir,items) in by_heir.iter().take(HEIRS_LISTED) {
            facts=facts.add(format!("Left to {}",self.mention(Ref::Player(*heir))),items.iter().map(|item|self.mention_as(Ref::Gear(*item),"")).collect::<String>());
        }
        if let Some((heir,event))=death.home_left_to {
            let home=usize::try_from(world.chronicle[event.index()].value).ok().and_then(|at|saved.content.dwellings.get(at)).map_or_else(||"Home".to_owned(),|home|format!("{} place",proper_name(&home.name)));
            facts=facts.add(escape(&home),self.mention(Ref::Player(heir)));
        }
        let strip=self.death_strip(&story);
        let mut steps=Vec::new();
        let mut step=|said:String|steps.push(context! {said=>html(said)});
        // The page offers a fight or an outing once to a sheet: what the opening or the strip already opened is not offered again, and a
        // step with nothing left to offer is not written.
        let offered=format!("{lede}{obituary}{strip}");
        let new_to_the_sheet=|target:Ref|self.has_sheet(target)&&!offered.contains(&self.say_plain("why-row-data-ref",&[("{key}",(target.key()).to_string())]));
        // The fight and the outing are the chips that open their own sheets, where the page has them: the one line of how it ended.
        let mut ended=Vec::new();
        if let Some(fight)=story.fight.filter(|fight|new_to_the_sheet(Ref::Fight(*fight))) {ended.push(self.mention(Ref::Fight(fight)));}
        if let Some(outing)=story.fight.and_then(|fight|world.expedition_of_fight(fight)).or_else(||world.expedition_of_event(story.event)).filter(|outing|new_to_the_sheet(Ref::Expedition(outing.id))) {ended.push(self.mention(Ref::Expedition(outing.id)));}
        if !ended.is_empty() {step(ended.join(" "));}
        // Who was with them.
        if !story.with.is_empty() {
            step(story.with.iter().map(|(other,did)|format!("{} {}",self.mention(Ref::Player(*other)),match did {Did::Fled=>"left the fight while it was going",Did::LeftThem=>"ran and left them on the ground",Did::Fell=>"died in it too",Did::Stood=>"was there to the end and lived"})).collect::<Vec<_>>().join("; ")+".");
        }
        // What they carried and had run out of.
        let mut carried:Vec<String>=player.apothecary.belt.iter().map(|(item,grade)|self.meta(self.mention(Ref::Graded(*item,*grade)),"on the belt".to_owned())).collect();
        carried.extend(player.inventory.iter().filter(|(kind,_)|saved.content.remedy(**kind).is_some()).map(|(kind,quantity)|format!("{} ×{quantity}",self.mention(Ref::Kind(*kind)))));
        let ran_out=story.ran_out.iter().map(|(kind,event)|self.meta(self.mention(Ref::Kind(*kind)),clock(self.event(*event).time))).collect::<Vec<_>>();
        if !carried.is_empty()||!ran_out.is_empty() {
            let mut said=Vec::new();
            if !carried.is_empty() {said.push(format!("Still on them: {}.",carried.join(" · ")));}
            if !ran_out.is_empty() {said.push(format!("Out of {}.",ran_out.join(" · ")));}
            step(said.join(" "));
        }
        // What they believed of the danger, said only where it is something: a belief of a place that has no level to be wrong about is
        // not, and having judged it rightly, and being sure of it, is no reason for a death.
        if let (Some(believed),Some(actual))=(danger.believed,danger.actual) {
            if actual>0&&believed!=actual {step(self.say_plain("why-row-that-was-it-was-it",&[("{place}",(place).to_string()),("{believed}",(level(believed)).to_string()),("{it}",(self.aside(format!("Held with a confidence of {}",a2_analysis::scales::percent(i64::from(danger.confidence))),match danger.confidence {0..=399=>"and they were far from sure of it",400..=799=>"and they were fairly sure of it",_=>"and they were sure of it"})).to_string())]));}
        }
        // Who mourned them most: the spouse first, then the closest, among everyone who did.
        let mut mourners:Vec<String>=Vec::new();
        if let Some(spouse)=death.spouse.filter(|spouse|death.mourners.contains(&spouse.who)) {mourners.push(format!("{}, their spouse",self.mention(Ref::Player(spouse.who))));}
        mourners.extend(death.named.iter().filter(|other|death.spouse.is_none_or(|spouse|spouse.who!=**other)).map(|other|self.mention(Ref::Player(*other))));
        let onward=if mourners.is_empty() {None} else {
            let list=super::list_and(&world.telling,&mourners);
            Some(if death.mourners.len()>mourners.len() {format!("Mourned by {list} among the {}.",death.mourners.len())} else {format!("Mourned by {list}.")})
        };
        let body=self.assets.render("death-sheet.html",context! {
            lede=>html(lede),obituary,verdicts,also_wrong,facts_rows=>facts.rows(),strip=>html(strip),steps,onward=>onward.map(html),
            unchosen=>if story.chain.is_empty()&&!saved.decisions.is_empty() {"No decision of theirs falls in the half day before: they were following another's lead, or had been set on this since before it."} else {""},
            reasons=>html(self.reasons_said(self.event(story.event),None)),unscored=>if saved.decisions.is_empty() {Some(self.say_plain("reasons-unscored",&[]))} else {None},
        });
        let tip=format!("Day {} · {}{}",story.at.day(),match (story.monster,story.boss) {(Some(monster),_)=>format!("killed by a {}",self.label(Ref::Monster(monster))),(None,Some(boss))=>format!("killed by {}",self.label(Ref::Boss(boss))),(None,None)=>"not in a fight".to_owned()},if story.underrated() {" · followed from a false belief"} else {""});
        Entry {kind:"death",eyebrow:self.say_plain("why-row-death-day",&[("{day}",(story.at.day()).to_string())]),title:name,tip:capital(&tip),body,attrs:self.data("gone","true")}
    }
    /// What they are remembered for, in the telling pack's words: the most notable turn of their life that is no part of its end, and only
    /// where there is one. A wedding, a lord brought down, a rescue or a wonder found is a thing a person is remembered for; a fight lost, a
    /// floor missed, a mourning or a count of what befell them is only what happened. Nothing is said of a life with none.
    fn obituary(&self,story:&why::DeathStory)->Option<String> {
        let id=story.player;
        let reckoning=self.notability();
        let world=&self.saved.world;
        let remembered=|event:&EventId|world.chronicle.get(event.index()).filter(|known|known.id==*event).is_some_and(|known|matches!(self.saved.content.runtime.chronicle_name(known.kind),
            Some(ChronicleName::Wedding|ChronicleName::Widowed|ChronicleName::BossCleared|ChronicleName::Saved|ChronicleName::MomentFound)));
        let known=self.biographies.lines(id).iter().filter(|line|!line.tally&&line.evidence.iter().all(|event|*event!=story.event)&&line.evidence.first().is_some_and(remembered))
            .max_by_key(|line|line.evidence.iter().map(|event|reckoning.parts(event.index()).total()).max().unwrap_or(0))?;
        Some(self.say_html("obit-known",&[("{line}",self.told(&known.text,&known.mentions))]))
    }
    /// What a mention of a why or a death is called where a passage has no words of its own.
    pub(super) fn why_label(&self,target:Ref)->String {
        match target {
            Ref::Why(_)=>"?".into(),
            Ref::Death(id)=>match self.saved.world.players[id.index()].life {Life::Dead {at,..}=>self.say_plain("why-row-died-day",&[("{day}",(at.day()).to_string())]),Life::Alive=>"alive".into()},
            _=>unreachable!("only a why or a death is named here"),
        }
    }
}

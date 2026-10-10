//! Why it happened: a sheet behind a line of a life story that says what its person was
//! choosing between, and a sheet for every death that walks back from the last blow.
//! `a2_analysis::why` finds the decision and the chain; this words them. What a person
//! was choosing between is told from the decisions kept beside the run; where one was not
//! kept the sheet tells the reasons the event itself records and says so.
use minijinja::{context,Value};
use super::assets::html;
use std::fmt::Write;
use a2_analysis::biography::BiographyLine;
use a2_analysis::why::{self,Believed,Decision,Did,Scored};
use a2_base::{SimTime,ids::{ConsiderationId,EventId,PlayerId}};
use a2_content::{ConsiderationArgument,runtime::ChronicleName};
use a2_protocol::{Action,ReasonRef};
use a2_sim::state::{ChronicleEvent,Life};
use super::codex::Term;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::{capital,plural};
use super::{escape,readable};

/// A minute as a reader finds it on a day: "day 12, 14:30".
fn clock(time:SimTime)->String {let minute=time.minute_of_day();format!("day {}, {:02}:{:02}",time.day(),minute/60,minute%60)}
/// A minute as prose places it: "on the evening of day 12".
fn when_said(time:SimTime)->String {
    let part=match time.minute_of_day()/60 {0..=5=>"before dawn on",6..=11=>"on the morning of",12..=17=>"on the afternoon of",_=>"on the evening of"};
    format!("{part} day {}",time.day())
}
/// How wide the drawings of a why and a death are, in their own units.
const PLOT_WIDTH:i64=470;
/// Where a course's name ends in the drawing of the options, and its line of dots begins.
const LABEL:i64=250;
/// How long before a death its strip begins: the half day its chain of decisions covers.
const LAST_MINUTES:u32=720;
/// How many events a why's sheet lists as what the event came of and as what came of it: the nearest causes and the most notable effects.
const CAUSES_LISTED:usize=3;
/// How many events of what a why came of and what came of it make it worth a sheet of its own. A why with fewer is told in a line
/// under the statement it explains, where its causes are the lines around it.
const CHAIN_FOR_A_SHEET:usize=3;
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

/// The same without a link, for a drawing's title.
fn unlinked_action(ctx:&Ctx,action:&Action)->String {
    if let Action::Travel {to}=action {return format!("travel to {}",escape(&ctx.label(Ref::Location(*to))));}
    action_said(ctx,action)
}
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
    /// One scored way of going on as a row: its name, what it came to, and the terms that weighed most.
    fn option_row(&self,option:&Scored,chosen:bool,name:&dyn Fn(u16)->String)->Value {
        context! {chosen,shut=>!option.allowed,name=>html(name(option.id)),score=>option.utility,terms=>option.terms.iter().map(|(id,weight)|html(format!("{} {}",self.consideration(*id),signed(*weight)))).collect::<Vec<_>>()}
    }
    /// The courses a decision scored as dots on one line each, set by score: better to the right.
    fn score_plot(&self,options:&[Scored],chosen:Option<u16>)->Option<Value> {
        // One course has nothing to be set beside.
        if options.len()<2 {return None;}
        let (low,high)=options.iter().fold((i32::MAX,i32::MIN),|(low,high),option|(low.min(option.utility),high.max(option.utility)));
        let x=|utility:i32|if high==low {(LABEL+PLOT_WIDTH)/2} else {LABEL+14+a2_base::fixed::mul_div(i64::from(utility)-i64::from(low),PLOT_WIDTH-LABEL-24,i64::from(high)-i64::from(low))};
        Some(context! {
            width=>PLOT_WIDTH,height=>i64::try_from(options.len()).expect("options fit")*16+6,label=>LABEL,
            rows=>options.iter().enumerate().map(|(index,option)|context! {name=>html(self.method(option.id)),score=>option.utility,chosen=>chosen==Some(option.id),shut=>!option.allowed,x=>x(option.utility),y=>10+i64::try_from(index).expect("options fit")*16}).collect::<Vec<_>>(),
        })
    }
    /// The half day before a death on one line of time: where they were, how their stress
    /// ran, and when they decided, the close call marked. It ends at the death.
    fn death_strip(&self,story:&why::DeathStory)->String {
        let saved=self.saved;let (end,start)=(story.at.0,story.at.0.saturating_sub(LAST_MINUTES));
        let x=|minute:u32|a2_base::fixed::mul_div(i64::from(minute.clamp(start,end)-start),PLOT_WIDTH,i64::from((end-start).max(1)));
        let stays:Vec<_>=self.stays(story.player).iter().filter(|stay|stay.to.0>start&&stay.from.0<end).map(|stay|context! {
            key=>self.key(Ref::Location(stay.place)),ground=>super::timeline::ground(saved.content.locations[stay.place.index()].kind),
            from=>clock(SimTime(stay.from.0.max(start))),to=>clock(SimTime(stay.to.0.min(end))),x=>x(stay.from.0),wide=>(x(stay.to.0)-x(stay.from.0)).max(1),
        }).collect();
        // Stress: the level it stood at going in, then every change to the end.
        let changes=&self.nerve_histories()[story.player.index()].changes;
        let before=changes.iter().rev().find(|line|line.minute<=start).map_or(0,|line|line.after.min(100));
        let y=|stress:u16|2+i64::from(100-stress.min(100))/5;
        let mut path=format!("M0 {}",y(before));let mut last=before;
        for line in changes.iter().filter(|line|line.minute>start&&line.minute<=end) {write!(path,"H{}V{}",x(line.minute),y(line.after)).expect("string write");last=line.after.min(100);}
        write!(path,"H{PLOT_WIDTH}").expect("string write");
        let hours=i64::from((end-start)/60);
        self.assets.render("death-strip.html",context! {
            width=>PLOT_WIDTH,places=>plural(i64::try_from(stays.len()).expect("stays fit"),"place","places"),stays,died=>clock(story.at),
            stress=>context! {before,last,path,trend=>if last>before {"rising"} else if last<before {"easing"} else {"steady"}},
            ticks=>story.chain.iter().enumerate().map(|(index,decision)|context! {close=>story.close==Some(index),x=>x(decision.time.0).clamp(1,PLOT_WIDTH-1),
                said=>html(self.say_plain("why-row-chose-to-then",&[("{time}",(clock(decision.time)).to_string()),("{method}",(decision.method.map_or_else(||"nothing".to_owned(),|method|self.method(method.0))).to_string()),("{action}",(unlinked_action(self,&decision.action)).to_string())]))}).collect::<Vec<_>>(),
            hours=>[hours,hours/2,0].iter().map(|back|context! {x=>PLOT_WIDTH-a2_base::fixed::mul_div(*back,PLOT_WIDTH,hours.max(1)),anchor=>if *back==0 {"end"} else if *back==hours {"start"} else {"middle"},said=>if *back==0 {"death".to_owned()} else {format!("{back} h before")}}).collect::<Vec<_>>(),
        })
    }
    /// What a kept decision weighed: the options, what set the chosen one apart, and the beliefs it rested on.
    fn decision_said(&self,decision:&Decision)->String {
        let mut choice=None;
        if !decision.options.is_empty() {
            let chosen=decision.method.and_then(|method|decision.options.iter().find(|option|option.id==method.0));
            // In words first: what was chosen over what, how clearly, and what decided it. The figures follow.
            let who=self.label(Ref::Player(decision.player));
            let mut said=vec![self.say_plain("why-row-had-open-the-first-thing",&[("{time}",(capital(&when_said(decision.time))).to_string()),("{who}",(who).to_string()),("{courses}",(plural(i64::from(decision.open),"course","courses")).to_string()),("{id}",(chosen.map_or(String::new(),|chosen|format!(" and chose to {}",self.bold(self.method(chosen.id))))).to_string()),("{action}",(action_said(self,&decision.action)).to_string())])];
            let mut figures=Vec::new();
            if let (Some((margin,close)),Some(other),Some(chosen))=(decision.margin(),decision.runner_up(),chosen) {
                let held=decision.held.map_or(0,|held|held.inertia);
                let scores=format!("{} points to {}",chosen.utility,other.utility);
                said.push(match (margin>=0,close) {
                    (true,false)=>self.say_plain("why-row-it-was-a-clear-choice",&[("{id}",(self.method(other.id)).to_string())]),
                    (true,true)=>self.say_plain("why-row-it-was-a-close-call",&[("{id}",(self.method(other.id)).to_string())]),
                    (false,_)=>self.say_plain("why-row-to-looked-a-little-better",&[("{id}",(self.method(other.id)).to_string()),("{up}",(if decision.held.is_some_and(|held|held.protected) {", and this one had only just been taken up"} else {""}).to_string())]),
                });
                figures.push(if margin>=0 {self.say_plain("why-row-the-next-best-to-was",&[("{id}",(self.method(other.id)).to_string()),("{margin}",(margin).to_string()),("{scores}",(scores).to_string())])} else {self.say_plain("why-row-to-scored-points-higher",&[("{id}",(self.method(other.id)).to_string()),("{margin}",(-margin).to_string()),("{scores}",(scores).to_string())])});
                figures.push(self.say_plain("why-row-a-course-already-under-way",&[("{held}",(held).to_string())]));
                if let Some((term,more))=decision.tipped() {
                    said.push(self.say_plain("why-row-what-decided-it-most-was",&[("{term}",(self.consideration(term)).to_string())]));
                    figures.push(self.say_plain("why-row-on-this-alone-the-chosen",&[("{more}",(more).to_string()),("{term}",(self.consideration(term)).to_string())]));
                }
            }
            let options:Vec<_>=decision.options.iter().map(|option|self.option_row(option,decision.method.is_some_and(|method|method.0==option.id),&|id|self.method(id))).collect();
            choice=Some(context! {said=>html(said.join(" ")),plot=>self.score_plot(&decision.options,decision.method.map(|method|method.0)),figures=>html(figures.join(" ")),options});
        }
        if choice.is_none()&&decision.beliefs.is_empty() {return String::new();}
        self.assets.render("decision.html",context! {choice,beliefs=>decision.beliefs.iter().map(|believed|self.believed_said(believed)).collect::<Vec<_>>()})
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
            ReasonRef::Condition(kind)=>{let held=content.conditions[kind.index()].title.to_lowercase();say("reason-condition",&[("{condition}",if plain {held} else {escape(&held)})])},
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
    /// Whether the digest of an event has anything to say, which is what makes a row worth a why link.
    pub(super) fn speaks(&self,event:EventId)->bool {
        if let Some(known)=self.speaks.borrow().get(&event) {return *known;}
        let told=self.event(event);
        let speaks=!told.actors.is_empty()&&self.motive().digest(told).speaks();
        self.speaks.borrow_mut().insert(event,speaks);
        speaks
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
        a2_analysis::motive::Motive::new(&saved.world,&self.decisions,self.ties(),self.notability(),self.cause_index.get_or_init(||a2_analysis::motive::CauseIndex::new(&saved.world)))
    }
    /// The sentences of a digest, each with where it came from.
    fn digest_said(&self,digest:&a2_analysis::motive::Digest)->Vec<Value> {
        use a2_analysis::motive::Provenance;
        digest.lines.iter().map(|line|{
            let (mark,named)=match line.provenance {Provenance::Recorded=>("recorded","The record holds this."),Provenance::WorkedOut=>("worked out again","Read from a replayed decision or from the state the run ended in, not from the event itself.")};
            context! {told=>html(self.told(&line.told.text,&line.told.mentions)),slot=>format!("{:?}",line.slot).to_lowercase(),mark,named}
        }).collect()
    }
    /// What a digest rests on: the natures, the people, the events and the beliefs it used, each once, a line to a kind of thing. A nature is
    /// named and linked, for its sheet says what it is.
    fn rests_said(&self,digest:&a2_analysis::motive::Digest)->Vec<Value> {
        use a2_analysis::motive::Rest;
        let mut kinds:Vec<(&str,Vec<String>)>=Vec::new();
        for rest in &digest.rests_on {
            let (what,said)=match rest {
                Rest::Trait(kind)=>("Trait",self.mention(Ref::Term(Term::Trait(*kind)))),
                Rest::Person(person)=>("Person",self.mention(Ref::Player(*person))),
                Rest::Event(event)=>{let event=self.event(*event);("Event",format!("day {}: {}",event.time.day(),escape(&a2_analysis::history::recorded_sentence(&self.saved.world,event,&[]))))},
                Rest::Promise(promise)=>("Promise",escape(&self.saved.world.promise_words(*promise))),
                Rest::Fact(key)=>("Belief",self.fact_said(*key)),
            };
            match kinds.iter_mut().find(|(known,_)|*known==what) {Some((_,held))=>held.push(said),None=>kinds.push((what,vec![said]))}
        }
        kinds.into_iter().map(|(what,held)|context! {what,said=>html(held.join(if what=="Event" {"<br>"} else {" · "}))}).collect()
    }
    /// A list of events told, one line each with its day, for what a sheet's event came of and what came of it.
    fn chain_said(&self,events:&[&ChronicleEvent])->Vec<Value> {
        events.iter().map(|event|context! {day=>format!("Day {}",event.time.day()),told=>html(self.told_event(event))}).collect()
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
        let digest=self.motive().digest(self.event(event));
        digest.lines.iter().find(|line|line.slot==a2_analysis::motive::Slot::Want).map_or_else(String::new,|line|self.assets.render_inline("inline-why.html",&[("said",&self.told(&line.told.text,&line.told.mentions))]))
    }
    /// The key a drawing's mark opens for an event's why, where it has one.
    pub(super) fn why_key(&self,event:EventId)->Option<String> {self.why_ref(event).map(|why|self.key(why))}
    /// The why after a line of the chronicle, where someone did what it tells and their reasons were recorded.
    pub(super) fn why_of(&self,event:&ChronicleEvent)->String {
        let link=self.why_mention(event.id);
        if link.is_empty() {link} else {format!(" {link}")}
    }
    /// The link a line of a life story ends on: its person's death where the line tells
    /// it, and otherwise the why of the event behind it. Nothing for a line no decision is behind.
    pub(super) fn why_link(&self,player:PlayerId,line:&BiographyLine)->String {
        let Some(event)=line_event(&self.saved.world,player,line) else {return String::new();};
        if self.saved.content.runtime.chronicle_name(self.event(event).kind)==Some(ChronicleName::Death) {
            let key=self.key(Ref::Death(player));
            return self.assets.render_inline("mention.html",&[("class","why"),("key",&key),("kind","death"),("attrs"," aria-label=\"Why\""),("label","?")]);
        }
        self.why_mention(event)
    }
    pub(super) fn why_sheet(&self,id:EventId)->Entry {
        let event=self.event(id);let saved=self.saved;
        let kind=readable(&saved.content.chronicle_kinds[event.kind.index()].name);
        let who=event.actors.first().map_or_else(||"Nobody".to_owned(),|actor|self.label(Ref::Player(*actor)));
        // Only what a person decided has a decision behind it; anything else shows what it followed from.
        let decided=is_decision(&saved.content,event);
        let decision=if decided {self.decisions.behind(&saved.content,event)} else {None};
        let motive=self.motive();
        let digest=motive.digest(event);
        let came=motive.came_about(event);
        // The tooltip is the digest's first word on why: what drove them, or else what began it.
        let tip=digest.lines.iter().find(|line|line.slot==a2_analysis::motive::Slot::Want).or(digest.lines.first()).map_or_else(String::new,|line|line.told.text.clone());
        // A run saved without its decisions' scoring is partial in the sheets of decisions, and says so there.
        let unscored=decided&&saved.decisions.is_empty();
        let body=self.assets.render("why-sheet.html",context! {
            told=>html(self.told_event(event)),
            digest=>self.digest_said(&digest),rests=>self.rests_said(&digest),
            came=>self.chain_said(&came[..came.len().min(CAUSES_LISTED)]),followed=>self.chain_said(&motive.what_followed(event,CAUSES_LISTED)),
            decision=>decision.map(|decision|html(self.decision_said(decision))),
            reasons=>html(self.reasons_said(event,decision)),recorded=>html(if digest.lines.is_empty() {self.recorded_said(event)} else {String::new()}),
            unscored=>if unscored {Some(self.say_plain("reasons-unscored",&[]))} else {None},
        });
        Entry {kind:"why",eyebrow:self.say_plain("why-row-why-day",&[("{day}",(event.time.day()).to_string())]),title:format!("{who}: {kind}"),tip,body,attrs:String::new()}
    }

    /// What killed them, in a clause.
    pub(super) fn killed_by(&self,story:&why::DeathStory)->String {
        match (story.monster,story.boss,story.of) {
            (Some(monster),_,_)=>format!("killed by {}",self.mention_as(Ref::Monster(monster),&format!("a {}",self.label(Ref::Monster(monster))))),
            (None,Some(boss),_)=>format!("killed by {}",self.mention(Ref::Boss(boss))),
            (None,None,Some(cause))=>self.say_plain("why-row-of-what-day-tells",&[("{day}",(self.event(cause).time.day()).to_string()),("{cause}",(self.told_event(self.event(cause))).to_string())]),
            (None,None,None)=>"of a cause the chronicle does not name".to_owned(),
        }
    }
    pub(super) fn death_sheet(&self,id:PlayerId)->Entry {
        let saved=self.saved;let world=&saved.world;let player=&world.players[id.index()];
        let story=why::death_story(world,&saved.content,&self.decisions,id).expect("a death sheet is of someone who died");
        let name=self.label(Ref::Player(id));let place=self.mention(Ref::Location(story.place));
        let _=&place;
        let lede=super::rich(self,&self.run().cards[&id].headline);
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
        let mut steps=Vec::new();
        let mut step=|head:&str,said:String|steps.push(context! {head,said=>html(said)});
        // The fight.
        // The outing they died on tells what led up to the fight and what came of it, where the run still holds it.
        // The page offers a fight or an outing once to a sheet: what the opening, the obituary, the aftermath or the strip already opened is not
        // offered again, and a step with nothing left to offer is not written.
        let (lede,obituary,aftermath,strip)=(lede,html(self.obituary(&story).unwrap_or_default()),html(self.aftermath_said(id)),html(self.death_strip(&story)));
        let offered=format!("{lede}{obituary}{aftermath}{strip}");
        let new_to_the_sheet=|target:Ref|self.has_sheet(target)&&!offered.contains(&self.say_plain("why-row-data-ref",&[("{key}",(target.key()).to_string())]));
        // The fight and the outing are each a row in words, with the chip that opens its own sheet where the page has one.
        let article=|label:String|format!("{} {label}",if a2_base::prose::takes_an(&label) {"an"} else {"a"});
        let enemy=match (story.monster,story.boss) {
            (Some(monster),_)=>Some(self.mention_as(Ref::Monster(monster),&article(self.label(Ref::Monster(monster))))),
            (None,Some(boss))=>Some(self.mention(Ref::Boss(boss))),
            (None,None)=>None,
        };
        if let Some(fight)=story.fight.filter(|fight|new_to_the_sheet(Ref::Fight(*fight))) {
            let chip=self.fight_chips(self.mention(Ref::Fight(fight)));
            step("The fight",match enemy {
                Some(enemy)=>self.say_html("death-step-fight",&[("{enemy}",enemy),("{fight}",chip)]),
                None=>self.say_html("death-step-fight-bare",&[("{fight}",chip)]),
            });
        }
        if let Some(outing)=story.fight.and_then(|fight|world.expedition_of_fight(fight)).or_else(||world.expedition_of_event(story.event)).filter(|outing|new_to_the_sheet(Ref::Expedition(outing.id))) {
            let chip=self.fight_chips(self.mention(Ref::Expedition(outing.id)));
            let count=a2_base::prose::number_word(outing.members.len());
            step("The outing",match (outing.members.len(),outing.leader==id) {
                (1,_)=>self.say_html("death-step-outing-alone",&[("{outing}",chip)]),
                (_,true)=>self.say_html("death-step-outing-led",&[("{count}",count),("{outing}",chip)]),
                (_,false)=>self.say_html("death-step-outing",&[("{leader}",self.mention(Ref::Player(outing.leader))),("{count}",count),("{outing}",chip)]),
            });
        }
        // Who was with them.
        step("Companions",if story.with.is_empty() {"Nobody: they were alone.".to_owned()} else {
            story.with.iter().map(|(other,did)|format!("{} {}",self.mention(Ref::Player(*other)),match did {Did::Fled=>"left the fight while it was going",Did::LeftThem=>"ran and left them on the ground",Did::Fell=>"died in it too",Did::Stood=>"was there to the end and lived"})).collect::<Vec<_>>().join("; ")+"."
        });
        // What they carried and had run out of.
        let mut carried:Vec<String>=player.apothecary.belt.iter().map(|(item,grade)|self.meta(self.mention(Ref::Graded(*item,*grade)),"on the belt".to_owned())).collect();
        carried.extend(player.inventory.iter().filter(|(kind,_)|saved.content.remedy(**kind).is_some()).map(|(kind,quantity)|format!("{} ×{quantity}",self.mention(Ref::Kind(*kind)))));
        let ran_out=story.ran_out.iter().map(|(kind,event)|self.meta(self.mention(Ref::Kind(*kind)),clock(self.event(*event).time))).collect::<Vec<_>>();
        step("Carried",format!("{} {}",if carried.is_empty() {"Nothing to drink or bind with was on them at the end.".to_owned()} else {format!("Still on them at the end: {}.",carried.join(" · "))},if ran_out.is_empty() {"They are not recorded running out of anything in the half day before.".to_owned()} else {format!("They had run out of {}.",ran_out.join(" · "))}));
        // Why they were there: when they came, and what drove the decision that sent them, where its digest speaks.
        let mut there=match (story.arrived,story.on_the_way_from) {
            (Some((at,_)),_)=>self.say_plain("why-row-they-came-to-on",&[("{place}",(place).to_string()),("{at}",(clock(at)).to_string())]),
            (None,Some(from))=>self.say_plain("why-row-they-never-reached-it-they",&[("{Location}",(self.mention(Ref::Location(from))).to_string()),("{place}",(place).to_string())]),
            (None,None)=>self.say_plain("why-row-they-had-not-left-since",&[("{place}",(place).to_string())]),
        };
        if let Some((_,taken))=story.pursuing.filter(|(_,taken)|self.speaks(*taken)) {
            let digest=self.motive().digest(self.event(taken));
            if let Some(line)=digest.lines.iter().find(|line|line.slot==a2_analysis::motive::Slot::Want).or(digest.lines.first()) {
                write!(there," {}",self.told(&line.told.text,&line.told.mentions)).expect("string write");
                if let Some(why)=self.why_ref(taken) {write!(there," {}",self.mention(why)).expect("string write");}
            }
        }
        step("Why there",there);
        // What they believed of the danger.
        // Said only where it is something: a belief of a place that has no level to be wrong about is not.
        // Having judged it rightly, and being sure of it, is no reason for a death.
        if danger.believed.is_some()&&danger.actual.is_some_and(|actual|actual>0&&danger.believed!=Some(actual)) {step("Danger believed",match (danger.believed,danger.actual) {
            (Some(believed),actual)=>self.say_plain("why-row-that-was-it-was-it",&[("{place}",(place).to_string()),("{believed}",(level(believed)).to_string()),("{it}",(self.aside(format!("Held with a confidence of {}",a2_analysis::scales::percent(i64::from(danger.confidence))),match danger.confidence {0..=399=>"and they were far from sure of it",400..=799=>"and they were fairly sure of it",_=>"and they were sure of it"})).to_string()),("{level}",(actual.map_or_else(||"of a danger the pack cannot say".to_owned(),level)).to_string()),("{whose}",(whose).to_string()),("{learned}",(learned).to_string())]),
            (None,_)=>unreachable!("a belief is held"),
        });}
        // The decisions of the half day before, earliest first, and the first that was close.
        // In words: whether any of them was a near thing. The table of them follows.
        let close_said=match story.close.map(|index|story.chain[index]) {
            Some(decision)=>{
                let other=decision.runner_up().expect("a close call has a next best");
                let (margin,_)=decision.margin().expect("a close call has a margin");
                let looked=match margin {0=>"just as good as",margin if margin<0=>"a little better than",_=>"almost as good as"};
                self.say_plain("why-row-the-first-time-another-course",&[("{time}",(when_said(decision.time)).to_string()),("{id}",(self.method(other.id)).to_string()),("{looked}",(looked).to_string()),("{new}",(match decision.tipped() {Some((term,_))=>format!(" What kept them to it was mostly {}.",self.consideration(term)),None=>String::new()}).to_string())])
            },
            None=>"None of their last decisions was a close call: no other course looked nearly as good as the one they were on.".to_owned(),
        };
        // The table keeps the courses that had another to be weighed against; a stretch of the same course scored the same is one row,
        // with the times it began and ended, and what they did in it.
        struct Row {from:SimTime,to:SimTime,close:bool,did:Vec<String>,course:String,next:String,next_score:i32,ahead:String}
        let mut rows:Vec<Row>=Vec::new();
        for (index,decision) in story.chain.iter().enumerate() {
            let (Some(method),Some(other))=(decision.method,decision.runner_up()) else {continue;};
            let (course,next,ahead)=(self.method(method.0),self.method(other.id),decision.margin().map_or_else(||"·".to_owned(),|(margin,_)|signed(margin)));
            let did=action_said(self,&decision.action);
            match rows.last_mut().filter(|row|row.course==course&&row.next==next&&row.next_score==other.utility&&row.ahead==ahead) {
                Some(row)=>{row.to=decision.time;row.close|=story.close==Some(index);if !row.did.contains(&did) {row.did.push(did);}},
                None=>rows.push(Row {from:decision.time,to:decision.time,close:story.close==Some(index),did:vec![did],course,next,next_score:other.utility,ahead}),
            }
        }
        let chain:Vec<_>=rows.iter().map(|row|context! {
            close=>row.close,when=>if row.from==row.to {clock(row.from)} else {format!("{}–{:02}:{:02}",clock(row.from),row.to.minute_of_day()/60,row.to.minute_of_day()%60)},
            did=>html(row.did.join(", ")),course=>html(row.course.clone()),next=>html(row.next.clone()),next_score=>row.next_score,ahead=>row.ahead.clone(),
        }).collect();
        let chain_count=plural(i64::try_from(chain.len()).expect("courses fit"),"course","courses");
        let body=self.assets.render("death-sheet.html",context! {
            lede=>html(lede),obituary,aftermath,verdicts,also_wrong,strip,steps,chain,close_said=>html(close_said),
            has_chain=>!story.chain.is_empty(),chain_count,
            unchosen=>if saved.decisions.is_empty() {""} else {"No decision of theirs falls in the half day before: they were following another's lead, or had been set on this since before it."},
            last_decision=>html(story.chain.last().map_or(String::new(),|last|self.decision_said(last))),
            reasons=>html(self.reasons_said(self.event(story.event),None)),unscored=>if saved.decisions.is_empty() {Some(self.say_plain("reasons-unscored",&[]))} else {None},
            own=>Facts::default().add("Their own sheet",self.mention(Ref::Player(id))).rows(),
        });
        let tip=format!("Day {} · {}{}",story.at.day(),match (story.monster,story.boss) {(Some(monster),_)=>format!("killed by a {}",self.label(Ref::Monster(monster))),(None,Some(boss))=>format!("killed by {}",self.label(Ref::Boss(boss))),(None,None)=>"not in a fight".to_owned()},if story.underrated() {" · followed from a false belief"} else {""});
        Entry {kind:"death",eyebrow:self.say_plain("why-row-death-day",&[("{day}",(story.at.day()).to_string())]),title:self.say_plain("why-row-the-death-of",&[("{name}",(name).to_string())]),tip:capital(&tip),body,attrs:String::new()}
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
    /// What followed a death, as the card of the death tells it on every surface: what was left, who grieved and what changed. The mourners
    /// are a count and the closest few, never a wall of names.
    fn aftermath_said(&self,dead:PlayerId)->String {
        let told=self.run();
        let Some(card)=told.cards.get(&dead) else {return String::new();};
        let mut parts:Vec<String>=[&card.cost,&card.grief,&card.change].into_iter().flatten().map(|line|format!("<p>{}</p>",super::rich(self,line))).collect();
        if parts.is_empty() {parts.push(format!("<p>{}</p>",self.say_html("after-nothing",&[])));}
        parts.join("")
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

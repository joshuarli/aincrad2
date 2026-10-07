//! Why it happened: a sheet behind a line of a life story that says what its person was
//! choosing between, and a sheet for every death that walks back from the last blow.
//! `a2_analysis::why` finds the decision and the chain; this words them. What a person
//! was choosing between is told from the decisions kept beside the run; where one was not
//! kept the sheet tells the reasons the event itself records and says so.
use minijinja::context;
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
/// Whether an event has a why to open: someone did it, and what they were acting on was recorded.
pub(super) fn explains(event:&ChronicleEvent)->bool {!event.actors.is_empty()&&!event.reasons.is_empty()}

/// The event a line of a life story opens a why on: the first of its evidence that its
/// person did and that records reasons.
pub(super) fn line_event(world:&a2_sim::World,player:PlayerId,line:&BiographyLine)->Option<EventId> {
    line.evidence.iter().copied().find(|id|world.chronicle.get(id.index()).is_some_and(|event|event.actors.first()==Some(&player)&&!event.reasons.is_empty()))
}

impl<'a> Ctx<'a> {
    fn event(&self,id:EventId)->&'a ChronicleEvent {&self.saved.world.chronicle[id.index()]}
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
            (None,true,_)=>format!("read in a book{when}"),
            (None,false,Some(_))=>format!("their own eyes{when}"),
            (None,false,None)=>"no longer held when it was acted on".into(),
        }
    }
    /// One belief a decision rested on: what it was of, what was believed, whether that was so, and whose word it was.
    fn believed_said(&self,believed:&Believed)->String {
        let held=self.fact_value(believed.key,believed.value);
        let truth=match (believed.wrong(),believed.truth) {
            (Some(true),Some(truth))=>format!("<span class=\"state\" data-state=\"dead\">false</span> it was {}",self.fact_value(believed.key,truth)),
            (Some(false),_)=>"<span class=\"state\" data-state=\"alive\">true</span>".into(),
            _=>"<span class=\"state\">not known</span> the pack has no way to say what was so".into(),
        };
        format!("{}: believed {held} · {truth} · {}",self.fact_said(believed.key),self.source_said(believed))
    }
    /// One scored way of going on as a row: its name, what it came to, and the terms that weighed most.
    fn option_row(&self,option:&Scored,chosen:bool,name:&dyn Fn(u16)->String)->String {
        let terms=option.terms.iter().map(|(id,weight)|format!("{} {}",self.consideration(*id),signed(*weight))).collect::<Vec<_>>().join(" · ");
        format!("<tr{}><th scope=\"row\">{}{}</th><td class=\"num\">{}</td><td>{}</td></tr>",if chosen {" data-chosen"} else {""},name(option.id),if chosen {" <span class=\"state\" data-state=\"alive\">chosen</span>"} else if !option.allowed {" <span class=\"state\">shut out</span>"} else {""},option.utility,if terms.is_empty() {"nothing counted either way".into()} else {terms})
    }
    /// The courses a decision scored as dots on one line, better to the right: the chosen
    /// one filled, one a gate shut out hollow and faint. The figures are each dot's title.
    fn score_plot(&self,options:&[Scored],chosen:Option<u16>)->String {
        if options.len()<2 {return String::new();}
        let (low,high)=options.iter().fold((i32::MAX,i32::MIN),|(low,high),option|(low.min(option.utility),high.max(option.utility)));
        let x=|utility:i32|if high==low {(LABEL+PLOT_WIDTH)/2} else {LABEL+14+a2_base::fixed::mul_div(i64::from(utility)-i64::from(low),PLOT_WIDTH-LABEL-24,i64::from(high)-i64::from(low))};
        let mut rows=String::new();
        for (index,option) in options.iter().enumerate() {
            let y=10+i64::try_from(index).expect("options fit")*16;
            let state=if chosen==Some(option.id) {" data-chosen"} else if !option.allowed {" data-shut"} else {""};
            write!(rows,"<g class=\"score-row\"{state}><title>{}: scored {}{}</title><text x=\"{LABEL}\" y=\"{}\" text-anchor=\"end\">{}</text><path class=\"tl-rule\" d=\"M{} {y}.5H{}\"/><circle cx=\"{}\" cy=\"{y}\" r=\"4\"/></g>",self.method(option.id),option.utility,if option.allowed {""} else {", shut out"},y+3,self.method(option.id),LABEL+10,PLOT_WIDTH-6,x(option.utility)).expect("string write");
        }
        format!("<figure class=\"score-plot\"><svg class=\"tl-plot\" viewBox=\"0 0 {PLOT_WIDTH} {}\" role=\"img\" aria-label=\"The courses scored, the better further right\">{rows}</svg><figcaption>How good each course looked to them, better to the right. The filled dot is the one they chose.</figcaption></figure>",i64::try_from(options.len()).expect("options fit")*16+6)
    }
    /// The half day before a death on one line of time: where they were, how their stress
    /// ran, and when they decided, the close call marked. It ends at the death.
    fn death_strip(&self,story:&why::DeathStory)->String {
        let saved=self.saved;let (end,start)=(story.at.0,story.at.0.saturating_sub(LAST_MINUTES));
        let x=|minute:u32|a2_base::fixed::mul_div(i64::from(minute.clamp(start,end)-start),PLOT_WIDTH,i64::from((end-start).max(1)));
        let lane=|name:&str,figure:&str,height:i64,said:&str,body:&str|format!("<div class=\"tl-lane\"><span class=\"tl-name\">{name}<small>{figure}</small></span><svg class=\"tl-plot\" viewBox=\"0 0 {PLOT_WIDTH} {height}\" role=\"img\" aria-label=\"{}\">{body}</svg></div>",escape(said));
        let mut out=String::from("<div class=\"timeline life last-hours\">");
        // Where: a band for each stay that reaches into the half day, tinted by its ground.
        let mut body=String::new();let mut places=0;
        for stay in self.stays(story.player).iter().filter(|stay|stay.to.0>start&&stay.from.0<end) {
            places+=1;
            let (x0,x1)=(x(stay.from.0),x(stay.to.0));
            write!(body,"<a class=\"tl-mark\" data-ref=\"{}\" data-kind=\"location\" data-ground=\"{}\" data-note=\"From {} to {}\"><path class=\"tl-band\" d=\"M{x0} 7h{}\"/></a>",self.key(Ref::Location(stay.place)),super::timeline::ground(saved.content.locations[stay.place.index()].kind),clock(SimTime(stay.from.0.max(start))),clock(SimTime(stay.to.0.min(end))),(x1-x0).max(1)).expect("string write");
        }
        write!(body,"<path class=\"tl-died\" d=\"M{} 0v14\"><title>Died {}</title></path>",PLOT_WIDTH-1,clock(story.at)).expect("string write");
        out.push_str(&lane("Where",&plural(places,"place","places"),14,"Where they were in the half day before",&body));
        // Stress: the level it stood at going in, then every change to the end.
        let changes=&self.nerve_histories()[story.player.index()].changes;
        let before=changes.iter().rev().find(|line|line.minute<=start).map_or(0,|line|line.after.min(100));
        let y=|stress:u16|2+i64::from(100-stress.min(100))/5;
        let mut path=format!("M0 {}",y(before));let mut last=before;
        for line in changes.iter().filter(|line|line.minute>start&&line.minute<=end) {write!(path,"H{}V{}",x(line.minute),y(line.after)).expect("string write");last=line.after.min(100);}
        write!(path,"H{PLOT_WIDTH}").expect("string write");
        out.push_str(&lane("Stress",&if last>before {"rising".to_owned()} else if last<before {"easing".to_owned()} else {"steady".to_owned()},24,&format!("Stress from {before} to {last} of 100"),&format!("<path class=\"tl-rule\" d=\"M0 22.5H{PLOT_WIDTH}\"/><path class=\"tl-line\" d=\"{path}\"/>")));
        // Decisions: a tick for each, the close call in the page's warning colour.
        if !story.chain.is_empty() {
            let ticks:String=story.chain.iter().enumerate().map(|(index,decision)|format!("<g class=\"tl-tick\"{}><title>{}: chose to {}, then {}</title><path d=\"M{} 1v12\"/></g>",if story.close==Some(index) {" data-close"} else {""},clock(decision.time),decision.method.map_or_else(||"nothing".to_owned(),|method|self.method(method.0)),unlinked_action(self,&decision.action),x(decision.time.0).clamp(1,PLOT_WIDTH-1))).collect();
            out.push_str(&lane("Decisions",&story.chain.len().to_string(),14,"When they decided what to do",&ticks));
        }
        let hours=i64::from((end-start)/60);
        let mut labels=String::new();
        for back in [hours,hours/2,0] {
            let at=PLOT_WIDTH-a2_base::fixed::mul_div(back,PLOT_WIDTH,hours.max(1));
            write!(labels,"<text x=\"{at}\" y=\"12\" text-anchor=\"{}\">{}</text>",if back==0 {"end"} else if back==hours {"start"} else {"middle"},if back==0 {"death".to_owned()} else {format!("{back} h before")}).expect("string write");
        }
        out.push_str(&lane("","",14,"Hours before the death",&labels));
        out.push_str("</div>");out
    }
    /// What a kept decision weighed: the options, what set the chosen one apart, and the beliefs it rested on.
    fn decision_said(&self,decision:&Decision)->String {
        let mut choice=None;
        if !decision.options.is_empty() {
            let chosen=decision.method.and_then(|method|decision.options.iter().find(|option|option.id==method.0));
            // In words first: what was chosen over what, how clearly, and what decided it. The figures wait behind the disclosure.
            let who=self.label(Ref::Player(decision.player));
            let mut said=vec![format!("{}, {who} had {} open{}; the first thing they did was {}.",capital(&when_said(decision.time)),plural(i64::from(decision.open),"course","courses"),chosen.map_or(String::new(),|chosen|format!(" and chose to <b>{}</b>",self.method(chosen.id))),action_said(self,&decision.action))];
            let mut figures=Vec::new();
            if let (Some((margin,close)),Some(other),Some(chosen))=(decision.margin(),decision.runner_up(),chosen) {
                let held=decision.held.map_or(0,|held|held.inertia);
                let scores=format!("{} points to {}",chosen.utility,other.utility);
                said.push(match (margin>=0,close) {
                    (true,false)=>format!("It was a clear choice over the next best, to {}.",self.method(other.id)),
                    (true,true)=>format!("It was a close call: the next best, to {}, looked almost as good.",self.method(other.id)),
                    (false,_)=>format!("To {} looked a little better, but they stayed with what they had begun: a course already under way is kept unless another is clearly better{}.",self.method(other.id),if decision.held.is_some_and(|held|held.protected) {", and this one had only just been taken up"} else {""}),
                });
                figures.push(if margin>=0 {format!("The next best, to {}, was {margin} points behind ({scores}).",self.method(other.id))} else {format!("To {} scored {} points higher ({scores}).",self.method(other.id),-margin)});
                figures.push(format!("A course already under way is preferred by {held} points."));
                if let Some((term,more))=decision.tipped() {
                    said.push(format!("What decided it most was {}.",self.consideration(term)));
                    figures.push(format!("On this alone the chosen course led by {more} points: {}.",self.consideration(term)));
                }
            }
            let rows:String=decision.options.iter().map(|option|self.option_row(option,decision.method.is_some_and(|method|method.0==option.id),&|id|self.method(id))).collect();
            choice=Some(context! {said=>html(said.join(" ")),plot=>html(self.score_plot(&decision.options,decision.method.map(|method|method.0))),figures=>html(figures.join(" ")),rows=>html(rows)});
        }
        if choice.is_none()&&decision.beliefs.is_empty() {return String::new();}
        self.assets.render("decision.html",context! {choice,beliefs=>decision.beliefs.iter().map(|believed|html(self.believed_said(believed))).collect::<Vec<_>>()})
    }
    /// The reasons an event records: what its first actor was acting on when it happened.
    fn reasons_said(&self,event:&ChronicleEvent)->String {
        if event.reasons.is_empty() {return String::new();}
        let reasons:Vec<_>=event.reasons.iter().map(|reason| {
            // A consideration says under the pointer how much it counted.
            let (said,counted)=match &reason.reference {
                ReasonRef::Consideration {id,..}=>(format!("{} {}",self.consideration(*id),if reason.weight<0 {"weighed against it"} else {"weighed for it"}),signed(reason.weight)),
                ReasonRef::Belief(fact)=>(format!("a belief: {}",self.fact_said(a2_sim::state::FactKey::from(fact))),String::new()),
                ReasonRef::Memory {about,..}=>(format!("a memory of {}",self.mention(Ref::Player(*about))),String::new()),
                ReasonRef::Event(cause)=>(format!("what happened on day {}: {}",self.event(*cause).time.day(),self.told_event(self.event(*cause))),String::new()),
                other=>(escape(&readable(&format!("{other:?}").split(|letter:char|!letter.is_alphanumeric()).next().unwrap_or_default().to_lowercase())),String::new()),
            };
            context! {said=>html(said),counted}
        }).collect();
        self.assets.render("reasons.html",context! {reasons})
    }
    /// The why after a line of the chronicle, where someone did what it tells and their reasons were recorded.
    pub(super) fn why_of(&self,event:&ChronicleEvent)->String {
        if explains(event) {format!(" {}",self.mention(Ref::Why(event.id)))} else {String::new()}
    }
    /// The link a line of a life story ends on: its person's death where the line tells
    /// it, and otherwise the why of the event behind it. Nothing for a line no decision is behind.
    pub(super) fn why_link(&self,player:PlayerId,line:&BiographyLine)->String {
        let Some(event)=line_event(&self.saved.world,player,line) else {return String::new();};
        if self.saved.content.runtime.chronicle_name(self.event(event).kind)==Some(ChronicleName::Death) {
            let key=self.key(Ref::Death(player));
            return format!("<a class=\"why\" data-ref=\"{key}\" data-kind=\"death\">why</a>");
        }
        self.mention(Ref::Why(event))
    }
    pub(super) fn why_sheet(&self,id:EventId)->Entry {
        let event=self.event(id);let saved=self.saved;
        let kind=readable(&saved.content.chronicle_kinds[event.kind.index()].name);
        let who=event.actors.first().map_or_else(||"Nobody".to_owned(),|actor|self.label(Ref::Player(*actor)));
        let decision=self.decisions.behind(&saved.content,event);
        let tip=match decision {
            Some(decision)=>match (decision.method,decision.tipped()) {
                (Some(method),Some((term,_)))=>format!("Chose to {} · decided most by {}",saved.content.methods[method.index()].says,saved.content.considerations[term.index()].says),
                (Some(method),None)=>format!("Chose to {}",saved.content.methods[method.index()].says),
                _=>format!("Decided on {}",clock(decision.time)),
            },
            None=>"Reasons".to_owned(),
        };
        let body=self.assets.render("why-sheet.html",context! {
            told=>html(self.told_event(event)),decision=>decision.map(|decision|html(self.decision_said(decision))),reasons=>html(self.reasons_said(event)),
            unkept=>if saved.decisions.is_empty() {"This run was saved without the scoring of its decisions: only the reasons on the event remain."} else {"A run keeps the scoring of the decisions its page links to, and the one behind this lies further back than an episode reaches, or was another's to make."},
        });
        Entry {kind:"why",eyebrow:format!("Why · day {}",event.time.day()),title:format!("{who}: {kind}"),tip,body,attrs:String::new()}
    }

    /// What killed them, in a clause.
    fn killed_by(&self,story:&why::DeathStory)->String {
        match (story.monster,story.boss,story.of) {
            (Some(monster),_,_)=>format!("killed by {}",self.mention_as(Ref::Monster(monster),&format!("a {}",self.label(Ref::Monster(monster))))),
            (None,Some(boss),_)=>format!("killed by {}",self.mention(Ref::Boss(boss))),
            (None,None,Some(cause))=>format!("of what day {} tells: {}",self.event(cause).time.day(),self.told_event(self.event(cause))),
            (None,None,None)=>"of a cause the chronicle does not name".to_owned(),
        }
    }
    pub(super) fn death_sheet(&self,id:PlayerId)->Entry {
        let saved=self.saved;let world=&saved.world;let player=&world.players[id.index()];
        let story=why::death_story(world,&saved.content,&self.decisions,id).expect("a death sheet is of someone who died");
        let name=self.label(Ref::Player(id));let place=self.mention(Ref::Location(story.place));
        let lede=format!("{} died on {} in {place}, {}.",self.mention(Ref::Player(id)),clock(story.at),self.killed_by(&story));
        // Said plainly: whether the death followed from something false, and whose word it was.
        let danger=&story.danger;
        let key=saved.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).map(|kind|a2_sim::state::FactKey {kind,a:u32::from(story.place.0),b:0});
        let level=|value:i32|key.map_or_else(||value.to_string(),|key|self.fact_value(key,value));
        let whose=match (danger.told_by,danger.read) {(Some(by),_)=>format!("{}'s word",self.mention(Ref::Player(by))),(None,true)=>"a book's word".into(),(None,false)=>"their own reading".into()};
        let learned=danger.learned.map_or(String::new(),|learned|format!(", held since day {}",learned.day()));
        let verdict=|untrue:bool,said:String|context! {false=>untrue,said=>html(said)};
        let mut verdicts=vec![match (danger.believed,danger.actual) {
            (Some(believed),Some(actual)) if believed<actual=>verdict(true,format!("This death followed from a false belief. {name} took {place} for {} and it was {}. It was {whose}{learned}.",level(believed),level(actual))),
            (Some(believed),Some(actual))=>verdict(false,format!("Nothing they believed of the place was false: they took it for {} and it was {}. It was {whose}{learned}.",level(believed),level(actual))),
            (None,Some(actual))=>verdict(false,format!("They held no belief of how dangerous the place was. It was {}.",level(actual))),
            _=>verdict(false,"The pack has no way to say how dangerous the place was.".to_owned()),
        }];
        for wrong in story.wrong.iter().filter(|wrong|Some(wrong.key)!=key) {verdicts.push(verdict(true,format!("In the half day before, they also acted on this: {}.",self.believed_said(wrong))));}
        let mut steps=Vec::new();
        let mut step=|head:&str,said:String|steps.push(context! {head,said=>html(said)});
        // The fight.
        // The outing they died on tells what led up to the fight and what came of it, where the run still holds it.
        let outing=story.fight.and_then(|fight|world.expedition_of_fight(fight)).or_else(||world.expedition_of_event(story.event))
            .map_or(String::new(),|outing|format!(" The outing they were on: <span class=\"fights\">{}</span>",self.mention(Ref::Expedition(outing.id))));
        step("The fight",match story.fight {
            Some(fight)=>format!("Kept blow by blow: <span class=\"fights\">{}</span>",self.mention(Ref::Fight(fight))),
            None=>"Not kept blow by blow: a run keeps the fights it weighs most, and every attempt on a boss.".to_owned(),
        }+&outing);
        // Who was with them.
        step("Companions",if story.with.is_empty() {"Nobody: they were alone.".to_owned()} else {
            story.with.iter().map(|(other,did)|format!("{} {}",self.mention(Ref::Player(*other)),match did {Did::Fled=>"left the fight while it was going",Did::LeftThem=>"ran and left them on the ground",Did::Fell=>"died in it too",Did::Stood=>"was there to the end and lived"})).collect::<Vec<_>>().join("; ")+"."
        });
        // What they carried and had run out of.
        let mut carried:Vec<String>=player.apothecary.belt.iter().map(|(item,grade)|format!("{} <span class=\"meta\">grade {grade}, on the belt</span>",self.mention(Ref::Kind(*item)))).collect();
        carried.extend(player.inventory.iter().filter(|(kind,_)|saved.content.remedy(**kind).is_some()).map(|(kind,quantity)|format!("{} ×{quantity}",self.mention(Ref::Kind(*kind)))));
        let ran_out=story.ran_out.iter().map(|(kind,event)|format!("{} <span class=\"meta\">{}</span>",self.mention(Ref::Kind(*kind)),clock(self.event(*event).time))).collect::<Vec<_>>();
        step("Carried",format!("{} {}",if carried.is_empty() {"Nothing to drink or bind with was on them at the end.".to_owned()} else {format!("Still on them at the end: {}.",carried.join(" · "))},if ran_out.is_empty() {"They are not recorded running out of anything in the half day before.".to_owned()} else {format!("They had run out of {}.",ran_out.join(" · "))}));
        // Why they were there.
        let mut there=match (story.arrived,story.on_the_way_from) {
            (Some((at,_)),_)=>format!("They came to {place} on {}.",clock(at)),
            (None,Some(from))=>format!("They never reached it: they had set out from {} and died on the way to {place}.",self.mention(Ref::Location(from))),
            (None,None)=>format!("They had not left {place} since the first day."),
        };
        if let Some((method,taken))=story.pursuing {write!(there," They had set out to {} on {}{}.",self.method(method.0),clock(self.event(taken).time),if self.event(taken).reasons.is_empty() {String::new()} else {format!(" ({})",self.mention(Ref::Why(taken)))}).expect("string write");}
        step("Why there",there);
        // What they believed of the danger.
        step("Danger believed",match (danger.believed,danger.actual) {
            (Some(believed),actual)=>format!("That {place} was {}, <span title=\"Held with a confidence of {}\">{}</span>; it was {}. It was {whose}{learned}.",level(believed),a2_analysis::scales::percent(i64::from(danger.confidence)),match danger.confidence {0..=399=>"and they were far from sure of it",400..=799=>"and they were fairly sure of it",_=>"and they were sure of it"},actual.map_or_else(||"of a danger the pack cannot say".to_owned(),level)),
            (None,_)=>"They held no belief of its danger.".to_owned(),
        });
        // The decisions of the half day before, earliest first, and the first that was close.
        // In words: whether any of them was a near thing. The table of them waits behind the disclosure.
        let close_said=match story.close.map(|index|story.chain[index]) {
            Some(decision)=>{
                let other=decision.runner_up().expect("a close call has a next best");
                let (margin,_)=decision.margin().expect("a close call has a margin");
                let looked=match margin {0=>"just as good as",margin if margin<0=>"a little better than",_=>"almost as good as"};
                format!("The first time another course came close was {}: to {} looked {looked} what they had set out to do.{}",when_said(decision.time),self.method(other.id),
                    match decision.tipped() {Some((term,_))=>format!(" What kept them to it was mostly {}.",self.consideration(term)),None=>String::new()})
            },
            None=>"None of their last decisions was a close call: no other course looked nearly as good as the one they were on.".to_owned(),
        };
        let chain:Vec<_>=story.chain.iter().enumerate().map(|(index,decision)|context! {
            close=>story.close==Some(index),when=>clock(decision.time),did=>html(action_said(self,&decision.action)),
            course=>html(decision.method.map_or_else(||"nothing".to_owned(),|method|self.method(method.0))),
            next=>html(decision.runner_up().map_or_else(||"nothing else open".to_owned(),|other|self.method(other.id))),next_score=>decision.runner_up().map(|other|other.utility),
            ahead=>decision.margin().map_or_else(||"·".to_owned(),|(margin,_)|signed(margin)),
        }).collect();
        let body=self.assets.render("death-sheet.html",context! {
            lede=>html(lede),verdicts,strip=>html(self.death_strip(&story)),steps,chain,close_said=>html(close_said),
            chain_count=>plural(i64::try_from(story.chain.len()).expect("decisions fit"),"decision","decisions"),
            unchosen=>if saved.decisions.is_empty() {"This run was saved without the scoring of its decisions, so what they chose between in their last half day is not told."} else {"No decision of theirs falls in the half day before: they were following another's lead, or had been set on this since before it."},
            last_decision=>html(story.chain.last().map_or(String::new(),|last|self.decision_said(last))),
            reasons=>html(self.reasons_said(self.event(story.event))),
            own=>Facts::default().add("Their own sheet",self.mention(Ref::Player(id))).rows(),
        });
        let tip=format!("Day {} · {}{}",story.at.day(),match (story.monster,story.boss) {(Some(monster),_)=>format!("killed by a {}",self.label(Ref::Monster(monster))),(None,Some(boss))=>format!("killed by {}",self.label(Ref::Boss(boss))),(None,None)=>"not in a fight".to_owned()},if story.underrated() {" · followed from a false belief"} else {""});
        Entry {kind:"death",eyebrow:format!("Death · day {}",story.at.day()),title:format!("The death of {name}"),tip:capital(&tip),body,attrs:String::new()}
    }
    /// What a mention of a why or a death is called where a passage has no words of its own.
    pub(super) fn why_label(&self,target:Ref)->String {
        match target {
            Ref::Why(_)=>"why".into(),
            Ref::Death(id)=>match self.saved.world.players[id.index()].life {Life::Dead {at,..}=>format!("died day {}",at.day()),Life::Alive=>"alive".into()},
            _=>unreachable!("only a why or a death is named here"),
        }
    }
}

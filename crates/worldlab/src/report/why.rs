//! Why it happened: a sheet behind a line of a life story that says what its person was
//! choosing between, and a sheet for every death that walks back from the last blow.
//! `a2_analysis::why` finds the decision and the chain; this words them. What a person
//! was choosing between is told from the decisions kept beside the run; where one was not
//! kept the sheet tells the reasons the event itself records and says so.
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

/// Whether an event has a why to open: someone did it, and what they were acting on was recorded.
pub(super) fn explains(event:&ChronicleEvent)->bool {!event.actors.is_empty()&&!event.reasons.is_empty()}

/// The event a line of a life story opens a why on: the first of its evidence that its
/// person did and that records reasons.
pub(super) fn line_event(world:&a2_sim::World,player:PlayerId,line:&BiographyLine)->Option<EventId> {
    line.evidence.iter().copied().find(|id|world.chronicle.get(id.index()).is_some_and(|event|event.actors.first()==Some(&player)&&!event.reasons.is_empty()))
}

impl<'a> Ctx<'a> {
    fn event(&self,id:EventId)->&'a ChronicleEvent {&self.saved.world.chronicle[id.index()]}
    /// A consideration under its own name; one that reads a trait opens the trait.
    fn consideration(&self,id:ConsiderationId)->String {
        let def=&self.saved.content.considerations[id.index()];
        match def.argument {Some(ConsiderationArgument::Trait(held))=>self.mention_as(Term::Trait(held),&readable(&def.name)),_=>escape(&readable(&def.name))}
    }
    fn method(&self,id:u16)->String {escape(&readable(&self.saved.content.methods[usize::from(id)].name))}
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
        format!("<tr{}><th scope=\"row\">{}{}</th><td class=\"num\">{}</td><td>{}</td></tr>",if chosen {" data-chosen"} else {""},name(option.id),if chosen {" <span class=\"state\" data-state=\"alive\">chosen</span>"} else if !option.allowed {" <span class=\"state\">shut out</span>"} else {""},option.utility,if terms.is_empty() {"no term weighed".into()} else {terms})
    }
    /// What a kept decision weighed: the options, what set the chosen one apart, and the beliefs it rested on.
    fn decision_said(&self,decision:&Decision)->String {
        let mut out=String::new();
        if !decision.options.is_empty() {
            write!(out,"<h3>What they were choosing between</h3><p class=\"note\">Decided on {}: they went on to {}. {} were open to them; the best are shown, each with its score and the terms that weighed most in it.</p><div class=\"tally-scroll\"><table class=\"tally-table scored\"><thead><tr><th scope=\"col\">Way of going on</th><th scope=\"col\" class=\"num\">Score</th><th scope=\"col\">What weighed</th></tr></thead><tbody>",clock(decision.time),action_said(self,&decision.action),plural(i64::from(decision.open),"way of going on","ways of going on")).expect("string write");
            for option in &decision.options {out.push_str(&self.option_row(option,decision.method.is_some_and(|method|method.0==option.id),&|id|self.method(id)));}
            out.push_str("</tbody></table></div>");
            let mut tipped=Vec::new();
            if let (Some((margin,close)),Some(other))=(decision.margin(),decision.runner_up()) {
                let held=decision.held.map_or(0,|held|held.inertia);
                tipped.push(if margin>=0 {format!("It stood {margin} above {}{}.",self.method(other.id),if close {format!(": close, within the {held} a way in hand is held by")} else {String::new()})}
                    else {format!("It stood {} below {} and kept its place: a way in hand is held against anything within {held}{}.",-margin,self.method(other.id),if decision.held.is_some_and(|held|held.protected) {", and this one was newly taken up"} else {""})});
            }
            if let Some((term,more))=decision.tipped() {tipped.push(format!("What set it apart was {}, worth {more} more to it than to the next.",self.consideration(term)));}
            if !tipped.is_empty() {write!(out,"<p>{}</p>",tipped.join(" ")).expect("string write");}
        }
        if !decision.beliefs.is_empty() {
            out.push_str("<h3>What they believed that mattered</h3><ul class=\"believed\">");
            for believed in &decision.beliefs {write!(out,"<li>{}</li>",self.believed_said(believed)).expect("string write");}
            out.push_str("</ul>");
        }
        out
    }
    /// The reasons an event records: what its first actor was acting on when it happened.
    fn reasons_said(&self,event:&ChronicleEvent)->String {
        if event.reasons.is_empty() {return String::new();}
        let mut out=String::from("<h3>The reasons recorded on the event</h3><ul class=\"believed\">");
        for reason in &event.reasons {
            let said=match &reason.reference {
                ReasonRef::Consideration {id,..}=>format!("{} {}",self.consideration(*id),signed(reason.weight)),
                ReasonRef::Belief(fact)=>format!("a belief: {}",self.fact_said(a2_sim::state::FactKey::from(fact))),
                ReasonRef::Memory {about,..}=>format!("a memory of {}",self.mention(Ref::Player(*about))),
                ReasonRef::Event(cause)=>format!("what happened on day {}: {}",self.event(*cause).time.day(),self.told_event(self.event(*cause))),
                other=>escape(&readable(&format!("{other:?}").split(|letter:char|!letter.is_alphanumeric()).next().unwrap_or_default().to_lowercase())),
            };
            write!(out,"<li>{said}</li>").expect("string write");
        }
        out.push_str("</ul>");out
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
        let mut body=format!("<p class=\"lede\">{}</p>",self.told_event(event));
        let tip=match decision {
            Some(decision)=>{
                body.push_str(&self.decision_said(decision));
                match (decision.method,decision.tipped()) {
                    (Some(method),Some((term,_)))=>format!("Chose to {} · tipped by {}",readable(&saved.content.methods[method.index()].name),readable(&saved.content.considerations[term.index()].name)),
                    (Some(method),None)=>format!("Chose to {}",readable(&saved.content.methods[method.index()].name)),
                    _=>format!("Decided on {}",clock(decision.time)),
                }
            },
            None=>{
                write!(body,"<p class=\"note\">What this was chosen from was not kept. {}</p>",if saved.decisions.is_empty() {"This run was saved without the scoring of its decisions: only the reasons on the event remain."} else {"A run keeps the scoring of the decisions its page links to, and the one behind this lies further back than an episode reaches, or was another's to make."}).expect("string write");
                "The reasons recorded on the event".to_owned()
            },
        };
        body.push_str(&self.reasons_said(event));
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
        let mut body=format!("<p class=\"lede\">{} died on {} in {place}, {}.</p>",self.mention(Ref::Player(id)),clock(story.at),self.killed_by(&story));
        // Said plainly: whether the death followed from something false, and whose word it was.
        let danger=&story.danger;
        let key=saved.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).map(|kind|a2_sim::state::FactKey {kind,a:u32::from(story.place.0),b:0});
        let level=|value:i32|key.map_or_else(||value.to_string(),|key|self.fact_value(key,value));
        let whose=match (danger.told_by,danger.read) {(Some(by),_)=>format!("{}'s word",self.mention(Ref::Player(by))),(None,true)=>"a book's word".into(),(None,false)=>"their own reading".into()};
        let learned=danger.learned.map_or(String::new(),|learned|format!(", held since day {}",learned.day()));
        let verdict=match (danger.believed,danger.actual) {
            (Some(believed),Some(actual)) if believed<actual=>format!("<p class=\"verdict\" data-verdict=\"false\">This death followed from a false belief. {name} took {place} for {} and it was {}. It was {whose}{learned}.</p>",level(believed),level(actual)),
            (Some(believed),Some(actual))=>format!("<p class=\"verdict\">Nothing they believed of the place was false: they took it for {} and it was {}. It was {whose}{learned}.</p>",level(believed),level(actual)),
            (None,Some(actual))=>format!("<p class=\"verdict\">They held no belief of how dangerous the place was. It was {}.</p>",level(actual)),
            _=>"<p class=\"verdict\">The pack has no way to say how dangerous the place was.</p>".to_owned(),
        };
        body.push_str(&verdict);
        for wrong in story.wrong.iter().filter(|wrong|Some(wrong.key)!=key) {write!(body,"<p class=\"verdict\" data-verdict=\"false\">In the half day before, they also acted on this: {}.</p>",self.believed_said(wrong)).expect("string write");}
        body.push_str("<h3>The chain, backwards from the last blow</h3><ol class=\"story\">");
        let step=|body:&mut String,head:&str,said:String|write!(body,"<li><span class=\"day\">{head}</span>{said}</li>").expect("string write");
        // The fight.
        // The outing they died on tells what led up to the fight and what came of it, where the run still holds it.
        let outing=story.fight.and_then(|fight|world.expedition_of_fight(fight)).or_else(||world.expedition_of_event(story.event))
            .map_or(String::new(),|outing|format!(" The outing they were on: <span class=\"fights\">{}</span>",self.mention(Ref::Expedition(outing.id))));
        step(&mut body,"The fight",match story.fight {
            Some(fight)=>format!("The run kept it. <span class=\"fights\">{}</span>",self.mention(Ref::Fight(fight))),
            None=>"The run did not keep this fight blow by blow: it keeps the fights it weighs most, and every attempt on a boss.".to_owned(),
        }+&outing);
        // Who was with them.
        step(&mut body,"Who was with them",if story.with.is_empty() {"Nobody: they were alone.".to_owned()} else {
            story.with.iter().map(|(other,did)|format!("{} {}",self.mention(Ref::Player(*other)),match did {Did::Fled=>"left the fight while it was going",Did::LeftThem=>"ran and left them on the ground",Did::Fell=>"died in it too",Did::Stood=>"was there to the end and lived"})).collect::<Vec<_>>().join("; ")+"."
        });
        // What they carried and had run out of.
        let mut carried:Vec<String>=player.apothecary.belt.iter().map(|(item,grade)|format!("{} <span class=\"meta\">grade {grade}, on the belt</span>",self.mention(Ref::Kind(*item)))).collect();
        carried.extend(player.inventory.iter().filter(|(kind,_)|saved.content.remedy(**kind).is_some()).map(|(kind,quantity)|format!("{} ×{quantity}",self.mention(Ref::Kind(*kind)))));
        let ran_out=story.ran_out.iter().map(|(kind,event)|format!("{} <span class=\"meta\">{}</span>",self.mention(Ref::Kind(*kind)),clock(self.event(*event).time))).collect::<Vec<_>>();
        step(&mut body,"What they carried",format!("{} {}",if carried.is_empty() {"Nothing to drink or bind with was on them at the end.".to_owned()} else {format!("Still on them at the end: {}.",carried.join(" · "))},if ran_out.is_empty() {"They are not recorded running out of anything in the half day before.".to_owned()} else {format!("They had run out of {}.",ran_out.join(" · "))}));
        // Why they were there.
        let mut there=match (story.arrived,story.on_the_way_from) {
            (Some((at,_)),_)=>format!("They came to {place} on {}.",clock(at)),
            (None,Some(from))=>format!("They never reached it: they had set out from {} and died on the way to {place}.",self.mention(Ref::Location(from))),
            (None,None)=>format!("They had not left {place} since the first day."),
        };
        if let Some((method,taken))=story.pursuing {write!(there," They were set on {} since {}{}.",self.method(method.0),clock(self.event(taken).time),if self.event(taken).reasons.is_empty() {String::new()} else {format!(" ({})",self.mention(Ref::Why(taken)))}).expect("string write");}
        step(&mut body,"Why they were there",there);
        // What they believed of the danger.
        step(&mut body,"What they believed of it",match (danger.believed,danger.actual) {
            (Some(believed),actual)=>format!("That {place} was {}, held with a confidence of {}; it was {}. It was {whose}{learned}.",level(believed),a2_analysis::scales::percent(i64::from(danger.confidence)),actual.map_or_else(||"of a danger the pack cannot say".to_owned(),level)),
            (None,_)=>"They held no belief of its danger.".to_owned(),
        });
        body.push_str("</ol>");
        // The decisions of the half day before, earliest first, and the first that was close.
        if story.chain.is_empty() {
            write!(body,"<p class=\"note\">{}</p>",if saved.decisions.is_empty() {"This run was saved without the scoring of its decisions, so what they chose between in their last half day is not told."} else {"No decision of theirs falls in the half day before: they were following another's lead, or had been set on this since before it."}).expect("string write");
        } else {
            write!(body,"<h3>The last {}, as they were scored</h3><div class=\"tally-scroll\"><table class=\"tally-table scored\"><thead><tr><th scope=\"col\">When</th><th scope=\"col\">Went on to</th><th scope=\"col\">Set on</th><th scope=\"col\">Next best</th><th scope=\"col\" class=\"num\">Margin</th></tr></thead><tbody>",plural(i64::try_from(story.chain.len()).expect("decisions fit"),"decision","decisions")).expect("string write");
            for (index,decision) in story.chain.iter().enumerate() {
                let close=story.close==Some(index);
                write!(body,"<tr{}><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td><td class=\"num\">{}</td></tr>",if close {" data-close"} else {""},clock(decision.time),action_said(self,&decision.action),decision.method.map_or_else(||"nothing".to_owned(),|method|self.method(method.0)),
                    decision.runner_up().map_or_else(||"nothing else open".to_owned(),|other|format!("{} <span class=\"meta\">{}</span>",self.method(other.id),other.utility)),decision.margin().map_or_else(||"·".to_owned(),|(margin,_)|signed(margin))).expect("string write");
            }
            body.push_str("</tbody></table></div>");
            match story.close.map(|index|story.chain[index]) {
                Some(decision)=>{
                    let other=decision.runner_up().expect("a close call has a next best");
                    let (margin,_)=decision.margin().expect("a close call has a margin");
                    let stood=match margin {0=>"level with".to_owned(),margin if margin<0=>format!("{} above",margin.unsigned_abs()),margin=>format!("{margin} below")};
                    write!(body,"<p>The earliest point another choice was scored close: on {}, {} stood {stood} what they were set on, within the {} a way in hand is held by.{}</p>",clock(decision.time),self.method(other.id),decision.held.map_or(0,|held|held.inertia),
                        match decision.tipped() {Some((term,more))=>format!(" What kept them to it was {}, worth {more} more to it.",self.consideration(term)),None=>String::new()}).expect("string write");
                },
                None=>body.push_str("<p>In none of them was another choice scored close: nothing else open came within the margin a way in hand is held by.</p>"),
            }
            if let Some(last)=story.chain.last() {body.push_str(&self.decision_said(last));}
        }
        let record=self.event(story.event);
        body.push_str(&self.reasons_said(record));
        body.push_str(&Facts::default().add("Their own sheet",self.mention(Ref::Player(id))).html("wide"));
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

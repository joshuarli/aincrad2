//! Curated lives assembled from recorded events and authored presentation templates.
use std::collections::{BTreeMap,BTreeSet};
use a2_base::{SimTime,ids::{EventId,PlayerId}};
use a2_content::{Content,StoryletKind};
use a2_protocol::ReasonRef;
use a2_sim::{World,state::{ChronicleEvent,EndReason,Life}};
use crate::{history,stories::{self,Detection}};

// A life card has room for twelve beats. The underlying chronicle remains complete.
pub const MAX_BIOGRAPHY_LINES:usize=12;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BiographyLine {
    pub from:SimTime,
    pub to:SimTime,
    pub text:String,
    pub evidence:Vec<EventId>,
}
impl BiographyLine {
    pub fn render(&self,why:bool)->String {
        let days=if self.from.day()==self.to.day(){format!("Day {}",self.from.day())}else{format!("Days {}–{}",self.from.day(),self.to.day())};
        let mut line=format!("{days} · {}",self.text);
        if why&&!self.evidence.is_empty() {
            line.push_str(&format!(" (evidence: {})",self.evidence.iter().take(3).map(|id|format!("#{}",id.0)).collect::<Vec<_>>().join(", ")));
            if self.evidence.len()>3 {line.push_str(&format!("; {} more recorded events",self.evidence.len()-3));}
        }
        line
    }
}

/// Build once per saved run so all cards share event indexing and story recognition.
/// Text never uses current memory-ring slots to explain an earlier decision.
pub struct BiographyIndex {players:Vec<Vec<BiographyLine>>}
impl BiographyIndex {
    pub fn new(world:&World,content:&Content,scores:&[i64])->Self {
        Self::with_detections(world,content,scores,&stories::detect(world,content))
    }
    pub fn with_detections(world:&World,content:&Content,scores:&[i64],detections:&[Detection])->Self {
        assert_eq!(scores.len(),world.chronicle.len(),"one significance score per chronicle event");
        let mut events=vec![Vec::new();world.players.len()];
        let mut by_id=BTreeMap::new();let mut commitments=BTreeMap::<_,Vec<_>>::new();
        for (index,event) in world.chronicle.iter().enumerate() {
            assert!(by_id.insert(event.id,event).is_none(),"chronicle event IDs are unique");
            let actors:BTreeSet<_>=event.actors.iter().copied().collect();
            for actor in actors {events[actor.index()].push((event,scores[index]));}
            if let Some(commitment)=event.commitment {commitments.entry(commitment).or_default().push(event);}
        }
        let templates:BTreeMap<_,_>=content.templates.iter().map(|template|(template.name.as_str(),template.text.as_str())).collect();
        let context=Context {world,content,templates,by_id,commitments};
        let players=events.iter().enumerate().map(|(index,events)|context.life(PlayerId(u32::try_from(index).expect("player ID fits")),events,detections)).collect();
        Self {players}
    }
    pub fn lines(&self,player:PlayerId)->&[BiographyLine] {&self.players[player.index()]}
}

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum Emphasis {Routine,Milestone,Recognition,Change,Consequence,CausalConsequence,Death}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum Theme {Survival,Promises,Career,Personality,Boss,Discovery,Relationships,Knowledge,Goals,Equipment,Progression,Hunting,Trade,Conversation,Recognition,Ending}
impl Theme {
    fn template(name:&str)->Self {
        match name {
            "biography-death"|"biography-near-death"|"biography-wealth-loss"|"biography-misinformation-harm"=>Self::Survival,
            "biography-broken-promise"|"biography-refusal"=>Self::Promises,"biography-career"=>Self::Career,
            "biography-trait-change"=>Self::Personality,"biography-discovery"=>Self::Discovery,
            "biography-boss-clear"|"biography-retreat"|"biography-boss-attempt"|"biography-boss-surprise"|"biography-missed-clear"=>Self::Boss,
            "biography-friendship"|"biography-rescue"=>Self::Relationships,"biography-lie-discovered"=>Self::Knowledge,
            "biography-goal-achieved"|"biography-quest-completed"=>Self::Goals,"biography-inheritance"|"biography-upgrades"|"biography-failed-upgrades"=>Self::Equipment,
            "biography-levels"=>Self::Progression,"biography-hunting"=>Self::Hunting,"biography-trading"=>Self::Trade,
            "biography-conversations"=>Self::Conversation,_=>panic!("unclassified biography theme for {name}"),
        }
    }
}
#[derive(PartialEq,Eq,PartialOrd,Ord)]
enum Repetition {BrokenPromise(Vec<PlayerId>),NearDeath,WealthLoss,MisinformationHarm}
struct Candidate {line:BiographyLine,emphasis:Emphasis,theme:Theme,repeat:Option<Repetition>,score:i64,mandatory:bool}
struct Context<'a> {
    world:&'a World,content:&'a Content,templates:BTreeMap<&'a str,&'a str>,
    by_id:BTreeMap<EventId,&'a ChronicleEvent>,commitments:BTreeMap<a2_base::ids::CommitmentId,Vec<&'a ChronicleEvent>>,
}
impl Context<'_> {
    fn kind(&self,event:&ChronicleEvent)->&str {&self.content.chronicle_kinds[event.kind.index()].name}
    fn template(&self,name:&str,values:&[(&str,String)])->String {
        let mut text=self.templates.get(name).unwrap_or_else(||panic!("missing biography presentation template {name}")).to_string();
        for (token,value) in values {text=text.replace(token,value);}
        assert!(!text.contains('{'),"unresolved biography template token in {name}");text
    }
    fn name(&self,player:PlayerId)->String {history::player_name(self.world,self.content,player).to_owned()}
    fn event_line(&self,event:&ChronicleEvent,template:&str)->BiographyLine {
        let career=if self.kind(event)=="career-change" {
            self.content.careers.get(usize::try_from(event.value).expect("career ID is nonnegative")).expect("career event references an authored career").name.replace('-'," ")
        }else{String::new()};
        let goal=if self.kind(event)=="goal-achieved" {
            self.content.goals.get(usize::try_from(event.value).expect("goal ID is nonnegative")).expect("goal event references an authored goal").name.replace('-'," ")
        }else{String::new()};
        let trait_=event.reasons.iter().find_map(|reason|match &reason.reference {ReasonRef::Trait(trait_)=>Some(trait_.name.replace('-'," ")),_=>None}).unwrap_or_else(||"temperament".into());
        let actor=event.actors.first().map(|id|self.name(*id)).unwrap_or_else(||"The players".into());
        let other=event.actors.get(1).map(|id|self.name(*id)).unwrap_or_else(||"another player".into());
        let text=self.template(template,&[("{actor}",actor),("{other}",other),("{location}",self.content.locations[event.location.index()].name.clone()),
            ("{value}",event.value.to_string()),("{career}",career),("{goal}",goal),("{trait}",trait_),
            ("{direction}",if event.value<0{"decreased"}else{"increased"}.into())]);
        BiographyLine {from:event.time,to:event.time,text,evidence:vec![event.id]}
    }
    // Event links and commitment IDs survive history. A final memory-ring slot does not.
    fn causes(&self,event:&ChronicleEvent)->Vec<&ChronicleEvent> {
        let mut pending=vec![event];let mut visited=BTreeSet::from([event.id]);let mut causes=Vec::new();
        while let Some(current)=pending.pop() {
            for reason in &current.reasons {
                let prior:Vec<_>=match &reason.reference {
                    ReasonRef::Event(id)=>self.by_id.get(id).copied().into_iter().collect(),
                    ReasonRef::Commitment(id)=>self.commitments.get(id).cloned().unwrap_or_default(),
                    _=>Vec::new(),
                };
                for prior in prior {if (prior.time,prior.id)<(current.time,current.id)&&visited.insert(prior.id){causes.push(prior);pending.push(prior);}}
            }
        }
        causes.sort_by_key(|event|(event.time,event.id));causes
    }
    fn life(&self,player:PlayerId,events:&[(&ChronicleEvent,i64)],detections:&[Detection])->Vec<BiographyLine> {
        if events.is_empty(){return Vec::new();}
        let mut candidates=Vec::new();let mut activities=BTreeMap::<&str,Vec<(&ChronicleEvent,i64)>>::new();
        for (event,score) in events {
            let kind=self.kind(event);
            // A party receipt can include members who died earlier in the episode.
            // Personal retreat prose requires its named actor to still be alive then.
            if matches!(kind,"boss-retreat"|"retreated")&&let Some(actor)=event.actors.first()
                &&let Life::Dead {at,event:death}=&self.world.players[actor.index()].life
                &&(*at,*death)<(event.time,event.id) {continue;}
            let (template,emphasis)=match kind {
                "death"=>("biography-death",Emphasis::Death),"career-change"=>("biography-career",Emphasis::Change),
                "near-death"=>("biography-near-death",Emphasis::Consequence),"wealth-loss"=>("biography-wealth-loss",Emphasis::Consequence),
                "commitment-broken"=>("biography-broken-promise",Emphasis::Consequence),"trait-drift"=>("biography-trait-change",Emphasis::Change),
                "misinformation-harm"=>("biography-misinformation-harm",Emphasis::Consequence),
                "boss-clear"|"boss-cleared"=>("biography-boss-clear",Emphasis::Consequence),"boss-retreat"|"retreated"=>("biography-retreat",Emphasis::Change),
                "boss-attempt"=>("biography-boss-attempt",Emphasis::Recognition),"boss-surprise"=>("biography-boss-surprise",Emphasis::Change),
                "discovery"=>("biography-discovery",Emphasis::Recognition),"friend-added"=>("biography-friendship",Emphasis::Recognition),
                "saved"=>("biography-rescue",Emphasis::Consequence),"lie-detected"|"misinformed"=>("biography-lie-discovered",Emphasis::Recognition),
                "goal-achieved"=>("biography-goal-achieved",Emphasis::Recognition),"quest-completed"=>("biography-quest-completed",Emphasis::Milestone),
                "loot-after-death"|"inheritance"=>("biography-inheritance",Emphasis::Recognition),
                "clear-missed"|"missed-clear"=>("biography-missed-clear",Emphasis::Recognition),
                "commitment-refused"|"proposal-refused"=>("biography-refusal",Emphasis::Routine),
                "hunt"=>{activities.entry("biography-hunting").or_default().push((*event,*score));continue;},
                "trade"|"fair-trade"|"buy"|"sell"|"fact-sold"|"guide-sold"=>{activities.entry("biography-trading").or_default().push((*event,*score));continue;},
                "conversation"=>{activities.entry("biography-conversations").or_default().push((*event,*score));continue;},
                "upgrade"|"npc-upgrade"=>{activities.entry(if event.value>0{"biography-upgrades"}else{"biography-failed-upgrades"}).or_default().push((*event,*score));continue;},
                "upgrade-success"=>{activities.entry("biography-upgrades").or_default().push((*event,*score));continue;},
                "upgrade-failure"=>{activities.entry("biography-failed-upgrades").or_default().push((*event,*score));continue;},
                "level-up"=>{activities.entry("biography-levels").or_default().push((*event,*score));continue;},
                _=>continue,
            };
            let mut line=self.event_line(event,template);let mut emphasis=emphasis;
            let causes=self.causes(event);
            if kind=="career-change"&&let Some(death)=causes.iter().rev().find(|cause|self.kind(cause)=="death"&&!cause.actors.is_empty()) {
                line.text.push(' ');line.text.push_str(&self.template("biography-cites-death",&[("{other}",self.name(death.actors[0]))]));
                line.evidence.push(death.id);emphasis=Emphasis::CausalConsequence;
            }
            if matches!(kind,"commitment-refused"|"proposal-refused")&&event.actors.len()>=2
                &&let Some(broken)=causes.iter().rev().find(|cause|self.kind(cause)=="commitment-broken"&&cause.actors.first()==event.actors.get(1)&&cause.actors.contains(&event.actors[0])) {
                line.text.push(' ');line.text.push_str(&self.template("biography-cites-broken-promise",&[("{other}",self.name(event.actors[1]))]));
                line.evidence.push(broken.id);emphasis=Emphasis::CausalConsequence;
            }
            if kind=="trait-drift"&&let Some(cause)=causes.iter().rev().find(|cause|matches!(self.kind(cause),"near-death"|"wealth-loss")) {
                let cause_text=self.event_line(cause,if self.kind(cause)=="near-death"{"biography-near-death"}else{"biography-wealth-loss"}).text;
                line.text.push(' ');line.text.push_str(&self.template("biography-cites-loss",&[("{cause}",cause_text)]));line.evidence.push(cause.id);emphasis=Emphasis::CausalConsequence;
            }
            let repeat=match kind {
                "commitment-broken"=>{let mut actors=event.actors.clone();actors.sort();actors.dedup();Some(Repetition::BrokenPromise(actors))},
                "near-death"=>Some(Repetition::NearDeath),"wealth-loss"=>Some(Repetition::WealthLoss),
                "misinformation-harm"=>Some(Repetition::MisinformationHarm),_=>None,
            };
            candidates.push(Candidate {line,emphasis,theme:Theme::template(template),repeat,score:*score,mandatory:kind=="death"&&event.actors.first()==Some(&player)});
        }
        for (template,mut activity) in activities {
            activity.sort_by_key(|(event,_)|(event.time,event.id));
            let first=activity[0].0;let last=activity.last().expect("activity is nonempty").0;
            let locations:BTreeSet<_>=activity.iter().map(|(event,_)|event.location).collect();
            let locations=locations.into_iter().map(|id|self.content.locations[id.index()].name.as_str()).collect::<Vec<_>>().join(", ");
            let activity_templates:BTreeSet<_>=activity.iter().filter_map(|(event,_)|match self.kind(event) {
                "buy"=>Some("biography-activity-buy"),"sell"=>Some("biography-activity-sell"),
                "trade"|"fair-trade"=>Some("biography-activity-trade"),"fact-sold"|"guide-sold"=>Some("biography-activity-information"),_=>None,
            }).collect();
            let descriptions=activity_templates.into_iter().map(|template|self.template(template,&[])).collect::<Vec<_>>();
            let descriptions=descriptions.join(" and ");
            let highest=activity.iter().map(|(event,_)|event.value).max().expect("activity is nonempty");
            let text=self.template(template,&[("{actor}",self.name(player)),("{count}",activity.len().to_string()),("{locations}",locations),("{activities}",descriptions),("{value}",highest.to_string())]);
            candidates.push(Candidate {line:BiographyLine {from:first.time,to:last.time,text,evidence:activity.iter().map(|(event,_)|event.id).collect()},
                theme:Theme::template(template),repeat:None,emphasis:if template=="biography-failed-upgrades"{Emphasis::Change}else if template=="biography-levels"{Emphasis::Milestone}else{Emphasis::Routine},score:activity.iter().map(|(_,score)|*score).max().expect("activity is nonempty"),mandatory:false});
        }
        let mut recognized=BTreeMap::<&str,&Detection>::new();
        for detection in detections.iter().filter(|detection|detection.actors.contains(&player)&&!detection.evidence.is_empty()) {
            // These consequences are recognized above using durable causal references.
            if matches!(detection.pattern.as_str(),"death-caused-career-change"|"broken-commitment-refusal"|"stale-beta-belief-death"){continue;}
            let replace=recognized.get(detection.pattern.as_str()).is_none_or(|prior|detection.evidence.len()>prior.evidence.len());
            if replace {recognized.insert(&detection.pattern,detection);}
        }
        for detection in recognized.into_values() {
            let Some(definition)=self.content.storylets.iter().find(|definition|definition.kind==StoryletKind::Observe&&definition.requires==[detection.pattern.clone()])else{continue;};
            let evidence:Vec<_>=detection.evidence.iter().filter_map(|id|self.by_id.get(id).copied()).collect();
            let Some(first)=evidence.iter().min_by_key(|event|(event.time,event.id))else{continue;};
            let last=evidence.iter().max_by_key(|event|(event.time,event.id)).expect("story has evidence");
            let companions=detection.actors.iter().filter(|id|**id!=player).map(|id|self.name(*id)).collect::<Vec<_>>().join(" and ");
            let text=self.template(&definition.present,&[("{p0}",self.name(player)),("{companions}",companions)]);
            candidates.push(Candidate {line:BiographyLine {from:first.time,to:last.time,text,evidence:detection.evidence.clone()},emphasis:Emphasis::Recognition,theme:Theme::Recognition,repeat:None,score:i64::from(definition.weight),mandatory:false});
        }
        // Repeated losses and obligations share one representative authored beat;
        // every contributing event remains inspectable across the complete time span.
        let mut repetitions=BTreeMap::<Repetition,Vec<Candidate>>::new();let mut unique=Vec::new();
        for mut candidate in candidates {
            if let Some(repeat)=candidate.repeat.take(){repetitions.entry(repeat).or_default().push(candidate);}else{unique.push(candidate);}
        }
        for mut repeated in repetitions.into_values() {
            repeated.sort_by_key(|candidate|(std::cmp::Reverse(candidate.emphasis),std::cmp::Reverse(candidate.score),candidate.line.from,candidate.line.evidence.first().copied()));
            let mut repeated=repeated.into_iter();
            let mut representative=repeated.next().expect("a repetition group contains an event");
            let mut evidence:BTreeSet<_>=representative.line.evidence.iter().copied().collect();
            for candidate in repeated {
                representative.line.from=representative.line.from.min(candidate.line.from);
                representative.line.to=representative.line.to.max(candidate.line.to);evidence.extend(candidate.line.evidence);
            }
            // The first evidence ID supports the displayed representative sentence.
            let first=representative.line.evidence[0];evidence.remove(&first);
            representative.line.evidence=std::iter::once(first).chain(evidence).collect();unique.push(representative);
        }
        let mut candidates=unique;
        let person=&self.world.players[player.index()];
        let ending=match (&person.life,&self.world.ended) {
            (Life::Alive,Some(EndReason::FloorCleared {..}))=>"biography-ending-clear",
            (Life::Alive,_)=>"biography-ending-alive",(Life::Dead {..},_)=>"biography-ending-dead",
        };
        let text=self.template(ending,&[("{actor}",self.name(player)),("{level}",person.body.level.to_string())]);
        let evidence=self.world.chronicle.iter().rev().find(|event|self.kind(event)=="run-ended").map(|event|vec![event.id]).unwrap_or_default();
        candidates.push(Candidate {line:BiographyLine {from:self.world.time,to:self.world.time,text,evidence},emphasis:Emphasis::Routine,theme:Theme::Ending,repeat:None,score:0,mandatory:true});
        candidates.sort_by_key(|candidate|(std::cmp::Reverse(candidate.mandatory),std::cmp::Reverse(candidate.emphasis),std::cmp::Reverse(candidate.score),candidate.line.from,candidate.line.evidence.clone()));
        let mut selected=Vec::new();let mut covered=BTreeSet::new();let mut texts=BTreeSet::new();
        let mut themes=BTreeMap::<Theme,usize>::new();let mut deferred=Vec::new();
        // Establish each available part of the life before giving a theme a second beat.
        // Two lines per theme leaves room for a turn or consequence without saturation.
        for candidate in candidates {
            if selected.len()==MAX_BIOGRAPHY_LINES{break;}
            if !candidate.mandatory&&themes.contains_key(&candidate.theme){deferred.push(candidate);continue;}
            if !candidate.mandatory&&(!candidate.line.evidence.is_empty()&&candidate.line.evidence.iter().all(|id|covered.contains(id))||texts.contains(&candidate.line.text)){continue;}
            texts.insert(candidate.line.text.clone());covered.extend(candidate.line.evidence.iter().copied());
            *themes.entry(candidate.theme).or_default()+=1;selected.push(candidate.line);
        }
        for candidate in deferred {
            if selected.len()==MAX_BIOGRAPHY_LINES{break;}
            if themes.get(&candidate.theme).is_some_and(|count|*count>=2){continue;}
            if !candidate.line.evidence.is_empty()&&candidate.line.evidence.iter().all(|id|covered.contains(id))||texts.contains(&candidate.line.text){continue;}
            texts.insert(candidate.line.text.clone());covered.extend(candidate.line.evidence.iter().copied());
            *themes.entry(candidate.theme).or_default()+=1;selected.push(candidate.line);
        }
        selected.sort_by_key(|line|(line.from,line.evidence.first().copied().unwrap_or(EventId(u32::MAX))));selected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::LocationId;
    use a2_protocol::{NamedPlayer,Reason};

    fn fixture()->(Content,World) {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/floor1")).unwrap();
        content.population.count=4;content.population.beta_count=0;
        let mut world=World::new(&content,1);world.chronicle.clear();(content,world)
    }
    fn recorded(content:&Content,id:u32,time:u32,kind:&str,actors:&[u32],value:i32)->ChronicleEvent {
        ChronicleEvent {id:EventId(id),time:SimTime(time),kind:content.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap().id,
            actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:None,value}
    }
    fn index(world:&World,content:&Content)->BiographyIndex {BiographyIndex::new(world,content,&vec![100;world.chronicle.len()])}

    #[test]
    fn noisy_progression_does_not_pad_a_life_or_repeat_its_name() {
        let (mut content,mut world)=fixture();
        if !content.chronicle_kinds.iter().any(|kind|kind.name=="level-up") {
            let id=a2_base::ids::ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap());
            content.chronicle_kinds.push(a2_content::ChronicleKindDef {id,name:"level-up".into(),significance:300,magnitude_curve:None,template:"legacy level".into()});
        }
        world.players[0].name=a2_base::ids::NameId(0);content.names[0]="Shun Ito".into();
        let level_goal=content.goals.iter().find(|goal|goal.name=="level-up").unwrap().id;
        let discover_goal=content.goals.iter().find(|goal|goal.name=="discover").unwrap().id;
        let mut drift=recorded(&content,7,6*1440,"trait-drift",&[0],10);
        drift.reasons.push(Reason {reference:ReasonRef::Trait(a2_protocol::NamedTrait {id:content.traits[0].id,name:content.traits[0].name.clone()}),weight:10});
        world.chronicle=vec![recorded(&content,0,0,"career-change",&[0],0),recorded(&content,1,1440,"conversation",&[0,1],0),
            recorded(&content,2,2*1440,"hunt",&[0],1),recorded(&content,3,3*1440,"buy",&[0],50),
            recorded(&content,4,6*1440,"level-up",&[0],10),recorded(&content,5,6*1440,"goal-achieved",&[0],i32::from(level_goal.0)),
            recorded(&content,6,0,"goal-achieved",&[0],i32::from(discover_goal.0)),drift,recorded(&content,8,7*1440,"retreated",&[0],0),
            recorded(&content,9,8*1440,"commitment-refused",&[0,1],0),recorded(&content,10,9*1440,"death",&[0],0)];
        world.players[0].life=Life::Dead {at:SimTime(9*1440),event:EventId(10)};world.time=SimTime(30*1440);
        let biography=index(&world,&content);let lines=biography.lines(PlayerId(0));
        assert_eq!(lines.len(),1);assert_eq!(lines[0].evidence,vec![EventId(10)]);
        assert_eq!((lines[0].from,lines[0].to),(SimTime(9*1440),SimTime(9*1440)));
        assert!(lines[0].render(false).starts_with("Day 9 · Died"));assert!(!lines[0].text.contains("Shun Ito"));
        assert_eq!(world.chronicle.len(),11);
    }
    #[test]
    fn only_recognized_sustained_arcs_use_date_ranges() {
        let (mut content,mut world)=fixture();world.players[0].name=a2_base::ids::NameId(0);content.names[0]="Shun Ito".into();
        for day in 1..6 {world.chronicle.push(recorded(&content,day-1,day*1440,"party-hunt",&[0,1,2],1));}
        world.chronicle.push(recorded(&content,5,6*1440,"near-death",&[0],100));
        world.chronicle.push(recorded(&content,6,7*1440,"near-death",&[0],10));world.time=SimTime(8*1440);
        let mut scores=vec![100;world.chronicle.len()];scores[6]=500;
        let biography=BiographyIndex::new(&world,&content,&scores);let lines=biography.lines(PlayerId(0));
        let arc=lines.iter().find(|line|line.evidence.len()==5).unwrap();
        assert_eq!((arc.from.day(),arc.to.day()),(1,5));assert!(arc.render(false).starts_with("Days 1–5"));
        let close_call=lines.iter().find(|line|line.evidence.first()==Some(&EventId(6))).unwrap();
        assert_eq!(close_call.from,SimTime(7*1440));assert_eq!(close_call.from,close_call.to);
        assert!(close_call.render(false).starts_with("Day 7"));
        assert!(lines.iter().all(|line|!line.text.contains("Shun Ito")));
    }
    #[test]
    fn causal_betrayal_keeps_counterpart_identity_without_naming_the_protagonist() {
        let (mut content,mut world)=fixture();
        world.players[0].name=a2_base::ids::NameId(0);world.players[1].name=a2_base::ids::NameId(1);
        content.names[0]="Shun Ito".into();content.names[1]="Riku Sasaki".into();
        let broken=recorded(&content,0,1440,"commitment-broken",&[1,0],0);
        let mut refusal=recorded(&content,1,2*1440,"commitment-refused",&[0,1],0);
        refusal.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:-100});world.chronicle=vec![broken,refusal];world.time=SimTime(3*1440);
        let biography=index(&world,&content);let lines=biography.lines(PlayerId(0));
        assert_eq!(lines.len(),1);assert_eq!(lines[0].evidence,vec![EventId(1),EventId(0)]);
        assert_eq!(lines[0].from,SimTime(2*1440));assert_eq!(lines[0].from,lines[0].to);
        assert!(lines[0].text.contains("Riku Sasaki"));assert!(!lines[0].text.contains("Shun Ito"));
    }

    #[test]
    fn repeated_activity_is_compressed_with_complete_inspectable_evidence() {
        let (content,mut world)=fixture();
        for id in 0..80 {world.chronicle.push(recorded(&content,id,id,"conversation",&[0,1],0));}
        world.time=SimTime(81);
        let biography=index(&world,&content);let lines=biography.lines(PlayerId(0));
        assert_eq!(lines.len(),2);assert_eq!(lines[0].evidence.len(),80);
        assert!(lines[0].text.contains("exchanged news"));assert!(!lines[0].text.contains("80"));
        let readable=lines[0].render(true);
        assert!(!readable.contains("conversation ×"));assert!(!readable.contains("[conversation]"));
        assert!(readable.contains("77 more recorded events"));assert!(readable.len()<350);
        assert_eq!(world.chronicle.len(),80);
    }
    #[test]
    fn real_hunt_receipts_and_party_summary_do_not_claim_multiple_expeditions() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,60,"hunt",&[0,1],2),recorded(&content,1,60,"party-hunt",&[0,1],1),recorded(&content,2,60,"hunt",&[0,1],1),
            recorded(&content,3,70,"upgrade",&[0],2),recorded(&content,4,80,"npc-upgrade",&[0],-3)];
        world.time=SimTime(90);let biography=index(&world,&content);let lines=biography.lines(PlayerId(0));
        let hunt=lines.iter().find(|line|line.text.contains("hunted in")).unwrap();
        assert_eq!(hunt.evidence,vec![EventId(0),EventId(2)]);assert!(!hunt.text.contains("expeditions"));
        assert!(lines.iter().any(|line|line.text.contains("successfully upgraded equipment as far as +2")));
        assert!(lines.iter().any(|line|line.text.contains("spent materials on failed upgrades")));
    }
    #[test]
    fn only_durable_explicit_causes_can_explain_a_career_change() {
        let (content,mut world)=fixture();
        let death=recorded(&content,0,10,"death",&[1],0);
        let mut career=recorded(&content,1,10,"career-change",&[0],0);
        career.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:100});
        world.chronicle=vec![death,career];world.time=SimTime(20);
        let biography=index(&world,&content);let linked=biography.lines(PlayerId(0)).iter().find(|line|line.text.contains("profession")).unwrap();
        assert!(linked.text.contains("recorded choice cites the death"));assert_eq!(linked.evidence,vec![EventId(1),EventId(0)]);
        world.chronicle[1].reasons=vec![Reason {reference:ReasonRef::Memory {about:NamedPlayer {id:PlayerId(1),name:"Someone".into()},slot:0},weight:-100}];
        let biography=index(&world,&content);let unlinked=biography.lines(PlayerId(0)).iter().find(|line|line.text.contains("profession")).unwrap();
        assert!(!unlinked.text.contains("death"));assert!(!unlinked.text.contains("grief"));
        world.chronicle[1].reasons=vec![Reason {reference:ReasonRef::Event(EventId(0)),weight:100}];world.chronicle[0].time=SimTime(11);
        let biography=index(&world,&content);assert!(!biography.lines(PlayerId(0)).iter().any(|line|line.text.contains("cites the death")));
    }
    #[test]
    fn crowded_lives_keep_death_and_ending_and_order_simultaneous_beats_by_id() {
        let (content,mut world)=fixture();
        for id in 0..25 {world.chronicle.push(recorded(&content,id,id,"wealth-loss",&[0],i32::try_from(id+1).unwrap()));}
        world.chronicle.push(recorded(&content,25,30,"wealth-loss",&[0],50));
        world.chronicle.push(recorded(&content,26,30,"discovery",&[0],0));
        world.chronicle.push(recorded(&content,27,30,"death",&[0],0));
        world.players[0].life=Life::Dead {at:SimTime(30),event:EventId(27)};world.time=SimTime(30);
        let mut scores=vec![100;world.chronicle.len()];scores[25]=999;
        let biography=BiographyIndex::new(&world,&content,&scores);let lines=biography.lines(PlayerId(0));
        assert_eq!(lines.len(),4);assert!(lines.iter().any(|line|line.evidence==vec![EventId(27)]));
        assert!(lines.last().unwrap().text.contains("did not survive"));
        let loss=lines.iter().position(|line|line.evidence.contains(&EventId(25))).unwrap();
        assert_eq!(lines[loss].evidence.len(),26);assert_eq!(lines[loss].evidence[0],EventId(25));
        let discovery=lines.iter().position(|line|line.evidence==vec![EventId(26)]).unwrap();
        let death=lines.iter().position(|line|line.evidence==vec![EventId(27)]).unwrap();assert!(loss<discovery&&discovery<death);
    }
    #[test]
    fn reciprocal_broken_promises_leave_room_for_a_varied_life() {
        let (mut content,_)=fixture();content.population.count=8;
        let mut world=World::new(&content,1);world.chronicle.clear();
        world.chronicle.push(recorded(&content,0,0,"career-change",&[0],0));
        let mut all_broken=Vec::new();
        for other in 1..8 {
            for repetition in 0..4 {
                let id=u32::try_from(world.chronicle.len()).unwrap();
                let actors=if repetition%2==0{vec![0,other]}else{vec![other,0]};
                world.chronicle.push(recorded(&content,id,id,"commitment-broken",&actors,0));all_broken.push(EventId(id));
            }
        }
        let level=u32::try_from(world.chronicle.len()).unwrap();world.chronicle.push(recorded(&content,level,40,"level-up",&[0],5));
        for time in 41..46 {
            let id=u32::try_from(world.chronicle.len()).unwrap();world.chronicle.push(recorded(&content,id,time,"party-hunt",&[0,1,2],1));
        }
        let death=u32::try_from(world.chronicle.len()).unwrap();world.chronicle.push(recorded(&content,death,50,"death",&[0],0));
        world.players[0].life=Life::Dead {at:SimTime(50),event:EventId(death)};world.time=SimTime(60);
        let biography=index(&world,&content);let lines=biography.lines(PlayerId(0));
        assert!(lines.len()<=MAX_BIOGRAPHY_LINES);
        assert!(lines.iter().any(|line|line.text.contains("profession")));
        assert!(lines.iter().any(|line|line.text.contains("reached level 5")));
        assert!(lines.iter().any(|line|line.text.contains("repeatedly hunted alongside")));
        assert!(lines.iter().any(|line|line.evidence==vec![EventId(death)]));
        assert!(lines.last().unwrap().text.contains("did not survive"));
        let broken:Vec<_>=lines.iter().filter(|line|line.text.contains("unkept obligations")||line.text.contains("broke a promise")).collect();
        assert!(!broken.is_empty());assert!(broken.len()<=2);
        for line in broken {
            assert_eq!(line.evidence.len(),4);
            assert!(line.from<line.to);
            assert!(line.evidence.iter().all(|id|all_broken.contains(id)));
            let counterparts:BTreeSet<_>=line.evidence.iter().flat_map(|id|&world.chronicle[id.index()].actors).filter(|actor|**actor!=PlayerId(0)).collect();
            assert_eq!(counterparts.len(),1);
        }
    }

    #[test]
    fn retreat_claims_require_the_named_actor_to_be_alive_at_that_event() {
        let (content,mut world)=fixture();
        let before=recorded(&content,0,10,"retreated",&[1,0],0);
        let death=recorded(&content,1,10,"death",&[1],0);
        let mut after=recorded(&content,2,10,"retreated",&[1,0],0);after.location=LocationId(1);
        let earlier=recorded(&content,3,20,"boss-retreat",&[2,0],0);
        let later_death=recorded(&content,4,30,"death",&[2],0);
        world.chronicle=vec![before,death,after,earlier,later_death];
        world.players[1].life=Life::Dead {at:SimTime(10),event:EventId(1)};
        world.players[2].life=Life::Dead {at:SimTime(30),event:EventId(4)};world.time=SimTime(40);
        let biography=index(&world,&content);
        for player in [PlayerId(0),PlayerId(1)] {
            let lines=biography.lines(player);
            assert!(lines.iter().any(|line|line.evidence==vec![EventId(0)]));
            assert!(!lines.iter().any(|line|line.evidence==vec![EventId(2)]));
        }
        assert!(biography.lines(PlayerId(0)).iter().any(|line|line.evidence==vec![EventId(3)]));
        assert_eq!(history::query(&world,&content,&history::ChronicleFilter {kind:Some("retreated"),..Default::default()}).len(),2);
        assert_eq!(world.chronicle.len(),5);
    }

    #[test]
    fn diagnostic_scores_are_excluded_even_when_requested_and_floor_clear_is_shared() {
        let (content,mut world)=fixture();
        let mut harm=recorded(&content,2,20,"misinformation-harm",&[0],5);
        harm.reasons.push(Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:a2_base::ids::FactKindId(0),a:12,b:0}),weight:998});
        world.chronicle=vec![recorded(&content,0,10,"wrong-belief-use",&[0],0),recorded(&content,1,11,"misinformation-attribution-unknown",&[0],0),harm];
        world.time=SimTime(30);world.ended=Some(EndReason::FloorCleared {boss:a2_base::ids::BossId(0)});
        let biography=index(&world,&content);let text=biography.lines(PlayerId(0)).iter().map(|line|line.render(true)).collect::<Vec<_>>().join("\n");
        assert!(text.contains("misinformation"));assert!(text.contains("when the floor was cleared"));
        for diagnostic in ["wrong-belief-use","misinformation-attribution-unknown","belief 0(12,0)","+998","[misinformation-harm]","took part in defeating"] {assert!(!text.contains(diagnostic),"{diagnostic}");}
        assert!(biography.lines(PlayerId(3)).is_empty());
    }
}

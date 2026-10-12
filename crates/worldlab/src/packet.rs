//! Reading packets: for each event a rule chooses, one plain-text file of what happened, what each person
//! involved held at the time, why the act was done and what came of it, written so that a reader who has
//! never seen the simulation can answer from the file alone. Read from a saved run; what people held is the
//! run replayed to the event's time, as `player --at` does. Nothing here is seen by anyone in the world.
use super::*;
use a2_analysis::notability;
use a2_base::ids::{ChronicleKindId,LocationId};
use a2_protocol::{FactRef,ReasonRef};
use a2_sim::state::{ChronicleEvent,FactKey,Life,Source};

/// Events of the same day and the same person shown beside an item.
const SAME_DAY_SHOWN:usize=12;
/// How far after an item, in days, and how many events of the persons involved are shown as what followed.
const FOLLOWED_DAYS:u32=7;
const FOLLOWED_SHOWN:usize=12;
/// A dull life is read over its last year, within these bounds.
const LIFE_DAYS:u32=365;
const LIFE_EVENTS_SHOWN:usize=200;
const LIFE_INCIDENTS_SHOWN:usize=64;
const MINUTES_PER_DAY:u32=1440;

/// How events are chosen. A closed set: each rule orders its events by notability, highest first, and ends
/// ties in ascending event ID.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum Rule {RefusalsNamingImpression,RefusalsNamingAnswer,WarningsTold}
impl Rule {
    const ALL:[Self;3]=[Self::RefusalsNamingImpression,Self::RefusalsNamingAnswer,Self::WarningsTold];
    fn name(self)->&'static str {
        match self {Self::RefusalsNamingImpression=>"refusals-naming-impression",Self::RefusalsNamingAnswer=>"refusals-naming-answer",Self::WarningsTold=>"warnings-told"}
    }
    fn ordering(self)->&'static str {
        match self {
            Self::RefusalsNamingImpression=>"refusals (commitment-refused) with a reason that names an impression held against the proposer (a negative weight), by notability high to low, then event ID ascending",
            Self::RefusalsNamingAnswer=>"proposals (commitment-proposed) with a reason that names an expected answer and whose commitment was then refused, by notability high to low, then event ID ascending; each is shown with the refusal that followed",
            Self::WarningsTold=>"warnings told (storylet-offer of warn-a-friend), by notability high to low, then event ID ascending",
        }
    }
    pub(crate) fn parse(given:&str)->Result<Self> {
        Self::ALL.into_iter().find(|rule|rule.name()==given)
            .ok_or_else(||format!("unknown rule {given}; one of {}",Self::ALL.map(Self::name).join(", ")).into())
    }
}

fn kind_named(content:&Content,name:&str)->Result<ChronicleKindId> {
    content.chronicle_kinds.iter().find(|kind|kind.name==name).map(|kind|kind.id).ok_or_else(||format!("the pack has no chronicle kind {name}").into())
}

/// The events a rule chooses, at most `top`, each with its notability, in the rule's order.
pub(crate) fn select(world:&World,content:&Content,rule:Rule,top:usize)->Result<Vec<(EventId,i64)>> {
    let wanted:Box<dyn Fn(&ChronicleEvent)->bool>=match rule {
        Rule::RefusalsNamingAnswer=>{
            let proposed=kind_named(content,"commitment-proposed")?;
            let refused=kind_named(content,"commitment-refused")?;
            let mut refusals:BTreeMap<_,Vec<EventId>>=BTreeMap::new();
            for event in world.chronicle.iter().filter(|event|event.kind==refused) {if let Some(commitment)=event.commitment {refusals.entry(commitment).or_default().push(event.id);}}
            Box::new(move|event|event.kind==proposed&&event.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::ExpectedAnswer {..}))
                &&event.commitment.is_some_and(|commitment|refusals.get(&commitment).is_some_and(|later|later.iter().any(|id|*id>event.id))))
        },
        Rule::RefusalsNamingImpression=>{
            let refused=kind_named(content,"commitment-refused")?;
            Box::new(move|event|event.kind==refused&&event.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::Impression {..})&&reason.weight<0))
        },
        Rule::WarningsTold=>{
            let offer=kind_named(content,"storylet-offer")?;
            let warn=content.storylets.iter().find(|storylet|storylet.name=="warn-a-friend").ok_or("the pack has no warn-a-friend storylet")?.id;
            Box::new(move|event|event.kind==offer&&event.value==i32::from(warn.0))
        },
    };
    let scores=notability::scores(world,content);
    let mut chosen:Vec<(EventId,i64)>=world.chronicle.iter().filter(|event|wanted(event)).map(|event|(event.id,scores[event.id.index()])).collect();
    if chosen.is_empty() {return Err(format!("no event of the run matches the rule {}",rule.name()).into());}
    chosen.sort_by_key(|(id,score)|(std::cmp::Reverse(*score),*id));
    chosen.truncate(top);
    Ok(chosen)
}

fn name(world:&World,content:&Content,person:PlayerId)->String {format!("{} (#{})",history::player_name(world,content,person),person.0)}
fn place(content:&Content,location:LocationId)->&str {&content.locations[location.index()].name}

fn event_line(world:&World,content:&Content,id:EventId)->String {
    world.chronicle.get(id.index()).filter(|event|event.id==id).map_or_else(||format!("event #{} (not in the record)",id.0),|event|history::render(world,content,event))
}

/// What `person` holds of the given persons (all of them when `focus` is `None`): impressions with the acts they
/// rest on, the acts held, the beliefs the event's reasons cite as they are held, and the tie to each.
fn holdings(world:&World,content:&Content,person:PlayerId,focus:Option<&[PlayerId]>,cited:&[FactRef],incident_cap:usize)->Vec<String> {
    let holder=&world.players[person.index()];
    let concerns=|about:PlayerId|focus.is_none_or(|focus|focus.contains(&about));
    let mut out=Vec::new();
    let learned=|key:incident::Key|holder.incidents.learned_event(key).map_or_else(String::new,|event|format!(", learned at event #{}",event.0));
    let impressions:Vec<_>=holder.impressions.iter().filter(|held|concerns(held.about)).collect();
    out.push(if impressions.is_empty() {"impressions held: none".to_owned()} else {"impressions held:".to_owned()});
    for held in impressions {
        let definition=&content.impressions[held.impression.index()];
        out.push(format!("  {} of {}: {}",definition.name,name(world,content,held.about),definition.says));
        for support in held.supporting() {
            let key=(support.kind,support.doer,support.target,support.day);
            match holder.incidents.get(key) {
                Some(incident)=>out.push(format!("    rests on {}{}",incident::line(world,content,incident),learned(key))),
                None=>out.push(format!("    rests on {} by {} on day {}, no longer held",content.incidents[support.kind.index()].name,name(world,content,support.doer),support.day)),
            }
        }
    }
    let incidents:Vec<_>=holder.incidents.held().iter().filter(|held|concerns(held.doer)||held.target.is_some_and(concerns)).collect();
    out.push(format!("acts held of or to these people: {}",if incidents.is_empty() {"none".to_owned()} else {incidents.len().to_string()}));
    for held in incidents.iter().take(incident_cap) {out.push(format!("  {}{}",incident::line(world,content,held),learned(held.key())));}
    if incidents.len()>incident_cap {out.push(format!("  ({} more not shown)",incidents.len()-incident_cap));}
    for fact in cited {
        let key=FactKey::from(fact);
        match holder.beliefs.binary_search_by_key(&key,|belief|belief.key) {
            Ok(at)=>{
                let belief=&holder.beliefs[at];
                let source=match &belief.source {Source::Observed=>"seen".to_owned(),Source::Told(by)=>format!("told by {}",name(world,content,*by)),Source::Book(item)=>format!("read in item #{}",item.0),Source::Registry(location)=>format!("read at {}",place(content,*location))};
                out.push(format!("belief cited: {} = {}, confidence {}, {source}, {} hops, learned day {}{}{}",world.fact_words(key),belief.value,belief.confidence.get(),belief.hops,belief.learned.day(),
                    belief.learned_event.map_or_else(String::new,|event|format!(", at event #{}",event.0)),if belief.contested {", contested"} else {""}));
            },
            Err(_)=>out.push(format!("belief cited: {} is no longer held",world.fact_words(key))),
        }
    }
    if let Some(focus)=focus {
        for other in focus.iter().filter(|other|**other!=person) {
            match holder.relations.iter().find(|tie|tie.to==*other) {
                Some(tie)=>out.push(format!("tie to {}: trust {}, affinity {}, respect {}, familiarity {}, {}",name(world,content,*other),tie.trust.get(),tie.affinity.get(),tie.respect.get(),tie.familiarity.get(),if tie.friend {"friend"} else {"not a friend"})),
                None=>out.push(format!("tie to {}: none",name(world,content,*other))),
            }
        }
    }
    out
}

fn people_of(event:&ChronicleEvent)->Vec<PlayerId> {
    let mut people:Vec<PlayerId>=Vec::new();
    for actor in &event.actors {if !people.contains(actor) {people.push(*actor);}}
    people
}

/// Everything of one item that is read from the run: the event, the reasons and where they came from, what each
/// person held at the event's time (`held`, the run replayed there), the same day, and what followed.
fn item(world:&World,content:&Content,held:&World,event:&ChronicleEvent)->Vec<String> {
    let causes=history::Causes::new(world);
    let people=people_of(event);
    let mut out=vec!["== The event ==".to_owned(),history::render(world,content,event),
        format!("at {}, minute {}, day {}",place(content,event.location),event.time.0,event.time.day()),
        format!("people: {}",people.iter().map(|person|name(world,content,*person)).collect::<Vec<_>>().join(", "))];
    out.push(String::new());out.push("== Reasons recorded on it ==".to_owned());
    let decider=event.actors.first().copied();
    let mut cited=Vec::new();
    if event.reasons.is_empty() {out.push("none".to_owned());}
    for reason in &event.reasons {
        out.push(format!("weight {}: {}",reason.weight,history::reason_text(world,reason)));
        match &reason.reference {
            ReasonRef::Belief(fact)=>cited.push(fact.clone()),
            ReasonRef::Impression {impression,about}=>if let Some(decider)=decider {
                let held_impression=held.players[decider.index()].impressions.iter().find(|held|held.impression==*impression&&held.about==*about);
                for line in held_impression.into_iter().flat_map(|held_impression|held_impression.supporting()).map(|support|{
                    let key=(support.kind,support.doer,support.target,support.day);
                    let said=held.players[decider.index()].incidents.get(key).map_or_else(||format!("{} by {} on day {}, no longer held",content.incidents[support.kind.index()].name,name(world,content,support.doer),support.day),|incident|incident::line(world,content,incident));
                    match held.players[decider.index()].incidents.learned_event(key) {
                        Some(learned)=>format!("  rests on {said}\n    learned at: {}",event_line(world,content,learned)),
                        None=>format!("  rests on {said}\n    learned at: nothing recorded (took part, saw, or the record is not kept)"),
                    }
                }) {out.push(line);}
            },
            _=>{},
        }
    }
    out.push(String::new());out.push("== Causes recorded, with their roles ==".to_owned());
    let edges=causes.direct_edges(event);
    if edges.is_empty() {out.push("none".to_owned());}
    for edge in edges {
        let cause=&world.chronicle[causes.position_of(edge.cause).expect("a direct cause is recorded")];
        out.push(format!("because #{} ({}) [{}]: {}",edge.cause.0,edge.role.name(),content.chronicle_kinds[cause.kind.index()].name,history::render(world,content,cause)));
    }
    out.push(String::new());out.push(format!("== What each held at minute {} ==",event.time.0));
    for person in &people {
        out.push(format!("-- {}",name(world,content,*person)));
        let own_cited:&[FactRef]=if Some(*person)==decider {&cited} else {&[]};
        out.extend(holdings(held,content,*person,Some(&people),own_cited,usize::MAX).into_iter().map(|line|format!("  {line}")));
    }
    if let Some(decider)=decider {
        out.push(String::new());out.push(format!("== The same day, {} ==",name(world,content,decider)));
        let same:Vec<_>=world.chronicle.iter().filter(|other|other.id!=event.id&&other.time.day()==event.time.day()&&other.actors.contains(&decider)).collect();
        if same.is_empty() {out.push("nothing else recorded".to_owned());}
        out.extend(same.iter().take(SAME_DAY_SHOWN).map(|other|history::render(world,content,other)));
        if same.len()>SAME_DAY_SHOWN {out.push(format!("({} more not shown)",same.len()-SAME_DAY_SHOWN));}
    }
    out.push(String::new());out.push(format!("== What followed: events of these people within {FOLLOWED_DAYS} days =="));
    let until=event.time.0.saturating_add(FOLLOWED_DAYS*MINUTES_PER_DAY);
    let followed:Vec<_>=world.chronicle.iter().filter(|other|other.id>event.id&&other.time.0<=until&&other.actors.iter().any(|actor|people.contains(actor))).collect();
    if followed.is_empty() {out.push("nothing recorded".to_owned());}
    out.extend(followed.iter().take(FOLLOWED_SHOWN).map(|other|history::render(world,content,other)));
    if followed.len()>FOLLOWED_SHOWN {out.push(format!("({} more not shown)",followed.len()-FOLLOWED_SHOWN));}
    out
}

/// What names a run in a packet without naming where it is kept: facts that find the same run again.
fn run_line(saved:&SavedRun)->String {
    format!("run: seed {}, content {}, {} people, ended day {} ({})",saved.meta.seed,saved.meta.content_fingerprint,saved.meta.players,saved.world.time.day(),saved.meta.end_reason)
}

/// The text of one chosen item of `saved`.
fn item_text(saved:&SavedRun,rule:Rule,rank:usize,of:usize,event:&ChronicleEvent,score:i64)->Result<String> {
    let held=held_at(saved,event.time)?;
    let mut lines=vec![format!("reading packet: {} item {rank} of {of}",rule.name()),format!("chosen by: {}",rule.ordering()),run_line(saved),
        format!("event: #{} at minute {} (day {}), notability {score}",event.id.0,event.time.0,event.time.day()),String::new()];
    if rule==Rule::RefusalsNamingAnswer {
        let refusal=event.commitment.and_then(|commitment|saved.world.chronicle.iter().find(|later|later.id>event.id&&later.commitment==Some(commitment)&&saved.content.chronicle_kinds[later.kind.index()].name=="commitment-refused"));
        lines.push("the refusal that followed:".to_owned());
        lines.push(refusal.map_or_else(||"none recorded".to_owned(),|refusal|history::render(&saved.world,&saved.content,refusal)));
        lines.push(String::new());
    }
    lines.extend(item(&saved.world,&saved.content,&held,event));
    Ok(join(lines))
}

/// The counterpart of `event` in another run: the lowest-ID event of the same kind by the same first person
/// on the same day. When there is none, what that person did that day there instead.
fn counterpart_text(other:&SavedRun,mine:&ChronicleEvent,kind:&str,person_name:&str)->Result<String> {
    let found=other.world.chronicle.iter().find(|event|other.content.chronicle_kinds[event.kind.index()].name==kind&&event.actors.first()==mine.actors.first()&&event.time.day()==mine.time.day());
    let mut lines=vec![format!("counterpart in the other run, for event #{} ({kind} by {person_name} on day {})",mine.id.0,mine.time.day()),run_line(other),String::new()];
    match found {
        Some(event)=>{
            lines.push(format!("matched: event #{}, the lowest ID of that kind by that person that day",event.id.0));lines.push(String::new());
            lines.extend(item(&other.world,&other.content,&held_at(other,event.time)?,event));
        },
        None=>{
            lines.push(format!("none: the other run records no {kind} by {person_name} on day {}",mine.time.day()));
            lines.push(String::new());lines.push("== What that person did that day in the other run ==".to_owned());
            let same:Vec<_>=other.world.chronicle.iter().filter(|event|event.time.day()==mine.time.day()&&mine.actors.first().is_some_and(|person|event.actors.contains(person))).collect();
            if same.is_empty() {lines.push("nothing recorded".to_owned());}
            lines.extend(same.iter().take(SAME_DAY_SHOWN).map(|event|history::render(&other.world,&other.content,event)));
            if same.len()>SAME_DAY_SHOWN {lines.push(format!("({} more not shown)",same.len()-SAME_DAY_SHOWN));}
        },
    }
    Ok(join(lines))
}

fn join(lines:Vec<String>)->String {let mut text=lines.join("\n");text.push('\n');text}

fn held_at(saved:&SavedRun,at:SimTime)->Result<World> {
    if at>saved.world.time {return Err("requested time follows the end of the recorded run".into());}
    require_reproduction(saved,at,at)?;
    replay(saved,Some(at),at)
}

/// An ordinary life: the biography, the last year of the chronicle, and what they held at the end.
fn life_text(world:&World,content:&Content,run:&str,person:PlayerId,biographies:&BiographyIndex)->String {
    let player=&world.players[person.index()];
    let end=match player.life {Life::Alive=>world.time,Life::Dead {at,..}=>at};
    let from=end.0.saturating_sub(LIFE_DAYS*MINUTES_PER_DAY);
    let mut lines=vec![format!("reading packet: an ordinary life, {}",name(world,content,person)),run.to_owned(),String::new(),"== Biography ==".to_owned()];
    lines.push(match player.life {Life::Alive=>format!("survived to day {}",world.time.day()),Life::Dead {at,..}=>format!("died day {}",at.day())});
    lines.push(biographies.opening(person).text.clone());
    lines.extend(biographies.lines(person).iter().map(|line|line.render(false)));
    lines.push(String::new());lines.push(format!("== The chronicle, days {} to {} ==",SimTime(from).day(),end.day()));
    let year:Vec<_>=world.chronicle.iter().filter(|event|event.actors.contains(&person)&&event.time.0>from&&event.time<=end).collect();
    if year.is_empty() {lines.push("nothing recorded".to_owned());}
    // The most recent events are kept, oldest first among them, and the cut says what it dropped and from when.
    let cut=year.len().saturating_sub(LIFE_EVENTS_SHOWN);
    if cut>0 {lines.push(format!("(earlier {cut} events not shown; the events below run from day {} to day {})",year[cut].time.day(),end.day()));}
    lines.extend(year[cut..].iter().map(|event|history::render(world,content,event)));
    lines.push(String::new());lines.push(format!("== Held at the end (minute {}) ==",world.time.0));
    lines.push(format!("beliefs held: {}",player.beliefs.len()));
    lines.extend(holdings(world,content,person,None,&[],LIFE_INCIDENTS_SHOWN));
    join(lines)
}

/// Writes the packet files of `rule` for `run` into `output`, with each item's counterpart in `other` and the
/// ordinary lives asked for. Everything is chosen and checked before the directory is made.
pub(crate) fn write(run:&Path,other:Option<&Path>,rule:&str,top:usize,lives:Option<&str>,output:&Path)->Result<()> {
    let rule=Rule::parse(rule)?;
    if top==0 {return Err("--top must be at least 1".into());}
    let saved=storage::load(run)?;
    let chosen=select(&saved.world,&saved.content,rule,top)?;
    let other=other.map(storage::load).transpose()?;
    let lives:Vec<PlayerId>=lives.map(|list|list.split(',').map(|one|resolve_player(&saved,one.trim())).collect::<Result<_>>()).transpose()?.unwrap_or_default();
    if output.exists()&&fs::read_dir(output)?.next().is_some() {return Err(format!("{} is not empty",output.display()).into());}
    fs::create_dir_all(output)?;
    let mut written=Vec::new();
    for (index,(id,score)) in chosen.iter().enumerate() {
        let event=&saved.world.chronicle[id.index()];
        let stem=format!("{}-{:02}-event-{}",rule.name(),index+1,id.0);
        fs::write(output.join(format!("{stem}.txt")),item_text(&saved,rule,index+1,chosen.len(),event,*score)?)?;written.push(format!("{stem}.txt"));
        if let Some(other)=&other {
            let kind=&saved.content.chronicle_kinds[event.kind.index()].name;
            let person=event.actors.first().map_or_else(||"no one".to_owned(),|person|name(&saved.world,&saved.content,*person));
            fs::write(output.join(format!("{stem}.other.txt")),counterpart_text(other,event,kind,&person)?)?;written.push(format!("{stem}.other.txt"));
        }
    }
    if !lives.is_empty() {
        let scores=notability::scores(&saved.world,&saved.content);
        let biographies=biography_index(&saved,&scores);
        for person in lives {
            let file=format!("life-{}.txt",person.0);
            fs::write(output.join(&file),life_text(&saved.world,&saved.content,&run_line(&saved),person,&biographies))?;written.push(file);
        }
    }
    for file in written {println!("{file}");}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::{Bundle,Good,Impression,ProposalClass,Reason};

    /// Eight idle people in one town, one of whom has seen a theft and holds an impression resting on it, and a
    /// record of refusals and warnings written by hand so that the ordering is the only thing under test.
    fn world() -> (World,Vec<EventId>,EventId) {
        let mut content=crate::test_support::content().clone();content.population.count=8;content.population.cast=false;content.crime.lift_notice=30000;content.resolve_runtime().unwrap();
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut world=World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),71).told_in(crate::test_support::telling(&content));
        let town=world.content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Town).unwrap().id;
        for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;person.sheet.traits.clear();person.conditions.clear();}
        world.lift(PlayerId(0),PlayerId(1),Bundle {goods:vec![Good::Col {amount:10}]}).unwrap();
        let seen=world.players[2].incidents.held().first().expect("a bystander noticed").reference();
        let ill=world.content.impressions[0].id;
        world.players[2].impressions.push(Impression {impression:ill,about:PlayerId(0),support:std::array::from_fn(|at|(at==0).then_some(seen))});
        let kind=|wanted:&str|world.content.chronicle_kinds.iter().find(|kind|kind.name==wanted).unwrap().id;
        let (refused,offer,proposed)=(kind("commitment-refused"),kind("storylet-offer"),kind("commitment-proposed"));
        let warn=world.content.storylets.iter().find(|storylet|storylet.name=="warn-a-friend").unwrap().id;
        let place=world.players[2].body.location;
        // An impression held against the person (negative), one held in their favour (positive), and an expected
        // answer; the favourable one is a refusal driven by something else.
        let against=Reason {reference:ReasonRef::Impression {impression:ill,about:PlayerId(0)},weight:-300};
        let favour=Reason {reference:ReasonRef::Impression {impression:ill,about:PlayerId(0)},weight:300};
        let plain=Reason {reference:ReasonRef::Trait(a2_base::ids::TraitId(0)),weight:100};
        let answer=Reason {reference:ReasonRef::ExpectedAnswer {of:PlayerId(0),class:ProposalClass::Practical},weight:-40};
        let (c0,c1)=(Some(a2_base::ids::CommitmentId(0)),Some(a2_base::ids::CommitmentId(1)));
        // Written in time order, so that an event's slot is its ID.
        let events=[(refused,vec![PlayerId(2),PlayerId(0)],vec![against.clone()],0,None),(refused,vec![PlayerId(3),PlayerId(0)],vec![against.clone()],0,None),
            (refused,vec![PlayerId(4),PlayerId(0)],vec![plain.clone()],0,None),(offer,vec![PlayerId(2),PlayerId(3),PlayerId(0)],vec![against.clone()],i32::from(warn.0),None),
            (refused,vec![PlayerId(5),PlayerId(0)],vec![against],0,None),(refused,vec![PlayerId(6),PlayerId(0)],vec![favour],0,None),
            (proposed,vec![PlayerId(0),PlayerId(6)],vec![answer.clone()],0,c0),(proposed,vec![PlayerId(0),PlayerId(7)],vec![answer],0,c1),
            (refused,vec![PlayerId(6),PlayerId(0)],vec![plain],0,c0)];
        let mut ids=Vec::new();
        for (at,(kind,actors,reasons,value,commitment)) in events.into_iter().enumerate() {
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            let time=SimTime(world.time.0+1+u32::try_from(at).unwrap()*MINUTES_PER_DAY);
            world.chronicle.push(ChronicleEvent {id,time,kind,actors,location:place,reasons,item:None,commitment,fact:None,value,second:None,expedition:None});
            ids.push(id);
        }
        let warning=ids[3];
        (world,ids,warning)
    }

    #[test]
    fn a_rule_orders_by_notability_then_event_id_and_names_only_what_it_means() {
        let (world,ids,warning)=world();let content=world.content.clone();
        let chosen=select(&world,&content,Rule::RefusalsNamingImpression,10).unwrap();
        // Only refusals with an impression held against the proposer are chosen, in the stated order; one that names
        // an impression in their favour, and one that names none, are not.
        let mut expected:Vec<EventId>=vec![ids[0],ids[1],ids[4]];
        let scores=notability::scores(&world,&content);
        expected.sort_by_key(|id|(std::cmp::Reverse(scores[id.index()]),*id));
        assert_eq!(chosen.iter().map(|(id,_)|*id).collect::<Vec<_>>(),expected);
        assert!(chosen.iter().all(|(id,score)|*score==scores[id.index()]));
        assert_eq!(select(&world,&content,Rule::RefusalsNamingImpression,2).unwrap(),chosen[..2]);
        assert_eq!(select(&world,&content,Rule::WarningsTold,10).unwrap().iter().map(|(id,_)|*id).collect::<Vec<_>>(),[warning]);
        // The answer rule picks the proposal that named an expected answer and was then refused, not the unrefused one.
        assert_eq!(select(&world,&content,Rule::RefusalsNamingAnswer,10).unwrap().iter().map(|(id,_)|*id).collect::<Vec<_>>(),[ids[6]]);
        // With nothing to choose the rule fails and names itself, rather than returning nothing.
        let mut bare=world.clone();bare.chronicle.truncate(ids[0].index());
        assert!(select(&bare,&content,Rule::RefusalsNamingAnswer,10).unwrap_err().to_string().contains("refusals-naming-answer"));
        assert!(Rule::parse("bogus").unwrap_err().to_string().contains("refusals-naming-impression"));
    }

    #[test]
    fn a_packet_is_the_same_bytes_twice_and_says_what_was_held_and_why() {
        let (world,ids,_)=world();let content=world.content.clone();
        let render=||join(item(&world,&content,&world,&world.chronicle[ids[0].index()]));
        let (first,second)=(render(),render());
        assert_eq!(first,second);
        for expected in ["== The event ==","== Reasons recorded on it ==","weight -300:","rests on stole by","learned at: ","== What each held at minute","impressions held:","acts held of or to these people: 1","== What followed"] {
            assert!(first.contains(expected),"missing {expected:?} in\n{first}");
        }
        let biographies=BiographyIndex::with(&world,&content,&notability::scores(&world,&content),&[],&[]);
        let life=life_text(&world,&content,"run: test",PlayerId(2),&biographies);
        assert_eq!(life,life_text(&world,&content,"run: test",PlayerId(2),&biographies));
        assert!(life.contains("== Held at the end")&&life.contains("== The chronicle, days"),"{life}");
    }

    #[test]
    fn a_life_shows_the_most_recent_events_and_says_what_was_cut() {
        let (mut world,ids,_)=world();let content=world.content.clone();
        let refused=world.chronicle[ids[0].index()].kind;let place=world.chronicle[ids[0].index()].location;
        let start=world.chronicle.last().unwrap().time.0+60;
        let first=world.chronicle.len();
        for at in 0..500u32 {
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            world.chronicle.push(ChronicleEvent {id,time:SimTime(start+at*60),kind:refused,actors:vec![PlayerId(2),PlayerId(0)],location:place,reasons:Vec::new(),item:None,commitment:None,fact:None,value:0,second:None,expedition:None});
        }
        world.time=SimTime(start+500*60);
        let biographies=BiographyIndex::with(&world,&content,&notability::scores(&world,&content),&[],&[]);
        let life=life_text(&world,&content,"run: test",PlayerId(2),&biographies);
        let shown=|id:usize|life.contains(&format!("#{:<6} ",id));
        assert!(shown(first+499)&&!shown(first),"{life}");
        let year=2+500;
        assert!(life.contains(&format!("(earlier {} events not shown",year-LIFE_EVENTS_SHOWN)),"{life}");
        assert!(life.find(&format!("#{:<6} ",first+300)).unwrap()<life.find(&format!("#{:<6} ",first+499)).unwrap(),"newest last");
    }
}

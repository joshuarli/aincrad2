//! Who holds a particular act, on whose word, and where the word began. Read from a saved run's
//! stores and chronicle; nothing here is seen by anyone in the world.
use a2_base::ids::{EventId,IncidentKindId,ItemId,LocationId,PlayerId};
use a2_content::Content;
use a2_protocol::{Incident,IncidentSource,IncidentStatus,ReasonRef};
use a2_sim::World;

/// What makes two records one incident: kind, doer, target and day.
pub(crate) type Key=(IncidentKindId,PlayerId,Option<PlayerId>,u32);

/// Where the word of an incident began, as far as the stores and the chronicle of the run show.
#[derive(Clone,PartialEq,Eq,Debug)]
pub(crate) enum Root {
    /// Someone who holds it as their own part in the act or their own sight of it.
    Witness(PlayerId),
    /// The first teller does not hold it and never did: the hearer's learning cites a talk that cites a lie
    /// of theirs. `holds` are the doers the liar holds for the same kind of act, target and day.
    Lie {liar:PlayerId,lie:EventId,holds:Vec<PlayerId>},
    Read {item:ItemId},
    Board {location:LocationId},
    /// The next teller back no longer holds it and no lie is recorded: they let it go, or the chain turns on itself.
    Lost {at:PlayerId},
}

/// One holder's incident followed back teller by teller. The first link is the holder asked about.
#[derive(Clone,PartialEq,Eq,Debug)]
pub(crate) struct Trace {pub chain:Vec<(PlayerId,Incident)>,pub root:Root}

fn event_causes(world:&World,event:EventId)->impl Iterator<Item=EventId>+'_ {
    world.chronicle[event.index()].reasons.iter().filter_map(|reason|match reason.reference {ReasonRef::Event(cause)=>Some(cause),_=>None})
}

/// The lie by `teller` behind `hearer`'s learning of the incident, if the chronicle records one: the
/// learning cites the talk, and the talk cites each lie told in it.
fn lie_behind(world:&World,content:&Content,hearer:PlayerId,key:Key,teller:PlayerId)->Option<EventId> {
    let learned=world.players[hearer.index()].incidents.learned_event(key)?;
    let is_lie=|event:EventId|content.chronicle_kinds[world.chronicle[event.index()].kind.index()].name=="lie"&&world.chronicle[event.index()].actors.first()==Some(&teller);
    event_causes(world,learned).flat_map(|talk|event_causes(world,talk)).find(|event|is_lie(*event))
}

/// Follows `holder`'s incident back through each teller's own store to a witness, a book, a board, or the
/// teller who made it up. Nothing when `holder` does not hold it.
pub(crate) fn trace(world:&World,content:&Content,holder:PlayerId,key:Key)->Option<Trace> {
    let mut chain:Vec<(PlayerId,Incident)>=Vec::new();let mut at=holder;
    loop {
        let incident=world.players[at.index()].incidents.get(key)?.clone();
        chain.push((at,incident.clone()));
        let root=match incident.source {
            IncidentSource::TookPart|IncidentSource::Saw=>Root::Witness(at),
            IncidentSource::Read {item}=>Root::Read {item},
            IncidentSource::Board {location}=>Root::Board {location},
            IncidentSource::Told {by}=>{
                if !chain.iter().any(|(seen,_)|*seen==by)&&world.players[by.index()].incidents.get(key).is_some() {at=by;continue;}
                // A teller who stands as the root of something they do not hold either let it go or never held it.
                let claimed=incident.evidence.known_origin().is_some_and(|origin|origin.actor==by);
                match lie_behind(world,content,at,key,by).filter(|_|claimed) {
                    Some(lie)=>Root::Lie {liar:by,lie,holds:world.players[by.index()].incidents.held().iter().filter(|held|held.kind==key.0&&held.target==key.2&&held.day==key.3).map(|held|held.doer).collect()},
                    None=>Root::Lost {at:by},
                }
            },
        };
        return Some(Trace {chain,root});
    }
}

fn name(world:&World,content:&Content,person:PlayerId)->String {format!("{} (#{})",a2_analysis::history::player_name(world,content,person),person.0)}

/// One incident as its holder has it, in a line.
pub(crate) fn line(world:&World,content:&Content,incident:&Incident)->String {
    let source=match incident.source {
        IncidentSource::TookPart=>"took part".to_owned(),IncidentSource::Saw=>"saw it".to_owned(),
        IncidentSource::Told {by}=>format!("told by {}",name(world,content,by)),
        IncidentSource::Read {item}=>format!("read in item #{}",item.0),
        IncidentSource::Board {location}=>format!("read on the board at {}",content.locations[location.index()].name),
    };
    let status=match incident.status {IncidentStatus::Held=>"held",IncidentStatus::Contested=>"contested",IncidentStatus::Withdrawn=>"withdrawn"};
    format!("{} by {}{} on day {}: {source}, {} hops, confidence {}, {status}",content.incidents[incident.kind.index()].name,name(world,content,incident.doer),
        incident.target.map_or_else(String::new,|target|format!(" to {}",name(world,content,target))),incident.day,incident.hops,incident.confidence.get())
}

/// What `holder` makes of the people their incidents are of, each impression with the incidents it rests on
/// as the holder has them now, newest first. Empty when they hold none.
pub(crate) fn impressions(world:&World,content:&Content,holder:PlayerId)->Vec<String> {
    let person=&world.players[holder.index()];
    let mut lines=Vec::new();
    for held in &person.impressions {
        let definition=&content.impressions[held.impression.index()];
        lines.push(format!("{} of {}: {}",definition.name,name(world,content,held.about),definition.says));
        for support in held.supporting() {
            match person.incidents.get((support.kind,support.doer,support.target,support.day)) {
                Some(incident)=>lines.push(format!("  rests on {}",line(world,content,incident))),
                None=>lines.push(format!("  rests on {} by {} on day {}, no longer held",content.incidents[support.kind.index()].name,name(world,content,support.doer),support.day)),
            }
        }
    }
    lines
}

/// Every holder of an incident of `kind` laid to `doer` (narrowed by target, day and holder where given),
/// each followed back to where the word began.
pub(crate) fn report(world:&World,content:&Content,kind:IncidentKindId,doer:PlayerId,target:Option<PlayerId>,day:Option<u32>,holder:Option<PlayerId>)->Vec<String> {
    let mut lines=Vec::new();
    for person in world.players.iter().filter(|person|holder.is_none_or(|holder|holder==person.id)) {
        for incident in person.incidents.held().iter().filter(|held|held.kind==kind&&held.doer==doer&&target.is_none_or(|target|held.target==Some(target))&&day.is_none_or(|day|held.day==day)) {
            let traced=trace(world,content,person.id,incident.key()).expect("a held incident is traced");
            lines.push(format!("{} holds {}",name(world,content,person.id),line(world,content,incident)));
            for (teller,told) in traced.chain.iter().skip(1) {lines.push(format!("  <- {} holds {}",name(world,content,*teller),line(world,content,told)));}
            lines.push(format!("  root: {}",match &traced.root {
                Root::Witness(who)=>format!("{} was there",name(world,content,*who)),
                Root::Lie {liar,lie,holds}=>format!("{} named another doer (lie, event #{}){}",name(world,content,*liar),lie.0,
                    if holds.is_empty() {"; they hold no such act of anyone now".to_owned()} else {format!("; they hold it of {}",holds.iter().map(|doer|name(world,content,*doer)).collect::<Vec<_>>().join(", "))}),
                Root::Read {item}=>format!("written in item #{}",item.0),
                Root::Board {location}=>format!("posted at {}",content.locations[location.index()].name),
                Root::Lost {at}=>format!("lost at {}, who no longer holds it",name(world,content,*at)),
            }));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::{Act,Action,Bundle,Good,IncidentAssertion,Turn};

    /// Eight idle people in one town of the shipped world, where every bystander notices a lift.
    fn town()->World {
        let mut content=crate::test_support::content().clone();content.population.count=8;content.population.cast=false;content.crime.lift_notice=30000;content.resolve_runtime().unwrap();
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut world=World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),71);
        let town=world.content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Town).unwrap().id;
        for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;person.sheet.traits.clear();person.conditions.clear();}
        world
    }
    fn tell(world:&mut World,from:PlayerId,to:PlayerId,said:IncidentAssertion) {
        world.players[from.index()].activity=None;
        let report=world.apply(from,Turn {acts:vec![Act::Tell {to,facts:Vec::new(),incidents:vec![said],via:None}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
    }

    #[test]
    fn a_lie_naming_another_doer_is_held_by_the_hearer_and_traced_to_the_liar_and_a_true_word_to_its_witness() {
        let mut world=town();let content=world.content.clone();
        let (thief,victim,framed)=(PlayerId(0),PlayerId(1),PlayerId(6));
        // Three people are away while the theft happens; everyone who stays sees it.
        let away=content.locations.iter().find(|location|location.id!=world.players[0].body.location).unwrap().id;
        let town=world.players[0].body.location;
        let (dupe,relay,last)=(PlayerId(3),PlayerId(4),PlayerId(5));
        for absent in [dupe,relay,last] {world.players[absent.index()].body.location=away;}
        world.lift(thief,victim,Bundle {goods:vec![Good::Col {amount:10}]}).unwrap();
        for absent in [dupe,relay,last] {world.players[absent.index()].body.location=town;assert!(world.players[absent.index()].incidents.is_empty());}
        let witness=PlayerId(2);
        let seen=world.players[witness.index()].incidents.held().first().expect("a bystander noticed").clone();
        let key=seen.key();assert_eq!((seen.doer,seen.target),(thief,Some(victim)));
        // A true word passes from the witness through two mouths.
        tell(&mut world,witness,relay,IncidentAssertion {incident:seen.reference(),doer:None});
        tell(&mut world,relay,last,IncidentAssertion {incident:seen.reference(),doer:None});
        let honest=trace(&world,&content,last,key).unwrap();
        assert_eq!(honest.chain.iter().map(|(who,held)|(*who,held.hops)).collect::<Vec<_>>(),[(last,2),(relay,1),(witness,0)]);
        assert_eq!(honest.root,Root::Witness(witness));
        // The thief lays it at someone else's door; the dupe holds the false act, and it is traced to the liar.
        let own=world.players[thief.index()].incidents.get(key).expect("the thief holds their own theft").clone();
        tell(&mut world,thief,dupe,IncidentAssertion {incident:own.reference(),doer:Some(framed)});
        let false_key=(key.0,framed,key.2,key.3);
        let held=world.players[dupe.index()].incidents.get(false_key).expect("the hearer holds the lie").clone();
        assert_eq!((held.source,held.status),(IncidentSource::Told {by:thief},IncidentStatus::Held));
        let lied=trace(&world,&content,dupe,false_key).unwrap();
        let lie=world.chronicle.iter().rev().find(|event|content.chronicle_kinds[event.kind.index()].name=="lie").expect("the lie is recorded").id;
        assert_eq!((lied.chain.len(),lied.root.clone()),(1,Root::Lie {liar:thief,lie,holds:vec![thief]}));
        // Passed on in good faith, it is still the liar's.
        tell(&mut world,dupe,last,IncidentAssertion {incident:held.reference(),doer:None});
        let passed=trace(&world,&content,last,false_key).unwrap();
        assert_eq!((passed.chain.iter().map(|(who,_)|*who).collect::<Vec<_>>(),passed.root),(vec![last,dupe],Root::Lie {liar:thief,lie,holds:vec![thief]}));
        // The reading says so in words, for every holder of the charge.
        let stole=content.incidents.iter().find(|kind|kind.name=="stole").unwrap().id;
        let lines=report(&world,&content,stole,framed,None,None,None);
        assert_eq!(lines.iter().filter(|line|line.contains(" holds stole by ")&&!line.starts_with("  ")).count(),2,"{lines:#?}");
        assert!(lines.iter().filter(|line|line.starts_with("  root: ")).all(|line|line.contains("named another doer (lie, event #")&&line.contains(&format!("(#{})",thief.0))),"{lines:#?}");
        assert!(report(&world,&content,stole,thief,Some(victim),Some(key.3),Some(last)).last().unwrap().contains("was there"));
        // Someone who holds nothing of it has no trace, and a teller who let it go leaves the word lost.
        assert!(trace(&world,&content,framed,false_key).is_none());
        let mut forgetful=world.clone();forgetful.players[relay.index()].incidents=Default::default();
        assert_eq!(trace(&forgetful,&content,last,key).unwrap().root,Root::Lost {at:relay});
    }
}

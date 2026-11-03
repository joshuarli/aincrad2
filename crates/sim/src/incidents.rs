//! Who comes to hold an incident. The store itself, with its merging and letting go, is the
//! model's; here the world hands a particular act to the people who came to know of it.
use a2_base::ids::{EventId,PlayerId};
use a2_content::runtime::FactName;
use crate::state::FactKey;
use a2_base::Permille;
use a2_content::{ChronicleConsequence,ChronicleValueType};
use a2_model::incident::{IncidentKey,Keeping,Kept};
use a2_protocol::{EvidenceId,EvidenceStatus,Incident,IncidentSource,IncidentStatus};
use crate::World;

/// How near the act the nearest word of it stands: anything nearer is the holder's own part or sight.
const WORD:u8=2;

impl World {
    /// Hands `holder` one arrival of an incident with the event it arrived at, under the pack's
    /// bounds. Every way an incident reaches a person ends here. With no room for incidents at
    /// all nothing is kept, which is how a pack switches them off.
    pub(crate) fn hold_incident(&mut self,holder:PlayerId,incident:Incident,learned_event:Option<EventId>)->Kept {
        assert!(!self.is_outsider(holder),"an outsider receives the whole incident delivery at the barrier");
        let content=&self.content;let today=self.time.day();
        let player=&mut self.players[holder.index()];
        let (incidents,relations)=(&mut player.incidents,&player.relations);
        let reading=a2_model::impression::Reading {impressions:&content.impressions,holder,friend:&|other|relations.iter().any(|tie|tie.friend&&tie.to==other),today,limit:usize::from(content.tuning.impression_limit)};
        let mut counts=reading.could_count(&incident);
        let kept=incidents.take_in_letting_go(incident,learned_event,&Keeping {limit:usize::from(content.tuning.incident_limit),kinds:&content.incidents,today,holder,relations},&mut |gone|counts|=reading.could_count(gone));
        if kept!=Kept::Dropped&&counts {self.read_impressions(holder);}
        kept
    }
    /// The deed belief the same act adds to, where the incident's kind names one and the pack keeps deeds:
    /// whatever would keep that deed unsaid keeps the incident unsaid.
    pub(crate) fn incident_deed_key(&self,incident:&Incident)->Option<FactKey> {
        let deed=self.content.incidents[incident.kind.index()].deed?;
        Some(FactKey {kind:self.content.runtime.fact(FactName::Deed)?,a:incident.doer.0,b:u32::from(deed.0)})
    }
    /// Says to `to` an incident `from` holds. The hearer has it as told by that person and one retelling
    /// further off, as sure as they would be of a fact from the same mouth, with whoever the teller had
    /// it from kept as its root. With `named`, the teller says that person did it: nothing of how they
    /// came by the true act goes with the false one, and they stand as its only root.
    pub(crate) fn tell_incident(&mut self,from:PlayerId,to:PlayerId,mut incident:Incident,named:Option<PlayerId>,cause:Option<EventId>) {
        if self.is_outsider(to) {self.defer_effect(crate::company_effects::Effect::TellIncident {from,to,incident,named,cause});return;}
        if from==to {return;}
        if let Some(doer)=named {
            incident.doer=doer;incident.hops=0;incident.learned=self.time;incident.status=IncidentStatus::Held;
            incident.evidence=EvidenceStatus {known_origin:Some(EvidenceId {actor:from,at:self.time}),..Default::default()};
        }
        incident.evidence.observed_remainder=0;
        incident.evidence.received=Some(EvidenceId {actor:from,at:incident.learned});
        incident.confidence=self.told_confidence(from,to,incident.confidence);
        // Of an act of one's own that adds to a name, the word is a boast and is taken as one.
        if incident.doer==from&&self.content.incidents[incident.kind.index()].deed.is_some() {incident.confidence=incident.confidence.min(Permille::new(i32::from(self.content.renown.brag_confidence)));}
        incident.source=IncidentSource::Told {by:from};incident.hops=incident.hops.saturating_add(1);incident.learned=self.time;
        self.hear_incident(to,incident,from,cause);
    }
    /// Hands `holder` an incident that reached them by `said_by`'s word, and records the learning where it
    /// was one: the incident is new to them, or a root they had not heard from now supports it. Nothing is
    /// written for the same word again, for an arrival that found no room, or for word of what the holder
    /// took part in or saw, whose record is the act's own event. The record cites what carried the word.
    pub(crate) fn hear_incident(&mut self,holder:PlayerId,incident:Incident,said_by:PlayerId,cause:Option<EventId>)->Kept {
        let key=incident.key();
        let own=self.players[holder.index()].incidents.get(key).is_some_and(|held|held.source.distance()<IncidentSource::Told {by:said_by}.distance());
        let kept=self.hold_incident(holder,incident,cause);
        // Word that names another doer for an act the holder saw is known false as it is heard.
        let seen_otherwise=kept!=Kept::Dropped&&self.players[holder.index()].incidents.held().iter().any(|own|own.source.distance()<WORD&&self.same_act_other_doer(own.key(),key));
        if own||!matches!(kept,Kept::New|Kept::Supported) {if seen_otherwise {self.find_incident_false(holder,key);}return kept;}
        let person=&self.players[holder.index()];
        let held=person.incidents.get(key).expect("an incident kept is held");
        // Where this arrival is how the holder now has it, the record is where they learned it.
        let adopted=kept==Kept::New||(cause.is_some()&&person.incidents.learned_event(key)==cause);
        let receipt=crate::receipt::Receipt::IncidentLearned {holder,teller:said_by,doer:held.doer,target:held.target,incident:held.kind,hops:i32::from(held.hops)};
        let event=self.record_with_causes(receipt,person.body.location,Some(Vec::new()),cause.map(crate::receipt::event_reason).into_iter().collect(),None);
        if adopted {self.players[holder.index()].incidents.set_learned_event(key,event);}
        if seen_otherwise {self.find_incident_false(holder,key);}
        kept
    }
    /// Gives each of `holders` the acts the event's kind declares, as someone who came to know of the
    /// event. It is called wherever the event's deed or its relationship memory is given, with the same
    /// people, so an act nobody noticed is held by nobody but whoever did it. The doer and the
    /// person it was done to took part; anyone else saw. Holding an incident teaches no deed.
    pub(crate) fn witness_incidents(&mut self,event:EventId,holders:&[PlayerId]) {self.witness_incidents_by(event,holders,None);}
    /// The same, of an event that names several doers, for the one of them whose deed is being taught:
    /// each of a posting's accusers is taught as a false accuser in turn, and holds their own part once.
    pub(crate) fn witness_incidents_by(&mut self,event:EventId,holders:&[PlayerId],one:Option<PlayerId>) {
        if self.content.tuning.incident_limit==0 {return;}
        let content=self.content.clone();
        let recorded=&self.chronicle[event.index()];
        let definition=&content.chronicle_kinds[recorded.kind.index()];
        let (day,time,place)=(recorded.time.day(),recorded.time,recorded.location);
        for line in &definition.consequences {
            let ChronicleConsequence::Incident {kind,doer,target}=*line else {continue;};
            let recorded=&self.chronicle[event.index()];
            let doers:Vec<PlayerId>=if matches!(definition.schema.roles[usize::from(doer)].value_type,ChronicleValueType::Group {..}) {recorded.actors.get(usize::from(doer)..).unwrap_or(&[]).iter().copied().filter(|doer|one.is_none_or(|one|one==*doer)).collect()} else {recorded.actors.get(usize::from(doer)).copied().into_iter().collect()};
            for doer in doers {
            let recorded=&self.chronicle[event.index()];
            let (first,group)=match target {
                None=>(None,&[][..]),
                Some(role)=>{let at=usize::from(role).min(recorded.actors.len());(recorded.actors.get(at).copied(),if matches!(definition.schema.roles[usize::from(role)].value_type,ChronicleValueType::Group {..}) {&recorded.actors[at..]} else {&[][..]})},
            };
            let arrivals:Vec<_>=holders.iter().copied().filter(|holder|self.players[holder.index()].is_alive()).map(|holder|{
                let target=if group.contains(&holder) {Some(holder)} else {first}.filter(|target|*target!=doer);
                let source=if holder==doer||target==Some(holder) {IncidentSource::TookPart} else {IncidentSource::Saw};
                let evidence=EvidenceStatus {known_origin:Some(EvidenceId {actor:holder,at:time}),observed_at:Some(time),..Default::default()};
                (holder,Incident {kind,doer,target,day,place:Some(place),source,evidence,confidence:Permille::ONE,hops:0,learned:self.time,status:IncidentStatus::Held})
            }).collect();
            let witnessed:Vec<(PlayerId,a2_protocol::IncidentRef)>=arrivals.iter().map(|(holder,incident)|(*holder,incident.reference())).collect();
            for (holder,incident) in arrivals {
                self.witness_incident(holder,incident,event);
            }
            self.presume_from_witnessing(&witnessed);
            }
        }
    }
    pub(crate) fn witness_incident(&mut self,holder:PlayerId,incident:Incident,event:EventId) {
        if self.delivers_later(holder) {self.defer_effect(crate::company_effects::Effect::WitnessIncident {holder,incident,event});return;}
        let key=incident.key();
        self.hold_incident(holder,incident,Some(event));
        for told in self.contradicted_by(holder,key) {self.find_incident_false(holder,told);}
    }
    /// Whether two incidents are the same act laid to different doers: the same kind, day and person it was
    /// done to. Only an act that can be laid at another's door is ever in question, and only one done to
    /// someone, since the people of two acts done to nobody in particular are not otherwise told apart.
    fn same_act_other_doer(&self,one:IncidentKey,other:IncidentKey)->bool {
        self.content.incidents[one.0.index()].lie_allowed&&one.0==other.0&&one.2.is_some()&&one.2==other.2&&one.3==other.3&&one.1!=other.1
    }
    /// The incidents `holder` has on another's word that their own sight of `seen` shows to name the wrong doer.
    fn contradicted_by(&self,holder:PlayerId,seen:IncidentKey)->Vec<IncidentKey> {
        if !self.content.incidents[seen.0.index()].lie_allowed {return Vec::new();}
        let store=&self.players[holder.index()].incidents;
        if !store.get(seen).is_some_and(|own|own.source.distance()<WORD) {return Vec::new();}
        store.held().iter().filter(|held|held.source.distance()>=WORD&&held.status!=IncidentStatus::Withdrawn&&self.same_act_other_doer(seen,held.key())).map(Incident::key).collect()
    }
    /// `holder` saw for themself that the act of `told` was another's doing. The told incident is kept,
    /// withdrawn, as evidence of having been misled, and whoever told it at first hand is held to have
    /// misinformed them, exactly as when a told fact is seen to be wrong.
    fn find_incident_false(&mut self,holder:PlayerId,told:IncidentKey) {
        // Found false once, it stays so: hearing it again is not being misled again.
        let Some(held)=self.players[holder.index()].incidents.get(told).filter(|held|held.status!=IncidentStatus::Withdrawn).cloned() else {return;};
        self.players[holder.index()].incidents.set_status(told,IncidentStatus::Withdrawn);
        self.read_impressions(holder);
        let IncidentSource::Told {by}=held.source else {return;};
        if by==holder||held.hops!=1 {return;}
        let Some(what)=self.incident_deed_key(&held) else {return;};
        let event=self.record(crate::receipt::Receipt::Misinformed {learner:holder,teller:by,what,confidence:i32::from(held.confidence.get()),actual:0},self.players[holder.index()].body.location);
        self.blame_misinformer(holder,by,event,held.confidence);
    }
    /// Marks as withdrawn what `holder` has on `root`'s word of `doer` doing `deed`: the word of someone
    /// shown, or owning, to have spoken falsely. What the holder took part in or saw stands. The incidents
    /// are kept and count for nothing. Returns how many were withdrawn.
    pub(crate) fn withdraw_word_of(&mut self,holder:PlayerId,root:PlayerId,doer:PlayerId,deed:a2_base::ids::DeedKindId)->usize {
        let content=self.content.clone();
        let store=&mut self.players[holder.index()].incidents;
        let keys:Vec<IncidentKey>=store.held().iter().filter(|held|held.doer==doer&&held.status!=IncidentStatus::Withdrawn&&held.source.distance()>=WORD&&content.incidents[held.kind.index()].deed==Some(deed)&&held.evidence.known_origin.is_some_and(|origin|origin.actor==root)).map(Incident::key).collect();
        for key in &keys {store.set_status(*key,IncidentStatus::Withdrawn);}
        if !keys.is_empty() {self.read_impressions(holder);}
        keys.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_base::SimTime;
    use a2_model::incident::IncidentKey;
    use a2_protocol::{Act,Action,Bundle,Failure,Good,IncidentAssertion,Turn,TurnReport};
    use crate::receipt::Receipt;
    use crate::state::{Belief,ItemOwner,Source};

    fn directory()->std::path::PathBuf {std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")}
    fn content(people:u16,limit:Option<u16>)->a2_content::Content {
        let mut content=a2_cardinal::compile(&directory()).unwrap();content.population.count=people;content.population.cast=false;
        if let Some(limit)=limit {content.tuning.incident_limit=limit;}
        content.resolve_runtime().unwrap();content
    }
    fn world_of(content:&a2_content::Content)->World {World::new(content,&a2_cardinal::battle::compile_battle(&directory()).unwrap(),71)}
    /// Eight people standing idle in one town, holding nothing of one another.
    fn town_world()->World {
        let mut world=world_of(&content(8,None));
        let town=world.content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Town).unwrap().id;
        for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;}
        world
    }
    fn kind(world:&World,name:&str)->IncidentKindId {world.content.incidents.iter().find(|kind|kind.name==name).unwrap().id}
    fn holders(world:&World,kind:IncidentKindId)->Vec<PlayerId> {world.players.iter().filter(|person|person.incidents.held().iter().any(|held|held.kind==kind)).map(|person|person.id).collect()}
    fn coins(amount:u32)->Bundle {Bundle {goods:vec![Good::Col {amount}]}}

    #[test]
    fn an_unnoticed_theft_leaves_an_incident_with_the_thief_alone() {
        let mut world=town_world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
        let (thief,victim)=(PlayerId(0),PlayerId(1));let town=world.players[0].body.location;
        let events=world.chronicle.len();
        world.lift(thief,victim,coins(10)).unwrap();
        let stole=kind(&world,"stole");let theft=world.crimes.ledger[0].event;
        assert!(world.crimes.ledger[0].witnesses.is_empty());assert_eq!(holders(&world,stole),[thief]);
        let held=&world.players[0].incidents.held()[0];
        assert_eq!((held.kind,held.doer,held.target,held.day,held.place),(stole,thief,Some(victim),world.time.day(),Some(town)));
        assert_eq!((held.source,held.hops,held.confidence,held.status,held.learned),(IncidentSource::TookPart,0,Permille::ONE,IncidentStatus::Held,world.time));
        assert_eq!(held.evidence.known_origin,Some(EvidenceId {actor:thief,at:world.time}));
        assert_eq!(world.players[0].incidents.learned_event(held.key()),Some(theft),"the act itself is where its doer learned it");
        assert_eq!(world.observe(thief).me.incidents,world.players[0].incidents.held());
        // The borrowed view reads the store where it is kept and says the same as the owned one.
        let borrowed=world.observe_view_minding(thief,world.players[0].mind.status());
        assert!(std::ptr::eq(borrowed.me.incidents,world.players[0].incidents.held()));
        assert_eq!(borrowed.into_observation(),world.observe_state(thief));
        let owned=world.observe(thief);assert_eq!(crate::view::AgentView::from_observation(&owned).me.incidents,world.players[0].incidents.held());
        for other in 1..8 {assert!(world.observe(PlayerId(other)).me.incidents.is_empty());}
        // The act's own event is its record: nothing further is written for whoever was there.
        assert!(world.chronicle.range(events..).all(|event|world.content.chronicle_kinds[event.kind.index()].name!="fact-learned"||event.actors==[thief]));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_noticed_theft_leaves_an_incident_with_each_who_noticed_and_no_one_else() {
        let mut world=town_world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=1000;
        let remote=world.content.locations.iter().find(|location|location.id!=world.players[0].body.location).unwrap().id;
        for (raw,person) in world.players.iter_mut().enumerate() {person.sheet.traits.clear();person.conditions.clear();if raw>4 {person.body.location=remote;}}
        let (thief,victim)=(PlayerId(0),PlayerId(1));
        world.lift(thief,victim,coins(10)).unwrap();
        let stole=kind(&world,"stole");let noticed=world.crimes.ledger[0].witnesses.clone();
        assert!(!noticed.is_empty(),"somebody noticed");assert!(noticed.len()<4,"and somebody standing there did not");
        let mut expected=noticed.clone();expected.push(thief);expected.sort();
        assert_eq!(holders(&world,stole),expected);
        for holder in expected {
            let held=world.players[holder.index()].incidents.held();assert_eq!(held.len(),1);
            assert_eq!((held[0].doer,held[0].target),(thief,Some(victim)));
            assert_eq!(held[0].source,if holder==thief||holder==victim {IncidentSource::TookPart} else {IncidentSource::Saw});
            assert_eq!(held[0].evidence.known_origin.unwrap().actor,holder,"each who saw is a root of their own");
        }
    }

    #[test]
    fn the_carrier_of_stolen_goods_is_held_the_doer_by_the_recogniser_and_the_first_thief_is_not_revealed() {
        let mut world=town_world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
        let (thief,victim,buyer)=(PlayerId(0),PlayerId(1),PlayerId(2));let item=world.players[1].weapon.unwrap();
        world.lift(thief,victim,Bundle {goods:vec![Good::Item {item}]}).unwrap();
        world.transfer_item(item,ItemOwner::Player(buyer));world.players[2].weapon=Some(item);
        world.recognise_stolen_items();
        let stole=kind(&world,"stole");let recognition=world.chronicle.iter().rev().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="caught-stealing").unwrap().id;
        let held=world.players[1].incidents.held();
        assert_eq!(held.len(),1);
        assert_eq!((held[0].kind,held[0].doer,held[0].target,held[0].source),(stole,buyer,None,IncidentSource::Saw));
        assert_eq!(world.players[1].incidents.learned_event(held[0].key()),Some(recognition));
        assert!(world.players.iter().filter(|person|person.id!=thief).all(|person|person.incidents.held().iter().all(|held|held.doer!=thief)),"nobody but the thief holds the theft");
        assert_eq!(holders(&world,stole),[thief,victim]);assert!(world.players[2].incidents.is_empty(),"the carrier knows of no theft");
        // Seeing the piece again on the same day is the same incident.
        let before=world.players[1].incidents.clone();world.recognise_stolen_items();assert_eq!(world.players[1].incidents,before);
    }

    #[test]
    fn holding_an_incident_writes_no_deed_belief_and_no_event() {
        let mut world=town_world();let (events,stole)=(world.chronicle.len(),kind(&world,"stole"));
        let beliefs:Vec<_>=world.players.iter().map(|person|person.beliefs.clone()).collect();
        let told=Incident {kind:stole,doer:PlayerId(3),target:Some(PlayerId(4)),day:0,place:None,source:IncidentSource::Told {by:PlayerId(5)},evidence:EvidenceStatus {known_origin:Some(EvidenceId {actor:PlayerId(5),at:SimTime::ZERO}),received:Some(EvidenceId {actor:PlayerId(5),at:world.time}),..Default::default()},confidence:Permille::new(600),hops:1,learned:world.time,status:IncidentStatus::Held};
        assert_eq!(world.hold_incident(PlayerId(2),told.clone(),None),Kept::New);
        assert_eq!(world.players[2].incidents.held(),[told]);
        assert_eq!(world.players.iter().map(|person|person.beliefs.clone()).collect::<Vec<_>>(),beliefs);assert_eq!(world.chronicle.len(),events);
        // A deed seen teaches its witnesses the deed and the incident each by its own road.
        let town=world.players[0].body.location;
        let event=world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
        let treated=kind(&world,"treated");
        let patient=world.players[1].incidents.get((treated,PlayerId(0),Some(PlayerId(1)),world.time.day())).unwrap();
        assert_eq!(patient.source,IncidentSource::TookPart);assert_eq!(world.players[1].incidents.learned_event(patient.key()),Some(event));
        assert!(holders(&world,treated).contains(&PlayerId(0)));
    }

    /// `holder` holds, as someone who stood by, that `doer` did an act of `name` to `target` today.
    fn seen(world:&mut World,holder:PlayerId,name:&str,doer:PlayerId,target:Option<PlayerId>)->Incident {
        let incident=Incident {kind:kind(world,name),doer,target,day:world.time.day(),place:Some(world.players[holder.index()].body.location),source:IncidentSource::Saw,
            evidence:EvidenceStatus {known_origin:Some(EvidenceId {actor:holder,at:world.time}),observed_at:Some(world.time),..Default::default()},confidence:Permille::ONE,hops:0,learned:world.time,status:IncidentStatus::Held};
        assert_eq!(world.hold_incident(holder,incident.clone(),None),Kept::New);incident
    }
    fn as_held(incident:&Incident)->IncidentAssertion {IncidentAssertion {incident:incident.reference(),doer:None}}
    /// One Tell of incidents and nothing else, as any controller submits it, by someone free to speak.
    fn tell(world:&mut World,from:PlayerId,to:PlayerId,incidents:Vec<IncidentAssertion>)->TurnReport {
        world.players[from.index()].activity=None;
        world.apply(from,Turn {acts:vec![Act::Tell {to,facts:Vec::new(),incidents,via:None}],action:Action::Wait {minutes:1}})
    }
    fn causes(event:&crate::state::ChronicleEvent)->Vec<EventId> {event.reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(cause)=>Some(cause),_=>None}).collect()}
    fn events_of<'a>(world:&'a World,name:&str)->Vec<&'a crate::state::ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).collect()}

    #[test]
    fn a_company_delivers_an_incident_with_its_learning_record_at_the_barrier() {
        let mut world=town_world();
        let (teller,hearer)=(PlayerId(0),PlayerId(1));
        let held=seen(&mut world,teller,"stole",PlayerId(3),Some(PlayerId(4)));
        let mut expected=world.clone();
        expected.tell_incident(teller,hearer,held.clone(),None,None);
        let before=world.players[hearer.index()].clone();
        let events=world.chronicle.len();
        let mut copy=world.company_copy_for(teller);
        copy.tell_incident(teller,hearer,held,None,None);
        assert_eq!(copy.players[hearer.index()],before);
        assert_eq!(copy.chronicle.len(),events);
        let effects=copy.finish_company_work();
        drop(copy);world.settle_copies();
        world.deliver_company_effects(*effects);
        assert_eq!(world.players[hearer.index()],expected.players[hearer.index()]);
        assert_eq!(world.chronicle,expected.chronicle);
    }

    #[test]
    fn a_told_incident_reaches_the_hearer_as_told_one_hop_further_and_as_sure_as_a_fact_from_the_same_mouth() {
        let mut world=town_world();let (teller,hearer)=(PlayerId(0),PlayerId(1));
        let at=world.ensure_relationship(hearer,teller).unwrap();world.players[hearer.index()].relations[at].trust=a2_base::Signed::new(300);
        let held=seen(&mut world,teller,"stole",PlayerId(3),Some(PlayerId(4)));
        // A fact the teller is as sure of, said in the same breath.
        let danger=crate::state::FactKey {kind:world.content.runtime.fact(FactName::ZoneDanger).unwrap(),a:u32::from(world.content.locations.iter().find(|place|!place.safe).unwrap().id.0),b:0};
        world.players[teller.index()].beliefs=vec![Belief {learned_event:None,origin:None,evidence:Default::default(),key:danger,value:3,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false}];
        let report=world.apply(teller,Turn {acts:vec![Act::Tell {to:hearer,facts:vec![a2_protocol::Assertion {cite_source:true,fact:danger.into(),value:None}],incidents:vec![as_held(&held)],via:None}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
        let told=world.players[hearer.index()].incidents.get(held.key()).expect("the hearer holds what they were told").clone();
        assert_eq!((told.source,told.hops,told.status,told.learned,told.place),(IncidentSource::Told {by:teller},1,IncidentStatus::Held,world.time,held.place));
        assert_eq!(told.evidence.known_origin,held.evidence.known_origin,"whoever saw it is still its root");
        assert_eq!(told.evidence.received,Some(EvidenceId {actor:teller,at:held.learned}));
        let fact=world.players[hearer.index()].beliefs.iter().find(|belief|belief.key==danger).expect("the fact was heard too").clone();
        assert_eq!(told.confidence,fact.confidence,"an incident is taken as surely as a fact from the same mouth");
        assert!(told.confidence<Permille::ONE&&told.confidence>Permille::ZERO);
        // What the hearer is shown is the claim: who, what, when, on whose word. No event stands behind it.
        // The simulation keeps where it was heard beside the incident; the incident a controller is given has no such field.
        assert_eq!(world.observe(hearer).me.incidents,[told.clone()]);
        assert!(world.players[hearer.index()].incidents.learned_event(told.key()).is_some());
        // Passed on again it is two retellings off, and the first witness is its root still.
        let third=PlayerId(2);assert!(tell(&mut world,hearer,third,vec![as_held(&told)]).act_failures.is_empty());
        let again=world.players[third.index()].incidents.get(held.key()).unwrap();
        assert_eq!((again.source,again.hops,again.evidence.known_origin),(IncidentSource::Told {by:hearer},2,held.evidence.known_origin));
        assert!(again.confidence<told.confidence);
        // Telling takes nothing from the teller and teaches no deed.
        assert_eq!(world.players[teller.index()].incidents.held(),[held]);
        assert!(world.players[hearer.index()].beliefs.iter().all(|belief|Some(belief.key.kind)!=world.content.runtime.fact(FactName::Deed)));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn two_tellings_from_one_root_are_one_and_from_two_roots_they_support_each_other() {
        let mut world=town_world();let (witness,relay,other,hearer)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(5));
        let held=seen(&mut world,witness,"attacked",PlayerId(3),Some(PlayerId(4)));
        assert!(tell(&mut world,witness,hearer,vec![as_held(&held)]).act_failures.is_empty());
        let first=world.players[hearer.index()].incidents.get(held.key()).unwrap().clone();
        // The same mouth again is the same delivery: nothing changes.
        assert!(tell(&mut world,witness,hearer,vec![as_held(&held)]).act_failures.is_empty());
        assert_eq!(world.players[hearer.index()].incidents.held(),[first.clone()]);
        // The witness's word by another mouth is the same word: heard again, no surer, supported by no one.
        assert!(tell(&mut world,witness,relay,vec![as_held(&held)]).act_failures.is_empty());
        let relayed=world.players[relay.index()].incidents.get(held.key()).unwrap().clone();
        assert!(tell(&mut world,relay,hearer,vec![as_held(&relayed)]).act_failures.is_empty());
        let second=world.players[hearer.index()].incidents.get(held.key()).unwrap().clone();
        assert_eq!(world.players[hearer.index()].incidents.len(),1);
        assert_eq!((second.confidence,second.evidence.support,second.evidence.repetitions,second.source,second.hops),(first.confidence,[None;4],1,first.source,1));
        // Someone else who saw it for themself is a second root, and the two support each other.
        world.time=world.time.plus_minutes(5);
        let own=seen(&mut world,other,"attacked",PlayerId(3),Some(PlayerId(4)));
        assert!(tell(&mut world,other,hearer,vec![as_held(&own)]).act_failures.is_empty());
        let third=world.players[hearer.index()].incidents.get(held.key()).unwrap().clone();
        assert_eq!(world.players[hearer.index()].incidents.len(),1);
        assert!(third.confidence>second.confidence);
        assert_eq!((third.evidence.known_origin,third.evidence.support[0]),(held.evidence.known_origin,own.evidence.known_origin));
        assert_eq!((third.source,third.learned),(first.source,first.learned),"the first learning stands");
    }

    #[test]
    fn a_teller_may_name_another_doer_only_for_an_act_one_can_be_charged_with_and_the_lie_is_theirs_alone() {
        let mut world=town_world();let (liar,hearer,thief,victim,framed)=(PlayerId(0),PlayerId(1),PlayerId(3),PlayerId(4),PlayerId(6));
        let held=seen(&mut world,liar,"stole",thief,Some(victim));
        let events=world.chronicle.len();
        let report=tell(&mut world,liar,hearer,vec![IncidentAssertion {incident:held.reference(),doer:Some(framed)}]);
        assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
        let false_key=(held.kind,framed,Some(victim),held.day);
        let heard=world.players[hearer.index()].incidents.held();
        assert_eq!(heard.len(),1,"the hearer holds the false act and nothing of the true one");
        assert_eq!((heard[0].key(),heard[0].source,heard[0].hops),(false_key,IncidentSource::Told {by:liar},1));
        assert_eq!(heard[0].evidence.known_origin.map(|root|root.actor),Some(liar),"the liar is the root of what they made up");
        assert_eq!((heard[0].evidence.observed_at,heard[0].evidence.support),(None,[None;4]));
        // The liar still holds the truth and does not hold their own invention.
        assert_eq!(world.players[liar.index()].incidents.held(),[held.clone()]);
        // It is recorded as a lie that the liar alone knows of, and the talk cites it.
        let lies=events_of(&world,"lie");assert_eq!(lies.len(),1);assert!(lies[0].id.index()>=events);
        assert_eq!(lies[0].actors,[liar,hearer]);
        assert!(world.event_known(lies[0],liar)&&!world.event_known(lies[0],hearer));
        let talk=*events_of(&world,"conversation").last().unwrap();
        assert_eq!(causes(talk),[lies[0].id]);
        // Naming the doer already held is no lie.
        let lies_before=events_of(&world,"lie").len();
        assert!(tell(&mut world,liar,PlayerId(2),vec![IncidentAssertion {incident:held.reference(),doer:Some(thief)}]).act_failures.is_empty());
        assert_eq!(events_of(&world,"lie").len(),lies_before);assert_eq!(world.players[2].incidents.held()[0].doer,thief);
        // Nobody is slandered with a kindness, with an act they do not hold, with the victim as doer, or with someone who does not exist.
        let kind_act=seen(&mut world,liar,"treated",thief,Some(victim));
        let refused=|world:&mut World,said:IncidentAssertion|tell(world,liar,PlayerId(2),vec![said]).act_failures.first().map(|failure|failure.1.clone());
        assert_eq!(refused(&mut world,IncidentAssertion {incident:kind_act.reference(),doer:Some(framed)}),Some(Failure::LieNotAllowed));
        assert_eq!(refused(&mut world,IncidentAssertion {incident:a2_protocol::IncidentRef {day:held.day+1,..held.reference()},doer:None}),Some(Failure::InvalidParams));
        assert_eq!(refused(&mut world,IncidentAssertion {incident:held.reference(),doer:Some(victim)}),Some(Failure::InvalidParams));
        assert_eq!(refused(&mut world,IncidentAssertion {incident:held.reference(),doer:Some(PlayerId(99))}),Some(Failure::InvalidParams));
        assert_eq!(refused(&mut world,IncidentAssertion {incident:a2_protocol::IncidentRef {kind:IncidentKindId(999),..held.reference()},doer:None}),Some(Failure::InvalidParams));
        // An incident its holder no longer takes to be so is not passed on as held.
        assert!(world.players[liar.index()].incidents.set_status(kind_act.key(),IncidentStatus::Withdrawn));
        assert_eq!(refused(&mut world,as_held(&kind_act)),Some(Failure::InvalidParams));
        // One talk holds eight false words and no more, a false fact and a false doer counted alike.
        let mut world=town_world();
        let many:Vec<_>=(0..9).map(|day|{world.time=SimTime(day*1440);seen(&mut world,liar,"stole",thief,Some(victim))}).collect();
        let false_doers=|count:usize|many.iter().take(count).map(|held|IncidentAssertion {incident:held.reference(),doer:Some(framed)}).collect::<Vec<_>>();
        let before=world.chronicle.len();
        assert_eq!(tell(&mut world,liar,hearer,false_doers(9)).act_failures.first().map(|failure|failure.1.clone()),Some(Failure::InvalidParams));
        assert_eq!(world.chronicle.len(),before,"a refused tell records nothing");assert!(world.players[hearer.index()].incidents.is_empty());
        assert!(tell(&mut world,liar,hearer,false_doers(8)).act_failures.is_empty());
        assert_eq!((events_of(&world,"lie").len(),world.players[hearer.index()].incidents.len()),(8,8));
        assert_eq!(causes(events_of(&world,"conversation").last().unwrap()).len(),8);
    }

    #[test]
    fn a_turn_from_an_outside_controller_tells_an_incident() {
        let mut world=town_world();let (teller,hearer)=(PlayerId(1),PlayerId(2));
        let stole=kind(&world,"stole");assert_eq!(stole,IncidentKindId(0),"the wire fixture names the first kind");
        world.time=SimTime::ZERO;
        let true_one=seen(&mut world,teller,"stole",PlayerId(3),Some(PlayerId(4)));let other=seen(&mut world,teller,"stole",PlayerId(3),None);
        world.setup_external(teller,0).unwrap();assert_eq!(world.advance_until_external(),Some(teller));
        // What the controller is shown is all it needs to say it.
        let shown=world.observe(teller).me.incidents;assert_eq!(shown,[other.clone(),true_one.clone()]);
        // The turn of the shared wire fixture `tell-incident.json`: one incident as held, one laid at another's door.
        let turn=Turn {acts:vec![Act::Tell {to:hearer,facts:Vec::new(),incidents:vec![as_held(&shown[1]),IncidentAssertion {incident:shown[0].reference(),doer:Some(PlayerId(5))}],via:None}],action:Action::Wait {minutes:10}};
        let report=world.submit_external(teller,turn);
        assert!(report.act_failures.is_empty()&&report.action_failure.is_none(),"{report:?}");
        let heard=world.players[hearer.index()].incidents.held();
        assert_eq!(heard.iter().map(|held|(held.doer,held.target,held.source)).collect::<Vec<_>>(),[(PlayerId(3),Some(PlayerId(4)),IncidentSource::Told {by:teller}),(PlayerId(5),None,IncidentSource::Told {by:teller})]);
        assert_eq!(events_of(&world,"lie").len(),1,"the second names another doer");
    }

    /// Seats the first two people at the town's tavern table for a session that ends now, each good for one conversation.
    fn tavern_pair()->World {
        let mut world=town_world();world.time=SimTime(3*1440+60);
        for person in [PlayerId(0),PlayerId(1)] {
            let seated=&mut world.players[person.index()];seated.policy.tavern_talk=1;seated.policy.share=a2_protocol::ShareMode::Open;
            seated.activity=Some(crate::state::Activity {id:EpisodeId(person.0),action:Action::HangOut {slot:0},started:SimTime(3*1440),ends:world.time,attribution:Default::default(),expedition:None});
        }
        world
    }
    fn told_to(world:&World,hearer:PlayerId)->Vec<(IncidentKindId,PlayerId)> {world.players[hearer.index()].incidents.held().iter().filter(|held|matches!(held.source,IncidentSource::Told {..})).map(|held|(held.kind,held.doer)).collect()}

    #[test]
    fn tavern_talk_passes_incidents_each_way_up_to_the_bound_in_the_order_of_the_topic_rule() {
        for bound in [1u16,2] {
            let mut world=tavern_pair();std::sync::Arc::make_mut(&mut world.content).tuning.gossip_incidents=bound;
            let town=world.players[0].body.location;
            // The first speaker cares about one person and holds three acts; the second holds one.
            let at=world.ensure_relationship(PlayerId(0),PlayerId(4)).unwrap();world.players[0].relations[at].familiarity=Permille::new(900);
            let held=[seen(&mut world,PlayerId(0),"treated",PlayerId(5),Some(PlayerId(6))),seen(&mut world,PlayerId(0),"stole",PlayerId(3),Some(PlayerId(4))),seen(&mut world,PlayerId(0),"attacked",PlayerId(7),Some(PlayerId(6)))];
            let back=seen(&mut world,PlayerId(1),"saved",PlayerId(2),Some(PlayerId(3)));
            let context=crate::topics::TopicContext::of_player(&world.players[0],world.time);let scorer=crate::topics::TopicScorer::new(&world.content,&context);
            let mut ranked=held.to_vec();ranked.sort_by_key(|incident|(std::cmp::Reverse(scorer.score_incident(incident)),incident.key()));
            assert_eq!(ranked[0].key(),held[1].key(),"what touches someone the speaker cares about comes first");
            let talks=events_of(&world,"conversation").len();
            world.gossip(town,0);
            assert_eq!(events_of(&world,"conversation").len(),talks+1);
            let mut expected:Vec<_>=ranked.iter().take(usize::from(bound)).map(|incident|(incident.kind,incident.doer)).collect();expected.sort();
            assert_eq!(told_to(&world,PlayerId(1)),expected);
            assert_eq!(told_to(&world,PlayerId(0)),[(back.kind,back.doer)]);
            let heard=world.players[1].incidents.get(ranked[0].key()).unwrap();
            assert_eq!((heard.source,heard.hops,heard.confidence),(IncidentSource::Told {by:PlayerId(0)},1,world.told_confidence(PlayerId(0),PlayerId(1),Permille::ONE)));
        }
    }

    #[test]
    fn what_would_keep_a_deed_unsaid_at_the_tavern_keeps_its_incident_unsaid() {
        use a2_protocol::ShareMode;
        let setup=||{let mut world=tavern_pair();let stolen=seen(&mut world,PlayerId(0),"stole",PlayerId(3),Some(PlayerId(4)));let back=seen(&mut world,PlayerId(1),"saved",PlayerId(2),Some(PlayerId(3)));(world,stolen,back)};
        let talk=|world:&mut World|{let town=world.players[0].body.location;world.gossip(town,0);};
        // Open and guarded speakers say it: a deed is no secret. A secretive one says nothing but reputations.
        for (share,said) in [(ShareMode::Open,true),(ShareMode::Guarded,true),(ShareMode::Secretive,false)] {
            let (mut world,stolen,back)=setup();world.players[0].policy.share=share.clone();talk(&mut world);
            assert_eq!(world.players[1].incidents.get(stolen.key()).is_some(),said,"{share:?}");
            assert!(world.players[0].incidents.get(back.key()).is_some(),"the other speaks for themself");
        }
        // Paid to keep quiet about the thief's thieving, the speaker keeps the theft quiet too, and says the next thing.
        let (mut world,stolen,_)=setup();let other=seen(&mut world,PlayerId(0),"treated",PlayerId(5),Some(PlayerId(6)));
        let deed=world.incident_deed_key(&stolen).unwrap();
        world.crimes.bribes.push(crate::crime::BribeAgreement {commitment:CommitmentId(0),briber:PlayerId(3),taker:PlayerId(0),purpose:a2_protocol::BribePurpose::Silence {fact:deed.into()},taken:EventId(0),broken:None});
        talk(&mut world);
        assert!(world.players[1].incidents.get(stolen.key()).is_none());assert!(world.players[1].incidents.get(other.key()).is_some());
        // What the speaker no longer takes to be so is not passed on.
        let (mut world,stolen,_)=setup();world.players[0].incidents.set_status(stolen.key(),IncidentStatus::Withdrawn);talk(&mut world);
        assert!(told_to(&world,PlayerId(1)).is_empty());
        // Where talk passes nothing, or incidents are kept out of talk, or nobody keeps any, none passes; the two still talk.
        for switch in 0..3 {
            let (mut world,_,_)=setup();
            {let tuning=&mut std::sync::Arc::make_mut(&mut world.content).tuning;match switch {0=>tuning.withhold_gossip=1,1=>tuning.gossip_incidents=0,_=>tuning.incident_limit=0}}
            let talks=events_of(&world,"conversation").len();talk(&mut world);
            assert_eq!(events_of(&world,"conversation").len(),talks+1);
            assert!(told_to(&world,PlayerId(0)).is_empty()&&told_to(&world,PlayerId(1)).is_empty(),"switch {switch}");
        }
    }

    #[test]
    fn an_incident_its_holder_saw_writes_no_learning_and_the_same_incident_told_to_another_writes_exactly_one() {
        let mut world=town_world();let (medic,patient,hearer,other)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3));
        let town=world.players[0].body.location;
        // Two of them are elsewhere while it happens and come back afterwards.
        let away=world.content.locations.iter().find(|location|location.id!=town).unwrap().id;
        for absent in [hearer,other] {world.players[absent.index()].body.location=away;}
        let act=world.record(Receipt::Treated {medic,patient:Some(patient),wounds_treated:1},town);
        for absent in [hearer,other] {world.players[absent.index()].body.location=town;assert!(world.players[absent.index()].incidents.is_empty());}
        let held=world.players[patient.index()].incidents.held()[0].clone();
        assert_eq!(world.players[patient.index()].incidents.learned_event(held.key()),Some(act));
        assert!(events_of(&world,"incident-learned").is_empty(),"the act's own event is the record of whoever was there");
        assert!(tell(&mut world,patient,hearer,vec![as_held(&held)]).act_failures.is_empty());
        let learned=events_of(&world,"incident-learned");assert_eq!(learned.len(),1);
        let (event,talk)=(learned[0].clone(),events_of(&world,"conversation").last().unwrap().id);
        assert_eq!((event.actors.clone(),event.value,event.second),(vec![hearer,patient,medic,patient],i32::from(held.kind.0),Some(1)));
        assert_eq!(causes(&event),[talk],"it cites the talk that carried it and nothing of the act");
        assert_eq!(world.players[hearer.index()].incidents.learned_event(held.key()),Some(event.id));
        // Only whoever came to hold it knows that they did: not the teller, nor the people it is about.
        assert_eq!([hearer,patient,medic].map(|who|world.event_known(&event,who)),[true,false,false]);
        // The role of an edge that leaves it is a learning's.
        assert_eq!(world.content.cause_role(event.kind,event.kind,false),a2_content::runtime::CauseRole::Learned);
        // The same word again is no learning; nor is word of what the hearer saw for themself.
        assert!(tell(&mut world,patient,hearer,vec![as_held(&held)]).act_failures.is_empty());
        let heard=world.players[hearer.index()].incidents.held()[0].clone();
        assert!(tell(&mut world,hearer,medic,vec![as_held(&heard)]).act_failures.is_empty());
        assert_eq!(events_of(&world,"incident-learned").len(),1);
        assert_eq!(world.players[medic.index()].incidents.learned_event(held.key()),Some(act));
        // A second root is a change, recorded once more, and the first learning stands.
        let own=world.players[medic.index()].incidents.held()[0].clone();
        assert!(tell(&mut world,medic,hearer,vec![as_held(&own)]).act_failures.is_empty());
        assert_eq!(events_of(&world,"incident-learned").len(),2);
        assert_eq!(world.players[hearer.index()].incidents.learned_event(held.key()),Some(event.id));
        // Someone with no room for incidents learns none.
        world.players[other.index()].incidents=Default::default();std::sync::Arc::make_mut(&mut world.content).tuning.incident_limit=0;
        assert!(tell(&mut world,patient,other,vec![as_held(&held)]).act_failures.is_empty());
        assert_eq!(events_of(&world,"incident-learned").len(),2);
        std::sync::Arc::make_mut(&mut world.content).tuning.incident_limit=64;world.validate_invariants().unwrap();
    }

    fn status_of(world:&World,holder:PlayerId,key:IncidentKey)->Option<IncidentStatus> {world.players[holder.index()].incidents.get(key).map(|held|held.status)}

    #[test]
    fn what_the_holder_saw_overturns_what_they_were_told_and_blames_whoever_told_them_at_first_hand() {
        let mut world=town_world();let (liar,witness,relay,thief,victim,framed)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3),PlayerId(4),PlayerId(6));
        let truth=seen(&mut world,liar,"stole",thief,Some(victim));let own=seen(&mut world,witness,"stole",thief,Some(victim));
        let false_key=(truth.kind,framed,Some(victim),truth.day);
        let lie=IncidentAssertion {incident:truth.reference(),doer:Some(framed)};
        // The relay did not see it and takes the liar's word; the witness saw who it was.
        assert!(tell(&mut world,liar,relay,vec![lie.clone()]).act_failures.is_empty());
        assert_eq!(status_of(&world,relay,false_key),Some(IncidentStatus::Held));assert!(events_of(&world,"misinformed").is_empty());
        assert!(tell(&mut world,liar,witness,vec![lie.clone()]).act_failures.is_empty());
        assert_eq!(status_of(&world,witness,false_key),Some(IncidentStatus::Withdrawn),"kept, as evidence of having been misled");
        assert_eq!(status_of(&world,witness,own.key()),Some(IncidentStatus::Held));
        // The teller is blamed as for a fact seen to be wrong: the event, the memory, the act held as theirs, less reliance.
        let found=events_of(&world,"misinformed");assert_eq!(found.len(),1);
        assert_eq!((found[0].actors.clone(),found[0].fact,found[0].second),(vec![witness,liar],world.incident_deed_key(&Incident {doer:framed,..truth.clone()}),Some(0)));
        assert_eq!(found[0].value,i32::from(world.players[witness.index()].incidents.get(false_key).unwrap().confidence.get()),"how sure the false word had made them");
        let tie=world.players[witness.index()].relations.iter().find(|tie|tie.to==liar).expect("the witness has a view of the liar");
        assert!(tie.reliability[0]<0&&tie.memories.iter().any(|memory|memory.event==found[0].id));
        let misled=kind(&world,"misled");
        assert!(world.players[witness.index()].incidents.held().iter().any(|held|(held.kind,held.doer,held.target)==(misled,liar,Some(witness))));
        // Hearing the same lie again is not being misled again.
        assert!(tell(&mut world,liar,witness,vec![lie.clone()]).act_failures.is_empty());assert_eq!(events_of(&world,"misinformed").len(),1);
        // Someone who only passed it on is disbelieved and not blamed.
        let second=PlayerId(5);seen(&mut world,second,"stole",thief,Some(victim));
        let passed=world.players[relay.index()].incidents.get(false_key).unwrap().clone();
        assert!(tell(&mut world,relay,second,vec![as_held(&passed)]).act_failures.is_empty());
        assert_eq!(status_of(&world,second,false_key),Some(IncidentStatus::Withdrawn));assert_eq!(events_of(&world,"misinformed").len(),1);
        // The other order: told first, then seen. A theft everyone notices happens after the lie about that day's thief.
        let mut world=town_world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=30000;
        for person in &mut world.players {person.sheet.traits.clear();person.conditions.clear();}
        let truth=seen(&mut world,liar,"stole",thief,Some(victim));
        for hearer in [witness,relay] {assert!(tell(&mut world,liar,hearer,vec![lie.clone()]).act_failures.is_empty());assert_eq!(status_of(&world,hearer,false_key),Some(IncidentStatus::Held));}
        world.players[thief.index()].activity=None;world.lift(thief,victim,coins(10)).unwrap();
        let noticed=world.crimes.ledger[0].witnesses.clone();
        assert!([witness,relay].iter().any(|hearer|noticed.contains(hearer)),"one of the two who were lied to noticed the theft: {noticed:?}");
        for hearer in [witness,relay] {
            let saw=noticed.contains(&hearer);
            assert_eq!(status_of(&world,hearer,false_key),Some(if saw {IncidentStatus::Withdrawn} else {IncidentStatus::Held}));
            assert_eq!(events_of(&world,"misinformed").iter().filter(|event|event.actors==[hearer,liar]).count(),usize::from(saw));
        }
        assert_eq!(status_of(&world,liar,truth.key()),Some(IncidentStatus::Held));
        // An act nobody can be falsely charged with is never in question: two kindnesses to one person on one day are two acts.
        let mut world=town_world();
        let mine=seen(&mut world,witness,"treated",thief,Some(victim));let theirs=seen(&mut world,relay,"treated",framed,Some(victim));
        assert!(tell(&mut world,relay,witness,vec![as_held(&theirs)]).act_failures.is_empty());
        assert_eq!((status_of(&world,witness,mine.key()),status_of(&world,witness,theirs.key())),(Some(IncidentStatus::Held),Some(IncidentStatus::Held)));
        assert!(events_of(&world,"misinformed").is_empty());
    }

    #[test]
    fn an_overturned_posting_withdraws_the_accusers_word_from_those_present_and_leaves_them_holding_a_false_accusation() {
        let mut world=town_world();let (accused,accuser,answerer,told,absent,onlooker,victim)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3),PlayerId(4),PlayerId(6),PlayerId(5));
        let rules=&mut std::sync::Arc::make_mut(&mut world.content).crime;rules.accusation_base=1000;rules.accusation_threshold=1;
        let town=world.players[0].body.location;let away=world.content.locations.iter().find(|location|location.id!=town).unwrap().id;
        // The accuser holds a theft by the accused and says so to two people; a third saw such a thing for themself.
        let charge=seen(&mut world,accuser,"stole",accused,Some(victim));let own=seen(&mut world,onlooker,"stole",accused,Some(victim));
        for hearer in [told,absent] {assert!(tell(&mut world,accuser,hearer,vec![as_held(&charge)]).act_failures.is_empty());}
        world.players[absent.index()].body.location=away;
        let deed=world.incident_deed_key(&charge).unwrap();
        for (holder,value) in [(accuser,1),(answerer,0)] {world.learn(holder,Belief {learned_event:None,origin:None,evidence:Default::default(),key:deed,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});}
        world.accuse(accuser,accused,deed.into()).unwrap();
        assert_eq!(status_of(&world,told,charge.key()),Some(IncidentStatus::Held),"a posting withdraws nothing until it falls");
        let learned=events_of(&world,"incident-learned").len();
        world.answer_posting(answerer,PostingId(0),vec![deed.into()]).unwrap();
        // Whoever stood there no longer takes the accuser's word; whoever was away still does; what was seen stands.
        assert_eq!(status_of(&world,told,charge.key()),Some(IncidentStatus::Withdrawn));
        assert_eq!(status_of(&world,absent,charge.key()),Some(IncidentStatus::Held));
        assert_eq!((status_of(&world,onlooker,own.key()),status_of(&world,accuser,charge.key())),(Some(IncidentStatus::Held),Some(IncidentStatus::Held)));
        assert_eq!(world.players[told.index()].incidents.len(),2,"the withdrawn incident is kept beside the new one");
        assert_eq!(events_of(&world,"incident-learned").len(),learned,"the overturning is its own record");
        // The posting's fall names the accuser, and those present hold the false accusation as theirs, once.
        let fell=*events_of(&world,"posting-fell").last().unwrap();assert_eq!(fell.actors,[accused,answerer,accuser]);
        let false_charge=(kind(&world,"falsely-accused"),accuser,Some(accused),world.time.day());
        for present in [accused,accuser,answerer,told,onlooker] {
            let held=world.players[present.index()].incidents.get(false_charge).unwrap_or_else(||panic!("{present:?} was there"));
            assert_eq!((held.source,held.evidence.repetitions),(if present==accuser||present==accused {IncidentSource::TookPart} else {IncidentSource::Saw},0));
            assert_eq!(world.players[present.index()].incidents.learned_event(false_charge),Some(fell.id));
        }
        assert!(world.players[absent.index()].incidents.get(false_charge).is_none());
        assert!(world.event_known(fell,accused)&&world.event_known(fell,answerer)&&!world.event_known(fell,accuser),"being named is not being there");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_teller_owning_to_a_fabrication_withdraws_what_they_told_of_it() {
        let mut world=town_world();let (liar,hearer,thief,victim,framed)=(PlayerId(0),PlayerId(1),PlayerId(3),PlayerId(4),PlayerId(6));
        let truth=seen(&mut world,liar,"stole",thief,Some(victim));let false_key=(truth.kind,framed,Some(victim),truth.day);
        assert!(tell(&mut world,liar,hearer,vec![IncidentAssertion {incident:truth.reference(),doer:Some(framed)}]).act_failures.is_empty());
        let charged=world.incident_deed_key(&Incident {doer:framed,..truth.clone()}).unwrap();
        let admit=|world:&mut World,to:PlayerId,about:crate::state::FactKey|{world.players[liar.index()].activity=None;world.apply(liar,Turn {acts:vec![Act::AdmitFabrication {to,fact:about.into()}],action:Action::Wait {minutes:1}}).act_failures};
        // Nothing can be owned to that the listener does not have from this speaker.
        let true_deed=world.incident_deed_key(&truth).unwrap();
        assert_eq!(admit(&mut world,hearer,true_deed).first().map(|failure|failure.1.clone()),Some(Failure::InvalidParams));
        assert_eq!(admit(&mut world,PlayerId(2),charged).first().map(|failure|failure.1.clone()),Some(Failure::InvalidParams));
        assert!(admit(&mut world,hearer,charged).is_empty());
        assert_eq!(status_of(&world,hearer,false_key),Some(IncidentStatus::Withdrawn));assert_eq!(events_of(&world,"fabrication-admitted").len(),1);
        // What is withdrawn is not passed on, at a table or in a Tell.
        assert!(world.gossip_incidents(hearer).is_empty());
        let withdrawn=world.players[hearer.index()].incidents.get(false_key).unwrap().clone();
        assert_eq!(tell(&mut world,hearer,PlayerId(2),vec![as_held(&withdrawn)]).act_failures.first().map(|failure|failure.1.clone()),Some(Failure::InvalidParams));
    }

    /// What a run did, with incidents and the record of learning them left out: every other event as it was
    /// recorded, and what each person is, has, believes and thinks of others.
    fn course(world:&World)->impl PartialEq+std::fmt::Debug {
        let learned=world.content.chronicle_kinds.iter().find(|kind|kind.name=="incident-learned").map(|kind|kind.id);
        let events:Vec<_>=world.chronicle.iter().filter(|event|Some(event.kind)!=learned).map(|event|(event.time,event.kind,event.actors.clone(),event.location,event.item,event.commitment,event.fact,event.value,event.second)).collect();
        let people:Vec<_>=world.players.iter().map(|person|(person.body.location,person.body.level,person.wallet,person.is_alive(),person.activity.as_ref().map(|activity|(activity.action.clone(),activity.ends)),
            person.beliefs.iter().map(|belief|(belief.key,belief.value,belief.confidence,belief.source.clone(),belief.hops,belief.learned)).collect::<Vec<_>>(),
            person.relations.iter().map(|tie|(tie.to,tie.trust,tie.affinity,tie.familiarity,tie.respect,tie.friend,tie.reliability)).collect::<Vec<_>>())).collect();
        (world.time,events,people)
    }

    #[test]
    fn gossip_incidents_zero_keeps_incidents_out_of_talk_and_leaves_every_other_behaviour_identical() {
        let mut shipped=content(24,None);shipped.tuning.gossip_incidents=1;
        // What a listener is presumed to hold is its own capability and would change who is told what: it is off in both worlds so that only this switch is read.
        shipped.tuning.presumed_limit=0;let mut silent=shipped.clone();silent.tuning.gossip_incidents=0;
        let mut on=world_of(&shipped);let mut off=world_of(&silent);
        for world in [&mut on,&mut off] {
            let town=world.players[0].body.location;
            world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
            world.run_until(SimTime(6*1440));
        }
        let told=|world:&World|world.players.iter().flat_map(|person|person.incidents.held()).filter(|held|matches!(held.source,IncidentSource::Told {..})).count();
        assert!(told(&on)>0,"with the switch on, people hear of acts at the tavern");
        assert_eq!(told(&off),0);assert!(off.players.iter().any(|person|!person.incidents.is_empty()),"what people saw they still hold");
        assert_eq!(course(&on),course(&off));
    }

    #[test]
    fn a_promise_kept_or_broken_is_held_by_the_other_party_as_done_to_themselves() {
        let mut world=town_world();let town=world.players[0].body.location;
        let window=a2_protocol::Window {start:world.time.plus_minutes(30),end:world.time.plus_minutes(60)};
        world.propose(PlayerId(0),PlayerId(1),a2_protocol::Proposal::Meet {at:town,window:window.clone()},None).unwrap();
        let message=*world.players[1].standing.inbox.last().unwrap();world.reply(PlayerId(1),message,true).unwrap();
        let promise=world.standing.commitments.last().unwrap().id;
        let duty=|world:&World,who:PlayerId|world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations.iter().position(|duty|duty.who==who).unwrap();
        // One of them came and the other did not.
        let (came,stayed_away)=(duty(&world,PlayerId(0)),duty(&world,PlayerId(1)));
        world.terminal_obligation(promise,came,crate::state::OStatus::Met);
        world.terminal_obligation(promise,stayed_away,crate::state::OStatus::Broken(crate::state::BreakReason::NoShow));
        let (kept,broke)=(kind(&world,"kept-word"),kind(&world,"broke-word"));
        let wronged=world.players[0].incidents.held().iter().find(|held|held.kind==broke).expect("the one who came holds the absence");
        assert_eq!((wronged.doer,wronged.target,wronged.source),(PlayerId(1),Some(PlayerId(0)),IncidentSource::TookPart));
        let other=world.players[1].incidents.held().iter().find(|held|held.kind==kept).expect("the absent one was not let down");
        assert_eq!((other.doer,other.target),(PlayerId(0),Some(PlayerId(1))));
        // A promise that could not be paid is no broken word: it leaves no incident, as it leaves no deed.
        let mut world=town_world();
        world.propose(PlayerId(0),PlayerId(1),a2_protocol::Proposal::Meet {at:town,window},None).unwrap();
        let message=*world.players[1].standing.inbox.last().unwrap();world.reply(PlayerId(1),message,true).unwrap();
        let promise=world.standing.commitments.last().unwrap().id;
        world.terminal_obligation(promise,0,crate::state::OStatus::Broken(crate::state::BreakReason::InsufficientCol));
        assert!(world.players.iter().all(|person|person.incidents.held().iter().all(|held|held.kind!=broke)));
    }

    #[test]
    fn incident_limit_zero_stores_nothing_and_leaves_every_other_behaviour_identical() {
        // Presuming what another holds is its own capability, and a held incident would leave its repeating out of talk: off in both worlds so that only this switch is read.
        let unpresuming=|limit|{let mut pack=content(24,limit);pack.tuning.presumed_limit=0;pack};
        let mut on=world_of(&unpresuming(None));let mut off=world_of(&unpresuming(Some(0)));
        for world in [&mut on,&mut off] {
            let town=world.players[0].body.location;
            world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
            world.run_until(SimTime(3*1440));
        }
        assert!(off.players.iter().all(|person|person.incidents.is_empty()));
        assert!(off.players.iter().all(|person|off.observe(person.id).me.incidents.is_empty()));
        assert!(on.players.iter().filter(|person|!person.incidents.is_empty()).count()>1,"with room for them, incidents are held");
        assert!(on.players.iter().all(|person|person.incidents.len()<=usize::from(on.content.tuning.incident_limit)));
        // Nothing but the incidents and the record of hearing them differs: every other event, and every person otherwise.
        assert!(events_of(&off,"incident-learned").is_empty());
        assert_eq!(course(&on),course(&off));
    }

    #[test]
    fn a_save_restored_mid_run_continues_to_the_same_hash_with_incidents_populated() {
        let content=content(24,None);let mut world=world_of(&content);
        let town=world.players[0].body.location;
        world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
        world.run_until(SimTime(5*1440));
        assert!(world.players.iter().any(|person|!person.incidents.is_empty()),"incidents are held when the run is saved");
        // Some of them came by word, each with the record of its learning beside it.
        let heard:Vec<_>=world.players.iter().flat_map(|person|person.incidents.with_events()).filter(|(held,_)|matches!(held.source,IncidentSource::Told {..})).collect();
        assert!(!heard.is_empty()&&!events_of(&world,"incident-learned").is_empty(),"incidents told at the tavern are held when the run is saved");
        assert!(heard.iter().all(|(_,learned)|learned.is_some_and(|event|world.content.chronicle_kinds[world.chronicle[event.index()].kind.index()].name=="incident-learned")));
        let mut restored=World::restore(&content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(restored.players.iter().map(|person|person.incidents.clone()).collect::<Vec<_>>(),world.players.iter().map(|person|person.incidents.clone()).collect::<Vec<_>>());
        assert_eq!(restored.hash(),world.hash());
        for candidate in [&mut world,&mut restored] {candidate.run_until(SimTime(7*1440));}
        assert_eq!(restored.hash(),world.hash());assert_eq!(restored.snapshot(),world.snapshot());
        // A store out of order, or longer than the pack allows, is refused when read back.
        let mut broken=world.clone();let holder=broken.players.iter().position(|person|!person.incidents.is_empty()).unwrap();
        std::sync::Arc::make_mut(&mut broken.content).tuning.incident_limit=0;broken.content_fp=broken.content.fingerprint();
        let refused=World::restore(&broken.content,&broken.battle,&broken.snapshot()).unwrap_err();
        assert!(refused.contains("incidents exceed their bound"),"{refused}: person {holder}");
    }
}

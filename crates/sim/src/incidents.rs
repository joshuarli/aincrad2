//! Who comes to hold an incident. The store itself, with its merging and letting go, is the
//! model's; here the world hands a particular act to the people who came to know of it.
use a2_base::ids::{EventId,PlayerId};
use a2_base::Permille;
use a2_content::{ChronicleConsequence,ChronicleValueType};
use a2_model::incident::{Keeping,Kept};
use a2_protocol::{EvidenceId,EvidenceStatus,Incident,IncidentSource,IncidentStatus};
use crate::World;

impl World {
    /// Hands `holder` one arrival of an incident with the event it arrived at, under the pack's
    /// bounds. Every way an incident reaches a person ends here. With no room for incidents at
    /// all nothing is kept, which is how a pack switches them off.
    pub(crate) fn hold_incident(&mut self,holder:PlayerId,incident:Incident,learned_event:Option<EventId>)->Kept {
        let content=&self.content;let today=self.time.day();
        let player=&mut self.players[holder.index()];
        player.incidents.take_in(incident,learned_event,&Keeping {limit:usize::from(content.tuning.incident_limit),kinds:&content.incidents,today,holder,relations:&player.relations})
    }
    /// Gives each of `holders` the acts the event's kind declares, as someone who came to know of the
    /// event. It is called wherever the event's deed or its relationship memory is given, with the same
    /// people, so an act nobody noticed is held by nobody but whoever did it. The doer and the
    /// person it was done to took part; anyone else saw. Holding an incident teaches no deed.
    pub(crate) fn witness_incidents(&mut self,event:EventId,holders:&[PlayerId]) {
        if self.content.tuning.incident_limit==0 {return;}
        let content=self.content.clone();
        let recorded=&self.chronicle[event.index()];
        let definition=&content.chronicle_kinds[recorded.kind.index()];
        let (day,time,place)=(recorded.time.day(),recorded.time,recorded.location);
        for line in &definition.consequences {
            let ChronicleConsequence::Incident {kind,doer,target}=*line else {continue;};
            let recorded=&self.chronicle[event.index()];
            let Some(&doer)=recorded.actors.get(usize::from(doer)) else {continue;};
            // A role holds one person at its own place among the actors, but for a group, which
            // is last and holds everyone from its place on.
            let (first,group)=match target {
                None=>(None,&[][..]),
                Some(role)=>{let at=usize::from(role).min(recorded.actors.len());(recorded.actors.get(at).copied(),if matches!(definition.schema.roles[usize::from(role)].value_type,ChronicleValueType::Group {..}) {&recorded.actors[at..]} else {&[][..]})},
            };
            let arrivals:Vec<_>=holders.iter().copied().filter(|holder|self.players[holder.index()].is_alive()).map(|holder|{
                // Of an act done to several, each of them holds what was done to themselves.
                let target=if group.contains(&holder) {Some(holder)} else {first}.filter(|target|*target!=doer);
                let source=if holder==doer||target==Some(holder) {IncidentSource::TookPart} else {IncidentSource::Saw};
                let evidence=EvidenceStatus {known_origin:Some(EvidenceId {actor:holder,at:time}),observed_at:Some(time),..Default::default()};
                (holder,Incident {kind,doer,target,day,place:Some(place),source,evidence,confidence:Permille::ONE,hops:0,learned:self.time,status:IncidentStatus::Held})
            }).collect();
            for (holder,incident) in arrivals {self.hold_incident(holder,incident,Some(event));}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_base::SimTime;
    use a2_protocol::{Bundle,Good};
    use crate::receipt::Receipt;
    use crate::state::ItemOwner;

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
        assert!(world.chronicle[events..].iter().all(|event|world.content.chronicle_kinds[event.kind.index()].name!="fact-learned"||event.actors==[thief]));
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

    #[test]
    fn a_promise_kept_or_broken_is_held_by_the_other_party_as_done_to_themselves() {
        let mut world=town_world();let town=world.players[0].body.location;
        let window=a2_protocol::Window {start:world.time.plus_minutes(30),end:world.time.plus_minutes(60)};
        world.propose(PlayerId(0),PlayerId(1),a2_protocol::Proposal::Meet {at:town,window:window.clone()},None).unwrap();
        let message=*world.players[1].standing.inbox.last().unwrap();world.reply(PlayerId(1),message,true).unwrap();
        let promise=world.standing.commitments.last().unwrap().id;
        let duty=|world:&World,who:PlayerId|world.standing.commitments[promise.index()].obligations.iter().position(|duty|duty.who==who).unwrap();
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
        let mut on=world_of(&content(24,None));let mut off=world_of(&content(24,Some(0)));
        for world in [&mut on,&mut off] {
            let town=world.players[0].body.location;
            world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
            world.run_until(SimTime(3*1440));
        }
        assert!(off.players.iter().all(|person|person.incidents.is_empty()));
        assert!(off.players.iter().all(|person|off.observe(person.id).me.incidents.is_empty()));
        assert!(on.players.iter().filter(|person|!person.incidents.is_empty()).count()>1,"with room for them, incidents are held");
        assert!(on.players.iter().all(|person|person.incidents.len()<=usize::from(on.content.tuning.incident_limit)));
        // Nothing but the store itself differs: the same events, and every person otherwise the same.
        assert_eq!(on.chronicle,off.chronicle);
        for person in &mut on.players {person.incidents=Default::default();}
        assert_eq!(on.players,off.players);assert_eq!(on.time,off.time);
    }

    #[test]
    fn a_save_restored_mid_run_continues_to_the_same_hash_with_incidents_populated() {
        let content=content(24,None);let mut world=world_of(&content);
        let town=world.players[0].body.location;
        world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
        world.run_until(SimTime(2*1440));
        assert!(world.players.iter().any(|person|!person.incidents.is_empty()),"incidents are held when the run is saved");
        let mut restored=World::restore(&content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(restored.players.iter().map(|person|person.incidents.clone()).collect::<Vec<_>>(),world.players.iter().map(|person|person.incidents.clone()).collect::<Vec<_>>());
        assert_eq!(restored.hash(),world.hash());
        for candidate in [&mut world,&mut restored] {candidate.run_until(SimTime(4*1440));}
        assert_eq!(restored.hash(),world.hash());assert_eq!(restored.snapshot(),world.snapshot());
        // A store out of order, or longer than the pack allows, is refused when read back.
        let mut broken=world.clone();let holder=broken.players.iter().position(|person|!person.incidents.is_empty()).unwrap();
        std::sync::Arc::make_mut(&mut broken.content).tuning.incident_limit=0;broken.content_fp=broken.content.fingerprint();
        let refused=World::restore(&broken.content,&broken.battle,&broken.snapshot()).unwrap_err();
        assert!(refused.contains("incidents exceed their bound"),"{refused}: person {holder}");
    }
}

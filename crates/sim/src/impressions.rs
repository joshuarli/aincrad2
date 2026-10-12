//! What each person makes of the people their incidents are of. The reading is the model's and
//! is pure; here the world keeps its result beside the incidents and reads again whenever those
//! incidents, the holder's friends or the day change, so that no decision has to work it out.
use a2_base::ids::PlayerId;
use a2_model::impression::Reading;
use a2_protocol::Impression;
use crate::World;

impl World {
    /// What `holder`'s incidents add up to as the world stands now, kept or not.
    pub(crate) fn impressions_read_afresh(&self,holder:PlayerId)->Vec<Impression> {
        let person=&self.players[holder.index()];
        Reading {impressions:&self.content.impressions,holder,friend:&|other|person.relations.iter().any(|tie|tie.friend&&tie.to==other),today:self.time.day(),limit:usize::from(self.content.tuning.impression_limit)}.read(person.incidents.held())
    }
    /// Reads `holder`'s incidents again and keeps what they now add up to. It is called wherever
    /// one of those incidents is taken in, made surer, let go or withdrawn, when the holder makes a
    /// friend, and for everyone as each day starts. With no room for impressions none is held,
    /// which is how a pack switches them off. Reading sets no trust, affinity, goal or membership.
    pub(crate) fn read_impressions(&mut self,holder:PlayerId) {
        let fresh=self.impressions_read_afresh(holder);
        let held=&mut self.players[holder.index()].impressions;
        if *held==fresh {return;}
        // The list never takes more room than the most it has held, which the bound caps.
        held.clear();
        if held.capacity()<fresh.len() {held.reserve_exact(fresh.len());}
        held.extend_from_slice(&fresh);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_base::{Permille,SimTime};
    use a2_protocol::{Act,Action,EvidenceId,EvidenceStatus,Incident,IncidentAssertion,IncidentSource,IncidentStatus,Turn};
    use crate::receipt::Receipt;

    fn directory()->std::path::PathBuf {std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")}
    pub(crate) fn content(people:u16,limit:Option<u16>)->a2_content::Content {
        let mut content=a2_cardinal::compile(&directory()).unwrap();content.population.count=people;content.population.cast=false;
        if let Some(limit)=limit {content.tuning.impression_limit=limit;}
        content.resolve_runtime().unwrap();content
    }
    pub(crate) fn world_of(content:&a2_content::Content)->World {World::new(content,&a2_cardinal::battle::compile_battle(&directory()).unwrap(),71)}
    /// Eight people standing idle in one town, holding nothing of one another.
    pub(crate) fn town_world(limit:Option<u16>)->World {
        let mut world=world_of(&content(8,limit));
        let town=world.content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Town).unwrap().id;
        for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;}
        world
    }
    pub(crate) fn incident_kind(world:&World,name:&str)->IncidentKindId {world.content.incidents.iter().find(|kind|kind.name==name).unwrap().id}
    pub(crate) fn impression(world:&World,name:&str)->ImpressionId {world.content.impressions.iter().find(|impression|impression.name==name).unwrap().id}
    /// `holder` comes to hold, at first hand and now, that `doer` did an act of `name` to `target` on `day`.
    pub(crate) fn first_hand(world:&mut World,holder:PlayerId,name:&str,doer:PlayerId,target:Option<PlayerId>,day:u32)->Incident {
        let source=if holder==doer||target==Some(holder) {IncidentSource::TookPart} else {IncidentSource::Saw};
        let incident=Incident {kind:incident_kind(world,name),doer,target,day,place:Some(world.players[holder.index()].body.location),source,
            evidence:EvidenceStatus {known_origin:Some(EvidenceId {actor:holder,at:world.time}),observed_at:Some(world.time),..Default::default()},confidence:Permille::ONE,hops:0,learned:world.time,status:IncidentStatus::Held};
        world.hold_incident(holder,incident.clone(),None);incident
    }
    pub(crate) fn held(world:&World,holder:PlayerId)->Vec<(PlayerId,&str)> {world.players[holder.index()].impressions.iter().map(|held|(held.about,world.content.impressions[held.impression.index()].name.as_str())).collect()}
    /// Everyone's kept impressions are what their incidents make now.
    pub(crate) fn as_read_afresh(world:&World) {for person in &world.players {assert_eq!(person.impressions,world.impressions_read_afresh(person.id),"{:?}",person.id);}}
    /// One Tell of incidents as held, by someone free to speak.
    pub(crate) fn tell(world:&mut World,from:PlayerId,to:PlayerId,incidents:&[Incident]) {
        world.players[from.index()].activity=None;
        let report=world.apply(from,Turn {acts:vec![Act::Tell {to,facts:Vec::new(),incidents:incidents.iter().map(|incident|IncidentAssertion {incident:incident.reference(),doer:None}).collect(),via:None}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
    }

    #[test]
    fn an_impression_is_held_as_its_incidents_arrive_shown_in_both_views_and_let_go_when_they_no_longer_make_it() {
        let mut world=town_world(None);let (holder,other,them)=(PlayerId(0),PlayerId(1),PlayerId(3));
        let day=world.time.day();
        first_hand(&mut world,holder,"broke-word",them,Some(holder),day);
        assert!(held(&world,holder).is_empty(),"one failure is not an impression");
        let second=first_hand(&mut world,holder,"abandoned",them,Some(holder),day);
        assert_eq!(held(&world,holder),[(them,"let-me-down")]);
        let kept=world.players[holder.index()].impressions[0];
        assert_eq!(kept.supporting().map(|key|key.kind).collect::<Vec<_>>(),[incident_kind(&world,"broke-word"),incident_kind(&world,"abandoned")],"the incidents behind it, newest first and those come by together in their own order");
        // The holder's own views show it; nobody else's does.
        assert_eq!(world.observe(holder).me.impressions,[kept]);
        let borrowed=world.observe_view_minding(holder,world.players[holder.index()].mind.status());
        assert!(std::ptr::eq(borrowed.me.impressions,world.players[holder.index()].impressions.as_slice()),"the borrowed view reads them where they are kept");
        assert_eq!(borrowed.into_observation(),world.observe_state(holder));
        let owned=world.observe(holder);assert_eq!(crate::view::AgentView::from_observation(&owned).me.impressions,[kept]);
        for raw in 1..8 {assert!(world.observe(PlayerId(raw)).me.impressions.is_empty());}
        // Holding it moved nothing else of the holder's: no tie to the person, no belief, no event.
        assert!(world.players[holder.index()].relations.iter().all(|tie|tie.to!=them)&&world.players[holder.index()].beliefs.is_empty());
        as_read_afresh(&world);
        // Found false, an incident counts for nothing and the impression goes with it.
        world.players[holder.index()].incidents.set_status(second.key(),IncidentStatus::Withdrawn);world.read_impressions(holder);
        assert!(held(&world,holder).is_empty());
        world.players[holder.index()].incidents.set_status(second.key(),IncidentStatus::Held);world.read_impressions(holder);
        assert_eq!(held(&world,holder),[(them,"let-me-down")]);
        // The window lapses as the days start, with no incident arriving.
        let _=other;
        world.run_until(SimTime((day+29)*1440));assert_eq!(held(&world,holder),[(them,"let-me-down")]);
        world.run_until(SimTime((day+32)*1440));assert!(held(&world,holder).is_empty(),"thirty days on, the failures have aged out");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn two_people_with_different_exposure_to_the_same_events_hold_different_impressions_of_the_same_person() {
        let mut world=town_world(None);let (wronged,partner,onlooker,absent,them)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(4),PlayerId(3));
        let town=world.players[0].body.location;let away=world.content.locations.iter().find(|location|location.id!=town).unwrap().id;
        world.players[absent.index()].body.location=away;
        // Two promises to the first person, a day apart, both broken by the same one, as the world records them.
        // (Two on one day would be one incident: the same act, person and day.)
        for minute in [30,90] {
            let window=a2_protocol::Window {start:world.time.plus_minutes(minute),end:world.time.plus_minutes(minute+20)};
            world.propose(them,wronged,a2_protocol::Proposal::Meet {at:town,window},None).unwrap();
            let message=*world.players[wronged.index()].standing.inbox.last().unwrap();world.reply(wronged,message,true).unwrap();
            let promise=world.standing.commitments.last().unwrap().id;
            let duty=|world:&World,who:PlayerId|world.standing.commitments[promise.index()].obligations.iter().position(|duty|duty.who==who).unwrap();
            let (came,stayed_away)=(duty(&world,wronged),duty(&world,them));
            world.terminal_obligation(promise,came,crate::state::OStatus::Met);
            world.terminal_obligation(promise,stayed_away,crate::state::OStatus::Broken(crate::state::BreakReason::NoShow));
            world.time=world.time.plus_minutes(1441);
        }
        // Then the same person tends the second one's wounds twice, which the first does not see done to themself.
        for _ in 0..2 {world.record(Receipt::Treated {medic:them,patient:Some(partner),wounds_treated:1},town);world.time=world.time.plus_minutes(1441);world.read_impressions(partner);}
        let broke=incident_kind(&world,"broke-word");
        assert_eq!(held(&world,wronged),[(them,"let-me-down")]);
        assert_eq!(held(&world,partner),[(them,"stood-by-me")],"the one they tended holds the other reading of the same person");
        // Whoever stood by saw promises to somebody else broken: an incident each, and no impression of their own.
        assert_eq!(world.players[onlooker.index()].incidents.held().iter().filter(|held|held.kind==broke&&held.doer==them).count(),2);
        assert!(held(&world,onlooker).is_empty());
        // Whoever was elsewhere holds nothing at all, and the one it is about holds nothing of themself.
        assert!(world.players[absent.index()].incidents.is_empty()&&held(&world,absent).is_empty());
        assert!(held(&world,them).iter().all(|(about,_)|*about!=them));
        as_read_afresh(&world);
    }

    #[test]
    fn told_copies_of_one_root_do_not_make_ill_spoken_of_and_a_second_root_does() {
        let mut world=town_world(None);let (witness,relay,second,hearer,them)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(5),PlayerId(3));
        let day=world.time.day();
        // One person saw two harms and says so; the hearer has both on that one word.
        let theft=first_hand(&mut world,witness,"stole",them,Some(PlayerId(6)),day);
        let attack=first_hand(&mut world,witness,"attacked",them,Some(PlayerId(7)),day);
        tell(&mut world,witness,hearer,&[theft.clone(),attack.clone()]);
        assert_eq!(world.players[hearer.index()].incidents.len(),2);
        assert!(held(&world,hearer).is_empty(),"two acts, one person's word");
        // The same word by another mouth is the same word.
        tell(&mut world,witness,relay,&[theft.clone(),attack.clone()]);
        let relayed:Vec<Incident>=world.players[relay.index()].incidents.held().to_vec();
        tell(&mut world,relay,hearer,&relayed);
        assert!(held(&world,hearer).is_empty(),"heard twice over, it still began with one person");
        assert!(held(&world,relay).is_empty());
        // Somebody else who saw one of them for themself is a second root.
        world.time=world.time.plus_minutes(5);
        let own=first_hand(&mut world,second,"attacked",them,Some(PlayerId(7)),day);
        tell(&mut world,second,hearer,&[own]);
        assert_eq!(world.players[hearer.index()].incidents.len(),2,"still two incidents");
        assert_eq!(held(&world,hearer),[(them,"ill-spoken-of")]);
        // The witness saw it all and holds no hearsay.
        assert!(held(&world,witness).is_empty());
        as_read_afresh(&world);
    }

    /// What a run did apart from impressions: every event with its reasons, and what each person is, has, believes, holds and thinks of others.
    pub(crate) fn course(world:&World)->impl PartialEq+std::fmt::Debug {
        let events:Vec<_>=world.chronicle.iter().map(|event|(event.time,event.kind,event.actors.clone(),event.location,event.item,event.commitment,event.fact,event.value,event.second,event.reasons.clone())).collect();
        let people:Vec<_>=world.players.iter().map(|person|(person.body.location,person.body.level,person.wallet,person.is_alive(),person.activity.as_ref().map(|activity|(activity.action.clone(),activity.ends)),
            person.beliefs.clone(),person.incidents.clone(),
            person.relations.iter().map(|tie|(tie.to,tie.trust,tie.affinity,tie.familiarity,tie.respect,tie.friend,tie.reliability)).collect::<Vec<_>>())).collect();
        (world.time,events,people)
    }
    /// A small world a few days in, in which people have kept and broken promises and talked.
    fn lived_in(content:&a2_content::Content,days:u32)->World {
        let mut world=world_of(content);let town=world.players[0].body.location;
        world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
        world.run_until(SimTime(days*1440));world
    }

    #[test]
    fn saved_impressions_equal_a_fresh_reading_at_every_checked_snapshot() {
        let mut world=world_of(&content(32,None));let town=world.players[0].body.location;
        world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
        let mut holding=0usize;
        // Checked at the turn of each day and at odd minutes within it, so that neither the daily reading nor an arrival is what makes it true.
        for step in 1..=36u32 {
            world.run_until(SimTime(step*397));
            for person in &world.players {assert_eq!(person.impressions,world.impressions_read_afresh(person.id),"minute {}: {:?}",step*397,person.id);}
            world.validate_invariants().unwrap();
            holding=holding.max(world.players.iter().filter(|person|!person.impressions.is_empty()).count());
        }
        assert!(holding>0,"somebody came to hold an impression");
        assert!(world.players.iter().all(|person|person.impressions.len()<=usize::from(world.content.tuning.impression_limit)));
        // A kept list that is not what the incidents make is refused when read back.
        let holder=world.players.iter().position(|person|!person.impressions.is_empty()).expect("someone holds one at the end");
        let mut stale=world.clone();stale.players[holder].impressions.clear();
        assert!(World::restore(&stale.content,&stale.battle,&stale.snapshot()).unwrap_err().contains("a person's impressions are not what their incidents make"));
    }

    #[test]
    fn impression_limit_zero_holds_none_and_until_something_reads_them_changes_nothing_else() {
        let (shipped,none)=(content(24,None),content(24,Some(0)));
        let (on,off)=(lived_in(&shipped,6),lived_in(&none,6));
        assert!(off.players.iter().all(|person|person.impressions.is_empty()&&off.observe(person.id).me.impressions.is_empty()));
        assert!(on.players.iter().any(|person|!person.impressions.is_empty()),"with room for them, impressions are held");
        assert!(off.players.iter().any(|person|!person.incidents.is_empty()),"incidents are held either way");
        off.validate_invariants().unwrap();
        // Nothing reads an impression yet, so holding them moves nothing: every event with its reasons, and every person otherwise.
        assert_eq!(course(&on),course(&off));
    }

    #[test]
    fn a_save_restored_mid_run_continues_to_the_same_hash_with_impressions_held() {
        let content=content(24,None);let mut world=lived_in(&content,6);
        assert!(world.players.iter().any(|person|!person.impressions.is_empty()),"impressions are held when the run is saved");
        let mut restored=World::restore(&content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(restored.players.iter().map(|person|person.impressions.clone()).collect::<Vec<_>>(),world.players.iter().map(|person|person.impressions.clone()).collect::<Vec<_>>());
        assert_eq!(restored.hash(),world.hash());
        for candidate in [&mut world,&mut restored] {candidate.run_until(SimTime(8*1440));}
        assert_eq!(restored.hash(),world.hash());assert_eq!(restored.snapshot(),world.snapshot());
        // More impressions than the pack allows are refused when read back.
        let mut broken=world.clone();
        std::sync::Arc::make_mut(&mut broken.content).tuning.impression_limit=0;broken.content_fp=broken.content.fingerprint();
        assert!(World::restore(&broken.content,&broken.battle,&broken.snapshot()).unwrap_err().contains("impressions exceed their bound"));
    }
}

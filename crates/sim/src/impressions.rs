//! What each person makes of the people their incidents are of. The reading is the model's and
//! is pure; here the world keeps its result beside the incidents and reads again whenever those
//! incidents, the holder's friends or the day change, so that no decision has to work it out.
use a2_base::ids::{EventId,ImpressionId,LocationId,PlayerId};
use a2_content::ImpressionHook;
use a2_model::impression::Reading;
use a2_protocol::{Impression,Reason,ReasonRef};
use crate::World;

/// How many of the incidents behind the impressions an act named it cites the learning of.
pub(crate) const HELD_INCIDENT_CAUSES:usize=3;

impl World {
    /// What `holder`'s incidents add up to as the world stands now, kept or not.
    pub(crate) fn impressions_read_afresh(&self,holder:PlayerId)->Vec<Impression> {
        // Everyone is read as a day starts: the dead without waking them.
        let person=&self.players[holder.index()];let (relations,incidents)=(person.relations.peek(),person.incidents.peek());
        Reading {impressions:&self.content.impressions,holder,friend:&|other|a2_model::state::befriended(&relations,other),today:self.time.day(),limit:usize::from(self.content.tuning.impression_limit)}.read(incidents.held())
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
    /// What the impressions `holder` holds of `about` add at a hook, as the terms a record names.
    pub(crate) fn impression_terms(&self,holder:PlayerId,about:PlayerId,hook:ImpressionHook)->Vec<Reason> {
        a2_model::impression::weighed(&self.players[holder.index()].impressions,&self.content.impressions,about,hook).map(|(impression,weight)|Reason {reference:ReasonRef::Impression {impression,about},weight}).collect()
    }
    /// The incidents behind the impressions named among `terms`, as `holder` holds them now: each
    /// with the weight of its impression's term, its impression, its place among that impression's
    /// support (newest first), and the event its holder learned it at where one was recorded.
    pub(crate) fn weighed_incidents(&self,holder:PlayerId,terms:&[Reason])->Vec<(u32,ImpressionId,u8,Option<EventId>)> {
        let person=&self.players[holder.index()];
        terms.iter().filter_map(|reason|match reason.reference {ReasonRef::Impression {impression,about}=>Some((reason.weight.unsigned_abs(),impression,about)),_=>None})
            .flat_map(|(weight,impression,about)|a2_model::impression::held_of(&person.impressions,about).iter().filter(move |held|held.impression==impression)
                .flat_map(move |held|held.supporting().enumerate().map(move |(slot,key)|(weight,impression,u8::try_from(slot).expect("an impression's support is short"),person.incidents.learned_event((key.kind,key.doer,key.target,key.day))))))
            .collect()
    }
    /// Records an act of `holder`'s that came of their plan and of what they held someone to be: the
    /// plan's reasons, the impressions in `held`, and as causes the learning of up to three of the
    /// incidents those impressions rest on, heaviest impression first, then the lower impression and
    /// its newer incident. An impression is a term, never a cause; what it rests on was learned somewhere.
    /// The three are taken only as far as the causes the plan already names, and its own adoption,
    /// leave room within what one record may name.
    pub(crate) fn record_holding(&mut self,receipt:crate::receipt::Receipt,location:LocationId,holder:PlayerId,held:Vec<Reason>)->EventId {
        let mut behind=self.weighed_incidents(holder,&held);
        behind.sort_by_key(|(weight,impression,slot,_)|(std::cmp::Reverse(*weight),*impression,*slot));
        let mut reasons:Vec<Reason>=self.players[holder.index()].mind.intention.as_ref().map(|intention|intention.reasons.iter().cloned().collect()).unwrap_or_default();
        let named=reasons.iter().filter(|reason|matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))).count()+1;
        let room=crate::receipt::MAX_DIRECT_CAUSES.saturating_sub(named).min(HELD_INCIDENT_CAUSES);
        let causes:Vec<Reason>=behind.iter().take(room).filter_map(|(_,_,_,event)|*event).map(crate::receipt::event_reason).collect();
        reasons.extend(held);
        self.record_with_causes(receipt,location,Some(reasons),causes,None)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_base::{Permille,SimTime};
    use a2_protocol::{Act,Action,EvidenceId,EvidenceStatus,Incident,IncidentAssertion,IncidentSource,IncidentStatus,ReasonRef,Turn};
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
            evidence:EvidenceStatus {known_origin:Some(EvidenceId {actor:holder,at:world.time}),observed_at:Some(world.time),..Default::default()}.into(),confidence:Permille::ONE,hops:0,learned:world.time,status:IncidentStatus::Held};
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
        // Days of ordinary life go by in the town, so others may come to hold impressions of other people: only this one lapses.
        let _=other;
        world.run_until(SimTime((day+13)*1440));assert_eq!(held(&world,holder).into_iter().filter(|(about,_)|*about==them).collect::<Vec<_>>(),[(them,"let-me-down")]);
        world.run_until(SimTime((day+16)*1440));
        // Those days may also give the holder something new to hold against the same person; it rests on none of this.
        assert!(!world.players[holder.index()].impressions.iter().any(|kept|kept.about==them&&kept.supporting().any(|key|key.day<=day)),"a fortnight and more on, the failures have aged out");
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
            let duty=|world:&World,who:PlayerId|world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations.iter().position(|duty|duty.who==who).unwrap();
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

    const HOLDER:PlayerId=PlayerId(0);
    const THEM:PlayerId=PlayerId(3);
    fn causes(event:&crate::state::ChronicleEvent)->Vec<EventId> {event.reasons.iter().filter_map(|reason|match reason.reference {ReasonRef::Event(cause)=>Some(cause),_=>None}).collect()}
    fn events_of<'a>(world:&'a World,name:&str)->Vec<&'a crate::state::ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).collect()}
    fn names_impression(world:&World,event:&crate::state::ChronicleEvent,name:&str,about:PlayerId)->Option<i32> {
        event.reasons.iter().find(|reason|reason.reference==ReasonRef::Impression {impression:impression(world,name),about}).map(|reason|reason.weight)
    }
    /// The same people in a world that holds impressions and in one with no room for them.
    fn with_and_without(prepare:impl Fn(&mut World))->(World,World) {
        let (mut on,mut off)=(town_world(None),town_world(Some(0)));
        for world in [&mut on,&mut off] {prepare(world);}
        assert!(off.players.iter().all(|person|person.impressions.is_empty()));
        (on,off)
    }
    /// `THEM` asks `HOLDER` to meet, here and soon.
    fn ask(world:&mut World) {
        let town=world.players[HOLDER.index()].body.location;
        let window=a2_protocol::Window {start:world.time.plus_minutes(30),end:world.time.plus_minutes(90)};
        world.propose(THEM,HOLDER,a2_protocol::Proposal::Meet {at:town,window},None).unwrap();
    }
    /// What `HOLDER` decides to answer the proposal waiting for them, trusting `THEM` this much.
    fn answer(world:&World,trust:i16)->(bool,Turn) {
        let mut world=world.clone();
        let at=world.ensure_relationship(HOLDER,THEM).unwrap();world.players[HOLDER.index()].relations[at].trust=a2_base::Signed::new(i32::from(trust));
        let turn=crate::agent::decide(&world.observe(HOLDER),&world.content);
        let accept=turn.acts.iter().find_map(|act|match act {Act::Reply {accept,..}=>Some(*accept),_=>None}).expect("the proposal is answered");
        (accept,turn)
    }
    /// The least trust of `THEM`, in steps of twenty, at which `HOLDER` accepts in `world`.
    fn least_accepting_trust(world:&World)->i16 {
        let found=(-900..=900).step_by(20).find(|trust|answer(world,*trust).0).expect("enough trust accepts");
        assert!(found>-900,"too little trust refuses");found
    }
    /// Applies `HOLDER`'s own decision at that trust and returns the refusal it recorded, if it refused.
    fn decided(world:&mut World,trust:i16)->Option<crate::state::ChronicleEvent> {
        let at=world.ensure_relationship(HOLDER,THEM).unwrap();world.players[HOLDER.index()].relations[at].trust=a2_base::Signed::new(i32::from(trust));
        let turn=crate::agent::decide(&world.observe(HOLDER),&world.content);
        let before=world.chronicle.len();
        let report=world.apply(HOLDER,turn);assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
        world.chronicle.range(before..).find(|event|world.content.chronicle_kinds[event.kind.index()].name=="commitment-refused").cloned()
    }

    #[test]
    fn let_me_down_refuses_a_proposal_that_was_accepted_and_the_refusal_names_it_and_where_its_incidents_were_learned() {
        let (mut on,mut off)=with_and_without(|world|{
            let town=world.players[0].body.location;
            // Two promises to the holder, a day apart, broken by the same person, as the world records them.
            for _ in 0..2 {
                let window=a2_protocol::Window {start:world.time.plus_minutes(30),end:world.time.plus_minutes(60)};
                world.propose(THEM,HOLDER,a2_protocol::Proposal::Meet {at:town,window},None).unwrap();
                let message=*world.players[HOLDER.index()].standing.inbox.last().unwrap();world.reply(HOLDER,message,true).unwrap();
                let promise=world.standing.commitments.last().unwrap().id;
                let duty=|world:&World,who:PlayerId|world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations.iter().position(|duty|duty.who==who).unwrap();
                let (came,stayed_away)=(duty(world,HOLDER),duty(world,THEM));
                world.terminal_obligation(promise,came,crate::state::OStatus::Met);
                world.terminal_obligation(promise,stayed_away,crate::state::OStatus::Broken(crate::state::BreakReason::NoShow));
                world.time=world.time.plus_minutes(1441);
            }
            // What the holder remembers of it is set aside, so that only the incidents speak.
            for tie in &mut world.players[HOLDER.index()].relations {tie.memories.clear();}
            ask(world);
        });
        assert_eq!(held(&on,HOLDER),[(THEM,"let-me-down")]);
        assert_eq!(on.players[HOLDER.index()].incidents,off.players[HOLDER.index()].incidents,"both hold the same incidents");
        // With just enough trust to say yes where nothing is made of those incidents, the impression says no.
        let trust=least_accepting_trust(&off);
        assert!(answer(&off,trust).0&&!answer(&on,trust).0,"an acceptance became a refusal at trust {trust}");
        assert_eq!(decided(&mut off,trust),None,"with no room for impressions the holder accepts");
        let refusal=decided(&mut on,trust).expect("the holder refuses");
        assert_eq!(names_impression(&on,&refusal,"let-me-down",THEM),Some(-300),"the refusal names what it held them to be: {:?}",refusal.reasons);
        // Its causes reach the events at which the incidents behind the impression were learned: the broken promises themselves.
        let kept=on.players[HOLDER.index()].impressions[0];
        let learned:Vec<EventId>=kept.supporting().map(|key|on.players[HOLDER.index()].incidents.learned_event((key.kind,key.doer,key.target,key.day)).expect("a first-hand incident was learned at the act")).collect();
        assert_eq!(learned.len(),2);
        assert!(learned.iter().all(|event|on.content.chronicle_kinds[on.chronicle[event.index()].kind.index()].name=="commitment-broken"));
        assert!(learned.iter().all(|event|causes(&refusal).contains(event)),"{:?} cites {:?}",causes(&refusal),learned);
        assert!(causes(&refusal).len()<=crate::receipt::MAX_DIRECT_CAUSES);
        // Nothing but the answer was set by it: the holder's regard for the person is what the events left it.
        assert!(events_of(&off,"commitment-refused").is_empty()&&off.chronicle.iter().all(|event|event.reasons.iter().all(|reason|!matches!(reason.reference,ReasonRef::Impression {..}))));
    }

    #[test]
    fn ill_spoken_of_refuses_a_proposal_that_was_accepted_and_its_causes_are_the_hearings() {
        let (mut on,mut off)=with_and_without(|world|{
            let day=world.time.day();
            // Two people each saw a harm of the same person's and told the holder.
            for (witness,name,victim) in [(PlayerId(1),"stole",PlayerId(6)),(PlayerId(2),"attacked",PlayerId(7))] {
                let seen=first_hand(world,witness,name,THEM,Some(victim),day);tell(world,witness,HOLDER,&[seen]);
            }
            ask(world);
        });
        assert_eq!(held(&on,HOLDER),[(THEM,"ill-spoken-of")]);
        let trust=least_accepting_trust(&off);
        assert!(answer(&off,trust).0&&!answer(&on,trust).0,"an acceptance became a refusal at trust {trust}");
        assert_eq!(decided(&mut off,trust),None);
        let refusal=decided(&mut on,trust).expect("the holder refuses");
        assert_eq!(names_impression(&on,&refusal,"ill-spoken-of",THEM),Some(-150));
        // The hearings are its causes: each incident behind it was learned at the record of being told.
        let hearings:Vec<EventId>=events_of(&on,"incident-learned").iter().filter(|event|event.actors[0]==HOLDER).map(|event|event.id).collect();
        assert_eq!(hearings.len(),2);
        assert!(hearings.iter().all(|event|causes(&refusal).contains(event)),"{:?} cites {:?}",causes(&refusal),hearings);
        // The same two acts on one person's word are hearsay from one root, and refuse nothing.
        let (one_root,_)=with_and_without(|world|{
            let day=world.time.day();
            let seen=[first_hand(world,PlayerId(1),"stole",THEM,Some(PlayerId(6)),day),first_hand(world,PlayerId(1),"attacked",THEM,Some(PlayerId(7)),day)];
            tell(world,PlayerId(1),HOLDER,&seen);ask(world);
        });
        assert!(held(&one_root,HOLDER).is_empty()&&answer(&one_root,trust).0);
    }

    #[test]
    fn stood_by_me_accepts_a_proposal_that_was_refused_and_makes_an_approach_that_was_not_made() {
        let stood_by=|world:&mut World|{let day=world.time.day();for name in ["kept-word","treated"] {first_hand(world,HOLDER,name,THEM,Some(HOLDER),day);}};
        let (on,off)=with_and_without(|world|{stood_by(world);ask(world);});
        assert_eq!(held(&on,HOLDER),[(THEM,"stood-by-me")]);
        // A little less trust than it takes to say yes: the impression makes up the difference.
        let trust=least_accepting_trust(&off)-20;
        assert!(!answer(&off,trust).0&&answer(&on,trust).0,"a refusal became an acceptance at trust {trust}");
        // The approach: a hunter with materials to sell goes to a smith they count trustworthy. This one they
        // trust a little less than that, and count trustworthy all the same for having stood by them.
        let (on,off)=with_and_without(|world|{
            stood_by(world);
            let smith=world.content.runtime.career(a2_content::runtime::CareerName::Smith).expect("the pack has smiths");
            let material=world.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Material&&item.sell_price>0).unwrap().id;
            world.players[HOLDER.index()].inventory.insert(material,3);
            for (raw,trust) in [(THEM,-50),(PlayerId(4),-50)] {let at=world.ensure_relationship(HOLDER,raw).unwrap();let tie=&mut world.players[HOLDER.index()].relations[at];tie.trust=a2_base::Signed::new(trust);tie.occupation=Some(smith);}
        });
        let selling=|world:&World|->Vec<PlayerId> {
            let offer=world.content.storylets.iter().find(|storylet|storylet.name=="hunter-sells-material").unwrap().id;
            crate::agent::decide(&world.observe(HOLDER),&world.content).acts.iter().filter_map(|act|match act {Act::Propose {to,via,..} if *via==Some(offer)=>Some(*to),_=>None}).collect()
        };
        assert_eq!(selling(&off),Vec::<PlayerId>::new(),"neither smith is trusted enough to be approached");
        assert_eq!(selling(&on),[THEM],"the one who stood by them is approached, and the other still is not");
    }

    /// `HOLDER` has heard two harms of `THEM` from two people, then been let down by them at first hand, and has a friend standing by.
    fn warned_and_wronged(world:&mut World)->PlayerId {
        let (friend,day)=(PlayerId(5),world.time.day());
        for (witness,name,victim) in [(PlayerId(1),"stole",PlayerId(6)),(PlayerId(2),"attacked",PlayerId(7))] {
            let seen=first_hand(world,witness,name,THEM,Some(victim),day);tell(world,witness,HOLDER,&[seen]);
        }
        // Five minutes on, with whatever was due in them due now.
        let due:Vec<_>=world.queue.values().cloned().collect();world.queue.clear();
        world.move_clock(world.time.plus_minutes(5));
        for event in due {world.schedule(world.time,event);}
        let talk=world.record(Receipt::Conversation {speaker:THEM,partner:HOLDER},world.players[HOLDER.index()].body.location);
        let own=Incident {kind:incident_kind(world,"broke-word"),doer:THEM,target:Some(HOLDER),day,place:None,source:IncidentSource::TookPart,evidence:EvidenceStatus {known_origin:Some(EvidenceId {actor:HOLDER,at:world.time}),observed_at:Some(world.time),..Default::default()}.into(),confidence:Permille::ONE,hops:0,learned:world.time,status:IncidentStatus::Held};
        world.hold_incident(HOLDER,own,Some(talk));
        for (from,to) in [(HOLDER,friend),(friend,HOLDER)] {let at=world.ensure_relationship(from,to).unwrap();world.players[from.index()].relations[at].friend=true;}
        world.read_impressions(HOLDER);
        friend
    }
    fn warning(world:&World)->StoryletId {world.content.storylets.iter().find(|storylet|storylet.name=="warn-a-friend").unwrap().id}

    #[test]
    fn borne_out_has_a_warning_told_to_a_friend_standing_by_and_with_no_room_for_impressions_nothing_is_said() {
        let (mut on,off)=with_and_without(|world|{warned_and_wronged(world);});
        let friend=PlayerId(5);
        assert_eq!(held(&on,HOLDER),[(THEM,"ill-spoken-of"),(THEM,"borne-out")]);
        let told=|world:&World|->Vec<Act> {crate::agent::decide(&world.observe(HOLDER),&world.content).acts.into_iter().filter(|act|matches!(act,Act::Tell {via,..} if *via==Some(warning(world)))).collect()};
        assert!(told(&off).is_empty(),"nothing is made of the same incidents, and nothing is said");
        assert!(off.observe(HOLDER).opportunities.iter().all(|offer|offer.storylet!=warning(&off)));
        // Every friend standing by is warned, the one who told the holder part of it among them: the holder
        // keeps nothing yet of what a friend already knows.
        let acts=told(&on);
        let friends:Vec<PlayerId>=on.players[HOLDER.index()].relations.iter().filter(|tie|tie.friend).map(|tie|tie.to).collect();
        assert!(!acts.is_empty()&&acts.iter().all(|act|matches!(act,Act::Tell {to,..} if friends.contains(to)&&*to!=THEM)),"{acts:?}");
        let Act::Tell {to,facts,incidents,..}=acts.iter().find(|act|matches!(act,Act::Tell {to,..} if *to==friend)).expect("the friend is warned") else {unreachable!()};
        let support:Vec<_>=on.players[HOLDER.index()].impressions[1].supporting().collect();
        assert_eq!((*to,facts.len(),incidents.len()),(friend,0,3));
        assert!(support.iter().all(|key|incidents.iter().any(|said|said.incident==*key&&said.doer.is_none())),"what is told is what the impression rests on, as held");
        // The holder's own decision, applied: the friend holds all three on the holder's word, and none as the act.
        let turn=crate::agent::decide(&on.observe(HOLDER),&on.content);let before=on.chronicle.len();
        let report=on.apply(HOLDER,turn);assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
        let heard=on.players[friend.index()].incidents.held();
        assert_eq!(heard.len(),3);assert!(heard.iter().all(|held|held.doer==THEM&&held.source==IncidentSource::Told {by:HOLDER}));
        // The offer's record says why it was made: what the holder held, and where they learned what it rests on.
        let offered=on.chronicle.range(before..).find(|event|on.content.chronicle_kinds[event.kind.index()].name=="storylet-offer"&&event.actors.get(1)==Some(&friend)).expect("the offer is recorded").clone();
        assert_eq!((offered.actors.clone(),names_impression(&on,&offered,"borne-out",THEM)),(vec![HOLDER,friend,THEM],Some(1000)));
        let learned:Vec<EventId>=support.iter().filter_map(|key|on.players[HOLDER.index()].incidents.learned_event((key.kind,key.doer,key.target,key.day))).collect();
        assert_eq!(learned.len(),3);assert!(learned.iter().all(|event|causes(&offered).contains(event)));
        // The same warning is not offered to that friend again at once.
        assert!(on.observe(HOLDER).opportunities.iter().all(|offer|offer.storylet!=warning(&on)||offer.cast[1]!=friend));
        // A friend who is elsewhere is not warned, and nobody is warned about themself.
        let (away,_)=with_and_without(|world|{let friend=warned_and_wronged(world);let town=world.players[0].body.location;world.players[friend.index()].body.location=world.content.locations.iter().find(|place|place.id!=town).unwrap().id;});
        assert!(told(&away).iter().all(|act|!matches!(act,Act::Tell {to,..} if *to==friend)));
        let (only_them,_)=with_and_without(|world|{let friend=warned_and_wronged(world);world.players[HOLDER.index()].relations.iter_mut().for_each(|tie|tie.friend=tie.to==THEM);let _=friend;world.read_impressions(HOLDER);});
        assert!(told(&only_them).is_empty(),"the only friend is the one it is about");
    }

    #[test]
    fn an_outside_controller_is_shown_its_impressions_and_offered_the_warning_like_any_offer() {
        let mut world=town_world(None);let friend=warned_and_wronged(&mut world);
        world.setup_external(HOLDER,0).unwrap();assert_eq!(world.advance_until_external(),Some(HOLDER));
        let seen=world.observe(HOLDER);
        assert_eq!(seen.me.impressions.iter().map(|held|(held.about,world.content.impressions[held.impression.index()].name.as_str())).collect::<Vec<_>>(),[(THEM,"ill-spoken-of"),(THEM,"borne-out")]);
        let offer=seen.opportunities.iter().find(|offer|offer.storylet==warning(&world)&&offer.cast[1]==friend).expect("the warning is offered").clone();
        assert_eq!(offer.cast,[HOLDER,friend,THEM]);
        assert_eq!(offer.description,"warn-a-friend","named by its presentation, which a world with a telling pack puts into words");
        // The act it carries is an ordinary Tell, which the controller submits as it would any other.
        let report=world.submit_external(HOLDER,Turn {acts:vec![offer.act.clone()],action:Action::Wait {minutes:10}});
        assert!(report.act_failures.is_empty()&&report.action_failure.is_none(),"{report:?}");
        assert_eq!(world.players[friend.index()].incidents.held().iter().filter(|held|held.source==IncidentSource::Told {by:HOLDER}).count(),3);
        assert_eq!(events_of(&world,"storylet-offer").iter().filter(|event|event.actors==[HOLDER,friend,THEM]).count(),1);
        // A Tell that claims the offer with other incidents than the impression rests on is not that offer.
        let mut other=town_world(None);warned_and_wronged(&mut other);
        let Act::Tell {to,incidents,via,..}=offer.act else {unreachable!()};
        let fewer=Act::Tell {to,facts:Vec::new(),incidents:incidents[..1].to_vec(),via};
        other.players[HOLDER.index()].activity=None;
        assert_eq!(other.apply(HOLDER,Turn {acts:vec![fewer],action:Action::Wait {minutes:1}}).act_failures.first().map(|failure|failure.1.clone()),Some(a2_protocol::Failure::InvalidParams));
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
        // With none held, nothing names one: no reason on any event, and no warning offered or told.
        assert!(off.chronicle.iter().all(|event|event.reasons.iter().all(|reason|!matches!(reason.reference,ReasonRef::Impression {..}))));
        let warn=off.content.storylets.iter().find(|storylet|storylet.name=="warn-a-friend").unwrap().id;
        assert!(events_of(&off,"storylet-offer").iter().all(|event|event.value!=i32::from(warn.0)));
        // Two runs with none held are the same run, whatever the pack's impressions are.
        let mut bare=none.clone();bare.impressions.iter_mut().for_each(|impression|impression.count.at_least=u16::MAX);
        let unmade=lived_in(&bare,6);
        assert_eq!(course(&off),course(&unmade));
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

//! The subjective view lives with the model; the world fills it here.
pub use a2_model::view::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::receipt::Receipt;
    use crate::{World,Life};
    use a2_content::{FactKindDef,FactType,MemoryKindDef};
    use a2_base::ids::*;
    use a2_base::{Permille, Signed, SimTime};
    use a2_protocol::{ConditionStatus, HabitStatus, Sighting};
    use crate::state::{Belief, Relationship, Source};

    #[test]
    fn subjective_training_memory_and_public_briefing_preserve_owned_borrowed_projection() {
        let mut content=crate::tests::fixture();
        content.facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("zone-danger".into()),track:false,floor:0,cap:8});
        content.public_briefings.push(a2_content::PublicBriefingDef {location:LocationId(0),teaches:vec![a2_content::QuestFactDef {kind:FactKindId(0),a:1,b:0}]});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),42);
        world.players[0].mind.unproductive_training=vec![a2_protocol::UnproductiveTrainingStatus {location:LocationId(1),day:0}];
        let owned=world.observe_state(PlayerId(0));
        let borrowed=world.observe_view_minding(PlayerId(0),world.players[0].mind.status());
        assert_eq!(borrowed.into_observation(),owned);
        assert_eq!(owned.mind.unproductive_training,world.players[0].mind.unproductive_training);
        assert!(owned.beliefs.iter().any(|belief|belief.fact.kind==FactKindId(0)&&belief.fact.a==1&&belief.source==a2_protocol::BeliefSource::Observed));
        assert!(!owned.map.places.contains(&LocationId(1)),"a briefing never pretends somebody visited the ground");
        let restored=World::restore(&content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap();
        assert_eq!(restored.players[0].mind.unproductive_training,world.players[0].mind.unproductive_training);
        assert_eq!(restored.hash(),world.hash());
        let repeated=world.players[0].mind.unproductive_training[0].clone();
        world.players[0].mind.unproductive_training.push(repeated);
        assert!(World::restore(&content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap_err().contains("training-ground memory"));
    }

    #[test]
    fn belief_kind_queries_preserve_native_projection_and_supplied_owned_order() {
        use a2_protocol::{BeliefSource,FactRef};

        let mut content=crate::tests::fixture();
        for id in 0..5 {
            content.facts.push(FactKindDef {id:FactKindId(id),name:format!("known-{id}"),args:vec![FactType::Location,FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:128});
        }
        let mut guide=content.items[0].clone();
        guide.id=ItemKindId(2);guide.name="Guide".into();guide.kind=a2_content::ItemKind::Guide;
        guide.attack=0;guide.per_plus=0;guide.max_plus=0;
        content.items.push(guide);
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),42);
        let authored=world.create_item(ItemKindId(2),PlayerId(0),crate::ledger::Source::Birth);
        world.items[authored.index()].author=Some(PlayerId(1));
        let printed=world.create_item(ItemKindId(2),PlayerId(0),crate::ledger::Source::Birth);
        world.players[0].beliefs=[
            (0,0,0,Source::Observed),
            (2,0,0,Source::Told(PlayerId(1))),
            (2,0,1,Source::Registry(LocationId(0))),
            (2,1,0,Source::Book(authored)),
            (2,1,1,Source::Book(printed)),
            (4,0,0,Source::Observed),
        ].into_iter().enumerate().map(|(index,(kind,a,b,source))|Belief {origin:None,evidence:Default::default(),
            key:crate::FactKey {kind:FactKindId(kind),a,b},value:i32::try_from(index).unwrap(),confidence:Permille::new(700),source,hops:1,learned:SimTime(12),contested:false,
        }).collect();
        let mut owned=world.observe_state(PlayerId(0));
        let borrowed=world.observe_view_minding(PlayerId(0),world.players[0].mind.status());
        let external=AgentView::from_observation(&owned);
        for kind in [0,1,2,3,4,5,u16::MAX].map(FactKindId) {
            let expected:Vec<_>=borrowed.beliefs.iter().filter(|held|held.fact.kind==kind).collect();
            assert_eq!(borrowed.beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
            assert_eq!(external.beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
            let reversed:Vec<_>=expected.into_iter().rev().collect();
            assert_eq!(borrowed.beliefs.of_kind(kind).rev().collect::<Vec<_>>(),reversed);
            assert_eq!(external.beliefs.of_kind(kind).rev().collect::<Vec<_>>(),reversed);
        }
        let matching:Vec<_>=borrowed.beliefs.of_kind(FactKindId(2)).collect();
        assert_eq!(matching.iter().map(|held|held.source.clone()).collect::<Vec<_>>(),[
            BeliefSource::Told {source:PlayerId(1)},BeliefSource::Registry {location:LocationId(0)},
            BeliefSource::Guide {author:PlayerId(1),item:authored},BeliefSource::Observed,
        ]);
        drop(external);drop(borrowed);

        owned.beliefs.reverse();
        let mut duplicate=owned.beliefs[1].clone();
        duplicate.value=99;duplicate.last_confirmed=SimTime(14);
        owned.beliefs.insert(0,duplicate.clone());
        let external=AgentView::from_observation(&owned);
        for kind in [0,1,2,3,4,5,u16::MAX].map(FactKindId) {
            let expected:Vec<_>=external.beliefs.iter().filter(|held|held.fact.kind==kind).collect();
            assert_eq!(external.beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
            assert_eq!(external.beliefs.of_kind(kind).rev().collect::<Vec<_>>(),expected.into_iter().rev().collect::<Vec<_>>());
        }
        assert_eq!(external.beliefs.of_kind(duplicate.fact.kind).find(|held|held.fact==duplicate.fact),Some(duplicate.clone()));
        assert_eq!(external.beliefs.of(&FactRef {kind:duplicate.fact.kind,a:duplicate.fact.a,b:duplicate.fact.b}),Some(duplicate));
        drop(external);

        world.players[0].beliefs.clear();owned.beliefs.clear();
        let borrowed=world.observe_view_minding(PlayerId(0),world.players[0].mind.status());
        let external=AgentView::from_observation(&owned);
        for view in [&borrowed,&external] {
            assert_eq!(view.beliefs.of_kind(FactKindId(2)).next(),None);
            assert_eq!(view.beliefs.of_kind(FactKindId(2)).next_back(),None);
        }
    }

    #[test]
    fn borrowed_self_sets_and_memory_text_preserve_the_owned_observation() {
        let mut content=crate::tests::fixture();
        for id in 0..4 {content.conditions.push(a2_content::ConditionDef {id:ConditionId(id),name:format!("condition-{id}"),title:String::new(),slot:None,describe:String::new(),lasts_minutes:600,graded:true,modifiers:Vec::new(),in_a_fight:None,then:None});}
        content.memory_kinds.push(MemoryKindDef {id:MemoryKindId(0),name:"party-member-died".into()});
        content.memory_kinds.push(MemoryKindDef {id:MemoryKindId(1),name:"commitment-broken".into()});
        content.facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:128});
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"wealth-loss".into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema("wealth-loss"),consequences:crate::tests::shipped_consequences("wealth-loss")});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),42);
        let private=world.create_item(ItemKindId(0),PlayerId(1), crate::ledger::Source::Birth);world.items[private.index()].kills=772244;
        let event=world.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));
        world.propose(PlayerId(1),PlayerId(0),a2_protocol::Proposal::PartyInvite,None).unwrap();
        world.record(Receipt::WealthLoss {who:PlayerId(1),loss:991122333},LocationId(0));
        let player=&mut world.players[0];
        player.beliefs.push(Belief {origin:None,evidence:Default::default(),key:crate::FactKey {kind:FactKindId(0),a:1,b:0},value:3,confidence:Permille::ONE,source:Source::Told(PlayerId(1)),hops:1,learned:SimTime(12),contested:true});
        player.relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken:0,fights:0,to:PlayerId(1),familiarity:Permille::new(300),trust:Signed::new(-80),affinity:Signed::new(40),respect:Permille::new(200),friend:true,last_contact:400,memories:vec![crate::Memory {kind:MemoryKindId(0),event,day:0,magnitude:80,commitment:None}],seen:Some(Sighting {at:LocationId(1),time:SimTime(12)}),dead:true,occupation:Some(CareerId(0))});
        player.relations[0].memories.push(crate::Memory {kind:MemoryKindId(1),event,day:0,magnitude:80,commitment:None});
        player.map.stand_in(LocationId(1));player.explored_locations.push(LocationId(1));
        player.conditions=vec![crate::ActiveCondition {kind:ConditionId(3),grade:4,until:SimTime(600)},crate::ActiveCondition {kind:ConditionId(1),grade:1,until:SimTime(90)}];
        player.habits=vec![crate::HabitState {kind:HabitId(0),level:720,last_use_day:0},crate::HabitState {kind:HabitId(2),level:15,last_use_day:0}];
        for life in [Life::Alive,Life::Dead {at:SimTime(15),event}] {
            world.players[0].life=life;
            let owned=world.observe_state(PlayerId(0));
            let borrowed=world.observe_view_minding(PlayerId(0),world.players[0].mind.status());
            let projection=world.observe_projection(PlayerId(0),Default::default());
            let frozen=world.borrow_frozen_projection(PlayerId(0),&projection,world.players[0].mind.status());
            assert_eq!(frozen.clone().into_observation(),owned);
            assert_eq!(frozen.into_projection(),borrowed.clone().into_projection());
            assert_eq!(borrowed.me.inventory.iter().collect::<Vec<_>>(),owned.me.inventory);
            assert_eq!(borrowed.me.skills.iter().collect::<Vec<_>>(),owned.me.skills);
            assert_eq!(owned.me.conditions,[ConditionStatus {kind:ConditionId(3),grade:4,until:SimTime(600)},ConditionStatus {kind:ConditionId(1),grade:1,until:SimTime(90)}],"as held, in the order held");
            assert_eq!(owned.me.habits,[HabitStatus {kind:HabitId(0),level:720},HabitStatus {kind:HabitId(2),level:15}]);
            assert_eq!((&*borrowed.me.conditions,&*borrowed.me.habits),(owned.me.conditions.as_slice(),owned.me.habits.as_slice()));
            for belief in &owned.beliefs {assert_eq!(borrowed.beliefs.of(&belief.fact),Some(belief.clone()));}
            assert_eq!(borrowed.relationships.with(PlayerId(1)).unwrap().into_status(),owned.relationships[0]);
            assert!(borrowed.relationships.is_friend(PlayerId(1)));
            assert!(borrowed.relationships.with(PlayerId(3)).is_none());
            assert!(!borrowed.relationships.is_friend(PlayerId(3)));
            assert!(!owned.inbox.is_empty());
            assert_eq!(crate::agent::reply_evidence_view(&borrowed,&world.content,owned.inbox[0].id).0,[a2_protocol::Reason {reference:a2_protocol::ReasonRef::Memory {about:PlayerId(1),slot:1},weight:-80}]);
            for message in owned.inbox.iter().map(|message|message.id).chain([MessageId(u32::MAX)]) {
                assert_eq!(crate::agent::reply_evidence_view(&borrowed,&world.content,message),crate::agent::reply_evidence(&owned,&world.content,message));
            }
            let debug=format!("{borrowed:?}");assert!(!debug.contains("991122333"));assert!(!debug.contains("772244"));assert!(!debug.contains("last_contact"));assert!(!debug.contains("contested"));
            assert_eq!(borrowed.into_observation(),owned);
            let mut external=owned;external.relationships[0].memories[0].text="a separate explanation".into();
            let mut other=external.relationships[0].clone();other.player=PlayerId(3);other.friend=false;
            external.relationships.insert(0,other);
            let view=AgentView::from_observation(&external);
            for relationship in &external.relationships {assert_eq!(view.relationships.with(relationship.player).unwrap().into_status(),*relationship);assert_eq!(view.relationships.is_friend(relationship.player),relationship.friend);}
            assert!(view.relationships.with(PlayerId(2)).is_none());
            assert_eq!(AgentView::from_observation(&external).into_observation(),external);
        }
    }

    #[test]
    fn frozen_and_external_views_borrow_self_statuses_and_convert_exactly() {
        use std::borrow::Cow;
        use a2_protocol::{Graded,PastimeDone,RegistryEntry,RegistryStatus,SheetTrait};

        let content=crate::tests::fixture();
        let world=World::new(&content,&a2_battle::BattlePack::default(),42);
        let player=PlayerId(0);
        let mut observation=world.observe_state(player);
        observation.me.registry=Some(RegistryStatus {reviews:Vec::new(),guilds:Vec::new(),day:4,names:vec![RegistryEntry {person:PlayerId(1),deed:DeedKindId(0),count:7}]});
        observation.me.nerve.marks=vec![SheetTrait {kind:TraitId(0),level:2}];
        observation.me.pack.belt=vec![Graded {kind:ItemKindId(1),grade:3,qty:2}];
        observation.me.leisure.lifestyle=vec![SheetTrait {kind:TraitId(0),level:2}];
        observation.me.leisure.recent=vec![PastimeDone {pastime:PastimeId(0),day:3}];
        let external=AgentView::from_observation(&observation);
        let frozen=world.borrow_frozen_projection(player,&observation,observation.mind.clone());
        for view in [&external,&frozen] {
            assert!(matches!(view.me.registry.as_ref(),Some(Cow::Borrowed(registry)) if std::ptr::eq(*registry,observation.me.registry.as_ref().unwrap())));
            assert!(matches!(&view.me.nerve,Cow::Borrowed(nerve) if std::ptr::eq(*nerve,&observation.me.nerve)));
            assert!(matches!(&view.me.pack,Cow::Borrowed(pack) if std::ptr::eq(*pack,&observation.me.pack)));
            assert!(matches!(&view.me.leisure,Cow::Borrowed(leisure) if std::ptr::eq(*leisure,&observation.me.leisure)));
        }
        let owned=world.borrow_projection(player,observation.clone());
        assert_eq!(external.into_observation(),observation);
        assert_eq!(frozen.into_observation(),observation);
        assert_eq!(owned.into_observation(),observation);
    }

    #[test]
    fn frozen_projection_preserves_perception_while_self_sets_are_borrowed_again() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();
        content.population.count=3;
        let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
        let mut world=World::new(&content,&battle,42);
        let player=PlayerId(0);
        let mut projection=world.observe_projection(player,Default::default());
        let owned_projection=world.observe_view_minding(player,world.players[player.index()].mind.status()).into_projection();
        let mut view=world.borrow_frozen_projection(player,&projection,world.players[player.index()].mind.status());
        assert_eq!(view.clone().into_projection(),owned_projection);
        let prior_mind=std::mem::take(&mut view.mind);
        drop(view);
        projection.mind=prior_mind;

        world.record(Receipt::Conversation {speaker:player,partner:PlayerId(1)},LocationId(0));
        let own=&mut world.players[player.index()];
        own.wallet+=1;own.nerve.stress+=1;
        own.map.stand_in(LocationId(1));own.explored_locations.push(LocationId(1));
        *own.inventory.entry(ItemKindId(0)).or_default()+=1;

        let mut frozen=world.borrow_frozen_projection(player,&projection,world.players[player.index()].mind.status());
        let mut borrowed=world.borrow_projection(player,owned_projection);
        assert_eq!(frozen.me.col,projection.me.col,"derived self values stay frozen");
        assert_eq!(frozen.me.stress,projection.me.stress);
        assert!(frozen.map.been(LocationId(1)),"subjective sets are borrowed after the mutation");
        assert!(frozen.me.explored_locations.contains(&LocationId(1)));
        assert_eq!(frozen.clone().into_observation(),borrowed.clone().into_observation());
        assert_eq!(crate::agent::review_in_view(&mut frozen,&world.content),crate::agent::review_in_view(&mut borrowed,&world.content));
        assert_eq!(crate::agent::decide_with_evidence_view(&frozen,&world.content),crate::agent::decide_with_evidence_view(&borrowed,&world.content));
        assert_eq!(crate::agent::trace_view(&frozen,&world.content),crate::agent::trace_view(&borrowed,&world.content));
    }

    #[test]
    fn bounded_native_and_owned_controllers_and_snapshot_resume_agree() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();
        content.population.count=200;
        content.floors.retain(|floor|floor.number<=3);
        content.resolve_runtime().unwrap();
        assert_eq!(content.floors.iter().map(|floor|floor.number).collect::<Vec<_>>(),[1,2,3]);
        let battle=a2_cardinal::battle::compile_battle_for_world(&directory,&content).unwrap();
        a2_cardinal::battle::check_bridge(&content,&battle).unwrap();
        let checkpoint=SimTime(1440);
        let run_limit=SimTime(7*1440);
        for seed in [1,2,42] {
            let mut world=World::new(&content,&battle,seed);
            assert_eq!(world.players.len(),200);
            assert_bounded_controller_views(&world);
            world.run_until(checkpoint);
            assert_eq!(world.time,checkpoint,"seed {seed} must reach the checkpoint");
            assert_bounded_controller_views(&world);
            let mut resumed=World::restore(&content,&battle,&world.snapshot()).unwrap();
            assert_bounded_world_equality(&world,&resumed);
            world.run_until(run_limit);
            resumed.run_until(run_limit);
            let mut uninterrupted=World::new(&content,&battle,seed);
            uninterrupted.run_until(run_limit);
            assert_eq!(world.time,run_limit,"seed {seed} must reach seven days");
            assert_bounded_world_equality(&world,&resumed);
            assert_bounded_world_equality(&world,&uninterrupted);
            assert_bounded_controller_views(&world);
            assert_bounded_controller_views(&resumed);
            eprintln!("bounded portability seed={seed} people={} floors={} minute={} chronicle={} fights={} snapshot_bytes={} hash={:02x?}",world.players.len(),world.floors.len(),world.time.0,world.chronicle.len(),world.fight_count,world.snapshot().len(),world.hash());
        }
    }

    // Decoding both sides compares all persistent fields without treating native
    // scratch allocation or rebound pack caches as part of saved-world semantics.
    fn assert_bounded_world_equality(expected:&World,actual:&World) {
        let expected_bytes=expected.snapshot();
        let actual_bytes=actual.snapshot();
        let expected_state:World=postcard::from_bytes(&expected_bytes[8..]).unwrap();
        let actual_state:World=postcard::from_bytes(&actual_bytes[8..]).unwrap();
        assert_eq!(actual_state,expected_state,"persistent world structure differs");
        assert_eq!(actual_bytes,expected_bytes,"canonical world encoding differs");
        assert_eq!(actual.trace_player,expected.trace_player);
        assert_eq!(actual.traced,expected.traced);
        assert_eq!(actual.traces,expected.traces,"decision records outside snapshots differ");
    }

    fn assert_bounded_controller_views(world:&World) {
        for player in &world.players {
            let mut owned=world.observe(player.id);
            let mut borrowed=world.observe_view_minding(player.id,player.mind.status());
            let projection=world.observe_projection(player.id,Default::default());
            let mut frozen=world.borrow_frozen_projection(player.id,&projection,player.mind.status());
            if borrowed.me.alive&&borrowed.run_end.is_none() {borrowed.set_opportunities(world.offer_opportunities_view(&borrowed));}
            if frozen.me.alive&&frozen.run_end.is_none() {frozen.set_opportunities(world.offer_opportunities_view(&frozen));}
            assert_eq!(borrowed.clone().into_observation(),owned);
            assert_eq!(frozen.clone().into_observation(),owned);
            for kind in world.content.facts.iter().map(|kind|kind.id) {
                let expected:Vec<_>=owned.beliefs.iter().filter(|held|held.fact.kind==kind).cloned().collect();
                assert_eq!(borrowed.beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
                assert_eq!(frozen.beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
                assert_eq!(AgentView::from_observation(&owned).beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
            }
            if borrowed.run_end.is_some() {continue;}
            let actual=crate::agent::review_in_view(&mut borrowed,&world.content);
            let projected=crate::agent::review_in_view(&mut frozen,&world.content);
            let expected=crate::agent::review_with_transitions(&owned,&world.content);
            assert_eq!(actual,expected);
            assert_eq!(projected,expected);
            assert_eq!(frozen.clone().into_observation(),owned,"review restores every initial subjective field");
            assert_eq!(frozen.clone().into_projection(),borrowed.clone().into_projection());
            borrowed.mind=actual.0;frozen.mind=projected.0;owned.mind=expected.0;
            assert_eq!(crate::agent::decide_with_evidence_view(&borrowed,&world.content),crate::agent::decide_with_evidence(&owned,&world.content));
            assert_eq!(crate::agent::trace_view(&borrowed,&world.content),crate::agent::trace(&owned,&world.content));
            assert_eq!(crate::agent::decide_with_evidence_view(&frozen,&world.content),crate::agent::decide_with_evidence(&owned,&world.content));
            assert_eq!(crate::agent::trace_view(&frozen,&world.content),crate::agent::trace(&owned,&world.content));
        }
    }

    #[test]
    fn native_and_owned_controllers_make_the_same_reviews_and_turns() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content=a2_cardinal::compile(&directory).unwrap();
        let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
        let mut world=World::new(&content,&battle,42);
        let run_limit=SimTime(365*1440);
        for until in [SimTime::ZERO,SimTime(1440),run_limit] {
            world.run_until(until);
            if until==run_limit {
                if world.ended.is_none() { world.finish_stalled(); }
                assert!(world.ended.is_some());
            }
            for player in &world.players {
                let mut owned=world.observe(player.id);
                let mut borrowed=world.observe_view_minding(player.id,player.mind.status());
                let projection=world.observe_projection(player.id,Default::default());
                let mut frozen=world.borrow_frozen_projection(player.id,&projection,player.mind.status());
                if borrowed.me.alive&&borrowed.run_end.is_none() { borrowed.set_opportunities(world.offer_opportunities_view(&borrowed)); }
                if frozen.me.alive&&frozen.run_end.is_none() { frozen.set_opportunities(world.offer_opportunities_view(&frozen)); }
                assert_eq!(borrowed.clone().into_observation(),owned);
                assert_eq!(frozen.clone().into_observation(),owned);
                for kind in world.content.facts.iter().map(|kind|kind.id) {
                    let expected:Vec<_>=owned.beliefs.iter().filter(|held|held.fact.kind==kind).cloned().collect();
                    assert_eq!(borrowed.beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
                    assert_eq!(frozen.beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
                    assert_eq!(AgentView::from_observation(&owned).beliefs.of_kind(kind).collect::<Vec<_>>(),expected);
                }
                // A finished world still exposes every player's subjective history,
                // but accepts no further controller decisions.
                if borrowed.run_end.is_some() { continue; }
                let actual=crate::agent::review_in_view(&mut borrowed,&world.content);
                let projected=crate::agent::review_in_view(&mut frozen,&world.content);
                let expected=crate::agent::review_with_transitions(&owned,&world.content);
                assert_eq!(actual,expected);
                assert_eq!(projected,expected);
                assert_eq!(frozen.clone().into_observation(),owned,"review restores every initial subjective field");
                assert_eq!(frozen.clone().into_projection(),borrowed.clone().into_projection());
                borrowed.mind=actual.0;frozen.mind=projected.0;owned.mind=expected.0;
                assert_eq!(crate::agent::decide_with_evidence_view(&borrowed,&world.content),crate::agent::decide_with_evidence(&owned,&world.content));
                assert_eq!(crate::agent::trace_view(&borrowed,&world.content),crate::agent::trace(&owned,&world.content));
                assert_eq!(crate::agent::decide_with_evidence_view(&frozen,&world.content),crate::agent::decide_with_evidence(&owned,&world.content));
                assert_eq!(crate::agent::trace_view(&frozen,&world.content),crate::agent::trace(&owned,&world.content));
            }
        }
        let clone=world.clone();assert!(std::sync::Arc::ptr_eq(&world.content,&clone.content));assert!(std::sync::Arc::ptr_eq(&world.battle,&clone.battle));assert_eq!(clone.snapshot(),world.snapshot());
    }
}

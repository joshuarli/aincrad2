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
    fn borrowed_self_sets_and_memory_text_preserve_the_owned_observation() {
        let mut content=crate::tests::fixture();
        for id in 0..4 {content.conditions.push(a2_content::ConditionDef {id:ConditionId(id),name:format!("condition-{id}"),title:String::new(),slot:None,describe:String::new(),lasts_minutes:600,graded:true,modifiers:Vec::new(),in_a_fight:None,then:None});}
        content.memory_kinds.push(MemoryKindDef {id:MemoryKindId(0),name:"party-member-died".into()});
        content.memory_kinds.push(MemoryKindDef {id:MemoryKindId(1),name:"commitment-broken".into()});
        content.facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:128});
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"wealth-loss".into(),significance:1,template:crate::tests::shipped_template("wealth-loss"),magnitude_curve:None,schema:crate::tests::shipped_schema("wealth-loss"),consequences:crate::tests::shipped_consequences("wealth-loss")});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),42);
        let private=world.create_item(ItemKindId(0),PlayerId(1), crate::ledger::Source::Birth);world.items[private.index()].kills=772244;
        let event=world.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));
        world.propose(PlayerId(1),PlayerId(0),a2_protocol::Proposal::PartyInvite,None).unwrap();
        world.record(Receipt::WealthLoss {who:PlayerId(1),loss:991122333},LocationId(0));
        let player=&mut world.players[0];
        player.beliefs.push(Belief {key:crate::FactKey {kind:FactKindId(0),a:1,b:0},value:3,confidence:Permille::ONE,source:Source::Told(PlayerId(1)),hops:1,learned:SimTime(12),contested:true});
        player.relations.push(Relationship {to:PlayerId(1),familiarity:Permille::new(300),trust:Signed::new(-80),affinity:Signed::new(40),respect:Permille::new(200),friend:true,last_contact:400,memories:vec![crate::Memory {kind:MemoryKindId(0),event,day:0,magnitude:80,commitment:None}],seen:Some(Sighting {at:LocationId(1),time:SimTime(12)}),dead:true,occupation:Some(CareerId(0))});
        player.relations[0].memories.push(crate::Memory {kind:MemoryKindId(1),event,day:0,magnitude:80,commitment:None});
        player.map.stand_in(LocationId(1));player.explored_locations.push(LocationId(1));
        player.conditions=vec![crate::ActiveCondition {kind:ConditionId(3),grade:4,until:SimTime(600)},crate::ActiveCondition {kind:ConditionId(1),grade:1,until:SimTime(90)}];
        player.habits=vec![crate::HabitState {kind:HabitId(0),level:720,last_use_day:0},crate::HabitState {kind:HabitId(2),level:15,last_use_day:0}];
        for life in [Life::Alive,Life::Dead {at:SimTime(15),event}] {
            world.players[0].life=life;
            let owned=world.observe_state(PlayerId(0));
            let borrowed=world.observe_view_minding(PlayerId(0),world.players[0].mind.status());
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
                if borrowed.me.alive&&borrowed.run_end.is_none() { borrowed.set_opportunities(world.offer_opportunities_view(&borrowed)); }
                assert_eq!(borrowed.clone().into_observation(),owned);
                // A finished world still exposes every player's subjective history,
                // but accepts no further controller decisions.
                if borrowed.run_end.is_some() { continue; }
                let actual=crate::agent::review_in_view(&mut borrowed,&world.content);
                let expected=crate::agent::review_with_transitions(&owned,&world.content);
                assert_eq!(actual,expected);
                borrowed.mind=actual.0;owned.mind=expected.0;
                assert_eq!(crate::agent::decide_with_evidence_view(&borrowed,&world.content),crate::agent::decide_with_evidence(&owned,&world.content));
                assert_eq!(crate::agent::trace_view(&borrowed,&world.content),crate::agent::trace(&owned,&world.content));
            }
        }
        let clone=world.clone();assert!(std::sync::Arc::ptr_eq(&world.content,&clone.content));assert!(std::sync::Arc::ptr_eq(&world.battle,&clone.battle));assert_eq!(clone.snapshot(),world.snapshot());
    }
}

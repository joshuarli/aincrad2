use crate::tests::{human,lab,setup};
use a2_battle::{ActorId,Battle,CompanyId,Decider,Order,Recorder,ScopedOrder,Step,TargetSpec};

#[test]
fn scoped_guild_orders_reach_only_the_captains_assigned_recipient() {
    let lab=lab();let mut fight=setup((0..6).map(|id|human(&lab,id,if id<4 {0}else{1})).collect(),2);
    for actor in &mut fight.combatants[..3] {actor.company=Some(CompanyId(4));}
    fight.combatants[3].company=Some(CompanyId(9));
    fight.combatants[1].leader=true;
    fight.combatants[1].order_scope=a2_battle::OrderScope::Recipients;
    let command=ScopedOrder {by:ActorId(1),order:Order::FocusTarget(ActorId(5)),authority:500};
    fight.combatants[0].orders=vec![command];
    fight.script=vec![a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(1),action:a2_battle::ScriptAction::Effect(ActorId(1),a2_battle::pack::Effect::Order {part:Some(a2_battle::TagId(0))})}];
    let mut battle=Battle::new(&lab.pack,&fight,Recorder::Log);let mut seen=Vec::new();
    assert_eq!(battle.state().actors[0].orders,vec![command]);
    while seen.len()<4 {
        let Step::Need(request)=battle.advance() else {panic!("all recipients decide before this fight ends");};
        if request.actor.0<4&&!seen.contains(&request.actor) {
            let expected=if request.view.now>=1 {ScopedOrder {order:Order::FocusPart(a2_battle::TagId(0)),..command}}else{command};
            assert_eq!(request.view.me.scoped_orders,if request.actor==ActorId(0) {vec![expected]}else{Vec::new()},"neither another squad nor another guild receives this command");
            seen.push(request.actor);
        }
        let intent=a2_battle::Doctrine::new(&lab.pack).choose(&request.view);battle.submit(request.actor,intent).unwrap();
    }
    while battle.state().now<1 {
        let Step::Need(request)=battle.advance() else {panic!("the captain can update a command before the fight ends");};
        let intent=a2_battle::Doctrine::new(&lab.pack).choose(&request.view);battle.submit(request.actor,intent).unwrap();
    }
    assert!(battle.state().sides[0].orders.is_empty(),"a captain's voice never creates a side-wide company command");
    assert_eq!(battle.state().actors[0].orders,vec![ScopedOrder {order:Order::FocusPart(a2_battle::TagId(0)),..command}]);
    assert!(battle.state().actors[2].orders.is_empty()&&battle.state().actors[3].orders.is_empty());
    let bytes=postcard::to_allocvec(&fight).unwrap();assert_eq!(postcard::from_bytes::<a2_battle::Setup>(&bytes).unwrap(),fight);
}

#[test]
fn scoped_guild_order_regard_scales_existing_judgment_and_zero_remains_visible() {
    let lab=lab();let mut fight=setup((0..4).map(|id|human(&lab,id,if id<2 {0}else{1})).collect(),2);fight.combatants[1].order_scope=a2_battle::OrderScope::Recipients;
    let mut battle=Battle::new(&lab.pack,&fight,Recorder::Log);let Step::Need(request)=battle.advance() else {panic!("fresh fight needs a choice");};
    let mut pack=lab.pack.clone();let doctrine=&mut pack.doctrines[request.view.me.doctrine.index()];doctrine.rules.clear();doctrine.utility=vec![(a2_battle::pack::IntentKind::Damage,1000)];
    let mut view=request.view;view.enemies.iter_mut().find(|enemy|enemy.id==ActorId(2)).unwrap().health=0;
    let choose=|authority| {
        let mut view=view.clone();view.me.scoped_orders=vec![ScopedOrder {by:ActorId(1),order:Order::FocusTarget(ActorId(3)),authority}];
        assert_eq!(view.me.scoped_orders[0].authority,authority);
        a2_battle::Doctrine::new(&pack).choose(&view).targets
    };
    assert_eq!(choose(0),TargetSpec::Actors(vec![ActorId(2)]));
    assert_eq!(choose(500),TargetSpec::Actors(vec![ActorId(2)]));
    assert_eq!(choose(1000),TargetSpec::Actors(vec![ActorId(3)]));
    let mut entered=fight;entered.combatants[0].orders=vec![ScopedOrder {by:ActorId(1),order:Order::HoldRear,authority:0}];
    let outcome=a2_battle::resolve(&lab.pack,&entered,&mut a2_battle::Doctrine::new(&lab.pack),Recorder::Log);
    let dossier=a2_battle_text::Dossier::default();
    let reading=a2_battle_text::Reading::new(a2_battle_text::Source {pack:&lab.pack,text:&lab.text,setup:&entered,dossier:&dossier,log:&outcome.log,trace:None});
    let shown=a2_battle_text::sheet::sheet(&reading,a2_battle_text::Viewpoint::Participant(ActorId(0)),&a2_battle_text::Plain);
    assert!(shown.contains("regard 0‰, no effect"));
    let private=a2_battle_text::sheet::sheet(&reading,a2_battle_text::Viewpoint::Participant(ActorId(1)),&a2_battle_text::Plain);
    assert!(!private.contains("regard 0‰, no effect"),"another recipient's private command does not leak through the sheet");
}

#[test]
fn company_membership_does_not_change_party_leadership_and_empty_scoped_roles_stay_empty() {
    let lab=lab();let mut fight=setup(vec![human(&lab,0,0),human(&lab,1,0),human(&lab,2,1)],2);
    fight.combatants[0].company=Some(CompanyId(4));fight.combatants[0].leader=true;
    fight.script=vec![a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(0),action:a2_battle::ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Order {part:Some(a2_battle::TagId(0))})}];
    let mut party=Battle::new(&lab.pack,&fight,Recorder::Log);assert!(matches!(party.advance(),Step::Need(_)));
    assert_eq!(party.state().sides[0].orders,vec![Order::FocusPart(a2_battle::TagId(0))],"a guild member leading an ordinary party retains their party command");
    fight.combatants[0].order_scope=a2_battle::OrderScope::Recipients;
    let mut scoped=Battle::new(&lab.pack,&fight,Recorder::Log);assert!(matches!(scoped.advance(),Step::Need(_)));
    assert!(scoped.state().sides[0].orders.is_empty(),"a declared commander with no assigned recipients has no side-wide fallback");
    assert!(scoped.state().actors.iter().all(|actor|actor.orders.is_empty()));
}

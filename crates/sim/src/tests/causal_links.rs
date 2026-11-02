//! A lie, the plan that rested on it, the act that used it and the harm that followed are one
//! chain of recorded causes, and nothing that merely happened beside them is part of it.
use super::*;
use crate::{Belief,FactKey,Source};

const LIAR:PlayerId=PlayerId(1);
const HEARER:PlayerId=PlayerId(0);
const BYSTANDER:PlayerId=PlayerId(2);
const DANGER:FactKindId=FactKindId(2);

fn kind_name(world:&World,event:EventId)->&str {world.content.chronicle_kinds[world.chronicle[event.index()].kind.index()].name.as_str()}
fn events<'w>(world:&'w World,name:&str)->Vec<&'w crate::ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).collect()}

/// One town and one field. The field is worse than the liar says; the hearer's only plan is to
/// go and train where they believe it is mild.
fn content(followed:bool)->Content {
    let mut c=false_route_plan_fixture();c.facts[usize::from(DANGER.0)].track=followed;
    c.edges=fixture().edges;c.tuning.hop_decay=1000;c.population.count=3;c.names.push("Three".into());
    let curve=CurveId(u16::try_from(c.curves.len()).unwrap());c.curves.push(CurveDef {id:curve,name:"mild ground".into(),curve:a2_base::Curve::new(&[(-1000,1000),(1000,1000)]).unwrap()});
    c.considerations=vec![ConsiderationDef {says:String::new(),id:ConsiderationId(0),name:"Believed danger".into(),input:"believed-zone-danger".into(),argument:None,curve,weight:1000}];
    c.methods[0].considerations=vec![WeightedConsideration {consideration:ConsiderationId(0),gate:false}];
    // Standing in the field shows the hearer what it is, and that they were told otherwise.
    c.rel_rules.push(RelRuleDef {id:RelRuleId(1),name:"misinformed-me".into(),trust:-100,affinity:0,respect:0,familiarity:0,memory:false});
    for name in ["lie","fact-learned"] {c.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap()),name:name.into(),significance:10,magnitude_curve:None,schema:shipped_schema(name),consequences:shipped_consequences(name)});}
    c
}

fn danger()->FactRef {FactRef {kind:DANGER,a:1,b:0}}

/// The liar has seen the field and says it is milder than it is; a bystander greets the hearer in
/// the same minute and place; the hearer then decides for themself. `followed` is whether the
/// chronicle records the learning of a field's danger, which the shipped pack does not.
fn lied_to(followed:bool)->World {let mut world=told(followed);world.run_until(SimTime(0));world}
/// The same world before the hearer has decided anything.
fn told(followed:bool)->World {
    let c=content(followed);let mut world=World::new(&c,&a2_battle::BattlePack::default(),3);
    {let content=std::sync::Arc::make_mut(&mut world.content);
        content.monsters.push(MonsterDef {id:MonsterId(0),name:"Dire Wolf".into(),level:3,col_min:0,col_max:0,drops:vec![]});
        content.encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"field".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]});
        content.locations[1].encounter_table=Some(EncounterTableId(0));}
    assert_eq!(world.truth(&FactKey::from(&danger())),Some(3));
    world.learn(LIAR,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey::from(&danger()),value:3,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});
    let lie=Turn {acts:vec![Act::Tell {to:HEARER,facts:vec![Assertion {cite_source:true,fact:danger(),value:Some(1)}],incidents:Vec::new(),via:None}],action:Action::Wait {minutes:240}};
    let report=world.apply(LIAR,lie);assert_eq!((report.action_failure,report.act_failures),(None,Vec::new()));
    let greeting=Turn {acts:vec![Act::Tell {to:HEARER,facts:Vec::new(),incidents:Vec::new(),via:None}],action:Action::Wait {minutes:240}};
    let report=world.apply(BYSTANDER,greeting);assert_eq!((report.action_failure,report.act_failures),(None,Vec::new()));
    world
}

fn causes(event:&crate::ChronicleEvent)->Vec<EventId> {event.reasons.iter().filter_map(|reason|match reason.reference {ReasonRef::Event(cause)=>Some(cause),_=>None}).collect()}

#[test]
fn a_plan_names_where_its_assumptions_were_learned() {
    let mut world=lied_to(false);
    let talk=events(&world,"conversation")[0].id;assert_eq!(world.chronicle[talk.index()].actors,vec![LIAR,HEARER]);
    assert_eq!(world.players[HEARER.index()].beliefs.iter().find(|belief|belief.key==FactKey::from(&danger())).map(|belief|(belief.value,belief.learned_event)),Some((1,Some(talk))),"the lie is held as it was heard, learned at the talk");
    let (goal,plan)=(events(&world,"goal-adopted")[0].id,events(&world,"intention-change")[0].id);
    let held=world.players[HEARER.index()].mind.intention.as_ref().unwrap();
    assert_eq!(held.assumptions.iter().map(|assumption|assumption.fact.clone()).collect::<Vec<_>>(),vec![danger()]);
    assert!(world.chronicle[plan.index()].reasons.iter().any(|reason|reason.reference==ReasonRef::Belief(danger())),"the plan records the belief its method assumes");
    assert_eq!(causes(&world.chronicle[plan.index()]),vec![goal,talk],"the adoption names its goal and where its assumption was learned");
    assert!(held.reasons.iter().all(|reason|!matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))),"the plan's own reasons hold no cause, or every step would repeat it");
    // The step the plan takes cites the adoption, and reaches the talk only through it.
    world.run_until(SimTime(20));
    let steps:Vec<_>=world.chronicle.iter().filter(|event|event.id>plan&&causes(event).contains(&plan)).collect();
    assert!(!steps.is_empty(),"the journey cites the plan");
    assert!(steps.iter().all(|step|!causes(step).contains(&talk)));
}

/// Every recorded cause in the world, in chronicle order: the kind of the effect, the kind of what it cites, and
/// the role the two kinds give the edge. Nothing here is cited through a promise.
fn edges(world:&World)->Vec<(&str,&str,&str)> {
    world.chronicle.iter().flat_map(|event|causes(event).into_iter().map(move|cause|(kind_name(world,event.id),kind_name(world,cause),world.content.cause_role(event.kind,world.chronicle[cause.index()].kind,false).name()))).collect()
}

#[test]
fn a_lie_told_heard_assumed_used_and_paid_for_is_one_chain_and_nothing_beside_it_is_in_it() {
    let mut world=lied_to(false);
    // The journey costs the hearer blood.
    world.record_combat_belief_harm(HEARER,5,false,None);
    assert_eq!(world.chronicle.iter().map(|event|kind_name(&world,event.id)).collect::<Vec<_>>(),
        vec!["lie","conversation","conversation","career-change","goal-adopted","intention-change","wrong-belief-use","misinformation-harm"]);
    assert_eq!(edges(&world),vec![
        ("conversation","lie","recorded"),
        ("goal-adopted","career-change","recorded"),
        ("intention-change","goal-adopted","recorded"),("intention-change","conversation","recorded"),
        ("wrong-belief-use","conversation","recorded"),
        ("misinformation-harm","wrong-belief-use","recorded"),
    ]);
    // The lie's talk, not the bystander's, is what the plan and the use cite.
    let (lie,talk,greeting)=(EventId(0),EventId(1),EventId(2));
    assert_eq!((world.chronicle[talk.index()].actors.clone(),causes(&world.chronicle[talk.index()])),(vec![LIAR,HEARER],vec![lie]));
    for effect in ["intention-change","wrong-belief-use"] {assert!(causes(events(&world,effect)[0]).contains(&talk));}
    // The greeting was given to the same person in the same place and minute, and is no part of any of it.
    let (beside,told)=(&world.chronicle[greeting.index()],&world.chronicle[talk.index()]);
    assert_eq!((beside.time,beside.location,beside.actors.clone()),(told.time,told.location,vec![BYSTANDER,HEARER]));
    assert!(beside.reasons.is_empty());
    assert!(world.chronicle.iter().all(|event|!causes(event).contains(&greeting)),"nothing cites what merely happened beside it");
    // The hearer's own records cite the talk they know of and never the lie only its teller knows.
    assert!(world.chronicle.iter().filter(|event|event.actors.first()==Some(&HEARER)).all(|event|!causes(event).contains(&lie)));
    assert!(world.journal(HEARER).iter().all(|entry|!entry.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(lie))));
    // The journey itself follows from the plan.
    world.run_until(SimTime(20));
    let plan=events(&world,"intention-change")[0].id;
    let journey=world.chronicle.iter().find(|event|event.time==SimTime(20)&&event.actors==vec![HEARER]&&causes(event)==vec![plan]).expect("the journey cites the plan and nothing else");
    assert_eq!(world.content.cause_role(journey.kind,world.chronicle[plan.index()].kind,false),a2_content::runtime::CauseRole::Plan,"a step is its decider's plan carried out");
    world.validate_invariants().unwrap();
}

#[test]
fn where_the_chronicle_follows_the_learning_the_chain_runs_through_it() {
    let mut world=lied_to(true);
    world.record_combat_belief_harm(HEARER,5,false,None);
    assert_eq!(edges(&world),vec![
        ("conversation","lie","recorded"),
        ("fact-learned","conversation","recorded"),
        ("goal-adopted","career-change","recorded"),
        ("intention-change","goal-adopted","recorded"),("intention-change","fact-learned","learned"),
        ("wrong-belief-use","fact-learned","learned"),
        ("misinformation-harm","wrong-belief-use","recorded"),
    ]);
    // What each saw for themself is learned of no event; only the hearer's learning of the lie has a cause.
    let told:Vec<_>=events(&world,"fact-learned").into_iter().filter(|event|!causes(event).is_empty()).map(|event|(event.actors.clone(),event.fact,event.value)).collect();
    assert_eq!(told,vec![(vec![HEARER],Some(FactKey::from(&danger())),1)]);
}

/// What an episode is recorded as having wrongly rested on: the fact, what was believed and what was so, and the kinds its record cites.
fn wrongly_used(world:&World,who:PlayerId)->Vec<(Option<FactKey>,Option<i32>,i32,Vec<&str>)> {
    let attribution=&world.players[who.index()].activity.as_ref().expect("an episode is under way").attribution;
    assert!(attribution.known,"the episode's beliefs were read");
    attribution.wrong_belief_causes.iter().map(|id|{let event=&world.chronicle[id.index()];(event.fact,event.second,event.value,causes(event).into_iter().map(|cause|kind_name(world,cause)).collect())}).collect()
}

#[test]
fn a_turn_given_from_outside_rests_on_the_same_beliefs_as_the_one_a_person_chose() {
    let chosen=lied_to(false);
    let turn=Turn {acts:Vec::new(),action:chosen.players[HEARER.index()].activity.as_ref().unwrap().action.clone()};
    assert_eq!(turn.action,Action::Travel {to:LocationId(1)});
    // The same person with the same plan in mind, whose turn now comes from a controller outside the world.
    let mut given=told(false);given.setup_external(HEARER,0).unwrap();
    assert_eq!(given.advance_until_external(),Some(HEARER));
    given.players[HEARER.index()].mind=crate::mind::Mind::from(chosen.players[HEARER.index()].mind.status());
    let view=given.observe_view_minding(HEARER,given.players[HEARER.index()].mind.status());
    assert_eq!(crate::agent::belief_uses_view(&view,&given.content,&turn),vec![crate::agent::DecisionBeliefUse {decision_maker:HEARER,fact:danger(),value:1}]);
    drop(view);
    assert_eq!(given.submit_external(HEARER,turn).action_failure,None);
    assert_eq!(wrongly_used(&given,HEARER),vec![(Some(FactKey::from(&danger())),Some(1),3,vec!["conversation"])]);
    assert_eq!(wrongly_used(&given,HEARER),wrongly_used(&chosen,HEARER));
    // Hurt on the way, both are paid for the same.
    for mut world in [given,chosen] {
        world.record_combat_belief_harm(HEARER,5,false,None);
        assert_eq!(world.misinformation_metrics,crate::shared::Shared::from(crate::MisinformationMetrics {injured_episodes:1,attributed_harms:1,unknown_episodes:0}));
    }
}

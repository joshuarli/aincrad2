//! A lie, the plan that rested on it, the act that used it and the harm that followed are one
//! chain of recorded causes, and nothing that merely happened beside them is part of it.
use super::*;
use crate::{Belief,FactKey,Source};

const LIAR:PlayerId=PlayerId(1);
const HEARER:PlayerId=PlayerId(0);
const BYSTANDER:PlayerId=PlayerId(2);
const DANGER:FactKindId=FactKindId(2);

fn events<'w>(world:&'w World,name:&str)->Vec<&'w crate::ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).collect()}

/// One town and one field. The field is worse than the liar says; the hearer's only plan is to
/// go and train where they believe it is mild.
fn content()->Content {
    let mut c=false_route_plan_fixture();
    c.edges=fixture().edges;c.tuning.hop_decay=1000;c.population.count=3;c.names.push("Three".into());
    let curve=CurveId(u16::try_from(c.curves.len()).unwrap());c.curves.push(CurveDef {id:curve,name:"mild ground".into(),curve:a2_base::Curve::new(&[(-1000,1000),(1000,1000)]).unwrap()});
    c.considerations=vec![ConsiderationDef {says:String::new(),id:ConsiderationId(0),name:"Believed danger".into(),input:"believed-zone-danger".into(),argument:None,curve,weight:1000}];
    c.methods[0].considerations=vec![WeightedConsideration {consideration:ConsiderationId(0),gate:false}];
    // Standing in the field shows the hearer what it is, and that they were told otherwise.
    c.rel_rules.push(RelRuleDef {id:RelRuleId(1),name:"misinformed-me".into(),trust:-100,affinity:0,respect:0,familiarity:0,memory:false});
    c.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(c.chronicle_kinds.len()).unwrap()),name:"lie".into(),significance:10,magnitude_curve:None,schema:shipped_schema("lie"),consequences:shipped_consequences("lie")});
    c
}

fn danger()->FactRef {FactRef {kind:DANGER,a:1,b:0}}

/// The liar has seen the field and says it is milder than it is; a bystander greets the hearer in
/// the same minute and place; the hearer then decides for themself.
fn lied_to()->World {
    let c=content();let mut world=World::new(&c,&a2_battle::BattlePack::default(),3);
    {let content=std::sync::Arc::make_mut(&mut world.content);
        content.monsters.push(MonsterDef {id:MonsterId(0),name:"Dire Wolf".into(),level:3,col_min:0,col_max:0,drops:vec![]});
        content.encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"field".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]});
        content.locations[1].encounter_table=Some(EncounterTableId(0));}
    assert_eq!(world.truth(&FactKey::from(&danger())),Some(3));
    world.learn(LIAR,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey::from(&danger()),value:3,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});
    let lie=Turn {acts:vec![Act::Tell {to:HEARER,facts:vec![Assertion {cite_source:true,fact:danger(),value:Some(1)}],via:None}],action:Action::Wait {minutes:240}};
    let report=world.apply(LIAR,lie);assert_eq!((report.action_failure,report.act_failures),(None,Vec::new()));
    let greeting=Turn {acts:vec![Act::Tell {to:HEARER,facts:Vec::new(),via:None}],action:Action::Wait {minutes:240}};
    let report=world.apply(BYSTANDER,greeting);assert_eq!((report.action_failure,report.act_failures),(None,Vec::new()));
    world.run_until(SimTime(0));
    world
}

fn causes(event:&crate::ChronicleEvent)->Vec<EventId> {event.reasons.iter().filter_map(|reason|match reason.reference {ReasonRef::Event(cause)=>Some(cause),_=>None}).collect()}

#[test]
fn a_plan_names_where_its_assumptions_were_learned() {
    let mut world=lied_to();
    let talk=events(&world,"conversation")[0].id;assert_eq!(world.chronicle[talk.index()].actors,vec![LIAR,HEARER]);
    assert_eq!(world.players[HEARER.index()].beliefs.iter().find(|belief|belief.key==FactKey::from(&danger())).map(|belief|(belief.value,belief.learned_event)),Some((1,Some(talk))),"the lie is held as it was heard, learned at the talk");
    let (goal,plan)=(events(&world,"goal-adopted")[0].id,events(&world,"intention-change")[0].id);
    let held=world.players[HEARER.index()].mind.intention.as_ref().unwrap();
    assert_eq!(held.assumptions.iter().map(|assumption|assumption.fact.clone()).collect::<Vec<_>>(),vec![danger()]);
    assert_eq!(causes(&world.chronicle[plan.index()]),vec![goal,talk],"the adoption names its goal and where its assumption was learned");
    assert!(held.reasons.iter().all(|reason|!matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))),"the plan's own reasons hold no cause, or every step would repeat it");
    // The step the plan takes cites the adoption, and reaches the talk only through it.
    world.run_until(SimTime(20));
    let steps:Vec<_>=world.chronicle.iter().filter(|event|event.id>plan&&causes(event).contains(&plan)).collect();
    assert!(!steps.is_empty(),"the journey cites the plan");
    assert!(steps.iter().all(|step|!causes(step).contains(&talk)));
}

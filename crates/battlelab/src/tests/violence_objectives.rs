use super::{lab,human,setup};

#[test]
fn first_blood_is_an_engine_stop_before_any_further_controller_choice() {
    let lab=lab();let mut entered=setup(vec![human(&lab,0,0),human(&lab,1,1)],9);
    for side in &mut entered.sides {side.objective=a2_battle::Objective::FirstBlood;}
    entered.script.push(a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(0),action:a2_battle::ScriptAction::Effect(a2_battle::ActorId(1),a2_battle::pack::Effect::Gauge {gauge:lab.pack.core.vitality,amount:a2_battle::expr::Quantity::Const(-1),share:false,who:a2_battle::pack::Who::Target})});
    let mut engine=a2_battle::Battle::new(&lab.pack,&entered,a2_battle::Recorder::Log);
    let a2_battle::Step::Done(outcome)=engine.advance() else {panic!("first blood must end before a controller can continue")};
    assert_eq!(outcome.carryover[1].vitality,outcome.carryover[1].vitality_start-1);
    assert!(outcome.results.contains(&(a2_battle::SideId(0),a2_battle::SideResult::Won)));
}

#[test]
fn half_is_an_engine_stop_at_the_agreed_boundary() {
    let lab=lab();let mut entered=setup(vec![human(&lab,0,0),human(&lab,1,1)],9);
    for side in &mut entered.sides {side.objective=a2_battle::Objective::Half;}
    entered.script.push(a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(0),action:a2_battle::ScriptAction::Effect(a2_battle::ActorId(1),a2_battle::pack::Effect::Gauge {gauge:lab.pack.core.vitality,amount:a2_battle::expr::Quantity::Const(-500),share:true,who:a2_battle::pack::Who::Target})});
    let mut engine=a2_battle::Battle::new(&lab.pack,&entered,a2_battle::Recorder::Off);
    let a2_battle::Step::Done(outcome)=engine.advance() else {panic!("half vitality must end before a controller can continue")};
    assert!(i64::from(outcome.carryover[1].vitality)*2<=i64::from(outcome.carryover[1].vitality_max));
    assert!(outcome.carryover[1].alive);
}

#[test]
fn an_accidentally_mortal_blow_is_not_cut_short_by_first_blood() {
    let lab=lab();let mut entered=setup(vec![human(&lab,0,0),human(&lab,1,1)],9);
    for side in &mut entered.sides {side.objective=a2_battle::Objective::FirstBlood;}
    let effect=|gauge,amount,share|a2_battle::pack::Effect::Gauge {gauge,amount:a2_battle::expr::Quantity::Const(amount),share,who:a2_battle::pack::Who::Target};
    entered.script.push(a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(0),action:a2_battle::ScriptAction::Effect(a2_battle::ActorId(1),a2_battle::pack::Effect::Repeat {times:1,effects:vec![effect(lab.pack.core.vitality,-1,false),effect(lab.pack.core.blood.expect("people have blood"),-1000,true)]})});
    let mut engine=a2_battle::Battle::new(&lab.pack,&entered,a2_battle::Recorder::Off);
    let a2_battle::Step::Done(outcome)=engine.advance() else {panic!("the full mortal blow must end the duel")};
    assert!(!outcome.carryover[1].alive);
}


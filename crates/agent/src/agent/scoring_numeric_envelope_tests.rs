use super::*;
use crate::agent::fixtures::{pack,view,subjective};

fn score(shaped:i32,weight:u16,base:i32)->i32 {
    let mut content=pack();
    content.curves[0].curve=a2_base::Curve::new(&[(i32::MIN,shaped),(i32::MAX,shaped)]).unwrap();
    content.considerations[0].curve=CurveId(0);content.considerations[0].weight=weight;
    let actor=view();let observed=subjective(&actor,&mut content);
    let deliberation=Deliberation::new(&observed,&content);
    evaluate_scores(&deliberation,&content,&[WeightedConsideration {consideration:ConsiderationId(0),gate:false}],base,|_,_|{}).0
}
fn panic_text(run:impl FnOnce())->String {
    let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).expect_err("utility boundary must fail");
    panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|message|(*message).to_owned())).expect("panic has a diagnostic")
}

#[test]
fn numeric_envelope_utility_contribution_preserves_full_signed_domain() {
    assert_eq!(score(i32::MAX,1000,0),i32::MAX);
    assert_eq!(score(i32::MIN,1000,0),i32::MIN);
    assert!(panic_text(||{score(i32::MAX,1001,0);}).starts_with("utility contribution fits"));
    assert!(panic_text(||{score(i32::MIN,1001,0);}).starts_with("utility contribution fits"));
}

#[test]
fn numeric_envelope_utility_sum_checks_before_any_choice_comparison() {
    assert_eq!(score(1,1000,i32::MAX-1),i32::MAX);
    assert_eq!(score(-1,1000,i32::MIN+1),i32::MIN);
    assert_eq!(panic_text(||{score(1,1000,i32::MAX);}),"utility sum overflow");
    assert_eq!(panic_text(||{score(-1,1000,i32::MIN);}),"utility sum overflow");
}

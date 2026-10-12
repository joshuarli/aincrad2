use super::*;
use crate::driver::{init_record, step_record, validate_record};
use crate::profiles::Profile;
use crate::wire::{encode_json, parse_record_with, V2_LIMITS};

fn parse(text: &str) -> Json {
    parse_record_with(text, V2_LIMITS).expect("test JSON parses")
}

fn small_world() -> World {
    let params = parse(
        r#"{"bands":[{"leader":0,"members":[0,1],"purse":"5"}],"players":[{"wallet":"10"},{"wallet":"0"},{"wallet":"20"}],"schema":"world.params/1"}"#,
    );
    DRIVER.init(&params).expect("the small world builds")
}

#[test]
fn probe_small_world() {
    let w = small_world();
    println!("validity: {:?}", DRIVER.validity(&w));
    println!("state: {}", encode_json(&project(&w)));
    let mut w = w;
    for text in [
        r#"{"turn":{"acts":[{"give-purse":{"amount":"3"}}],"actor":0,"wait":10}}"#,
        r#"{"turn":{"acts":[{"pay-from-purse":{"amount":"4","to":2}}],"actor":0,"wait":10}}"#,
        r#"{"turn":{"acts":[{"group-stow":{"items":[1]}}],"actor":1,"wait":10}}"#,
    ] {
        let rec = step_record(&DRIVER, "probe", Profile::ReferenceV1, &mut w, &parse(text), &[]).expect("steps");
        println!("input: {text}");
        println!("result: {:?}", rec.result);
        println!("events: {}", encode_json(&Json::Arr(rec.events.clone())));
        println!("validity: {:?}", DRIVER.validity(&w));
    }
    println!("final: {}", encode_json(&project(&w)));
    let _ = (init_record::<WorldDomain>, validate_record::<WorldDomain>);
}

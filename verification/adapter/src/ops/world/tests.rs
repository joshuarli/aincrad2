use super::*;
use crate::driver::step_record;
use crate::profiles::Profile;
use crate::wire::{ResultClass, parse_record_with, V2_LIMITS};

fn parse(text: &str) -> Json {
    parse_record_with(text, V2_LIMITS).expect("test JSON parses")
}

/// The recipe of a small world: three people, wallets 10/0/20, and a band of the first two.
fn recipe() -> Json {
    let base = fresh(3);
    let kit: Vec<Json> = base
        .items
        .iter()
        .map(|item| {
            let a2_sim::ItemOwner::Player(owner) = item.owner else { unreachable!() };
            obj(vec![("class", s(class_of(&base, item.kind))), ("kind", n(item.kind.0)), ("owner", n(owner.0))])
        })
        .collect();
    let players: Vec<Json> = ["10", "0", "20"]
        .iter()
        .enumerate()
        .map(|(i, w)| obj(vec![("wallet", s(w)), ("weapon", opt(base.players[i].weapon.map(|x| n(x.0))))]))
        .collect();
    obj(vec![
        (
            "bands",
            Json::Arr(vec![obj(vec![
                ("leader", n(0)),
                ("members", Json::Arr(vec![n(0), n(1)])),
                ("purse", s(5)),
            ])]),
        ),
        ("items", Json::Arr(kit)),
        ("players", Json::Arr(players)),
        ("rules", rules_json(&base)),
        ("schema", s(PARAMS_SCHEMA)),
    ])
}

fn small_world() -> World {
    DRIVER.init(&recipe()).expect("the small world builds")
}

#[test]
fn a_small_world_is_valid_and_projects_every_declared_key() {
    let w = small_world();
    assert_eq!(DRIVER.validity(&w), Ok(()));
    assert_eq!(crate::driver::coverage_gaps(&DRIVER, &w), Vec::new());
}

#[test]
fn a_recipe_that_disagrees_with_the_pack_is_unsupported() {
    let Json::Obj(mut ms) = recipe() else { unreachable!() };
    for (k, v) in ms.iter_mut() {
        if k == "players" {
            if let Json::Arr(rows) = v {
                rows.push(obj(vec![("wallet", s(0)), ("weapon", Json::Null)]));
            }
        }
    }
    assert!(matches!(DRIVER.init(&Json::Obj(ms)), Err(StartError::Unsupported(_))));
}

#[test]
fn a_turn_is_applied_through_the_public_surface() {
    let mut w = small_world();
    let input = parse(r#"{"turn":{"actor":0,"acts":[{"give-purse":{"amount":"3"}}],"wait":10}}"#);
    let rec = step_record(&DRIVER, "t", Profile::ReferenceV1, &mut w, &input, &[]).expect("steps");
    assert_eq!(rec.result, ResultClass::Applied(Json::Obj(Vec::new())));
    assert_eq!(w.players[0].wallet, 7);
    assert_eq!(w.groups[0].purse, 8);
    assert_eq!(DRIVER.validity(&w), Ok(()));
}

fn base_projection() -> Json {
    project(&small_world())
}

fn with(projection: &Json, edit: impl Fn(&mut Vec<(String, Json)>)) -> Json {
    let Json::Obj(mut ms) = projection.clone() else { unreachable!() };
    edit(&mut ms);
    Json::Obj(ms)
}

/// Debt W-D1 (safety candidate): a band store lot request that names an item the world
/// does not hold must be refused as `missing-items`; the engine indexes its item table
/// with the unchecked identity and panics instead (`guild_works.rs`, `guild_store_used`).
#[test]
#[ignore = "debt W-D1: GroupStow of an unknown item panics (index out of bounds)"]
fn group_stow_of_an_unknown_item_is_refused() {
    let mut w = small_world();
    let input = parse(r#"{"turn":{"actor":0,"acts":[{"group-stow":{"items":[99]}}],"wait":5}}"#);
    let rec = step_record(&DRIVER, "w-d1", Profile::ReferenceV1, &mut w, &input, &[]).expect("steps");
    assert!(
        !matches!(rec.result, ResultClass::IntegrityFailure(_)),
        "the step panicked: {:?}",
        rec.result
    );
}

/// Debt W-D2 (behavior): the validator does not check that a dissolved band holds
/// nothing, which the model states because dissolution pays out the purse and leaves the
/// store at the band's address. The state is unreachable through the acts.
#[test]
#[ignore = "debt W-D2: validate_invariants accepts a dissolved band that still holds a purse"]
fn a_dissolved_band_that_holds_money_is_invalid() {
    let base = base_projection();
    let edited = with(&base, |ms| {
        for (k, v) in ms.iter_mut() {
            if k == "bands" {
                *v = Json::Arr(vec![obj(vec![
                    ("address", n(0)),
                    ("dissolved", Json::Bool(true)),
                    ("id", n(0)),
                    ("leader", Json::Null),
                    ("members", Json::Arr(Vec::new())),
                    ("purse", s(5)),
                    ("store", Json::Arr(Vec::new())),
                    ("store_other", n(0)),
                ])]);
            }
            if k == "players" {
                if let Json::Arr(rows) = v {
                    for row in rows.iter_mut() {
                        if let Json::Obj(fields) = row {
                            for (key, value) in fields.iter_mut() {
                                if key == "member" {
                                    *value = Json::Null;
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    // Membership commitments are all settled so only the band's holdings are wrong.
    let edited = with(&edited, |ms| {
        for (k, v) in ms.iter_mut() {
            if k == "commitments" {
                *v = Json::Arr(Vec::new());
            }
        }
    });
    let w = DRIVER.load(&edited).expect("the state builds");
    assert!(DRIVER.validity(&w).is_err(), "production accepted a dissolved band holding money");
}

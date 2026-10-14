//! Requires independently retained fixtures and the actual selected adapter/oracle.
//! This developmental execution check never qualifies nomination or runtime admission.

use std::path::Path;
use std::process::Command;
use serde_json::Value;

#[test]
#[ignore = "requires A2_RELEASE_INIT_REQUEST selecting reviewed retained fixtures and actual peers"]
fn matrix_release_init_actual_peers_ignore_inherited_root_and_retain_full_init_replies() {
    let request_path = std::env::var_os("A2_RELEASE_INIT_REQUEST").expect("select a reviewed strict release-init request");
    let request: Value = serde_json::from_slice(&std::fs::read(&request_path).unwrap()).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let definition: Value = serde_json::from_slice(&std::fs::read(request["pair_definition"].as_str().unwrap()).unwrap()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_a2-verification"))
        .arg("matrix-release-init").arg("--root").arg(&root).arg("--file").arg(&request_path)
        .env("A2_EVIDENCE_ROOT",root.join(".work/nonexistent-inherited-release-root"))
        .env("A2_CARDINAL","/nonexistent-compiler").output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8(output.stderr).unwrap());
    let binding: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(binding["qualification"],"developmental-unqualified");
    let bytes = std::fs::read(root.join(".work/evidence").join(binding["actual"]["path"].as_str().unwrap())).unwrap();
    assert_eq!(blake3::hash(&bytes).to_hex().as_str(),binding["actual"]["blake3"].as_str().unwrap());
    let report: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(report.len(),3);
    assert_eq!(report[0]["schema"],"a2-matrix-pair/5");
    assert_eq!(report[0]["producer"],"captured-release-init");
    assert_eq!(report[0]["release_usage"],"inspected-init-fixtures");
    assert_eq!(report[0]["sources"]["evidence_root"],request["evidence_root"]);
    assert_eq!(report[0]["subject"]["kind"],"adapter-linked");
    for (index,role,expected_key) in [(1,"unsafe-case","case_expected"),(2,"valid-control","control_expected")] {
        let member = &report[index];
        assert_eq!(member["role"],role);
        assert_eq!(member["mutated_observed"],member["baseline_observed"]);
        let mut replies = Vec::new();
        for (key,side,implementation) in [("baseline_observed","native","rust-adapter"),("baseline_expected","oracle","lean-oracle")] {
            let observation = &member[key];
            assert_eq!(observation["mode"],"init");
            assert_eq!(observation["status"],"completed");
            assert_eq!(observation["peer_completion"],"successful-exit");
            assert_eq!(observation["expected"],definition[expected_key][side]);
            let sent: Value = serde_json::from_str(observation["request"].as_str().unwrap()).unwrap();
            let mut reply: Value = serde_json::from_str(observation["reply"].as_str().unwrap()).unwrap();
            assert_eq!(sent["kind"],"init");
            assert_eq!(sent["domain"],"release");
            assert_eq!(sent["id"],member["case"]);
            assert_eq!(reply["kind"],"init");
            assert_eq!(reply["id"],sent["id"]);
            assert_eq!(reply["impl"],implementation);
            assert_eq!(reply["input"],sent["params"]);
            assert!(reply["pre"].is_null());
            assert_eq!(reply["events"],serde_json::json!([]));
            assert_eq!(reply["random"],serde_json::json!([]));
            if role == "unsafe-case" {
                assert_eq!(reply["result"]["refused"]["class"],definition[expected_key][side]["class"]);
                assert!(reply["post"].is_null());
            } else {
                assert_eq!(reply["result"],serde_json::json!({"applied":{}}));
                assert_eq!(reply["post"]["manifest"]["release_id"],report[0]["release_id"]);
                assert_eq!(reply["post"]["manifest"]["digest"],report[0]["release_manifest_digest"]);
            }
            reply.as_object_mut().unwrap().remove("impl");
            replies.push(reply);
        }
        assert_eq!(replies[0],replies[1],"actual full native/oracle Init records must agree");
    }
}

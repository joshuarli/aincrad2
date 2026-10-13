mod status {
    use serde::Deserialize;

    #[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "kebab-case")]
    pub enum Status {
        Pass,
        Fail,
        NotRun,
        Inconclusive,
        Unsupported,
        NotApplicable,
    }

    impl Status {
        pub const fn id(self) -> &'static str {
            match self {
                Self::Pass => "pass",
                Self::Fail => "fail",
                Self::NotRun => "not-run",
                Self::Inconclusive => "inconclusive",
                Self::Unsupported => "unsupported",
                Self::NotApplicable => "not-applicable",
            }
        }
    }
}

mod mutation {
    pub fn registered_detector(_text: &str) -> Result<String, String> {
        Err("test has no registered mutation parser".into())
    }
}

#[path = "../src/matrix.rs"]
mod matrix;

#[test]
fn matrix_rows_do_not_pass_without_a_complete_controlled_run() {
    use std::path::Path;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    let report = matrix::check(&root).expect("matrix inventory and evidence schema");
    assert_eq!(report.rows.len(), 50);
    assert!(report.rows.iter().all(|row| row.status != status::Status::Pass));
    assert!(report.rows.iter().all(|row| !row.contracts.is_empty()));

    for number in 1..=50 {
        assert_eq!(report.rows[number - 1].id, format!("A{number:02}"));
    }

    let evidence_exists = root
        .parent()
        .and_then(Path::parent)
        .expect("workspace evidence root")
        .join("evidence/durability-984f2d77/results.json")
        .is_file();
    for id in ["A42", "A44"] {
        let row = report.rows.iter().find(|row| row.id == id).expect("R8 row");
        if evidence_exists {
            assert_eq!(row.status, status::Status::NotRun);
            assert!(row.details.iter().any(|detail| detail.contains(&format!("observed {id}: pass in sealed"))));
        } else {
            assert_eq!(row.status, status::Status::Unsupported);
        }
    }
}

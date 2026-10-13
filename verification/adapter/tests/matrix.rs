#[path = "../src/status.rs"]
mod status;

// Captured boundary reports use the production wire parser and nominal case reader;
// no test-owned execution token or stand-in semantic driver is admitted here.
#[path = "../src/profiles.rs"]
mod profiles;
#[path = "../src/wire.rs"]
mod wire;
#[path = "../src/wire2.rs"]
mod wire2;
#[path = "../src/driver.rs"]
mod driver;
#[path = "../src/trace.rs"]
mod trace;
#[path = "../src/ops/mod.rs"]
mod ops;
#[path = "../src/serve.rs"]
mod serve;
#[path = "../src/oracle.rs"]
mod oracle;
#[path = "../src/registers.rs"]
mod registers;

mod mutation {
    /// The standalone matrix target avoids compiling the full mutation harness; this
    /// reader accepts only the semantic registration shape used by its source-mutation control.
    pub fn registered_detector(text: &str) -> Result<String, String> {
        let mut class = None;
        let mut paths = Vec::new();
        let mut detector = None;
        let mut cases = Vec::new();
        for line in text.lines().filter(|line| !line.trim().is_empty() && !line.starts_with('#')) {
            let mut fields = line.split_whitespace();
            match fields.next() {
                Some("class") => class = fields.next(),
                Some("paths") => paths.extend(fields),
                Some("detector") => detector = fields.next().map(str::to_owned),
                Some("cases") => cases.extend(fields),
                _ => {}
            }
        }
        if class != Some("semantic") || paths.is_empty() || cases.is_empty() {
            return Err("mutation expectation is not a complete semantic registration".into());
        }
        detector.filter(|name| !name.is_empty()).ok_or_else(|| "mutation expectation has no detector".into())
    }
}

// `evidence.rs` only needs this report type to define retained evidence records. The
// standalone matrix target exercises its real digest helper without importing the CLI's
// comparison process modules.
mod compare {
    #[derive(serde::Serialize)]
    pub struct CaseReport;
}

#[path = "../src/evidence.rs"]
mod evidence;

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

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::num::{NonZeroU16, NonZeroU32, NonZeroU64};
use std::path::Path;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tier {
    Edit,
    Change,
    Scenario,
    Manual,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum ResourceClass {
    Small,
    Medium,
    Large,
    Exclusive,
    Manual,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub gates: Vec<Gate>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub id: String,
    pub components: Vec<String>,
    pub owner: String,
    pub paths: Vec<String>,
    pub tier: Tier,
    pub impact: String,
    pub resource_class: ResourceClass,
    pub change_requires: Vec<String>,
    pub runner: Runner,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Runner {
    RustTests { cases: Vec<RustCase> },
    Xtask { commands: Vec<XtaskCommand>, timeout_seconds: u64 },
    PythonTests { suite: PythonSuite, timeout_seconds: u64 },
    WorldlabBench {
        content: BenchContent,
        players: NonZeroU16,
        day_cap: NonZeroU32,
        prepare_timeout_seconds: NonZeroU64,
        execute_timeout_seconds: NonZeroU64,
    },
    DocumentDiff,
    CargoMetadata,
    Manual { target: ManualTarget, command: String },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum PythonSuite {
    Acceptance,
    Bench,
}

impl PythonSuite {
    pub fn module(self) -> &'static str {
        match self {
            Self::Acceptance => "test_acceptance",
            Self::Bench => "test_bench",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum XtaskCommand {
    LintFloats,
    LintBanned,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum ManualTarget {
    MakeQuick,
    MakeTest,
    MakeCi,
    MakeDeterminism,
    MakeProbe,
    MakeExercise,
    MakeRefs,
    FullBattleCheck,
    OwnerProcedure,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BenchContent {
    Shipped,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RustCase {
    pub id: String,
    pub package: String,
    pub target: String,
    pub selector: String,
    pub fixture: String,
    pub oracle: String,
    #[serde(default)]
    pub seed_selection: Vec<u64>,
    #[serde(default)]
    pub actor_selection: Vec<String>,
    pub scenario: Option<String>,
    pub prepare_timeout_seconds: u64,
    pub execute_timeout_seconds: u64,
}

impl Manifest {
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join("xtask/gates.json");
        let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let manifest: Self = serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 2 {
            return Err(format!("unsupported gate catalogue schema {}", self.schema_version));
        }
        if self.gates.is_empty() {
            return Err("gate catalogue must contain gates".into());
        }
        let mut by_id = BTreeMap::new();
        let mut case_ids = BTreeSet::new();
        for gate in &self.gates {
            if !valid_id(&gate.id) || by_id.insert(gate.id.as_str(), gate).is_some() {
                return Err(format!("invalid or duplicate gate id {:?}", gate.id));
            }
            if gate.owner.trim().is_empty() || gate.impact.trim().is_empty() {
                return Err(format!("{} requires an owner and impact", gate.id));
            }
            if gate.components.iter().any(|value| !valid_component(value)) {
                return Err(format!("{} has an invalid component", gate.id));
            }
            let mut paths = BTreeSet::new();
            for path in &gate.paths {
                if !valid_catalog_path(path) || !paths.insert(path) {
                    return Err(format!("{} has an invalid or duplicate path {path:?}", gate.id));
                }
            }
            match (&gate.runner, gate.tier, gate.resource_class) {
                (Runner::Manual { command, .. }, Tier::Manual, ResourceClass::Manual)
                    if !command.trim().is_empty() && gate.paths.is_empty() && gate.components.is_empty() => {}
                (Runner::Manual { .. }, _, _) | (_, Tier::Manual, _) | (_, _, ResourceClass::Manual) => {
                    return Err(format!("{} has inconsistent manual-only fields", gate.id));
                }
                (_, _, _) if gate.paths.is_empty() => {
                    return Err(format!("automatic gate {} must have a source path", gate.id));
                }
                _ => {}
            }
            match &gate.runner {
                Runner::RustTests { cases } => {
                    if cases.is_empty() {
                        return Err(format!("{} has no Rust selectors", gate.id));
                    }
                    for case in cases {
                        if !valid_id(&case.id)
                            || !case_ids.insert(case.id.as_str())
                            || !valid_package(&case.package)
                            || !valid_target(&case.target)
                            || case.selector.trim().is_empty()
                            || case.selector.chars().any(char::is_whitespace)
                            || case.fixture.trim().is_empty()
                            || case.oracle.trim().is_empty()
                            || case.prepare_timeout_seconds == 0
                            || case.execute_timeout_seconds == 0
                        {
                            return Err(format!("{} has an invalid Rust selector {:?}", gate.id, case.id));
                        }
                    }
                }
                Runner::Xtask { commands, timeout_seconds }
                    if commands.is_empty() || *timeout_seconds == 0 =>
                {
                    return Err(format!("{} has an invalid xtask runner", gate.id));
                }
                Runner::PythonTests { timeout_seconds, .. } if *timeout_seconds == 0 => {
                    return Err(format!("{} Python test timeout must be positive", gate.id));
                }
                Runner::WorldlabBench { .. }
                    if gate.tier != Tier::Scenario || gate.resource_class != ResourceClass::Large =>
                {
                    return Err(format!("{} worldlab benchmark must be a large Scenario gate", gate.id));
                }
                Runner::Manual { .. }
                | Runner::DocumentDiff
                | Runner::CargoMetadata
                | Runner::Xtask { .. }
                | Runner::PythonTests { .. }
                | Runner::WorldlabBench { .. } => {}
            }
            let mut dependencies = BTreeSet::new();
            for dependency in &gate.change_requires {
                if !dependencies.insert(dependency) {
                    return Err(format!("{} repeats dependency {dependency}", gate.id));
                }
            }
        }
        for gate in &self.gates {
            for dependency in &gate.change_requires {
                let Some(required) = by_id.get(dependency.as_str()) else {
                    return Err(format!("{} depends on unknown gate {dependency}", gate.id));
                };
                if required.tier == Tier::Manual || matches!(required.runner, Runner::Manual { .. }) {
                    return Err(format!("automatic dependency {} reaches manual gate {dependency}", gate.id));
                }
                if required.tier > Tier::Change {
                    return Err(format!("automatic change dependency {dependency} exceeds the change tier"));
                }
                if gate.tier == Tier::Manual {
                    return Err(format!("manual gate {} cannot declare automatic dependencies", gate.id));
                }
            }
        }
        for gate in &self.gates {
            let mut visiting = BTreeSet::new();
            check_acyclic(gate, &by_id, &mut visiting)?;
        }
        Ok(())
    }
}

fn check_acyclic<'a>(gate: &'a Gate, by_id: &BTreeMap<&'a str, &'a Gate>, visiting: &mut BTreeSet<&'a str>) -> Result<(), String> {
    if !visiting.insert(&gate.id) {
        return Err(format!("verification dependency cycle reaches {}", gate.id));
    }
    for dependency in &gate.change_requires {
        let next = by_id.get(dependency.as_str()).ok_or_else(|| format!("unknown dependency {dependency}"))?;
        if visiting.contains(next.id.as_str()) {
            return Err(format!("verification dependency cycle reaches {}", next.id));
        }
        check_acyclic(next, by_id, visiting)?;
    }
    visiting.remove(gate.id.as_str());
    Ok(())
}

fn valid_id(value: &str) -> bool {
    !value.is_empty() && value.split('/').all(|part| {
        !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    })
}

fn valid_component(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && value.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn valid_package(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn valid_target(value: &str) -> bool {
    value == "lib" || value.strip_prefix("bin:").is_some_and(valid_package)
}

fn valid_catalog_path(value: &str) -> bool {
    if value.is_empty() || value.starts_with('/') || value.contains('\\') || value.split('/').any(|part| part == ".." || part == ".") {
        return false;
    }
    value.strip_suffix('/').unwrap_or(value).split('/').all(|part| !part.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::{plan, source};

    #[test]
    fn bench_paths_select_only_the_bounded_python_contract() {
        let manifest = Manifest::load(&source::workspace_root().unwrap()).unwrap();
        for path in ["experiments/bench.py", "experiments/test_bench.py"] {
            let selected = plan::select(&manifest, &plan::Request {
                paths: vec![path.into()],
                cases: Vec::new(),
                components: Vec::new(),
                tier: Tier::Edit,
            }).unwrap();
            assert_eq!(selected.status, plan::PlanStatus::Ready);
            assert_eq!(selected.selected.iter().map(|entry| entry.gate_id.as_str()).collect::<Vec<_>>(), ["experiments/bench"]);
            assert!(selected.deferred_gates.is_empty());
            assert!(selected.module_tests.is_empty());
        }
        let gate = manifest.gates.iter().find(|gate| gate.id == "experiments/bench").unwrap();
        assert_eq!(gate.resource_class, ResourceClass::Small);
        assert!(gate.change_requires.is_empty());
        match gate.runner {
            Runner::PythonTests { suite, timeout_seconds } => {
                assert_eq!(suite, PythonSuite::Bench);
                assert_eq!(suite.module(), "test_bench");
                assert!(timeout_seconds <= 120);
            }
            _ => panic!("bench changes must run their isolated Python boundary tests"),
        }
    }
}

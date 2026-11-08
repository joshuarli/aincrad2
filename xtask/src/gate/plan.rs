use super::catalog::{Gate, Manifest, Runner, Tier};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub paths: Vec<String>,
    pub cases: Vec<String>,
    pub components: Vec<String>,
    pub tier: Tier,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlanStatus {
    Ready,
    NoChanges,
    Deferred,
    CoverageGap,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Selection {
    pub gate_id: String,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Plan {
    pub status: PlanStatus,
    pub tier: Tier,
    pub changed_paths: Vec<String>,
    pub uncovered_paths: Vec<String>,
    pub selected: Vec<Selection>,
    pub omitted_manual: Vec<String>,
    pub deferred_gates: Vec<String>,
    pub unrun_change_sentinels: Vec<String>,
    pub module_tests: Vec<ModuleTest>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TargetScope {
    Lib,
    Bins,
    Any,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ModuleTest {
    pub crate_dir: String,
    pub filter: String,
    pub scope: TargetScope,
    pub paths: Vec<String>,
}

pub fn module_filter(path: &str) -> Option<(String, String, TargetScope)> {
    let (crate_dir, relative) = if let Some(rest) = path.strip_prefix("xtask/src/") {
        ("xtask".to_owned(), rest)
    } else {
        let rest = path.strip_prefix("crates/")?;
        let (dir, rest) = rest.split_once('/')?;
        (format!("crates/{dir}"), rest.strip_prefix("src/")?)
    };
    let stem = relative.strip_suffix(".rs")?;
    if stem.is_empty() || stem.split('/').any(str::is_empty) {
        return None;
    }
    let (filter, scope) = match stem {
        "lib" => ("tests::".to_owned(), TargetScope::Lib),
        "main" => ("tests::".to_owned(), TargetScope::Bins),
        _ if stem.starts_with("bin/") => ("tests::".to_owned(), TargetScope::Bins),
        _ => {
            let module = stem.strip_suffix("/mod").unwrap_or(stem);
            (format!("{}::", module.replace('/', "::")), TargetScope::Any)
        }
    };
    Some((crate_dir, filter, scope))
}

pub fn select(manifest: &Manifest, request: &Request) -> Result<Plan, String> {
    if request.tier == Tier::Manual {
        return Err("manual-only work runs by name with `cargo xtask gate manual --case ID`".into());
    }
    if request.paths.is_empty() && request.cases.is_empty() && request.components.is_empty() {
        return Err("choose --changed, --path, --component, or --case".into());
    }
    if !request.cases.is_empty() && (!request.paths.is_empty() || !request.components.is_empty()) {
        return Err("--case cannot be combined with paths or components".into());
    }

    let by_id: BTreeMap<&str, &Gate> = manifest.gates.iter().map(|gate| (gate.id.as_str(), gate)).collect();
    let mut selected: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut uncovered_paths = BTreeSet::new();
    let mut deferred_gates = BTreeSet::new();
    let mut omitted_manual = manifest.gates.iter().filter(|gate| gate.tier == Tier::Manual).map(|gate| gate.id.clone()).collect::<BTreeSet<_>>();

    for case in &request.cases {
        let Some(gate) = by_id.get(case.as_str()) else {
            return Err(format!("unknown gate {case}; add a catalogue entry instead of guessing a selector"));
        };
        if gate.tier == Tier::Manual || matches!(gate.runner, Runner::Manual { .. }) {
            return Err(format!("{case} is manual-only; automatic plan and run reject it"));
        }
        if gate.tier > request.tier {
            return Err(format!("{} requires tier {:?}, requested {:?}", gate.id, gate.tier, request.tier));
        }
        add(&mut selected, &gate.id, format!("explicit gate {}", gate.id));
    }

    for component in &request.components {
        let mut matched = false;
        for gate in &manifest.gates {
            if gate.components.iter().any(|candidate| candidate == component) {
                matched = true;
                if gate.tier == Tier::Manual || matches!(gate.runner, Runner::Manual { .. }) {
                    omitted_manual.insert(gate.id.clone());
                    continue;
                }
                if gate.tier == Tier::Scenario {
                    deferred_gates.insert(gate.id.clone());
                    continue;
                }
                if gate.tier <= request.tier {
                    add(&mut selected, &gate.id, format!("component {component}"));
                } else {
                    deferred_gates.insert(gate.id.clone());
                }
            }
        }
        if !matched {
            uncovered_paths.insert(format!("component:{component}"));
        }
    }

    let mut changed_paths = BTreeSet::new();
    let mut modules: BTreeMap<(String, String, TargetScope), BTreeSet<String>> = BTreeMap::new();
    for path in &request.paths {
        changed_paths.insert(path.clone());
        let mut matched = false;
        for gate in &manifest.gates {
            if gate.paths.iter().any(|pattern| path_matches(pattern, path)) {
                matched = true;
                if gate.tier == Tier::Manual || matches!(gate.runner, Runner::Manual { .. }) {
                    omitted_manual.insert(gate.id.clone());
                    continue;
                }
                if gate.tier == Tier::Scenario {
                    deferred_gates.insert(gate.id.clone());
                    continue;
                }
                if gate.tier <= request.tier {
                    add(&mut selected, &gate.id, format!("changed path {path}"));
                    if let Some(key) = module_filter(path) {
                        modules.entry(key).or_default().insert(path.clone());
                    }
                } else {
                    deferred_gates.insert(gate.id.clone());
                }
            }
        }
        if !matched {
            uncovered_paths.insert(path.clone());
        }
    }

    if request.tier >= Tier::Change {
        let mut queue: VecDeque<String> = selected.keys().cloned().collect();
        let mut expanded = BTreeSet::new();
        while let Some(id) = queue.pop_front() {
            if !expanded.insert(id.clone()) {
                continue;
            }
            let gate = by_id.get(id.as_str()).ok_or_else(|| format!("selected gate {id} disappeared"))?;
            for dependency in &gate.change_requires {
                let required = by_id.get(dependency.as_str()).ok_or_else(|| format!("{} depends on unknown gate {dependency}", gate.id))?;
                if required.tier == Tier::Manual || matches!(required.runner, Runner::Manual { .. }) {
                    return Err(format!("automatic expansion reaches manual-only gate {}", required.id));
                }
                add(&mut selected, dependency, format!("change sentinel for {}", gate.id));
                queue.push_back(dependency.clone());
            }
        }
    }

    let selected_ids = selected.keys().cloned().collect::<BTreeSet<_>>();
    let mut unrun_change_sentinels = BTreeSet::new();
    let mut sentinel_queue = VecDeque::from_iter(selected_ids.iter().cloned());
    let mut sentinel_seen = BTreeSet::new();
    while let Some(id) = sentinel_queue.pop_front() {
        if !sentinel_seen.insert(id.clone()) {
            continue;
        }
        if let Some(gate) = by_id.get(id.as_str()) {
            for dependency in &gate.change_requires {
                if !selected_ids.contains(dependency) {
                    unrun_change_sentinels.insert(dependency.clone());
                }
                sentinel_queue.push_back(dependency.clone());
            }
        }
    }
    let selected = selected.into_iter().map(|(gate_id, reasons)| Selection { gate_id, reasons: reasons.into_iter().collect() }).collect::<Vec<_>>();
    let status = if !uncovered_paths.is_empty() {
        PlanStatus::CoverageGap
    } else if selected.is_empty() {
        if deferred_gates.is_empty() { PlanStatus::NoChanges } else { PlanStatus::Deferred }
    } else {
        PlanStatus::Ready
    };
    Ok(Plan {
        status,
        tier: request.tier,
        changed_paths: changed_paths.into_iter().collect(),
        uncovered_paths: uncovered_paths.into_iter().collect(),
        selected,
        omitted_manual: omitted_manual.into_iter().collect(),
        deferred_gates: deferred_gates.into_iter().collect(),
        unrun_change_sentinels: unrun_change_sentinels.into_iter().collect(),
        module_tests: modules
            .into_iter()
            .map(|((crate_dir, filter, scope), paths)| ModuleTest { crate_dir, filter, scope, paths: paths.into_iter().collect() })
            .collect(),
    })
}

pub fn path_matches(pattern: &str, path: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix('/') {
        path.starts_with(&format!("{prefix}/"))
    } else {
        path == pattern
    }
}

fn add(selected: &mut BTreeMap<String, BTreeSet<String>>, gate_id: &str, reason: String) {
    selected.entry(gate_id.to_owned()).or_default().insert(reason);
}

#[cfg(test)]
mod tests {
    use super::{PlanStatus, Request, TargetScope, module_filter, select};
    use crate::gate::catalog::{Gate, Manifest, ManualTarget, ResourceClass, Runner, Tier};

    fn automatic_gate(id: &str, path: &str, tier: Tier, change_requires: &[&str]) -> Gate {
        Gate {
            id: id.into(),
            components: Vec::new(),
            owner: "planner test".into(),
            paths: vec![path.into()],
            tier,
            impact: "bounded fixture".into(),
            resource_class: ResourceClass::Small,
            change_requires: change_requires.iter().map(|value| (*value).into()).collect(),
            runner: Runner::DocumentDiff,
        }
    }

    fn manual_gate() -> Gate {
        Gate {
            id: "manual/qualification".into(),
            components: Vec::new(),
            owner: "owner".into(),
            paths: Vec::new(),
            tier: Tier::Manual,
            impact: "qualification".into(),
            resource_class: ResourceClass::Manual,
            change_requires: Vec::new(),
            runner: Runner::Manual {
                target: ManualTarget::OwnerProcedure,
                command: "owner procedure".into(),
            },
        }
    }

    fn manifest(gates: Vec<Gate>) -> Manifest {
        let manifest = Manifest { schema_version: 2, gates };
        manifest.validate().unwrap();
        manifest
    }

    fn request(paths: &[&str], cases: &[&str], tier: Tier) -> Request {
        Request {
            paths: paths.iter().map(|path| (*path).into()).collect(),
            cases: cases.iter().map(|case| (*case).into()).collect(),
            components: Vec::new(),
            tier,
        }
    }

    #[test]
    fn selection_is_deterministic_and_expands_change_sentinels() {
        let gates = vec![
            automatic_gate("deep/identity", "crates/base/", Tier::Edit, &[]),
            automatic_gate("base/replay", "crates/runtime/", Tier::Edit, &["deep/identity"]),
            automatic_gate("agent/decision", "crates/agent/", Tier::Change, &["base/replay"]),
            manual_gate(),
        ];
        let manifest = manifest(gates);

        let first = select(
            &manifest,
            &request(
                &["crates/agent/z.rs", "crates/agent/a.rs"],
                &[],
                Tier::Change,
            ),
        )
        .unwrap();
        let second = select(
            &manifest,
            &request(
                &["crates/agent/a.rs", "crates/agent/z.rs"],
                &[],
                Tier::Change,
            ),
        )
        .unwrap();

        assert_eq!(first, second);
        assert_eq!(first.status, PlanStatus::Ready);
        assert_eq!(
            first
                .selected
                .iter()
                .map(|selected| selected.gate_id.as_str())
                .collect::<Vec<_>>(),
            ["agent/decision", "base/replay", "deep/identity"]
        );
        assert_eq!(first.omitted_manual, ["manual/qualification"]);
        assert!(first.unrun_change_sentinels.is_empty());
    }

    #[test]
    fn new_and_renamed_paths_match_catalogued_directories_and_unknown_paths_gap() {
        let manifest = manifest(vec![automatic_gate(
            "agent/decision",
            "crates/agent/",
            Tier::Edit,
            &[],
        )]);

        let plan = select(
            &manifest,
            &request(
                &[
                    "crates/agent/renamed.rs",
                    "crates/agent/new.rs",
                    "crates/plugin/new.rs",
                ],
                &[],
                Tier::Edit,
            ),
        )
        .unwrap();

        assert_eq!(plan.status, PlanStatus::CoverageGap);
        assert_eq!(plan.uncovered_paths, ["crates/plugin/new.rs"]);
        assert_eq!(plan.selected[0].gate_id, "agent/decision");
        assert!(super::path_matches("crates/agent/", "crates/agent/new.rs"));
        assert!(!super::path_matches("crates/agent/", "crates/agents/new.rs"));
    }

    #[test]
    fn direct_manual_selection_is_rejected() {
        let manifest = manifest(vec![manual_gate()]);

        let error = select(&manifest, &request(&[], &["manual/qualification"], Tier::Change))
            .unwrap_err();

        assert!(error.contains("manual-only"));
    }

    #[test]
    fn catalogue_rejects_transitive_manual_dependency() {
        let manifest = Manifest {
            schema_version: 2,
            gates: vec![
                automatic_gate("agent/decision", "crates/agent/", Tier::Change, &["base/replay"]),
                automatic_gate("base/replay", "crates/runtime/", Tier::Edit, &["manual/qualification"]),
                manual_gate(),
            ],
        };

        let error = manifest.validate().unwrap_err();

        assert!(error.contains("reaches manual gate manual/qualification"));
    }

    #[test]
    fn scenario_workloads_require_explicit_case_selection() {
        let manifest = manifest(vec![automatic_gate(
            "sim/large-world",
            "crates/sim/",
            Tier::Scenario,
            &[],
        )]);

        let broad = select(
            &manifest,
            &request(&["crates/sim/src/world.rs"], &[], Tier::Scenario),
        )
        .unwrap();
        let explicit = select(
            &manifest,
            &request(&[], &["sim/large-world"], Tier::Scenario),
        )
        .unwrap();

        assert_eq!(broad.status, PlanStatus::Deferred);
        assert!(broad.selected.is_empty());
        assert_eq!(broad.deferred_gates, ["sim/large-world"]);
        assert_eq!(explicit.status, PlanStatus::Ready);
        assert_eq!(explicit.selected[0].gate_id, "sim/large-world");
    }

    #[test]
    fn module_filters_follow_the_source_path() {
        let filter = module_filter;
        assert_eq!(filter("crates/agent/src/agent/roster.rs"), Some(("crates/agent".into(), "agent::roster::".into(), TargetScope::Any)));
        assert_eq!(filter("crates/sim/src/world/mod.rs"), Some(("crates/sim".into(), "world::".into(), TargetScope::Any)));
        assert_eq!(filter("crates/base/src/lib.rs"), Some(("crates/base".into(), "tests::".into(), TargetScope::Lib)));
        assert_eq!(filter("crates/worldlab/src/main.rs"), Some(("crates/worldlab".into(), "tests::".into(), TargetScope::Bins)));
        assert_eq!(filter("crates/worldlab/src/bin/tool.rs"), Some(("crates/worldlab".into(), "tests::".into(), TargetScope::Bins)));
        assert_eq!(filter("xtask/src/gate/plan.rs"), Some(("xtask".into(), "gate::plan::".into(), TargetScope::Any)));
        assert_eq!(filter("crates/agent/src/data.json"), None);
        assert_eq!(filter("crates/agent/tests/it.rs"), None);
        assert_eq!(filter("docs/ROADMAP.md"), None);
    }

    #[test]
    fn plan_lists_module_tests_only_for_paths_a_selected_gate_covers() {
        let manifest = manifest(vec![
            automatic_gate("agent/decision", "crates/agent/src/", Tier::Edit, &[]),
            automatic_gate("sim/large-world", "crates/sim/src/", Tier::Scenario, &[]),
        ]);

        let plan = select(
            &manifest,
            &request(
                &[
                    "crates/agent/src/agent/roster.rs",
                    "crates/agent/src/agent/roster.rs",
                    "crates/agent/src/lib.rs",
                    "crates/agent/src/notes.txt",
                    "crates/sim/src/world.rs",
                    "crates/plugin/src/new.rs",
                ],
                &[],
                Tier::Edit,
            ),
        )
        .unwrap();

        assert_eq!(plan.status, PlanStatus::CoverageGap);
        assert_eq!(plan.uncovered_paths, ["crates/plugin/src/new.rs"]);
        assert_eq!(
            plan.module_tests.iter().map(|module| (module.filter.as_str(), module.paths.clone())).collect::<Vec<_>>(),
            [
                ("agent::roster::", vec!["crates/agent/src/agent/roster.rs".to_owned()]),
                ("tests::", vec!["crates/agent/src/lib.rs".to_owned()]),
            ]
        );
    }
}

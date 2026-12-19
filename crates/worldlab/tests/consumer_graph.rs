//! Cardinal may build fixtures, but cannot enter the compiler-free consumer graph.
fn graph(options:&[&str])->String {
    let output=std::process::Command::new(env!("CARGO"))
        .args(["tree","--locked","--offline","--edges","normal,build","--prefix","none"]).args(options)
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output().expect("inspect Cargo dependency graph");
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).expect("Cargo graph UTF-8")
}

#[test]
fn default_build_keeps_simulation_and_omits_presentation_and_servers() {
    let graph=graph(&[]);
    for package in ["a2-agent","a2-sim","a2-runtime","a2-worldlab"] {
        assert!(graph.lines().any(|line|line.split_whitespace().next()==Some(package)),"missing {package}");
    }
    for package in ["minijinja","a2-server","a2-gateway","a2-battlelab"] {
        assert!(graph.lines().all(|line|line.split_whitespace().next()!=Some(package)),"default build reaches {package}");
    }
}

#[test]
fn release_consumer_normal_and_build_graph_excludes_cardinal() {
    let graph=graph(&["-p","a2-worldlab","--no-default-features"]);
    assert!(graph.lines().all(|line|!line.starts_with("a2-cardinal ")),"consumer graph reaches Cardinal:\n{graph}");
    assert!(graph.lines().any(|line|line.starts_with("a2-release ")),"consumer must use the shared release loader");
}

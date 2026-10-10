//! Cardinal may build fixtures, but cannot enter the compiler-free consumer graph.
#[test]
fn release_consumer_normal_and_build_graph_excludes_cardinal() {
    let output=std::process::Command::new(env!("CARGO"))
        .args(["tree","--locked","--offline","-p","a2-worldlab","--no-default-features","--edges","normal,build","--prefix","none"])
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output().expect("inspect Cargo dependency graph");
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    let graph=String::from_utf8(output.stdout).expect("Cargo graph UTF-8");
    assert!(graph.lines().all(|line|!line.starts_with("a2-cardinal ")),"consumer graph reaches Cardinal:\n{graph}");
    assert!(graph.lines().any(|line|line.starts_with("a2-release ")),"consumer must use the shared release loader");
}

include!("enum-oracle-generated.rs");

#[test]
fn generated_enum_witnesses_match_rust_serde() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/sdk-enum-variants.json"))
        .expect("generated enum fixture is valid JSON");
    let enums = corpus["enums"].as_array().expect("enum fixture has an enum array");
    let mut enum_count = 0;
    let mut variant_count = 0;
    for definition in enums {
        let name = definition["name"].as_str().expect("enum fixture has a name");
        let variants = definition["variants"].as_array().expect("enum fixture has variants");
        enum_count += 1;
        for variant in variants {
            let tag = variant["tag"].as_str().expect("enum fixture has a variant tag");
            let wire = variant["wire"].clone();
            let expected = variant.get("serialized").cloned()
                .unwrap_or_else(|| panic!("Rust-serialized witness is missing for {name}::{tag}; refresh the enum fixture"));
            let actual = serialize_enum_case(name, wire.clone())
                .unwrap_or_else(|error| panic!("Rust serde rejected {name}::{tag} witness {wire}: {error}"));
            assert_eq!(actual, expected, "Rust serde wire changed for {name}::{tag}");
            variant_count += 1;
        }
    }
    assert!(enum_count > 0);
    assert!(variant_count > 0);
}

#[test]
#[ignore]
fn refresh_rust_serialized_enum_witnesses() {
    let mut corpus: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/sdk-enum-variants.json"))
        .expect("generated enum fixture is valid JSON");
    for definition in corpus["enums"].as_array_mut().expect("enum fixture has an enum array") {
        let name = definition["name"].as_str().expect("enum fixture has a name").to_owned();
        for variant in definition["variants"].as_array_mut().expect("enum fixture has variants") {
            let tag = variant["tag"].as_str().expect("enum fixture has a variant tag");
            let wire = variant["wire"].clone();
            let serialized = serialize_enum_case(&name, wire.clone())
                .unwrap_or_else(|error| panic!("Rust serde rejected {name}::{tag} witness {wire}: {error}"));
            variant["serialized"] = serialized;
        }
    }
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/sdk-enum-variants.json");
    let rendered = serde_json::to_string_pretty(&corpus).expect("serialized enum fixture is valid JSON") + "\n";
    std::fs::write(path, rendered).expect("write Rust-serialized enum witnesses");
}

#[test]
fn command_default_fixture_matches_rust_serde_normalization() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/command-defaults.json"))
        .expect("command-default fixture is valid JSON");
    let command: a2_server::Command = serde_json::from_value(fixture["input"].clone())
        .expect("Rust serde accepts the omission-bearing command");
    let normalized = serde_json::to_value(command).expect("Rust serde serializes the normalized command");
    assert_eq!(normalized, fixture["normalized"]);
}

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
            validate_enum_case(name, wire.clone())
                .unwrap_or_else(|error| panic!("Rust serde rejected {name}::{tag} witness {wire}: {error}"));
            variant_count += 1;
        }
    }
    assert!(enum_count > 0);
    assert!(variant_count > 0);
}

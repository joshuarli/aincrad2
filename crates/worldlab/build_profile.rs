use std::path::Path;

// Cargo has used both package-hash and package/hash directories below build.
// Locate the profile by its build directory rather than a fixed ancestor depth.
pub(crate) fn name(output: &Path) -> Option<&str> {
    output.ancestors().find(|path| path.file_name().is_some_and(|name| name == "build"))?
        .parent()?.file_name()?.to_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_cargo_layouts_and_custom_target_profiles() {
        for (path, expected) in [
            ("target/release/build/a2-worldlab-hash/out", "release"),
            ("target/release/build/a2-worldlab/hash/out", "release"),
            ("target/iteration/build/a2-worldlab/hash/out", "iteration"),
            ("target/aarch64-apple-darwin/release/build/a2-worldlab/hash/out", "release"),
        ] {
            assert_eq!(name(Path::new(path)), Some(expected));
        }
        assert_eq!(name(Path::new("target/unrecognized/out")), None);
    }
}

//! The loading-basis files are reference only. They must parse, carry their code reference,
//! and say they are reference only, so that nothing mistakes them for entered values.

use tpt_civil_standards::StandardsSet;

fn load(name: &str) -> StandardsSet {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap();
    StandardsSet::from_toml_str(&text).unwrap()
}

#[test]
fn loading_basis_files_are_reference_only() {
    for file in [
        "loading_nzta.toml",
        "loading_as5100.toml",
        "loading_eurocode.toml",
    ] {
        let set = load(file);
        assert_eq!(set.meta_text("status"), Some("reference only"), "{file}");
        assert!(
            set.meta_text("code").is_some_and(|c| !c.is_empty()),
            "{file} needs a code reference"
        );
        assert!(
            set.values.is_empty(),
            "{file} must not contain load values until they are checked"
        );
    }
}

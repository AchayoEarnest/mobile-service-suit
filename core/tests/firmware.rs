use suite_core::firmware::*;

#[test]
fn only_factory_names_are_accepted() {
    assert_eq!(parse_name("shiba-ab1a.240000.001-factory-0123abcd.zip"),
        Some(("shiba".into(), "ab1a.240000.001".into())));
    assert_eq!(parse_name("shiba-ota-ab1a-0123abcd.zip"), None);
}

#[test]
fn blocks_unless_every_check_passes() {
    let one = ["shiba".to_string()];
    assert!(problems(Some("shiba"), "ABC", "abc", &one).is_empty());
    assert_eq!(problems(Some("shiba"), "", "abc", &one).len(), 1);
    assert_eq!(problems(Some("husky"), "abc", "abc", &one).len(), 1);
    assert_eq!(problems(Some("shiba"), "abd", "abc", &[]).len(), 2);
}

#[test]
fn hashes_a_file() {
    let path = std::env::temp_dir().join("suite-hash-test");
    std::fs::write(&path, "abc").unwrap();
    assert!(sha256_file(&path).unwrap().starts_with("ba7816bf8f01cfea"));
    std::fs::remove_file(path).unwrap();
}

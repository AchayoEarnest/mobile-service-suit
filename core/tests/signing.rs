use suite_core::signing::signed;

#[test]
fn reads_signing_flag() {
    let json = r#"{"firmwares":[{"buildid":"A1","signed":false},{"buildid":"B2","signed":true}]}"#;
    assert_eq!(signed(json, "B2"), Some(true));
    assert_eq!(signed(json, "A1"), Some(false));
    assert_eq!(signed(json, "C3"), None);
}

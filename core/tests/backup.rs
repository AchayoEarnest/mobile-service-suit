use suite_core::backup::*;

#[test]
fn counts_nested_files_and_flags_missing_ones() {
    let dir = std::env::temp_dir().join("suite-backup-test");
    std::fs::create_dir_all(dir.join("a/b")).unwrap();
    std::fs::write(dir.join("a/b/x"), "1").unwrap();
    assert_eq!(count_files(&dir), 1);
    std::fs::remove_dir_all(&dir).unwrap();
    let f = |copied| vec![Folder { name: "DCIM".into(), on_phone: 2, copied }];
    assert!(is_complete(&f(2)));
    assert!(!is_complete(&f(1)));
    assert!(!is_complete(&[]));
}

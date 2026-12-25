use suite_core::{db::Db, library::*};

#[test]
fn imports_detects_changes_and_rejects_bad_input() {
    let path = std::env::temp_dir().join("suite-library.zip");
    std::fs::write(&path, "abc").unwrap();
    let entry = Entry { manufacturer: "Google".into(), model: "shiba".into(), version: "1".into(),
        source: "test".into(), path: path.display().to_string(), ..Default::default() };
    assert!(prepare(entry.clone(), "0000").is_err());
    assert!(prepare(Entry { source: " ".into(), ..entry.clone() }, "").is_err());
    let saved = prepare(entry, "").unwrap();
    assert!(!saved.published);
    let db = Db::memory().unwrap();
    db.add_firmware(&saved).unwrap();
    assert!(db.add_firmware(&saved).is_err());
    assert_eq!(integrity(&db.firmware().unwrap()[0]), "intact");
    std::fs::write(&path, "abd").unwrap();
    assert_eq!(integrity(&saved), "changed");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(integrity(&saved), "missing");
}

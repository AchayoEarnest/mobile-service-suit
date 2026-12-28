use suite_core::db::Db;

#[test]
fn creates_and_updates_jobs() {
    let db = Db::memory().unwrap();
    assert!(db.add_job("", "", "A15", "No sound").is_err());
    let id = db.add_job("Jane", "0700", "A15", "No sound").unwrap();
    assert!(db.update_job(id, "Lost", "").is_err());
    assert!(db.update_job(99, "Ready", "").is_err());
    db.update_job(id, "Ready", "Speaker replaced").unwrap();
    let jobs = db.jobs().unwrap();
    assert_eq!((jobs[0].reference.as_str(), jobs[0].status.as_str()), ("JOB-0001", "Ready"));
    assert!(jobs[0].work.is_empty());
}

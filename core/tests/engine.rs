use suite_core::{db::Db, mock::MockAdapter, *};

fn engine() -> Engine { Engine::new(Db::memory().unwrap()) }
fn flash(auth: Option<&str>, confirm: Option<&str>) -> Request {
    Request { serial: "MOCK1234".into(), kind: OpKind::Flash,
        authorization: auth.map(Into::into), confirmation: confirm.map(Into::into) }
}

#[test]
fn destructive_work_needs_authorization_and_confirmation() {
    let (e, a) = (engine(), MockAdapter::default());
    assert_eq!(e.run(&a, &flash(None, Some("1234"))), Err(Error::NotAuthorized));
    assert_eq!(e.run(&a, &flash(Some("job 7"), Some("0000"))), Err(Error::NotConfirmed));
    assert!(e.db.lock().unwrap().history().unwrap().is_empty());
}

#[test]
fn success_and_failure_are_recorded_and_masked() {
    let e = engine();
    let req = flash(Some("job 7"), Some("1234"));
    e.run(&MockAdapter::default(), &req).unwrap();
    assert!(e.run(&MockAdapter { fail_verify: true }, &req).is_err());
    let h = e.db.lock().unwrap().history().unwrap();
    assert_eq!((h[0].status.as_str(), h[1].status.as_str()), ("failed", "succeeded"));
    assert!(h.iter().all(|r| r.serial == "****1234" && r.simulated));
}

#[test]
fn unknown_device_is_rejected() {
    let mut req = flash(Some("job 7"), Some("1234"));
    req.serial = "REAL1234".into();
    assert!(matches!(engine().run(&MockAdapter::default(), &req), Err(Error::Device(_))));
}

#[test]
fn simulated_runs_do_not_count_as_real_results() {
    let e = engine();
    e.run(&MockAdapter::default(), &flash(Some("job 7"), Some("1234"))).unwrap();
    let s = e.db.lock().unwrap().stats().unwrap();
    assert_eq!((s.succeeded, s.failed, s.simulated), (0, 0, 1));
}

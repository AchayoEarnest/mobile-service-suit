use suite_core::{db::Record, export::*};

fn row(model: &str) -> Record {
    Record { id: 1, serial: "****1234".into(), model: model.into(), operation: "Flash".into(),
        status: "failed".into(), error: Some("bad (cable)".into()), simulated: false,
        started_at: "2026-12-25 09:00:00".into() }
}

#[test]
fn csv_escapes_quotes_and_formulas() {
    let out = csv(&[row("=HYPERLINK(\"x\")")]);
    assert!(out.contains("\"'=HYPERLINK(\"\"x\"\")\""));
}

#[test]
fn pdf_has_pages_and_escaped_text() {
    let rows: Vec<_> = (0..60).map(|_| row("Pixel")).collect();
    let bytes = pdf(&rows);
    std::fs::write(std::env::temp_dir().join("suite-report.pdf"), &bytes).unwrap();
    let out = String::from_utf8(bytes).unwrap();
    assert!(out.contains("/Count 3") && out.contains("bad \\(cable\\)"));
}

#[test]
fn receipt_includes_job_details_and_wraps_long_notes() {
    let job = suite_core::jobs::Job { id: 1, reference: "JOB-0001".into(), customer: "Jane".into(),
        phone: "0700".into(), device: "A15".into(), fault: "No (sound)".into(), status: "Ready".into(),
        notes: "x".repeat(250), created_at: "2026-12-29 09:00:00".into(), work: vec![] };
    let out = String::from_utf8(receipt(&job)).unwrap();
    assert!(out.contains("Repair receipt JOB-0001") && out.contains("No \\(sound\\)"));
    assert!(!out.contains(&"x".repeat(101)));
    std::fs::write(std::env::temp_dir().join("suite-receipt.pdf"), out).unwrap();
}

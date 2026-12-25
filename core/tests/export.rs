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

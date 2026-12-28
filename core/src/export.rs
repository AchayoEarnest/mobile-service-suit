//! Service reports. Serials are already masked in the database.
use crate::{db::Record, jobs::Job};

fn cells(r: &Record) -> [String; 7] {
    [format!("{} UTC", r.started_at), r.model.clone(), r.serial.clone(), r.operation.clone(),
     r.status.clone(), if r.simulated { "yes" } else { "no" }.into(), r.error.clone().unwrap_or_default()]
}
const HEAD: [&str; 7] = ["Time", "Device", "Serial", "Operation", "Result", "Simulated", "Error"];

/// Quotes a cell and stops spreadsheets treating it as a formula.
fn quote(v: &str) -> String {
    let guard = if v.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" };
    format!("\"{guard}{}\"", v.replace('"', "\"\""))
}

pub fn csv(rows: &[Record]) -> String {
    let mut out = HEAD.join(",") + "\r\n";
    for r in rows {
        out += &(cells(r).map(|c| quote(&c)).join(",") + "\r\n");
    }
    out
}

/// Plain landscape A4 text report. Non-ASCII characters are printed as "?".
pub fn pdf(rows: &[Record]) -> Vec<u8> {
    let mut lines = Vec::new();
    for r in rows {
        let c = cells(r);
        lines.push(format!("{}  {:<24.24} {}  {:<12} {:<9} {}", c[0], c[1], c[2], c[3], c[4],
            if r.simulated { "SIMULATED" } else { "" }));
        if !c[6].is_empty() { lines.push(format!("    Error: {:.110}", c[6])); }
    }
    if lines.is_empty() { lines.push("No operations recorded.".into()); }
    text_pdf("Service report", &lines)
}

/// Splits long or multi-line text so nothing runs off the page.
fn wrap(label: &str, value: &str) -> Vec<String> {
    let chars: Vec<char> = format!("{label}: {value}").replace(['\r', '\n'], " ").chars().collect();
    chars.chunks(100).map(|c| c.iter().collect()).collect()
}

/// A receipt the customer can be given.
pub fn receipt(job: &Job) -> Vec<u8> {
    let mut lines = Vec::new();
    for (label, value) in [("Received (UTC)", &job.created_at), ("Customer", &job.customer), ("Phone", &job.phone),
        ("Device", &job.device), ("Fault reported", &job.fault), ("Status", &job.status), ("Notes", &job.notes)] {
        lines.extend(wrap(label, value));
    }
    for work in &job.work {
        lines.extend(wrap("Work recorded", work));
    }
    lines.extend(["", "", "Customer signature: ______________________", "",
        "Technician signature: ____________________"].map(String::from));
    text_pdf(&format!("Repair receipt {}", job.reference), &lines)
}

fn text_pdf(title: &str, lines: &[String]) -> Vec<u8> {
    let text = |s: &str| s.chars().map(|c| match c {
        '(' | ')' | '\\' => format!("\\{c}"),
        ' '..='~' => c.to_string(),
        _ => "?".into(),
    }).collect::<String>();
    let pages: Vec<_> = lines.chunks(45).collect();

    // Objects: 1 catalog, 2 page tree, 3 font, then a page and its content for each page.
    let kids: String = (0..pages.len()).map(|i| format!("{} 0 R ", 4 + i * 2)).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".to_string(),
    ];
    for (i, page) in pages.iter().enumerate() {
        let mut body = format!("BT /F1 9 Tf 11 TL 36 560 Td ({}, page {} of {}) Tj T* T*",
            text(title), i + 1, pages.len());
        for line in page.iter() { body += &format!(" ({}) Tj T*", text(line)); }
        body += " ET";
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 842 595] \
            /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>", 5 + i * 2));
        objects.push(format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len()));
    }
    let mut out = String::from("%PDF-1.4\n");
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for (i, o) in objects.iter().enumerate() {
        xref += &format!("{:010} 00000 n \n", out.len());
        out += &format!("{} 0 obj\n{o}\nendobj\n", i + 1);
    }
    let start = out.len();
    out += &format!("{xref}trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n", objects.len() + 1);
    out.into_bytes()
}

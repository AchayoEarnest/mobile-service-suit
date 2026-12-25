//! Pixel factory image checks. Blocks by default; nothing is flashed here.
use crate::detect::{capture, find, parse_list, run};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs::File, io, path::Path};

/// `<codename>-<build>-factory-<8 hex>.zip` gives (codename, build).
pub fn parse_name(name: &str) -> Option<(String, String)> {
    let (front, tail) = name.strip_suffix(".zip")?.split_once("-factory-")?;
    let (codename, build) = front.split_once('-')?;
    let ok = !codename.is_empty() && !build.is_empty()
        && tail.len() == 8 && tail.chars().all(|c| c.is_ascii_hexdigit());
    ok.then(|| (codename.into(), build.into()))
}

/// Every reason the package must not be flashed. Empty means all checks passed.
pub fn problems(codename: Option<&str>, expected: &str, actual: &str, products: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let expected = expected.trim();
    if expected.is_empty() {
        out.push("Unverified: paste the SHA-256 from Google’s factory image page.".into());
    } else if !expected.eq_ignore_ascii_case(actual) {
        out.push("SHA-256 does not match. Download the file again.".into());
    }
    match (codename, products) {
        (None, _) => out.push("The file name is not a Pixel factory image name.".into()),
        (_, []) => out.push("No Fastboot device is connected, so compatibility is unknown.".into()),
        (Some(c), [p]) if p != c => out.push(format!("This image is for “{c}”, but the phone is “{p}”.")),
        (_, [_]) => {}
        _ => out.push("Connect only one Fastboot device.".into()),
    }
    out
}

#[derive(Serialize)]
pub struct Check {
    pub file: String, pub codename: Option<String>, pub build: Option<String>,
    pub sha256: String, pub problems: Vec<String>,
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut File::open(path)?, &mut hash)?;
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn connected_products() -> Vec<String> {
    let Some(fastboot) = find("fastboot") else { return Vec::new() };
    parse_list(&run(fastboot.clone(), &["devices"], 10).unwrap_or_default()).iter().map(|(serial, _)| {
        let out = capture(fastboot.clone(), &["-s", serial, "getvar", "product"], 10, true);
        crate::diagnose::field(&out.unwrap_or_default(), "product")
    }).collect()
}

pub fn check(path: &str, expected: &str) -> Result<Check, String> {
    let path = Path::new(path.trim());
    if !path.is_file() { return Err("That file was not found.".into()); }
    let file = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let (codename, build) = parse_name(&file).map_or((None, None), |(c, b)| (Some(c), Some(b)));
    let sha256 = sha256_file(path).map_err(|e| e.to_string())?;
    let problems = problems(codename.as_deref(), expected, &sha256, &connected_products());
    Ok(Check { file, codename, build, sha256, problems })
}

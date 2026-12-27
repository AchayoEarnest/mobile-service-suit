//! Signing status as reported by ipsw.me, a third-party service (not Apple).
use crate::detect::run;
use serde_json::Value;

pub fn signed(json: &str, build: &str) -> Option<bool> {
    let v: Value = serde_json::from_str(json).ok()?;
    v["firmwares"].as_array()?.iter().find(|f| f["buildid"].as_str() == Some(build))?["signed"].as_bool()
}

fn safe(s: &str) -> bool {
    !s.is_empty() && s.len() < 20 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == ',')
}

/// Sends only the model identifier over the network.
pub fn status(product: &str, build: &str) -> Result<String, String> {
    let product = product.trim();
    if !safe(product) { return Err("Invalid model identifier.".into()); }
    let curl = if cfg!(windows) { r"C:\Windows\System32\curl.exe" } else { "/usr/bin/curl" };
    let url = format!("https://api.ipsw.me/v4/device/{product}?type=ipsw");
    let json = run(curl.into(), &["--silent", "--fail", "--max-time", "20", &url], 25)
        .map_err(|e| format!("Could not reach ipsw.me: {e}"))?;
    Ok(match signed(&json, build) {
        Some(true) => "ipsw.me reports this build as signed.",
        Some(false) => "ipsw.me reports this build as NOT signed. A restore will likely be refused.",
        None => "ipsw.me has no record of this build for this model.",
    }.into())
}

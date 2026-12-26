//! OTA sideload. Writes to a phone, so it is locked unless explicitly enabled.
use crate::{detect::{find, run}, firmware::sha256_file, Adapter, Device, Engine, OpKind, Request};
use std::path::{Path, PathBuf};

pub const SWITCH: &str = "SUITE_ALLOW_UNTESTED_WRITES";
const UNCONFIRMED: &str = "Unconfirmed: package sent. Check on the phone that it installed.";

/// Serial and device code of each phone in sideload mode, from `adb devices -l`.
pub fn sideload_devices(out: &str) -> Vec<(String, String)> {
    out.lines().filter_map(|l| {
        let mut parts = l.split_whitespace();
        let serial = parts.next()?;
        if parts.next()? != "sideload" { return None; }
        let code = parts.find_map(|p| p.strip_prefix("device:")).unwrap_or("");
        Some((serial.to_string(), code.to_string()))
    }).collect()
}

/// True only if the package metadata names this device exactly.
pub fn targets(metadata: &str, device: &str) -> bool {
    !device.is_empty() && metadata.lines()
        .filter_map(|l| l.strip_prefix("pre-device="))
        .any(|list| list.trim().split(['|', ',']).any(|d| d == device))
}

struct Ota { adb: PathBuf, package: String, metadata: String }

impl Adapter for Ota {
    fn simulated(&self) -> bool { false }
    fn identify(&self, serial: &str) -> Result<Device, String> {
        sideload_devices(&run(self.adb.clone(), &["devices", "-l"], 10)?).into_iter()
            .find(|(s, _)| s == serial)
            .map(|(serial, model)| Device { serial, model })
            .ok_or_else(|| "The phone left sideload mode.".into())
    }
    fn validate(&self, _: OpKind, d: &Device) -> Result<(), String> {
        if targets(&self.metadata, &d.model) { Ok(()) }
        else { Err(format!("Blocked: the package does not name this device ({:?}).", d.model)) }
    }
    fn execute(&self, _: OpKind, d: &Device) -> Result<(), String> {
        run(self.adb.clone(), &["-s", &d.serial, "sideload", &self.package], 1800).map(|_| ())
    }
    /// A finished transfer does not prove the phone installed it.
    fn verify(&self, _: OpKind, _: &Device) -> Result<(), String> { Err(UNCONFIRMED.into()) }
}

pub fn install(engine: &Engine, path: &str, expected: &str, authorization: &str, confirmation: &str) -> Result<String, String> {
    if !cfg!(debug_assertions) || std::env::var(SWITCH).as_deref() != Ok("1") {
        return Err(format!("Sideload is locked because it is untested. See documentation/testing.md."));
    }
    let file = Path::new(path.trim());
    if !file.is_absolute() || !file.is_file() || !path.trim().to_lowercase().ends_with(".zip") {
        return Err("Choose an OTA .zip file that exists.".into());
    }
    let hash = sha256_file(file).map_err(|e| e.to_string())?;
    if !expected.trim().eq_ignore_ascii_case(&hash) {
        return Err("Blocked: SHA-256 does not match the published value.".into());
    }
    let adb = find("adb").ok_or("adb was not found")?;
    let devices = sideload_devices(&run(adb.clone(), &["devices", "-l"], 10)?);
    let [(serial, _)] = devices.as_slice() else { return Err("Put exactly one phone in sideload mode.".into()) };
    let package = path.trim().to_string();
    let metadata = crate::detect::zip_member(&package, "META-INF/com/android/metadata")?;
    let request = Request { serial: serial.clone(), kind: OpKind::Sideload,
        authorization: Some(authorization.into()), confirmation: Some(confirmation.trim().into()) };
    match engine.run(&Ota { adb, package, metadata }, &request) {
        Err(crate::Error::Failed(m)) if m == UNCONFIRMED => Ok(m),
        Err(e) => Err(format!("{e:?}")),
        Ok(_) => Ok("Done".into()),
    }
}

//! Pixel flashing, iPhone update and backup restore. None has run on real hardware.
use crate::{detect::*, firmware, ipsw, sideload::SWITCH, Adapter, Device, Engine, OpKind, Request};
use std::{fs, path::Path};

const UNCONFIRMED: &str = "Unconfirmed: commands finished. Check the device.";

struct Job<'a> {
    device: (String, String),
    check: &'a dyn Fn() -> Result<(), String>,
    work: &'a dyn Fn() -> Result<(), String>,
}
impl Adapter for Job<'_> {
    fn simulated(&self) -> bool { false }
    fn identify(&self, _: &str) -> Result<Device, String> {
        Ok(Device { serial: self.device.0.clone(), model: self.device.1.clone() })
    }
    fn validate(&self, _: OpKind, _: &Device) -> Result<(), String> { (self.check)() }
    fn execute(&self, _: OpKind, _: &Device) -> Result<(), String> { (self.work)() }
    fn verify(&self, _: OpKind, _: &Device) -> Result<(), String> { Err(UNCONFIRMED.into()) }
}

fn submit(engine: &Engine, job: Job, kind: OpKind, authorization: &str, confirmation: &str) -> Result<String, String> {
    let request = Request { serial: job.device.0.clone(), kind,
        authorization: Some(authorization.into()), confirmation: Some(confirmation.trim().into()) };
    match engine.run(&job, &request) {
        Err(crate::Error::Failed(m)) if m == UNCONFIRMED => Ok(m),
        Err(e) => Err(format!("{e:?}")),
        Ok(_) => Ok("Done".into()),
    }
}

fn unlocked() -> Result<(), String> {
    if cfg!(debug_assertions) && std::env::var(SWITCH).as_deref() == Ok("1") { Ok(()) }
    else { Err("Locked because it is untested. See documentation/testing.md.".into()) }
}

/// Picks bootloader, radio and system image from a factory zip listing.
pub fn factory_parts(listing: &str) -> Option<[Option<String>; 3]> {
    let find = |prefix: &str| listing.lines().find(|l| {
        let name = l.rsplit('/').next().unwrap_or("");
        !l.contains("..") && !l.starts_with('/') && name.starts_with(prefix)
    }).map(String::from);
    let image = find("image-").filter(|n| n.ends_with(".zip"))?;
    Some([find("bootloader-"), find("radio-"), Some(image)])
}

/// Flashes a Pixel without wiping data.
pub fn flash_pixel(engine: &Engine, path: &str, sha: &str, authorization: &str, confirmation: &str) -> Result<String, String> {
    unlocked()?;
    if cfg!(windows) { return Err("Flashing is only written for macOS and Linux.".into()); }
    let report = firmware::check(path, sha)?;
    if !report.problems.is_empty() { return Err(report.problems.join(" ")); }
    let fastboot = find("fastboot").ok_or("fastboot was not found")?;
    let devices = parse_list(&run(fastboot.clone(), &["devices"], 10)?);
    let [(serial, _)] = devices.as_slice() else { return Err("Connect exactly one Fastboot phone.".into()) };
    let fb = |args: &[&str], secs| {
        let mut all = vec!["-s", serial.as_str()];
        all.extend_from_slice(args);
        capture(fastboot.clone(), &all, secs, true)
    };
    let check = || match crate::diagnose::field(&fb(&["getvar", "unlocked"], 10)?, "unlocked").as_str() {
        "yes" => Ok(()),
        _ => Err("The bootloader is locked. Use an official OTA instead.".into()),
    };
    let work = || {
        let dir = std::env::temp_dir().join(format!("suite-flash-{}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let out = dir.to_str().ok_or("Bad temporary folder")?;
        let unzip = |args: &[&str]| run("/usr/bin/unzip".into(), args, 900);
        let parts = factory_parts(&unzip(&["-Z1", path.trim()])?).ok_or("No system image in this zip")?;
        for (i, member) in parts.iter().enumerate() {
            let Some(member) = member else { continue };
            unzip(&["-o", "-j", path.trim(), member, "-d", out])?;
            let file = dir.join(member.rsplit('/').next().unwrap_or(""));
            let file = file.to_str().ok_or("Bad file name")?;
            if i == 2 {
                fb(&["update", file], 1800)?;
            } else {
                fb(&["flash", if i == 0 { "bootloader" } else { "radio" }, file], 300)?;
                fb(&["reboot-bootloader"], 60)?;
            }
        }
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    };
    let job = Job { device: (serial.clone(), report.codename.unwrap_or_default()), check: &check, work: &work };
    submit(engine, job, OpKind::Flash, authorization, confirmation)
}

/// Restores an iPhone with idevicerestore. Erases only when `erase` is true.
pub fn update_ios(engine: &Engine, path: &str, product: &str, erase: bool, authorization: &str, confirmation: &str) -> Result<String, String> {
    unlocked()?;
    let tool = find("idevicerestore").ok_or("idevicerestore is not installed. Use Finder instead.")?;
    if !ipsw::inspect(path, product)?.compatible { return Err("Blocked: the IPSW does not list this model.".into()); }
    let apple: Vec<_> = scan().devices.into_iter()
        .filter(|d| ["Normal", "Recovery", "DFU"].contains(&d.mode.as_str())).collect();
    let [device] = apple.as_slice() else { return Err("Connect exactly one Apple device.".into()) };
    let check = || Ok(());
    let mut args = if erase { vec!["-e"] } else { Vec::new() };
    args.push(path.trim());
    let work = || run(tool.clone(), &args, 3600).map(|_| ());
    let job = Job { device: (device.serial.clone(), product.trim().into()), check: &check, work: &work };
    submit(engine, job, if erase { OpKind::FactoryReset } else { OpKind::IosUpdate }, authorization, confirmation)
}

/// Copies a backup into a new folder on the phone, so nothing is overwritten.
pub fn restore_backup(engine: &Engine, path: &str, authorization: &str, confirmation: &str) -> Result<String, String> {
    let dir = Path::new(path.trim());
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if !dir.is_absolute() || !dir.is_dir() || !name.starts_with("backup-")
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("Choose a backup- folder made by this app.".into());
    }
    let adb = find("adb").ok_or("adb was not found")?;
    let devices = parse_list(&run(adb.clone(), &["devices"], 10)?);
    let [(serial, _)] = devices.as_slice() else { return Err("Connect exactly one Android phone.".into()) };
    let stamp = std::time::UNIX_EPOCH.elapsed().map_err(|e| e.to_string())?.as_secs();
    let target = format!("/sdcard/Restored-{stamp}-{name}");
    let check = || Ok(());
    let work = || run(adb.clone(), &["-s", serial, "push", path.trim(), &target], 3600).map(|_| ());
    let job = Job { device: (serial.clone(), "Android (backup restore)".into()), check: &check, work: &work };
    submit(engine, job, OpKind::BackupRestore, authorization, confirmation)
}

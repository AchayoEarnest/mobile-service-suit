//! Read-only device detection. Nothing here writes to a device.
use serde::Serialize;
use serde_json::Value;
use std::{io::Read, path::PathBuf, process::{Command, Stdio}, thread, time::{Duration, Instant}};

#[derive(Serialize, Debug, PartialEq)]
pub struct Detected { pub serial: String, pub name: String, pub mode: String, pub os: String }

#[derive(Serialize, Default)]
pub struct Scan { pub devices: Vec<Detected>, pub notes: Vec<String> }

/// `adb devices` and `fastboot devices` output as (serial, state) pairs.
pub fn parse_list(out: &str) -> Vec<(String, String)> {
    out.lines()
        .filter(|l| !l.starts_with('*') && !l.starts_with("List of"))
        .filter_map(|l| {
            let mut p = l.split_whitespace();
            Some((p.next()?.to_string(), p.next()?.to_string()))
        })
        .collect()
}

pub fn prop(out: &str, key: &str) -> String {
    let start = format!("[{key}]: [");
    out.lines().find_map(|l| l.strip_prefix(&start)?.strip_suffix(']'))
        .unwrap_or("").to_string()
}

/// Apple devices from `system_profiler SPUSBDataType -json` (macOS).
pub fn parse_apple(json: &str) -> Vec<Detected> {
    fn walk(v: &Value, found: &mut Vec<Detected>) {
        if let Some(items) = v.as_array() {
            items.iter().for_each(|i| walk(i, found));
            return;
        }
        let text = |k: &str| v[k].as_str().unwrap_or("").to_lowercase();
        let vendor = text("vendor_id");
        let name = v["_name"].as_str().unwrap_or("");
        if vendor.contains("apple_vendor") || vendor.starts_with("0x05ac") {
            let id = text("product_id");
            let mode = if id.starts_with("0x1281") { Some("Recovery") }
                else if id.starts_with("0x1227") { Some("DFU") }
                else if ["iPhone", "iPad", "iPod"].iter().any(|n| name.starts_with(n)) { Some("Normal") }
                else { None };
            if let Some(mode) = mode {
                found.push(Detected {
                    serial: crate::mask(v["serial_num"].as_str().unwrap_or("")),
                    name: name.into(), mode: mode.into(), os: String::new(),
                });
            }
        }
        for key in ["SPUSBDataType", "_items"] {
            if !v[key].is_null() { walk(&v[key], found); }
        }
    }
    let mut found = Vec::new();
    if let Ok(v) = serde_json::from_str(json) { walk(&v, &mut found); }
    found
}

/// Apps opened from Finder have a short PATH, so check the usual install folders too.
pub(crate) fn find(tool: &str) -> Option<PathBuf> {
    let file = format!("{tool}{}", std::env::consts::EXE_SUFFIX);
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    dirs.extend(["/usr/local/bin", "/opt/homebrew/bin"].map(PathBuf::from));
    for (var, sub) in [("ANDROID_HOME", "platform-tools"), ("LOCALAPPDATA", "Android/Sdk/platform-tools")] {
        if let Some(base) = std::env::var_os(var) { dirs.push(PathBuf::from(base).join(sub)); }
    }
    dirs.into_iter().filter(|d| d.is_absolute()).map(|d| d.join(&file)).find(|p| p.is_file())
}

/// Runs a program without a shell and gives up after `secs` seconds.
pub(crate) fn run(program: PathBuf, args: &[&str], secs: u64) -> Result<String, String> {
    capture(program, args, secs, false)
}

/// `use_stderr` reads stderr instead, which is where `fastboot getvar` answers.
pub(crate) fn capture(program: PathBuf, args: &[&str], secs: u64, use_stderr: bool) -> Result<String, String> {
    let pick = |wanted: bool| if wanted { Stdio::piped() } else { Stdio::null() };
    let mut child = Command::new(program).args(args)
        .stdin(Stdio::null()).stdout(pick(!use_stderr)).stderr(pick(use_stderr))
        .spawn().map_err(|e| e.to_string())?;
    let mut pipe: Box<dyn Read + Send> = if use_stderr {
        Box::new(child.stderr.take().ok_or("no output")?)
    } else {
        Box::new(child.stdout.take().ok_or("no output")?)
    };
    let reader = thread::spawn(move || {
        let mut s = String::new();
        pipe.read_to_string(&mut s).map(|_| s)
    });
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if !status.success() { return Err(format!("exited with {status}")); }
            break;
        }
        if Instant::now() > end {
            let _ = child.kill();
            let _ = child.wait();
            return Err("timed out".into());
        }
        thread::sleep(Duration::from_millis(50));
    }
    // The adb server can keep the pipe open, so do not wait on the reader forever.
    while !reader.is_finished() {
        if Instant::now() > end { return Err("timed out reading output".into()); }
        thread::sleep(Duration::from_millis(20));
    }
    reader.join().map_err(|_| "read failed")?.map_err(|e| e.to_string())
}

pub fn scan() -> Scan {
    let mut scan = Scan::default();
    for tool in ["adb", "fastboot"] {
        let Some(path) = find(tool) else {
            scan.notes.push(format!("{tool} was not found. Install Android Platform Tools."));
            continue;
        };
        let out = match run(path.clone(), &["devices"], 10) {
            Ok(out) => out,
            Err(e) => { scan.notes.push(format!("{tool}: {e}")); continue; }
        };
        for (serial, state) in parse_list(&out) {
            let mut d = Detected { serial: crate::mask(&serial), name: "Android device".into(),
                mode: if tool == "adb" { format!("ADB: {state}") } else { "Fastboot".into() },
                os: String::new() };
            if tool == "adb" && state == "device" {
                if let Ok(p) = run(path.clone(), &["-s", &serial, "shell", "getprop"], 10) {
                    d.name = format!("{} {}", prop(&p, "ro.product.manufacturer"), prop(&p, "ro.product.model"));
                    d.os = format!("Android {}", prop(&p, "ro.build.version.release"));
                }
            }
            if state == "unauthorized" {
                scan.notes.push("Unlock the phone and accept the USB debugging prompt.".into());
            }
            scan.devices.push(d);
        }
    }
    if cfg!(target_os = "macos") {
        match run("/usr/sbin/system_profiler".into(), &["SPUSBDataType", "-json"], 15) {
            Ok(out) => scan.devices.extend(parse_apple(&out)),
            Err(e) => scan.notes.push(format!("Apple device check failed: {e}")),
        }
    } else {
        scan.notes.push("Apple device detection currently works on macOS only.".into());
    }
    scan
}

/// Reads one file from a zip. macOS and Linux have unzip; Windows ships tar.
pub(crate) fn zip_member(file: &str, member: &str) -> Result<String, String> {
    let (tool, flag): (PathBuf, &str) = if cfg!(windows) {
        (PathBuf::from(r"C:\Windows\System32\tar.exe"), "-xOf")
    } else {
        ("/usr/bin/unzip".into(), "-p")
    };
    run(tool, &[flag, file, member], 60).map_err(|e| format!("Could not read {member}: {e}"))
}

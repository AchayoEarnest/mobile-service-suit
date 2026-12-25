//! Read-only Android diagnostics. No command here changes a device.
use crate::detect::{capture, find, parse_list, prop, run};
use serde::Serialize;

#[derive(Serialize)]
pub struct Section { pub title: String, pub items: Vec<(String, String)> }

fn item(label: &str, value: impl Into<String>) -> (String, String) {
    let v: String = value.into();
    (label.into(), if v.trim().is_empty() { "Not reported".into() } else { v.trim().into() })
}

/// A `key: value` line, as printed by `dumpsys battery` and `fastboot getvar`.
pub fn field(out: &str, key: &str) -> String {
    out.lines().find_map(|l| {
        let (k, v) = l.trim().split_once(':')?;
        (k == key).then(|| v.trim().to_string())
    }).unwrap_or_default()
}

/// Reads the data line of `df -k /data`.
pub fn storage(df: &str) -> String {
    let cols: Vec<&str> = df.lines().last().unwrap_or("").split_whitespace().collect();
    let gb = |s: &str| s.parse::<f64>().ok().map(|kb| kb / 1_048_576.0);
    match (cols.get(1).and_then(|s| gb(s)), cols.get(3).and_then(|s| gb(s))) {
        (Some(total), Some(free)) => format!("{free:.1} GB free of {total:.1} GB"),
        _ => String::new(),
    }
}

pub fn advice(state: &str) -> &'static str {
    match state {
        "device" => "Connected and authorised",
        "unauthorized" => "Unlock the phone and accept the USB debugging prompt",
        "offline" => "Reconnect the cable, then turn USB debugging off and on",
        "recovery" => "In recovery mode",
        "sideload" => "Waiting for a sideload package",
        _ => "Unrecognised state: reconnect the device",
    }
}

pub fn report() -> Vec<Section> {
    let mut sections = Vec::new();
    let mut tools = Vec::new();
    for tool in ["adb", "fastboot"] {
        let version = find(tool).map(|p| run(p, &["--version"], 10));
        tools.push(item(tool, match version {
            Some(Ok(v)) => v.lines().take(2).collect::<Vec<_>>().join(", "),
            Some(Err(e)) => format!("Failed: {e}"),
            None => "Not found. Install Android Platform Tools.".into(),
        }));
    }
    sections.push(Section { title: "Tools".into(), items: tools });

    let mut count = 0;
    if let Some(adb) = find("adb") {
        for (serial, state) in parse_list(&run(adb.clone(), &["devices"], 10).unwrap_or_default()) {
            count += 1;
            let shell = |args: &[&str]| {
                let mut all = vec!["-s", serial.as_str(), "shell"];
                all.extend_from_slice(args);
                run(adb.clone(), &all, 10).unwrap_or_default()
            };
            let mut items = vec![item("Connection", advice(&state))];
            if state == "device" {
                let p = shell(&["getprop"]);
                let battery = shell(&["dumpsys", "battery"]);
                let level = field(&battery, "level");
                let temp = field(&battery, "temperature").parse::<f64>().ok();
                items.extend([
                    item("Model", prop(&p, "ro.product.model")),
                    item("Android version", prop(&p, "ro.build.version.release")),
                    item("Security patch", prop(&p, "ro.build.version.security_patch")),
                    item("Boot completed", match prop(&p, "sys.boot_completed").as_str() {
                        "1" => "Yes", "" => "", _ => "No" }),
                    item("Bootloader locked", match prop(&p, "ro.boot.flash.locked").as_str() {
                        "1" => "Yes", "0" => "No", _ => "" }),
                    item("Verified boot", prop(&p, "ro.boot.verifiedbootstate")),
                    item("Battery level", if level.is_empty() { level } else { format!("{level}%") }),
                    item("Battery temperature",
                        temp.map(|t| format!("{:.1} °C", t / 10.0)).unwrap_or_default()),
                    item("Data storage", storage(&shell(&["df", "-k", "/data"]))),
                ]);
            }
            sections.push(Section { title: format!("ADB device {count}"), items });
        }
    }
    if let Some(fastboot) = find("fastboot") {
        for (serial, _) in parse_list(&run(fastboot.clone(), &["devices"], 10).unwrap_or_default()) {
            count += 1;
            let var = |name: &str| field(&capture(fastboot.clone(),
                &["-s", &serial, "getvar", name], 10, true).unwrap_or_default(), name);
            sections.push(Section { title: format!("Fastboot device {count}"), items: vec![
                item("Product", var("product")),
                item("Bootloader unlocked", var("unlocked")),
                item("Current slot", var("current-slot")),
            ]});
        }
    }
    if count == 0 {
        sections.push(Section { title: "Devices".into(), items: vec![item("Android",
            "None found. Check the data cable, USB debugging and the on-screen prompt.")] });
    }
    sections
}

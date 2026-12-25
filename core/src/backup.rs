//! Copies shared Android folders to this computer. Nothing is written to the phone.
use crate::detect::{find, parse_list, prop, run};
use serde::Serialize;
use std::{fs, path::Path, sync::Mutex};

const FOLDERS: [&str; 6] = ["DCIM", "Pictures", "Download", "Documents", "Movies", "Music"];

#[derive(Serialize)]
pub struct Folder { pub name: String, pub on_phone: usize, pub copied: usize }

#[derive(Serialize)]
pub struct Backup { pub path: String, pub complete: bool, pub folders: Vec<Folder> }

pub fn count_files(dir: &Path) -> usize {
    fs::read_dir(dir).map(|entries| entries.flatten().map(|e| match e.file_type() {
        Ok(t) if t.is_dir() => count_files(&e.path()),
        Ok(t) if t.is_file() => 1,
        _ => 0,
    }).sum()).unwrap_or(0)
}

/// Complete only if something was found and no folder is short of files.
pub fn is_complete(folders: &[Folder]) -> bool {
    !folders.is_empty() && folders.iter().all(|f| f.copied >= f.on_phone)
}

pub fn android(db: &Mutex<crate::db::Db>, root: &Path, authorization: &str) -> Result<Backup, String> {
    if authorization.trim().is_empty() { return Err("Enter who authorised this backup.".into()); }
    let adb = find("adb").ok_or("adb was not found")?;
    let devices = parse_list(&run(adb.clone(), &["devices"], 10)?);
    let [(serial, state)] = devices.as_slice() else { return Err("Connect exactly one Android phone.".into()) };
    if state != "device" { return Err("Unlock the phone and allow USB debugging.".into()); }
    let shell = |cmd: &str| run(adb.clone(), &["-s", serial, "shell", cmd], 120);
    let model = prop(&shell("getprop")?, "ro.product.model");

    let stamp = std::time::UNIX_EPOCH.elapsed().map_err(|e| e.to_string())?.as_secs();
    let dest = root.join(format!("backup-{stamp}"));
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;

    let mut folders = Vec::new();
    // Folder names are fixed above, so no outside text reaches the phone's shell.
    for name in FOLDERS {
        let listing = shell(&format!("if [ -d /sdcard/{name} ]; then find /sdcard/{name}/ -type f; fi"))?;
        let on_phone = listing.lines().filter(|l| !l.is_empty()).count();
        if on_phone == 0 { continue; }
        let target = dest.join(name);
        let from = format!("/sdcard/{name}/.");
        let to = target.to_str().ok_or("Unsupported folder path")?;
        fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        // A failed or partial copy shows up in the counts below.
        let _ = run(adb.clone(), &["-s", serial, "pull", "-a", &from, to], 3600);
        folders.push(Folder { name: name.into(), on_phone, copied: count_files(&target) });
    }
    let complete = is_complete(&folders);
    db.lock().map_err(|e| e.to_string())?
        .add_reported(&crate::mask(serial), &model, "Android file backup", authorization.trim(), complete)
        .map_err(|e| e.to_string())?;
    Ok(Backup { path: dest.display().to_string(), complete, folders })
}

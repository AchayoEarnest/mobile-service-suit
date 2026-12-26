//! IPSW checks and the record of a restore done in Finder. This app restores nothing itself.
use crate::detect::{find, run, scan};
use serde::Serialize;
use std::{io::Cursor, path::Path};

#[derive(Serialize, Debug)]
pub struct Ipsw { pub version: String, pub build: String, pub products: Vec<String>, pub compatible: bool }

pub fn read_manifest(xml: &str, product: &str) -> Result<Ipsw, String> {
    let value = plist::Value::from_reader(Cursor::new(xml.as_bytes())).map_err(|e| e.to_string())?;
    let dict = value.as_dictionary().ok_or("Unexpected BuildManifest")?;
    let text = |k: &str| dict.get(k).and_then(|v| v.as_string()).unwrap_or("").to_string();
    let products: Vec<String> = dict.get("SupportedProductTypes").and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_string().map(Into::into)).collect()).unwrap_or_default();
    // Blocks unless the identifier is listed exactly.
    let compatible = products.iter().any(|p| p == product.trim());
    Ok(Ipsw { version: text("ProductVersion"), build: text("ProductBuildVersion"), products, compatible })
}

pub fn inspect(path: &str, product: &str) -> Result<Ipsw, String> {
    let path = Path::new(path.trim());
    let file = path.to_str().filter(|p| p.to_lowercase().ends_with(".ipsw") && path.is_absolute() && path.is_file())
        .ok_or("Choose an .ipsw file that exists.")?;
    let xml = crate::detect::zip_member(file, "BuildManifest.plist")?;
    read_manifest(&xml, product)
}

/// The model identifier, only if libimobiledevice happens to be installed.
pub fn connected_product() -> Option<String> {
    let out = run(find("ideviceinfo")?, &["-k", "ProductType"], 10).ok()?;
    Some(out.trim().to_string()).filter(|s| !s.is_empty())
}

/// Saves what the technician reports, after confirming which device is connected.
pub fn record(db: &std::sync::Mutex<crate::db::Db>, product: &str, authorization: &str, succeeded: bool) -> Result<(), String> {
    if authorization.trim().is_empty() || product.trim().is_empty() {
        return Err("Model identifier and authorisation are required.".into());
    }
    let apple: Vec<_> = scan().devices.into_iter()
        .filter(|d| ["Normal", "Recovery", "DFU"].contains(&d.mode.as_str())).collect();
    let [device] = apple.as_slice() else { return Err("Connect exactly one Apple device.".into()) };
    if succeeded && device.mode != "Normal" {
        return Err(format!("The device is still in {} mode, so success cannot be recorded.", device.mode));
    }
    db.lock().map_err(|e| e.to_string())?
        .add_reported(&device.serial, product.trim(), "iOS restore (reported)", authorization.trim(), succeeded)
        .map_err(|e| e.to_string())
}

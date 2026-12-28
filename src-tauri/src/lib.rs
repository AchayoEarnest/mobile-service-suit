use suite_core::{db::{Db, Record, Stats}, Engine};
use tauri::{Manager, State};

#[tauri::command]
fn history(engine: State<Engine>) -> Result<Vec<Record>, String> {
    engine.db.lock().map_err(|e| e.to_string())?.history().map_err(|e| e.to_string())
}

#[tauri::command]
fn stats(engine: State<Engine>) -> Result<Stats, String> {
    engine.db.lock().map_err(|e| e.to_string())?.stats().map_err(|e| e.to_string())
}

// async keeps the window responsive while the tools run
#[tauri::command]
async fn scan_devices() -> suite_core::detect::Scan {
    suite_core::detect::scan()
}

#[tauri::command]
async fn diagnose() -> Vec<suite_core::diagnose::Section> {
    suite_core::diagnose::report()
}

#[tauri::command]
async fn check_firmware(path: String, expected: String) -> Result<suite_core::firmware::Check, String> {
    tauri::async_runtime::spawn_blocking(move || suite_core::firmware::check(&path, &expected))
        .await.map_err(|e| e.to_string())?
}

/// Writes a report into the Downloads folder and returns its path.
#[tauri::command]
fn export_report(app: tauri::AppHandle, engine: State<Engine>, format: String) -> Result<String, String> {
    let rows = engine.db.lock().map_err(|e| e.to_string())?.all().map_err(|e| e.to_string())?;
    let bytes = match format.as_str() {
        "csv" => suite_core::export::csv(&rows).into_bytes(),
        "pdf" => suite_core::export::pdf(&rows),
        _ => return Err("Unknown format".into()),
    };
    let stamp = std::time::UNIX_EPOCH.elapsed().map_err(|e| e.to_string())?.as_millis();
    let path = app.path().download_dir().map_err(|e| e.to_string())?
        .join(format!("service-report-{stamp}.{format}"));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

use suite_core::library::{self, Entry};

#[tauri::command]
fn list_firmware(engine: State<Engine>) -> Result<Vec<Entry>, String> {
    engine.db.lock().map_err(|e| e.to_string())?.firmware().map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_firmware(engine: State<'_, Engine>, entry: Entry, expected: String) -> Result<(), String> {
    let entry = tauri::async_runtime::spawn_blocking(move || library::prepare(entry, &expected))
        .await.map_err(|e| e.to_string())??;
    engine.db.lock().map_err(|e| e.to_string())?.add_firmware(&entry)
        .map_err(|e| if e.to_string().contains("UNIQUE") { "This file is already in the library.".into() }
            else { e.to_string() })
}

#[tauri::command]
async fn verify_firmware(engine: State<'_, Engine>, id: i64) -> Result<String, String> {
    let entry = list_firmware(engine)?.into_iter().find(|e| e.id == id).ok_or("Entry not found")?;
    tauri::async_runtime::spawn_blocking(move || library::integrity(&entry).to_string())
        .await.map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_firmware(engine: State<Engine>, id: i64) -> Result<(), String> {
    engine.db.lock().map_err(|e| e.to_string())?.remove_firmware(id).map_err(|e| e.to_string())
}

use suite_core::ipsw;

#[tauri::command]
async fn inspect_ipsw(path: String, product: String) -> Result<ipsw::Ipsw, String> {
    ipsw::inspect(&path, &product)
}

#[tauri::command]
async fn apple_product() -> Option<String> {
    ipsw::connected_product()
}

#[tauri::command]
async fn record_restore(engine: State<'_, Engine>, product: String, authorization: String, succeeded: bool) -> Result<(), String> {
    ipsw::record(&engine.db, &product, &authorization, succeeded)
}

#[tauri::command]
async fn backup_android(app: tauri::AppHandle, authorization: String) -> Result<suite_core::backup::Backup, String> {
    let root = app.path().document_dir().map_err(|e| e.to_string())?.join("service-backups");
    tauri::async_runtime::spawn_blocking(move || {
        suite_core::backup::android(&app.state::<Engine>().db, &root, &authorization)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn sideload_ota(app: tauri::AppHandle, path: String, expected: String, authorization: String, confirmation: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        suite_core::sideload::install(&app.state::<Engine>(), &path, &expected, &authorization, &confirmation)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn advanced(app: tauri::AppHandle, action: String, path: String, extra: String, authorization: String, confirmation: String) -> Result<String, String> {
    use suite_core::advanced as a;
    tauri::async_runtime::spawn_blocking(move || {
        let e = app.state::<Engine>();
        match action.as_str() {
            "flash_pixel" => a::flash_pixel(&e, &path, &extra, &authorization, &confirmation),
            "update_ios" => a::update_ios(&e, &path, &extra, false, &authorization, &confirmation),
            "erase_ios" => a::update_ios(&e, &path, &extra, true, &authorization, &confirmation),
            "restore_backup" => a::restore_backup(&e, &path, &authorization, &confirmation),
            _ => Err("Unknown action".into()),
        }
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn signing_status(product: String, build: String) -> Result<String, String> {
    suite_core::signing::status(&product, &build)
}

#[tauri::command]
fn list_jobs(engine: State<Engine>) -> Result<Vec<suite_core::jobs::Job>, String> {
    engine.db.lock().map_err(|e| e.to_string())?.jobs().map_err(|e| e.to_string())
}

#[tauri::command]
fn add_job(engine: State<Engine>, customer: String, phone: String, device: String, fault: String) -> Result<i64, String> {
    engine.db.lock().map_err(|e| e.to_string())?.add_job(&customer, &phone, &device, &fault)
}

#[tauri::command]
fn update_job(engine: State<Engine>, id: i64, status: String, notes: String) -> Result<(), String> {
    engine.db.lock().map_err(|e| e.to_string())?.update_job(id, &status, &notes)
}

#[tauri::command]
fn job_receipt(app: tauri::AppHandle, engine: State<Engine>, id: i64) -> Result<String, String> {
    let jobs = engine.db.lock().map_err(|e| e.to_string())?.jobs().map_err(|e| e.to_string())?;
    let job = jobs.into_iter().find(|j| j.id == id).ok_or("Job not found")?;
    let stamp = std::time::UNIX_EPOCH.elapsed().map_err(|e| e.to_string())?.as_millis();
    let path = app.path().download_dir().map_err(|e| e.to_string())?
        .join(format!("receipt-{}-{stamp}.pdf", job.reference));
    std::fs::write(&path, suite_core::export::receipt(&job)).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

/// Development builds only. Release builds refuse to simulate a device.
#[tauri::command]
fn run_mock(engine: State<Engine>) -> Result<i64, String> {
    if !cfg!(debug_assertions) { return Err("Mock devices are disabled in release builds".into()); }
    let req = suite_core::Request { serial: "MOCK1234".into(), kind: suite_core::OpKind::ReadInfo,
        authorization: None, confirmation: None };
    engine.run(&suite_core::mock::MockAdapter::default(), &req).map_err(|e| format!("{e:?}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = Db::open(&dir.join("history.db").to_string_lossy())?;
            app.manage(Engine::new(db));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![history, stats, run_mock, scan_devices, diagnose, check_firmware, export_report,
            list_firmware, add_firmware, verify_firmware, remove_firmware,
            inspect_ipsw, apple_product, record_restore, backup_android, sideload_ota, advanced, signing_status, list_jobs, add_job, update_job, job_receipt])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

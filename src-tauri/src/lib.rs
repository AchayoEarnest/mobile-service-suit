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
        .invoke_handler(tauri::generate_handler![history, stats, run_mock, scan_devices, diagnose, check_firmware, export_report])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

//! Local firmware library. Files stay where they are; only their details are stored.
use crate::{db::Db, firmware::sha256_file};
use rusqlite::{params, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Entry {
    #[serde(default)] pub id: i64,
    pub manufacturer: String, pub model: String, pub region: String, pub version: String,
    pub source: String, pub path: String,
    #[serde(default)] pub sha256: String,
    /// True only when the file matched a published hash at import.
    #[serde(default)] pub published: bool,
}

/// Checks the details and hashes the file. Does not touch the database.
pub fn prepare(mut e: Entry, expected: &str) -> std::result::Result<Entry, String> {
    if [&e.manufacturer, &e.model, &e.version, &e.source].iter().any(|v| v.trim().is_empty()) {
        return Err("Manufacturer, model, version and source are required.".into());
    }
    let path = Path::new(&e.path);
    let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
    if !["zip", "ipsw", "img", "tar", "md5"].contains(&ext.as_str()) || !path.is_file() {
        return Err("Choose a .zip, .ipsw, .img, .tar or .md5 file that exists.".into());
    }
    e.sha256 = sha256_file(path).map_err(|x| x.to_string())?;
    let expected = expected.trim();
    if !expected.is_empty() && !expected.eq_ignore_ascii_case(&e.sha256) {
        return Err("SHA-256 does not match the published value. Not added.".into());
    }
    e.published = !expected.is_empty();
    Ok(e)
}

/// "intact", "changed" or "missing", compared with the hash recorded at import.
pub fn integrity(e: &Entry) -> &'static str {
    match sha256_file(Path::new(&e.path)) {
        Ok(h) if h == e.sha256 => "intact",
        Ok(_) => "changed",
        Err(_) => "missing",
    }
}

impl Db {
    fn library_table(&self) -> Result<()> {
        self.0.execute_batch("CREATE TABLE IF NOT EXISTS firmware(
            id INTEGER PRIMARY KEY, manufacturer TEXT, model TEXT, region TEXT, version TEXT,
            source TEXT, path TEXT, sha256 TEXT NOT NULL UNIQUE, published INTEGER)")
    }
    pub fn add_firmware(&self, e: &Entry) -> Result<()> {
        self.library_table()?;
        self.0.execute("INSERT INTO firmware(manufacturer,model,region,version,source,path,sha256,published)
            VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![e.manufacturer, e.model, e.region, e.version, e.source, e.path, e.sha256, e.published])?;
        Ok(())
    }
    pub fn firmware(&self) -> Result<Vec<Entry>> {
        self.library_table()?;
        let mut q = self.0.prepare("SELECT id,manufacturer,model,region,version,source,path,sha256,published
            FROM firmware ORDER BY manufacturer, model, version")?;
        let rows = q.query_map([], |r| Ok(Entry {
            id: r.get(0)?, manufacturer: r.get(1)?, model: r.get(2)?, region: r.get(3)?, version: r.get(4)?,
            source: r.get(5)?, path: r.get(6)?, sha256: r.get(7)?, published: r.get(8)?,
        }))?;
        rows.collect()
    }
    pub fn remove_firmware(&self, id: i64) -> Result<()> {
        self.0.execute("DELETE FROM firmware WHERE id=?1", [id])?;
        Ok(())
    }
}

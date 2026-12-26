use crate::{mask, Device, Request};
use rusqlite::{params, Connection, Result};
use serde::Serialize;

pub struct Db(pub(crate) Connection);

/// Success and failure counts cover real devices only.
#[derive(Serialize, Debug, PartialEq)]
pub struct Stats { pub succeeded: i64, pub failed: i64, pub simulated: i64 }

#[derive(Serialize)]
pub struct Record {
    pub id: i64, pub serial: String, pub model: String, pub operation: String,
    pub status: String, pub error: Option<String>, pub simulated: bool, pub started_at: String,
}

impl Db {
    pub fn open(path: &str) -> Result<Self> { Self::init(Connection::open(path)?) }
    pub fn memory() -> Result<Self> { Self::init(Connection::open_in_memory()?) }
    fn init(c: Connection) -> Result<Self> {
        c.execute_batch("CREATE TABLE IF NOT EXISTS operations(
            id INTEGER PRIMARY KEY, serial TEXT NOT NULL, model TEXT NOT NULL,
            operation TEXT NOT NULL, authorization TEXT, status TEXT NOT NULL,
            error TEXT, simulated INTEGER NOT NULL,
            started_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, finished_at TEXT);")?;
        Ok(Db(c))
    }
    pub(crate) fn start(&self, d: &Device, r: &Request, simulated: bool) -> Result<i64> {
        self.0.execute(
            "INSERT INTO operations(serial,model,operation,authorization,status,simulated)
             VALUES(?1,?2,?3,?4,'running',?5)",
            params![mask(&d.serial), d.model, format!("{:?}", r.kind), r.authorization, simulated])?;
        Ok(self.0.last_insert_rowid())
    }
    pub(crate) fn finish(&self, id: i64, error: Option<&String>) -> Result<()> {
        let status = match error {
            None => "succeeded",
            Some(e) if e.starts_with("Unconfirmed") => "unconfirmed",
            Some(_) => "failed",
        };
        self.0.execute(
            "UPDATE operations SET status=?2, error=?3, finished_at=CURRENT_TIMESTAMP WHERE id=?1",
            params![id, status, error])?;
        Ok(())
    }
    pub(crate) fn add_reported(&self, masked: &str, model: &str, operation: &str, authorization: &str, ok: bool) -> Result<()> {
        self.0.execute("INSERT INTO operations(serial,model,operation,authorization,status,simulated,finished_at)
            VALUES(?1,?2,?5,?3,?4,0,CURRENT_TIMESTAMP)",
            params![masked, model, authorization, if ok { "succeeded" } else { "failed" }, operation])?;
        Ok(())
    }
    pub fn stats(&self) -> Result<Stats> {
        self.0.query_row("SELECT
            COUNT(CASE WHEN simulated=0 AND status='succeeded' THEN 1 END),
            COUNT(CASE WHEN simulated=0 AND status='failed' THEN 1 END),
            COUNT(CASE WHEN simulated=1 THEN 1 END) FROM operations", [],
            |r| Ok(Stats { succeeded: r.get(0)?, failed: r.get(1)?, simulated: r.get(2)? }))
    }
    pub fn history(&self) -> Result<Vec<Record>> { self.newest(200) }
    /// Every record, for reports.
    pub fn all(&self) -> Result<Vec<Record>> { self.newest(-1) }
    fn newest(&self, limit: i64) -> Result<Vec<Record>> {
        let mut q = self.0.prepare("SELECT id,serial,model,operation,status,error,simulated,started_at
            FROM operations ORDER BY id DESC LIMIT ?1")?;
        let rows = q.query_map([limit], |r| Ok(Record {
            id: r.get(0)?, serial: r.get(1)?, model: r.get(2)?, operation: r.get(3)?,
            status: r.get(4)?, error: r.get(5)?, simulated: r.get(6)?, started_at: r.get(7)?,
        }))?;
        rows.collect()
    }
}

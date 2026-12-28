//! Repair jobs. Customer details stay in the local database.
use crate::db::Db;
use rusqlite::{params, Result};
use serde::Serialize;

pub const STATUSES: [&str; 5] = ["Received", "Diagnosing", "Waiting", "Ready", "Collected"];

#[derive(Serialize)]
pub struct Job {
    pub id: i64, pub reference: String, pub customer: String, pub phone: String, pub device: String,
    pub fault: String, pub status: String, pub notes: String, pub created_at: String,
    /// Operations whose "authorised by" field is exactly this job reference.
    pub work: Vec<String>,
}

impl Db {
    fn jobs_table(&self) -> Result<()> {
        self.0.execute_batch("CREATE TABLE IF NOT EXISTS jobs(
            id INTEGER PRIMARY KEY AUTOINCREMENT, customer TEXT NOT NULL, phone TEXT NOT NULL,
            device TEXT NOT NULL, fault TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'Received',
            notes TEXT NOT NULL DEFAULT '', created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)")
    }
    pub fn add_job(&self, customer: &str, phone: &str, device: &str, fault: &str) -> std::result::Result<i64, String> {
        if [customer, device, fault].iter().any(|v| v.trim().is_empty()) {
            return Err("Customer, device and fault are required.".into());
        }
        self.jobs_table().and_then(|_| self.0.execute(
            "INSERT INTO jobs(customer,phone,device,fault) VALUES(?1,?2,?3,?4)",
            params![customer.trim(), phone.trim(), device.trim(), fault.trim()]))
            .map_err(|e| e.to_string())?;
        Ok(self.0.last_insert_rowid())
    }
    pub fn update_job(&self, id: i64, status: &str, notes: &str) -> std::result::Result<(), String> {
        if !STATUSES.contains(&status) { return Err("Unknown status.".into()); }
        let changed = self.0.execute("UPDATE jobs SET status=?2, notes=?3 WHERE id=?1", params![id, status, notes])
            .map_err(|e| e.to_string())?;
        if changed == 1 { Ok(()) } else { Err("Job not found.".into()) }
    }
    pub fn jobs(&self) -> Result<Vec<Job>> {
        self.jobs_table()?;
        let mut q = self.0.prepare("SELECT id,customer,phone,device,fault,status,notes,created_at
            FROM jobs ORDER BY id DESC")?;
        let mut work = self.0.prepare("SELECT operation || ': ' || status FROM operations
            WHERE authorization=?1 ORDER BY id")?;
        let rows = q.query_map([], |r| Ok(Job {
            id: r.get(0)?, reference: format!("JOB-{:04}", r.get::<_, i64>(0)?), customer: r.get(1)?,
            phone: r.get(2)?, device: r.get(3)?, fault: r.get(4)?, status: r.get(5)?, notes: r.get(6)?,
            created_at: r.get(7)?, work: Vec::new(),
        }))?;
        rows.map(|row| {
            let mut job = row?;
            job.work = work.query_map([&job.reference], |r| r.get(0))?.collect::<Result<_>>()?;
            Ok(job)
        }).collect()
    }
}

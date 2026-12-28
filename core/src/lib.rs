//! Safety engine: identify, validate, confirm, record, execute, verify.
pub mod advanced;
pub mod backup;
pub mod db;
pub mod detect;
pub mod export;
pub mod diagnose;
pub mod firmware;
pub mod ipsw;
pub mod jobs;
pub mod library;
pub mod mock;
pub mod sideload;
pub mod signing;

use serde::Serialize;
use std::{collections::HashSet, sync::Mutex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum OpKind { ReadInfo, Sideload, Flash, FactoryReset, IosUpdate, BackupRestore }
impl OpKind {
    pub fn destructive(self) -> bool { self != OpKind::ReadInfo }
}

pub struct Request {
    pub serial: String,
    pub kind: OpKind,
    /// Who authorised the work, e.g. a job ticket or owner name.
    pub authorization: Option<String>,
    /// The technician types the last 4 characters of the serial.
    pub confirmation: Option<String>,
}

pub struct Device { pub serial: String, pub model: String }

/// One implementation per protocol (ADB, Fastboot, iOS, vendor).
pub trait Adapter {
    fn simulated(&self) -> bool;
    fn identify(&self, serial: &str) -> Result<Device, String>;
    fn validate(&self, kind: OpKind, device: &Device) -> Result<(), String>;
    fn execute(&self, kind: OpKind, device: &Device) -> Result<(), String>;
    fn verify(&self, kind: OpKind, device: &Device) -> Result<(), String>;
}

#[derive(Debug, PartialEq, Serialize)]
pub enum Error { Busy, NotAuthorized, NotConfirmed, Device(String), Failed(String), Database(String) }

pub fn mask(serial: &str) -> String {
    format!("****{}", tail(serial))
}
fn tail(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    c[c.len().saturating_sub(4)..].iter().collect()
}

pub struct Engine { pub db: Mutex<db::Db>, busy: Mutex<HashSet<String>> }

struct Lock<'a>(&'a Mutex<HashSet<String>>, String);
impl Drop for Lock<'_> {
    fn drop(&mut self) {
        if let Ok(mut set) = self.0.lock() { set.remove(&self.1); }
    }
}

impl Engine {
    pub fn new(db: db::Db) -> Self {
        Engine { db: Mutex::new(db), busy: Mutex::default() }
    }

    pub fn run(&self, adapter: &dyn Adapter, req: &Request) -> Result<i64, Error> {
        if !self.busy.lock().unwrap().insert(req.serial.clone()) { return Err(Error::Busy); }
        let _lock = Lock(&self.busy, req.serial.clone());

        let device = adapter.identify(&req.serial).map_err(Error::Device)?;
        if device.serial != req.serial { return Err(Error::Device("serial changed".into())); }
        adapter.validate(req.kind, &device).map_err(Error::Device)?;
        if req.kind.destructive() {
            if req.authorization.as_deref().map_or(true, |a| a.trim().is_empty()) {
                return Err(Error::NotAuthorized);
            }
            if req.confirmation.as_deref() != Some(tail(&device.serial).as_str()) {
                return Err(Error::NotConfirmed);
            }
        }

        // Recorded before execution, so a crash leaves a visible "running" row.
        let db_err = |e: rusqlite::Error| Error::Database(e.to_string());
        let id = self.db.lock().unwrap()
            .start(&device, req, adapter.simulated()).map_err(db_err)?;
        let result = adapter.execute(req.kind, &device)
            .and_then(|_| adapter.verify(req.kind, &device));
        self.db.lock().unwrap().finish(id, result.as_ref().err()).map_err(db_err)?;
        result.map(|_| id).map_err(Error::Failed)
    }
}

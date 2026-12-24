//! Simulated device for tests and development only. History marks it as simulated.
use crate::{Adapter, Device, OpKind};

#[derive(Default)]
pub struct MockAdapter { pub fail_verify: bool }

impl Adapter for MockAdapter {
    fn simulated(&self) -> bool { true }
    fn identify(&self, serial: &str) -> Result<Device, String> {
        if !serial.starts_with("MOCK") { return Err("device not found".into()); }
        Ok(Device { serial: serial.into(), model: "Mock device".into() })
    }
    fn validate(&self, _: OpKind, _: &Device) -> Result<(), String> { Ok(()) }
    fn execute(&self, _: OpKind, _: &Device) -> Result<(), String> { Ok(()) }
    fn verify(&self, _: OpKind, _: &Device) -> Result<(), String> {
        if self.fail_verify { Err("verification failed".into()) } else { Ok(()) }
    }
}

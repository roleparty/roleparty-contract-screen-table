use serde::{Deserialize, Serialize};

pub use roleparty_contract_commons::transport;

pub const PROTOCOL: &[u8] = b"roleparty-screen-table/v1";
pub const PORT: u16 = 7878;
pub const SERVICE_TYPE: &str = "_roleparty-table._udp.local.";
pub const FINGERPRINT_PROPERTY: &str = "fingerprint";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}

pub mod crypto;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct BeaconPing {
    pub id: u64,
    pub ts: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BeaconPong {
    pub id: u64,
    pub cmd: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HelloRequest {
    pub pub_key: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HelloResponse {
    pub pub_key: String,
}

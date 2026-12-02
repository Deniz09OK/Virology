pub mod crypto;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct BeaconPing {
    pub id: u64,
    pub ts: u64,
    /// Payload beacon chiffré (nonce || AES-256-GCM ciphertext), base64.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BeaconPong {
    pub id: u64,
    pub cmd: Option<String>,
}

/// Implant → C2 : échange de clé publique X25519 (32 octets, base64).
#[derive(Debug, Serialize, Deserialize)]
pub struct HelloRequest {
    pub pub_key: String,
}

/// C2 → Implant : clé publique X25519 du serveur (32 octets, base64).
#[derive(Debug, Serialize, Deserialize)]
pub struct HelloResponse {
    pub pub_key: String,
}

use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;
use x25519_dalek::{EphemeralSecret, PublicKey, SharedSecret};

pub const NONCE_LEN: usize = 12;

/// Génère une paire de clés éphémère X25519.
pub fn generate_keypair() -> (EphemeralSecret, PublicKey) {
    let secret = EphemeralSecret::random_from_rng(OsRng);
    let public = PublicKey::from(&secret);
    (secret, public)
}

/// Dérive une clé AES-256-GCM depuis le shared secret X25519 via HKDF-SHA256.
pub fn derive_session_key(shared: SharedSecret) -> Key<Aes256Gcm> {
    let hk = Hkdf::<Sha256>::new(None, shared.as_bytes());
    let mut okm = [0u8; 32];
    hk.expand(b"s0P0wn3d-session-key", &mut okm)
        .expect("hkdf expand");
    Key::<Aes256Gcm>::from(okm)
}

/// Chiffre `plaintext` avec la clé de session. Retourne nonce || ciphertext.
pub fn encrypt(key: &Key<Aes256Gcm>, plaintext: &[u8]) -> Vec<u8> {
    let cipher = Aes256Gcm::new(key);
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from(nonce_bytes);
    let mut out = nonce_bytes.to_vec();
    out.extend(cipher.encrypt(&nonce, plaintext).expect("encrypt"));
    out
}

/// Déchiffre `nonce || ciphertext` avec la clé de session.
pub fn decrypt(key: &Key<Aes256Gcm>, data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < NONCE_LEN {
        return None;
    }
    let (nonce_bytes, ciphertext) = data.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher.decrypt(nonce, ciphertext).ok()
}

//! Bank passwords and other secrets, encrypted on disk.
//!
//! `~/.config/penniwise/secrets.enc` holds `{bank: {KEY: value}}` as JSON, sealed with XChaCha20-Poly1305.
//! The 32-byte key lives in the desktop keyring (`secret-tool`, service "penniwise"); when no keyring
//! answers, in `~/.config/penniwise/secrets.key` (0600). The fetchers get the values as environment
//! variables when they start; the `.env` files keep only settings that are not secret.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::RngCore;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub type Store = BTreeMap<String, BTreeMap<String, String>>;

const MAGIC: &[u8] = b"PWS1";

pub fn dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("penniwise")
}

fn store_path() -> PathBuf {
    std::env::var_os("PENNIWISE_SECRETS").map(PathBuf::from).unwrap_or_else(|| dir().join("secrets.enc"))
}

fn key_file() -> PathBuf {
    dir().join("secrets.key")
}

/// Where the key is kept: "keyring" or "file".
pub fn key_place() -> &'static str {
    if keyring_get().is_some() { "keyring" } else { "file" }
}

fn keyring_get() -> Option<[u8; 32]> {
    if std::env::var_os("PENNIWISE_NO_KEYRING").is_some() {
        return None;
    }
    let out = Command::new("secret-tool").args(["lookup", "service", "penniwise", "key", "secrets"])
        .stderr(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let v = hex::decode(String::from_utf8_lossy(&out.stdout).trim()).ok()?;
    v.try_into().ok()
}

fn keyring_put(key: &[u8; 32]) -> bool {
    if std::env::var_os("PENNIWISE_NO_KEYRING").is_some() {
        return false;
    }
    use std::io::Write;
    let Ok(mut child) = Command::new("secret-tool")
        .args(["store", "--label=pennywise secrets key", "service", "penniwise", "key", "secrets"])
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return false };
    if let Some(mut i) = child.stdin.take() {
        let _ = i.write_all(hex::encode(key).as_bytes());
    }
    child.wait().map(|s| s.success()).unwrap_or(false) && keyring_get() == Some(*key)
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// The key: from the keyring, else the key file; made (and kept in the keyring when it can) the first time.
fn key() -> Result<[u8; 32], String> {
    if let Some(k) = keyring_get() {
        return Ok(k);
    }
    if let Ok(v) = std::fs::read_to_string(key_file()) {
        let k: [u8; 32] = hex::decode(v.trim()).map_err(|e| e.to_string())?.try_into().map_err(|_| "bad key file".to_string())?;
        // move it into the keyring when one is there now, and drop the file
        if keyring_put(&k) {
            let _ = std::fs::remove_file(key_file());
        }
        return Ok(k);
    }
    if store_path().exists() {
        return Err("the secrets key is missing (keyring and key file): the saved bank passwords cannot be read".into());
    }
    let mut k = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut k);
    if !keyring_put(&k) {
        write_private(&key_file(), hex::encode(k).as_bytes())?;
    }
    Ok(k)
}

pub fn seal(key: &[u8; 32], plain: &[u8]) -> Vec<u8> {
    let c = XChaCha20Poly1305::new(key.into());
    let mut n = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut n);
    let ct = c.encrypt(XNonce::from_slice(&n), plain).expect("encrypt");
    [MAGIC, &n[..], &ct[..]].concat()
}

pub fn open(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 4 + 24 || &data[..4] != MAGIC {
        return Err("not a pennywise secrets file".into());
    }
    let c = XChaCha20Poly1305::new(key.into());
    c.decrypt(XNonce::from_slice(&data[4..28]), &data[28..]).map_err(|_| "the secrets file does not open with this key".to_string())
}

pub fn load() -> Result<Store, String> {
    let p = store_path();
    let Ok(data) = std::fs::read(&p) else { return Ok(Store::new()) };
    let plain = open(&key()?, &data)?;
    serde_json::from_slice(&plain).map_err(|e| e.to_string())
}

pub fn save(s: &Store) -> Result<(), String> {
    let plain = serde_json::to_vec(s).map_err(|e| e.to_string())?;
    write_private(&store_path(), &seal(&key()?, &plain))
}

/// One bank's secrets, for the fetcher's environment.
pub fn for_bank(id: &str) -> BTreeMap<String, String> {
    load().ok().and_then(|mut s| s.remove(id)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seal_and_open() {
        let k = [7u8; 32];
        let s = seal(&k, b"hunter2");
        assert_eq!(open(&k, &s).unwrap(), b"hunter2");
        assert!(open(&[8u8; 32], &s).is_err());
        assert!(!s.windows(7).any(|w| w == b"hunter2"));
    }
}

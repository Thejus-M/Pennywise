//! Passkeys (WebAuthn): log in with the phone's fingerprint or face, or the PC's PIN. Browsers allow a
//! passkey only on a host name (not an IP), so pennywise uses them when opened by `passkey_host`
//! (config; for example omarchy.local). Kept in ~/.config/penniwise/passkeys.json (0600).
//! Also the per-device keys that let a passkey open the data a device saved for offline use.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use webauthn_rs::prelude::*;

#[derive(Serialize, Deserialize, Clone)]
pub struct Stored {
    pub id: String,
    pub name: String,
    pub added: String,
    pub cred: Passkey,
}

#[derive(Serialize, Deserialize, Default)]
pub struct File {
    pub user: Option<Uuid>,
    pub passkeys: Vec<Stored>,
    /// device id -> hex key (opens that device's saved data after a passkey or password login)
    #[serde(default)]
    pub devices: BTreeMap<String, String>,
}

fn path() -> PathBuf {
    crate::secrets::dir().join("passkeys.json")
}

pub fn load() -> File {
    std::fs::read(path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save(f: &File) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let p = path();
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

/// The WebAuthn checker for this host and port; None when the host is not the passkey host.
pub fn webauthn(passkey_host: &str, request_host: &str) -> Option<Webauthn> {
    let (h, port) = match request_host.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) => (h, Some(p)),
        _ => (request_host, None),
    };
    if passkey_host.is_empty() || h != passkey_host {
        return None;
    }
    let origin = Url::parse(&match port { Some(p) => format!("https://{h}:{p}"), None => format!("https://{h}") }).ok()?;
    WebauthnBuilder::new(passkey_host, &origin).ok()?.rp_name("pennywise").build().ok()
}

pub fn device_key(device: &str) -> Result<String, String> {
    if device.len() < 8 || device.len() > 64 || !device.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("not a device id".into());
    }
    let mut f = load();
    if let Some(k) = f.devices.get(device) {
        return Ok(k.clone());
    }
    use rand::RngCore;
    let mut k = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut k);
    let k = hex::encode(k);
    f.devices.insert(device.to_string(), k.clone());
    save(&f)?;
    Ok(k)
}

#[cfg(test)]
mod tests {
    #[test]
    fn host_names() {
        let o = webauthn_rs::prelude::Url::parse("https://localhost:8799").unwrap();
        let b = webauthn_rs::WebauthnBuilder::new("localhost", &o);
        println!("builder ok: {}", b.is_ok());
        if let Ok(b) = b { println!("build: {:?}", b.rp_name("pennywise").build().err()); }
        assert!(super::webauthn("localhost", "localhost:8799").is_some());
        assert!(super::webauthn("omarchy.local", "192.168.29.144:8787").is_none());
    }
}

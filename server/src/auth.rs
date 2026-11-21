//! One password, one signed session cookie. The cookie value is
//! `<expiry unix secs>.<keyed blake3 of the expiry>`, so the server keeps no
//! session table; "log out everywhere" rotates the key.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::http::{header, HeaderMap};
use rand::RngCore;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const COOKIE: &str = "pw_session";
const MAX_AGE: u64 = 30 * 24 * 3600;

pub fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut rand::rngs::OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("argon2 hash")
        .to_string()
}

pub fn verify_password(hash: &str, password: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| Argon2::default().verify_password(password.as_bytes(), &h).is_ok())
        .unwrap_or(false)
}

pub fn new_secret() -> String {
    let mut key = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut key);
    hex::encode(key)
}

fn key(secret: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    if let Ok(bytes) = hex::decode(secret) {
        if bytes.len() == 32 {
            out.copy_from_slice(&bytes);
        }
    }
    out
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn sign(secret: &str, exp: u64) -> String {
    blake3::keyed_hash(&key(secret), exp.to_string().as_bytes()).to_hex().to_string()
}

pub fn issue(secret: &str) -> String {
    let exp = now() + MAX_AGE;
    format!("{exp}.{}", sign(secret, exp))
}

pub fn valid(secret: &str, token: &str) -> bool {
    let Some((exp, sig)) = token.split_once('.') else { return false };
    let Ok(exp) = exp.parse::<u64>() else { return false };
    exp > now() && constant_eq(sig.as_bytes(), sign(secret, exp).as_bytes())
}

/// Compares two secrets in constant time (for the calendar token).
pub fn same_secret(a: &str, b: &str) -> bool {
    constant_eq(a.as_bytes(), b.as_bytes())
}

fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn cookie_from(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE)
        .map(|(_, v)| v.to_string())
}

pub fn set_cookie(token: &str, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!("{COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={MAX_AGE}{secure}")
}

pub fn clear_cookie() -> String {
    format!("{COOKIE}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0")
}

/// Wrong passwords: 5 free tries, then a wait that starts at one minute and doubles.
#[derive(Default)]
pub struct Throttle {
    failures: u32,
    locked_until: Option<Instant>,
}

impl Throttle {
    pub fn wait_left(&self) -> Option<Duration> {
        self.locked_until.and_then(|t| t.checked_duration_since(Instant::now()))
    }
    pub fn fail(&mut self) {
        self.failures += 1;
        if self.failures >= 5 {
            let mins = 1u64 << (self.failures - 5).min(6);
            self.locked_until = Some(Instant::now() + Duration::from_secs(60 * mins));
        }
    }
    pub fn ok(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_round_trip() {
        let s = new_secret();
        let t = issue(&s);
        assert!(valid(&s, &t));
        assert!(!valid(&new_secret(), &t));
        assert!(!valid(&s, "123.abc"));
    }

    #[test]
    fn password_round_trip() {
        let h = hash_password("correct horse");
        assert!(verify_password(&h, "correct horse"));
        assert!(!verify_password(&h, "wrong"));
    }
}

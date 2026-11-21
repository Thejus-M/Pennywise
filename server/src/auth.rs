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
#[derive(Default, Clone)]
pub struct Throttle {
    failures: u32,
    locked_until: Option<Instant>,
}

/// One throttle for each address that tries to log in, and one for all of
/// them together (so many addresses cannot share out the guesses). A
/// success clears only that address's count.
#[derive(Default)]
pub struct Throttles {
    all: Throttle,
    by_addr: std::collections::HashMap<String, Throttle>,
}

impl Throttles {
    pub fn wait_left(&self, addr: &str) -> Option<Duration> {
        let mine = self.by_addr.get(addr).and_then(Throttle::wait_left);
        let all = if self.all.failures >= 20 { self.all.wait_left() } else { None };
        mine.max(all)
    }
    /// Counts a wrong password; returns how many this address has had.
    pub fn fail(&mut self, addr: &str) -> u32 {
        self.all.fail();
        if self.by_addr.len() > 1000 {
            self.by_addr.retain(|_, t| t.wait_left().is_some());
        }
        let t = self.by_addr.entry(addr.to_string()).or_default();
        t.fail();
        t.failures
    }
    pub fn ok(&mut self, addr: &str) {
        self.by_addr.remove(addr);
        if self.by_addr.is_empty() {
            self.all.ok();
        }
    }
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
    fn the_wait_starts_after_five_tries_and_doubles() {
        let mut t = Throttle::default();
        for _ in 0..4 {
            t.fail();
        }
        assert!(t.wait_left().is_none());
        t.fail();
        let first = t.wait_left().unwrap();
        assert!(first > Duration::from_secs(55) && first <= Duration::from_secs(60));
        t.fail();
        assert!(t.wait_left().unwrap() > Duration::from_secs(115));
        t.ok();
        assert!(t.wait_left().is_none());
    }

    #[test]
    fn one_address_locked_does_not_lock_another() {
        let mut ts = Throttles::default();
        for _ in 0..5 {
            ts.fail("10.0.0.9");
        }
        assert!(ts.wait_left("10.0.0.9").is_some());
        assert!(ts.wait_left("10.0.0.2").is_none());
        ts.ok("10.0.0.2");
        assert!(ts.wait_left("10.0.0.9").is_some(), "a success elsewhere does not clear it");
    }

    #[test]
    fn many_addresses_together_hit_the_shared_limit() {
        let mut ts = Throttles::default();
        for i in 0..20 {
            ts.fail(&format!("10.0.1.{i}"));
        }
        assert!(ts.wait_left("10.0.2.1").is_some());
    }

    #[test]
    fn password_round_trip() {
        let h = hash_password("correct horse");
        assert!(verify_password(&h, "correct horse"));
        assert!(!verify_password(&h, "wrong"));
    }
}

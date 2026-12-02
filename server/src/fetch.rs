//! Starts, watches and stops the existing bank fetchers, the same way the
//! widget does: `.venv/bin/python -m src.main` in the fetcher folder, in a
//! new process group, pid in `output/fetch.pid`, progress in the status
//! file, the OTP on stdin, Cancel = SIGTERM to the whole group.

use crate::config::{bank_kind, Bank, BankKind, EnvField};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};

/// The fetch that runs now. The child itself is owned by the task that waits
/// for it to end; this keeps what the page still needs: which bank, and stdin.
pub struct Running {
    pub bank: String,
    pub stdin: Option<ChildStdin>,
}

pub fn output_dir(bank: &Bank) -> PathBuf {
    bank.dir.join("output")
}

pub fn status_path(bank: &Bank, kind: &BankKind) -> PathBuf {
    output_dir(bank).join(kind.status_file)
}

/// The status file as JSON, or `null` when the bank never ran.
pub fn read_status(bank: &Bank) -> Value {
    let Some(kind) = bank_kind(&bank.id) else { return Value::Null };
    std::fs::read(status_path(bank, kind))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null)
}

pub fn start(bank: &Bank, txdb_home: &Path) -> Result<(Running, Child), String> {
    let python = bank.dir.join(".venv/bin/python");
    if !python.exists() {
        return Err(format!("{} is not installed yet. Open Settings → Banks and press Install.", bank.id.to_uppercase()));
    }
    let out = output_dir(bank);
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let log = std::fs::File::create(out.join("widget-fetch.log")).map_err(|e| e.to_string())?;
    let log2 = log.try_clone().map_err(|e| e.to_string())?;
    let mut child = Command::new(&python)
        .args(["-m", "src.main"])
        .current_dir(&bank.dir)
        .env("TXDB_HOME", txdb_home)
        .envs(crate::secrets::for_bank(&bank.id))
        .stdin(Stdio::piped())
        .stdout(log)
        .stderr(log2)
        .process_group(0)
        .spawn()
        .map_err(|e| format!("the fetcher did not start: {e}"))?;
    if let Some(pid) = child.id() {
        let _ = std::fs::write(out.join("fetch.pid"), pid.to_string());
    }
    let stdin = child.stdin.take();
    Ok((Running { bank: bank.id.clone(), stdin }, child))
}

pub async fn send_otp(run: &mut Running, code: &str) -> Result<(), String> {
    let code: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if code.is_empty() {
        return Err("empty code".into());
    }
    let stdin = run.stdin.as_mut().ok_or("this fetch does not take a code")?;
    stdin.write_all(format!("{code}\n").as_bytes()).await.map_err(|e| e.to_string())?;
    stdin.flush().await.map_err(|e| e.to_string())
}

/// SIGTERM to the fetcher's process group (pid checked against `src.main`),
/// remove the QR, and write a `cancelled` status atomically.
pub fn cancel(bank: &Bank) -> Result<(), String> {
    let kind = bank_kind(&bank.id).ok_or("unknown bank")?;
    let out = output_dir(bank);
    if let Ok(pid) = std::fs::read_to_string(out.join("fetch.pid")) {
        if let Ok(pid) = pid.trim().parse::<i32>() {
            let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            if String::from_utf8_lossy(&cmdline).contains("src.main") {
                unsafe { libc::kill(-pid, libc::SIGTERM) };
            }
        }
    }
    let _ = std::fs::remove_file(out.join("qr.png"));
    let status = json!({"stage": "cancelled", "message": "Fetch cancelled.", "qr": "", "card": "", "step": "", "updated": ""});
    let tmp = out.join(format!(".{}.tmp", kind.status_file));
    std::fs::write(&tmp, status.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, status_path(bank, kind)).map_err(|e| e.to_string())
}

// ---- Settings → Banks ------------------------------------------------------

#[derive(Serialize)]
pub struct EnvView {
    key: &'static str,
    label: &'static str,
    secret: bool,
    required: bool,
    /// A value is saved. Secrets are never sent back, only this flag.
    saved: bool,
    /// The value itself, for fields that are not secret.
    value: Option<String>,
}

/// A fetcher's .env holds bank passwords: only this user may read it (0600). Files made by hand were 0644.
pub fn fix_env_perms(dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(".env");
        if let Ok(m) = std::fs::metadata(&p) {
            if m.permissions().mode() & 0o077 != 0 {
                let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
            }
        }
    }
}

/// Every secret value saved for these banks (passwords, security answers): log lines sent to the browser
/// have them masked.
pub fn secret_values(banks: &[Bank]) -> Vec<String> {
    let store = crate::secrets::load().unwrap_or_default();
    let mut out = Vec::new();
    for b in banks {
        let Some(kind) = crate::config::bank_kind(&b.id) else { continue };
        let env = read_env(&b.dir);
        let sec = store.get(&b.id).cloned().unwrap_or_default();
        let in_env = env.iter().filter(|(k, _)| is_secret_key(kind, k)).map(|(_, v)| v);
        for v in in_env.chain(sec.values()) {
            if v.len() >= 4 {
                out.push(v.clone());
            }
        }
    }
    out
}

/// A secret: a field marked secret, or a name that says so (password, security answer, token, PIN).
pub fn is_secret_key(kind: &BankKind, k: &str) -> bool {
    kind.env.iter().any(|f| f.key == k && f.secret)
        || ["PASSWORD", "SECURITY_ANSWER", "SECRET", "TOKEN", "_PIN", "MPIN"].iter().any(|w| k.contains(w))
}

/// Secrets still written in a bank's .env go into the encrypted store, and their lines leave the .env
/// (after a 0600 backup, .env.bak-<date>). Returns how many moved.
pub fn migrate_secrets(bank: &Bank) -> Result<usize, String> {
    let Some(kind) = crate::config::bank_kind(&bank.id) else { return Ok(0) };
    let env = read_env(&bank.dir);
    let moving: BTreeMap<String, String> = env.iter()
        .filter(|(k, v)| !v.is_empty() && is_secret_key(kind, k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if moving.is_empty() {
        return Ok(0);
    }
    let mut store = crate::secrets::load()?;
    store.entry(bank.id.clone()).or_default().extend(moving.clone());
    crate::secrets::save(&store)?;
    // the store must give them back before the .env loses them
    let back = crate::secrets::load()?;
    if moving.iter().any(|(k, v)| back.get(&bank.id).and_then(|m| m.get(k)) != Some(v)) {
        return Err("the encrypted store did not keep the values; .env left as it was".into());
    }
    use std::os::unix::fs::PermissionsExt;
    let path = bank.dir.join(".env");
    let bak = bank.dir.join(format!(".env.bak-{}", today()));
    if !bak.exists() {
        std::fs::copy(&path, &bak).map_err(|e| e.to_string())?;
        std::fs::set_permissions(&bak, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    let old = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let kept: Vec<&str> = old.lines().filter(|l| {
        let k = l.split_once('=').map(|(k, _)| k.trim()).unwrap_or("");
        !moving.contains_key(k)
    }).collect();
    let tmp = bank.dir.join(".env.penniwise.tmp");
    std::fs::write(&tmp, kept.join("\n") + "\n").map_err(|e| e.to_string())?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(moving.len())
}

fn today() -> String {
    let out = std::process::Command::new("date").arg("+%Y-%m-%d").output().ok();
    out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "old".into())
}

fn read_env(dir: &Path) -> BTreeMap<String, String> {
    fix_env_perms(dir);
    let text = std::fs::read_to_string(dir.join(".env")).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.starts_with('#') {
                return None;
            }
            let (k, v) = l.split_once('=')?;
            Some((k.trim().to_string(), v.trim().trim_matches('"').to_string()))
        })
        .collect()
}

pub fn env_view(bank: &Bank, kind: &BankKind) -> Vec<EnvView> {
    let mut env = read_env(&bank.dir);
    // secrets live in the encrypted store
    for (k, v) in crate::secrets::for_bank(&bank.id) {
        env.insert(k, v);
    }
    kind.env
        .iter()
        .map(|f: &EnvField| {
            let v = env.get(f.key).filter(|v| !v.is_empty());
            EnvView {
                key: f.key,
                label: f.label,
                secret: f.secret,
                required: f.required,
                saved: v.is_some(),
                value: if f.secret { None } else { v.cloned() },
            }
        })
        .collect()
}

/// Sets the given keys in the fetcher's `.env` (mode 600) and keeps every
/// other line as it is. An empty value removes the key.
pub fn write_env(bank: &Bank, kind: &BankKind, values: &BTreeMap<String, String>) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    for k in values.keys() {
        if !kind.env.iter().any(|f| f.key == k) {
            return Err(format!("unknown setting {k}"));
        }
        if values[k].contains('\n') {
            return Err(format!("{k} must be one line"));
        }
    }
    // secret fields go to the encrypted store (an empty value removes one); the rest to .env
    let (sec, values): (BTreeMap<String, String>, BTreeMap<String, String>) = values.iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .partition(|(k, _)| kind.env.iter().any(|f| f.key == k && f.secret));
    if !sec.is_empty() {
        let mut store = crate::secrets::load()?;
        let m = store.entry(bank.id.clone()).or_default();
        for (k, v) in &sec {
            if v.is_empty() { m.remove(k); } else { m.insert(k.clone(), v.clone()); }
        }
        crate::secrets::save(&store)?;
    }
    let values = &values;
    let path = bank.dir.join(".env");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    // a secret line still in .env (from before) is dropped when that secret is saved again
    let old: String = old.lines().filter(|l| !sec.contains_key(l.split_once('=').map(|(k, _)| k.trim()).unwrap_or(""))).collect::<Vec<_>>().join("\n");
    let mut done = std::collections::BTreeSet::new();
    let mut lines: Vec<String> = Vec::new();
    for line in old.lines() {
        let key = line.split_once('=').map(|(k, _)| k.trim()).filter(|k| !k.starts_with('#'));
        match key.and_then(|k| values.get_key_value(k)) {
            Some((k, v)) => {
                done.insert(k.clone());
                if !v.is_empty() {
                    lines.push(format!("{k}={v}"));
                }
            }
            None => lines.push(line.to_string()),
        }
    }
    for (k, v) in values {
        if !done.contains(k) && !v.is_empty() {
            lines.push(format!("{k}={v}"));
        }
    }
    let tmp = bank.dir.join(".env.penniwise.tmp");
    std::fs::write(&tmp, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// The install steps for a fetcher folder, each an argument list.
pub fn install_steps(kind: &BankKind) -> Vec<Vec<String>> {
    let mut pip: Vec<String> = ["uv", "pip", "install", "-r", "requirements.txt"].map(String::from).to_vec();
    pip.extend(kind.pip_extra.iter().map(|s| s.to_string()));
    vec![
        vec!["uv".into(), "venv".into(), "--allow-existing".into()],
        pip,
        vec![".venv/bin/python".into(), "-m".into(), "playwright".into(), "install".into(), "chromium".into()],
    ]
}

/// Runs one step and calls `line` for every output line.
pub async fn run_step(dir: &Path, step: &[String], mut line: impl FnMut(String)) -> Result<(), String> {
    line(format!("$ {}", step.join(" ")));
    let mut child = Command::new(&step[0])
        .args(&step[1..])
        .current_dir(dir)
        .env("VIRTUAL_ENV", dir.join(".venv"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("{} did not start: {e}", step[0]))?;
    // stdout splits on newline and on NUL too: the receipt reader ends every
    // live piece (each streamed LLM token) with NUL, so it shows at once.
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut err = BufReader::new(child.stderr.take().unwrap()).lines();
    let mut pending: Vec<u8> = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        tokio::select! {
            n = out.read(&mut buf) => match n {
                Ok(n) if n > 0 => {
                    pending.extend_from_slice(&buf[..n]);
                    for piece in take_pieces(&mut pending) {
                        line(piece);
                    }
                }
                _ => break,
            },
            l = err.next_line() => match l { Ok(Some(l)) => line(l), _ => {} },
        }
    }
    if !pending.is_empty() {
        line(String::from_utf8_lossy(&pending).into_owned());
    }
    while let Ok(Some(l)) = err.next_line().await {
        line(l);
    }
    let status = child.wait().await.map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("{} failed ({status})", step[0])) }
}

/// The complete pieces at the front of `pending` (ended by newline or NUL),
/// removed from it. Empty pieces after a NUL are dropped; an empty line stays.
fn take_pieces(pending: &mut Vec<u8>) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..pending.len() {
        let b = pending[i];
        if b == b'\n' || b == 0 {
            if !(b == 0 && i == start) {
                out.push(String::from_utf8_lossy(&pending[start..i]).into_owned());
            }
            start = i + 1;
        }
    }
    pending.drain(..start);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_split_on_newline_and_nul() {
        let mut p = b"a\0b\nc\0\0d".to_vec();
        assert_eq!(take_pieces(&mut p), vec!["a", "b", "c"]);
        assert_eq!(p, b"d");
        p.extend_from_slice(b"\n\n");
        assert_eq!(take_pieces(&mut p), vec!["d", ""]);
    }

    #[test]
    fn env_write_keeps_other_lines_and_hides_secrets() {
        let dir = std::env::temp_dir().join(format!("pw-env-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".env"), "# note\nSBI_USERNAME=old\nOTHER=1\n").unwrap();
        // the encrypted store and its key go to the test folder, never the real ones
        // SAFETY: only this test reads these variables
        unsafe {
            std::env::set_var("PENNIWISE_SECRETS", dir.join("secrets.enc"));
            std::env::set_var("PENNIWISE_NO_KEYRING", "1");
            std::env::set_var("XDG_CONFIG_HOME", &dir);
        }
        let bank = Bank { id: "sbi".into(), dir: dir.clone() };
        let kind = bank_kind("sbi").unwrap();
        let mut v = BTreeMap::new();
        v.insert("SBI_USERNAME".to_string(), "me".to_string());
        v.insert("SBI_PASSWORD".to_string(), "pw".to_string());
        write_env(&bank, kind, &v).unwrap();
        let text = std::fs::read_to_string(dir.join(".env")).unwrap();
        assert_eq!(text, "# note\nSBI_USERNAME=me\nOTHER=1\n");          // the password is not in .env
        assert_eq!(crate::secrets::for_bank("sbi").get("SBI_PASSWORD").map(String::as_str), Some("pw"));
        let raw = std::fs::read(dir.join("secrets.enc")).unwrap();
        assert!(!raw.windows(2).any(|w| w == b"pw" ) || !String::from_utf8_lossy(&raw).contains("SBI_PASSWORD"));
        // a secret answer still in .env moves into the store, the rest stays
        std::fs::write(dir.join(".env"), "SBI_USERNAME=me\nAXIS_SECURITY_ANSWER_1=blue\n").unwrap();
        let axis = Bank { id: "axis".into(), dir: dir.clone() };
        assert_eq!(migrate_secrets(&axis).unwrap(), 1);
        assert_eq!(std::fs::read_to_string(dir.join(".env")).unwrap(), "SBI_USERNAME=me\n");
        assert_eq!(crate::secrets::for_bank("axis").get("AXIS_SECURITY_ANSWER_1").map(String::as_str), Some("blue"));
        let view = env_view(&bank, kind);
        let pw = view.iter().find(|f| f.key == "SBI_PASSWORD").unwrap();
        assert!(pw.saved && pw.value.is_none());
        v.clear();
        v.insert("BAD".into(), "x".into());
        assert!(write_env(&bank, kind, &v).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

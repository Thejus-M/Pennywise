//! `~/.config/penniwise/config.toml`: where the data lives, the login, the
//! banks, and the developer switch. Written by `penniwise setup` and by the
//! Settings page; read once at start and kept in memory behind a lock.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Address and port to listen on. `0.0.0.0` lets the phone reach it on the LAN.
    pub listen: String,
    /// Folder that holds `txdb/`, `bin/txdb` and `data/` (the widget repo on the owner's PC).
    pub txdb_home: PathBuf,
    /// Python used to run `bin/txdb`.
    #[serde(default = "default_python")]
    pub python: String,
    /// argon2 hash of the login password. Empty until `penniwise setup`.
    #[serde(default)]
    pub password_hash: String,
    /// Hex key that signs session cookies.
    #[serde(default)]
    pub session_secret: String,
    /// argon2 hash of the 6-digit passcode: logs in like the password, and unlocks the saved data on a device.
    #[serde(default)]
    pub passcode_hash: String,
    /// The host name passkeys work on (browsers refuse them on an IP), e.g. "omarchy.local". Empty: off.
    #[serde(default)]
    pub passkey_host: String,
    /// Optional TLS, needed for the PWA on the phone.
    #[serde(default)]
    pub tls_cert: Option<PathBuf>,
    #[serde(default)]
    pub tls_key: Option<PathBuf>,
    /// Not used any more: with `tls_cert`/`tls_key`, HTTPS runs on `listen` only. Kept so old configs load.
    /// (Was: also serve HTTPS on this address (e.g. `0.0.0.0:8788`) while `listen`
    /// stays plain HTTP. Without it, `listen` itself is HTTPS.
    #[serde(default)]
    pub tls_listen: Option<String>,
    /// Where uploaded receipt photos go (default: <txdb_home>/data/inbox).
    #[serde(default)]
    pub receipts_inbox: Option<PathBuf>,
    /// The receipt reader project (receipt-ledger-stitcher); optional.
    #[serde(default)]
    pub receipt_reader: Option<PathBuf>,
    /// The order banks show in (bank ids, set on the Accounts page); banks
    /// not listed follow in the built-in order.
    #[serde(default)]
    pub bank_order: Vec<String>,
    /// Secret token for the calendar feed of due dates; empty = feed off.
    #[serde(default)]
    pub calendar_token: String,
    /// Put the amounts in the calendar feed (off by default).
    #[serde(default)]
    pub calendar_amounts: bool,
    #[serde(default)]
    pub developer: Developer,
    #[serde(default)]
    pub banks: Vec<Bank>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Developer {
    #[serde(default)]
    pub enabled: bool,
    /// One switch per developer module, e.g. `cashew = true`.
    #[serde(default)]
    pub modules: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bank {
    /// `hdfc`, `axis`, `sbi` or `icici`.
    pub id: String,
    /// The fetcher folder (holds `src/`, `.venv/`, `output/`).
    pub dir: PathBuf,
}

fn default_python() -> String {
    "python3".into()
}

/// What penniwise knows about each supported bank.
pub struct BankKind {
    pub id: &'static str,
    pub label: &'static str,
    /// The `txdb` bank name (`last-run`, `lastFetched`).
    pub txdb: &'static str,
    /// How the login is finished: a QR scan or an OTP typed into the page.
    pub login: &'static str,
    /// Status file inside `output/`.
    pub status_file: &'static str,
    /// Extra arguments for `uv pip install -r requirements.txt`.
    pub pip_extra: &'static [&'static str],
    /// Login settings the fetcher reads from its `.env`: (key, label, secret, required).
    pub env: &'static [EnvField],
}

pub struct EnvField {
    pub key: &'static str,
    pub label: &'static str,
    pub secret: bool,
    pub required: bool,
}

const fn f(key: &'static str, label: &'static str, secret: bool, required: bool) -> EnvField {
    EnvField { key, label, secret, required }
}

pub const BANK_KINDS: &[BankKind] = &[
    // HDFC logs in with the customer ID, password and SMS OTP when both are set; without them, by QR scan.
    BankKind { id: "hdfc", label: "HDFC", txdb: "HDFC", login: "otp", status_file: "fetch-status.json", pip_extra: &[],
        env: &[
            f("HDFC_USERNAME", "Customer ID", false, false),
            f("HDFC_PASSWORD", "Password", true, false),
        ] },
    BankKind { id: "axis", label: "Axis", txdb: "AXIS", login: "otp", status_file: "axis-fetch-status.json", pip_extra: &[],
        env: &[
            f("AXIS_USERNAME", "Customer ID", false, true),
            f("AXIS_PASSWORD", "Password", true, true),
            f("AXIS_ACCOUNT_LAST4", "Account last 4 digits (optional)", false, false),
            f("AXIS_SECURITY_ANSWERS", "Security answers (see the fetcher README)", true, false),
        ] },
    BankKind { id: "sbi", label: "SBI", txdb: "SBI", login: "otp", status_file: "sbi-fetch-status.json", pip_extra: &["--torch-backend=cpu"],
        env: &[
            f("SBI_USERNAME", "YONO username", false, true),
            f("SBI_PASSWORD", "YONO password", true, true),
            f("SBICARD_USERNAME", "SBI Card user id (fallback only)", false, false),
            f("SBICARD_PASSWORD", "SBI Card password (fallback only)", true, false),
        ] },
    // ICICI logs in with the user ID and password when both are set (optional), else by QR; the QR is
    // also the fallback when ICICI asks for a CAPTCHA or an OTP, so `login` stays "qr".
    BankKind { id: "icici", label: "ICICI", txdb: "ICICI", login: "qr", status_file: "icici-fetch-status.json", pip_extra: &[],
        env: &[f("ICICI_USER_ID", "User ID (optional: log in without the QR)", false, false), f("ICICI_PASSWORD", "Password", true, false)] },
];

pub fn bank_kind(id: &str) -> Option<&'static BankKind> {
    BANK_KINDS.iter().find(|k| k.id == id)
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"));
    base.join("penniwise").join("config.toml")
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}. Run `penniwise setup` first.", path.display()))?;
        toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Writes the file atomically with mode 600 (it holds the password hash).
    pub fn save(&self, path: &Path) -> Result<(), String> {
        use std::os::unix::fs::PermissionsExt;
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    /// Defaults for a first run: the widget repo and the fetchers in `~/Work`
    /// when they exist (the owner's PC), otherwise a fresh data folder.
    pub fn first_run() -> Self {
        let work = home().join("Work");
        let widget = work.join("omarchy-transactions");
        let txdb_home = if widget.join("bin/txdb").exists() {
            widget
        } else {
            home().join(".local/share/penniwise")
        };
        let banks = BANK_KINDS
            .iter()
            .filter_map(|k| {
                let dir = work.join(format!("{}-statement-fetcher", k.id));
                dir.join("src").exists().then(|| Bank { id: k.id.into(), dir })
            })
            .collect();
        Config {
            listen: "0.0.0.0:8787".into(),
            txdb_home,
            python: default_python(),
            password_hash: String::new(),
            session_secret: String::new(),
            passcode_hash: String::new(),
            passkey_host: String::new(),
            tls_cert: None,
            tls_key: None,
            tls_listen: None,
            receipts_inbox: None,
            receipt_reader: None,
            bank_order: Vec::new(),
            calendar_token: String::new(),
            calendar_amounts: false,
            developer: Developer::default(),
            banks,
        }
    }

    pub fn module_on(&self, name: &str) -> bool {
        self.developer.enabled && self.developer.modules.get(name).copied().unwrap_or(false)
    }

    pub fn inbox(&self) -> PathBuf {
        self.receipts_inbox.clone().unwrap_or_else(|| self.txdb_home.join("data").join("inbox"))
    }

    /// The receipt reader folder, when it is set up (has a .venv).
    pub fn reader(&self) -> Option<PathBuf> {
        let dir = self.receipt_reader.clone().unwrap_or_else(|| home().join("Work").join("receipt-ledger-stitcher"));
        dir.join(".venv/bin/python").exists().then_some(dir)
    }

    pub fn bank(&self, id: &str) -> Option<&Bank> {
        self.banks.iter().find(|b| b.id == id)
    }
}

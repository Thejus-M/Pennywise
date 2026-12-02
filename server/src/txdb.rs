//! The bridge to the Python `txdb` package: the snapshot (one JSON read
//! model, cached with an ETag) and the write commands (one at a time, as
//! argument lists, never through a shell).

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::process::Command;
use tokio::sync::Mutex;

/// Write commands a page may run. Everything else is refused.
/// `set-tracked*` is the "Reviewed" mark for normal users (ROADMAP 2.2).
pub const WRITE_COMMANDS: &[&str] = &[
    "rename",
    "txn-note",
    "txn-category",
    "note-bill",
    "set-tracked",
    "set-tracked-many",
    "account-name",
    "bill-paid",
    "transfer-split",
    "transfer-restore",
    "transfers-mark-seen",
    "receipt-link",
    "receipt-unlink",
    "receipt-cash",
    "receipt-ignore",
    "receipt-review",
    "receipt-remove",
    "receipt-set-category",
    "receipt-set-item-category",
    "txn-split",
    "txn-unsplit",
    "split-settle",
    "split-unsettle",
    "person-add",
    "person-remove",
    "person-rename",
    "cashew-unsynced",
    "cashew-account-set",
    "cashew-verify",
    "group-save",
    "group-delete",
    "trip-create",
    "trip-edit",
    "trip-delete",
    "trip-add",
    "trip-remove",
    "trip-budget",
    "trip-never",
    "refund-link",
    "refund-unlink",
    "refund-not",
    "refund-restore",
    "refund-mode",
    "refund-expect",
    "refund-unexpect",
    "refund-verify",
    "goods-set-category",
    "goods-merge",
    // the money plan (txdb/budget.py)
    "budget-seed",
    "envelope-set",
    "envelope-delete",
    "budget-assign",
    "budget-move",
    "receipt-use-computed",
    "receipt-recalc",
    "receipt-edit",
    "receipt-edit-item",
    "receipt-add-item",
    "receipt-delete-item",
    "account-lock",
    "dupe-ok",
    "dupe-remove",
    "merchant-merge",
    "receipt-balance",
    // "Received?" for online orders (txdb/received.py)
    "received",
    "received-undo",
    "received-snooze",
    "received-online",
    "received-due",
    // bills clubbed into one (txdb/clubs.py)
    "receipt-club",
    "receipt-unclub",
    "receipt-club-not",
];

/// Snapshot fields that belong to developer modules, per module.
const DEV_TXN_FIELDS: &[(&str, &[&str])] = &[("cashew", &["inCashew", "inCashewDays", "recurring"])];
const DEV_TOP_FIELDS: &[(&str, &[&str])] = &[
    ("cashew", &["recurring", "recurringError", "bankPending"]),
    ("portfolio", &["portfolio", "holdings", "allocation", "portfolioActivity", "portfolioHistory"]),
];

pub struct Txdb {
    pub home: PathBuf,
    pub python: String,
    /// Writes run one after the other, like the widget's queue.
    write_lock: Mutex<()>,
}

#[derive(Clone)]
pub struct Snapshot {
    pub body: axum::body::Bytes,
    pub etag: String,
}

impl Txdb {
    pub fn new(home: PathBuf, python: String) -> Self {
        Txdb { home, python, write_lock: Mutex::new(()) }
    }

    /// The database: `TXDB_DB` when set (the same variable txdb itself reads), else `<home>/data/transactions.db`.
    pub fn db_path(&self) -> PathBuf {
        std::env::var_os("TXDB_DB").map(PathBuf::from).unwrap_or_else(|| self.home.join("data").join("transactions.db"))
    }

    /// The folder of the database: bill photos and the change marker live there.
    pub fn data_dir(&self) -> PathBuf {
        self.db_path().parent().map(|p| p.to_path_buf()).unwrap_or_else(|| self.home.join("data"))
    }

    pub fn changed_file(&self) -> PathBuf {
        self.data_dir().join(".changed")
    }

    fn command(&self, args: &[String]) -> Command {
        let mut cmd = Command::new(&self.python);
        cmd.arg(self.home.join("bin").join("txdb"))
            .args(args)
            .current_dir(&self.home)
            .env("TXDB_HOME", &self.home)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        cmd
    }

    /// Runs one command and returns stdout, or the last stderr line as the error.
    pub async fn run(&self, args: &[String]) -> Result<Vec<u8>, String> {
        let out = self.command(args).output().await.map_err(|e| format!("txdb did not start: {e}"))?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            let line = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("txdb failed");
            Err(line.trim().to_string())
        }
    }

    pub async fn write(&self, args: &[String]) -> Result<(), String> {
        let Some(cmd) = args.first() else { return Err("no command".into()) };
        if !WRITE_COMMANDS.contains(&cmd.as_str()) {
            return Err(format!("command not allowed: {cmd}"));
        }
        let _guard = self.write_lock.lock().await;
        self.run(args).await.map(|_| ())
    }

    /// Builds the snapshot, drops the fields of developer modules that are
    /// off, and hashes it for the ETag.
    pub async fn snapshot(&self, module_on: impl Fn(&str) -> bool) -> Result<Snapshot, String> {
        let raw = self.run(&["snapshot".to_string()]).await?;
        let mut v: Value = serde_json::from_slice(&raw).map_err(|e| format!("snapshot is not JSON: {e}"))?;
        strip_dev_fields(&mut v, &module_on);
        let body = serde_json::to_vec(&v).map_err(|e| e.to_string())?;
        let etag = format!("\"{}\"", &blake3::hash(&body).to_hex()[..16]);
        Ok(Snapshot { body: body.into(), etag })
    }

    /// The stored photo (or thumbnail) path of a receipt, relative to data/.
    pub fn receipt_paths(&self, id: &str) -> Option<(String, String)> {
        let path = self.db_path();
        let conn = rusqlite::Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        conn.query_row("SELECT COALESCE(stored_path,''), COALESCE(thumb_path,'') FROM receipts WHERE id = ?", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .ok()
    }

    /// The product photo (PNG) of one bill line, cropped by `txdb item-photos`.
    pub fn item_photo(&self, id: &str, line: i64) -> Option<Vec<u8>> {
        let conn = rusqlite::Connection::open_with_flags(self.db_path(), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        conn.query_row("SELECT png FROM receipt_item_photos WHERE receipt_id = ? AND line_no = ?", rusqlite::params![id, line], |r| r.get(0))
            .ok()
    }

    /// `PRAGMA user_version` of the database, read-only.
    pub fn schema_version(&self) -> Option<i64> {
        schema_version(&self.db_path())
    }
}

fn schema_version(path: &Path) -> Option<i64> {
    let conn = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    conn.query_row("PRAGMA user_version", [], |r| r.get(0)).ok()
}

/// The quick first read for a page with nothing saved yet: the snapshot with
/// only the transactions since `since` (an ISO date) and without each
/// receipt's raw text. Every account, card, bill and balance field stays.
pub fn summary(body: &[u8], since: &str) -> Result<Vec<u8>, String> {
    let mut v: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    if let Some(obj) = v.as_object_mut() {
        if let Some(rows) = obj.get_mut("transactions").and_then(Value::as_array_mut) {
            rows.retain(|t| t["date"].as_str().is_some_and(|d| d >= since));
        }
        if let Some(rows) = obj.get_mut("receipts").and_then(Value::as_array_mut) {
            for r in rows.iter_mut().filter_map(Value::as_object_mut) {
                r.remove("rawText");
            }
        }
        obj.insert("partial".into(), Value::Bool(true));
    }
    serde_json::to_vec(&v).map_err(|e| e.to_string())
}

fn strip_dev_fields(v: &mut Value, module_on: &impl Fn(&str) -> bool) {
    let Some(obj) = v.as_object_mut() else { return };
    for (module, keys) in DEV_TOP_FIELDS {
        if !module_on(module) {
            for k in *keys {
                obj.remove(*k);
            }
        }
    }
    let off: Vec<&str> = DEV_TXN_FIELDS
        .iter()
        .filter(|(m, _)| !module_on(m))
        .flat_map(|(_, keys)| keys.iter().copied())
        .collect();
    if off.is_empty() {
        return;
    }
    if let Some(rows) = obj.get_mut("transactions").and_then(Value::as_array_mut) {
        for row in rows.iter_mut().filter_map(Value::as_object_mut) {
            for k in &off {
                row.remove(*k);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn summary_keeps_recent_rows_and_every_other_field() {
        let body = serde_json::to_vec(&json!({
            "transactions": [{"id": "new", "date": "2026-11-20"}, {"id": "old", "date": "2026-01-02"}],
            "cardOverviews": [{"last4": "2202"}], "balances": [{"accountId": "A"}], "bills": {"2202": {}},
            "receipts": [{"id": "r", "rawText": "long", "items": [1]}]
        }))
        .unwrap();
        let v: Value = serde_json::from_slice(&summary(&body, "2026-09-21").unwrap()).unwrap();
        assert_eq!(v["transactions"], json!([{"id": "new", "date": "2026-11-20"}]));
        assert_eq!(v["cardOverviews"], json!([{"last4": "2202"}]));
        assert_eq!(v["balances"], json!([{"accountId": "A"}]));
        assert_eq!(v["receipts"], json!([{"id": "r", "items": [1]}]));
        assert_eq!(v["partial"], json!(true));
    }

    #[test]
    fn dev_fields_go_when_module_off() {
        let mut v = json!({"transactions":[{"id":"a","inCashew":true}],"recurring":[1],"holdings":[]});
        strip_dev_fields(&mut v, &|_| false);
        assert_eq!(v, json!({"transactions":[{"id":"a"}]}));
    }

    #[test]
    fn dev_fields_stay_when_module_on() {
        let mut v = json!({"transactions":[{"id":"a","inCashew":true}],"recurring":[1]});
        strip_dev_fields(&mut v, &|m| m == "cashew");
        assert_eq!(v, json!({"transactions":[{"id":"a","inCashew":true}],"recurring":[1]}));
    }
}

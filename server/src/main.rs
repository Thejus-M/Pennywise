//! penniwise server: serves the web app, the snapshot read model, the write
//! commands, live events (SSE) and the bank-fetch control.
//!
//! `penniwise setup`  — write the config and set the password.
//! `penniwise` / `penniwise serve` — run the server.

mod auth;
mod calendar;
mod config;
mod fetch;
mod secrets;
mod passkey;
mod txdb;

use axum::body::Body;
use axum::extract::{Path, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use config::{bank_kind, Bank, Config, BANK_KINDS};
use futures::Stream;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, Mutex, Notify, RwLock};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::compression::CompressionLayer;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(rust_embed::Embed)]
#[folder = "../web/build"]
struct Web;

#[derive(Clone, Debug)]
struct Ev {
    name: &'static str,
    data: Value,
}

struct App {
    cfg_path: PathBuf,
    cfg: RwLock<Config>,
    txdb: txdb::Txdb,
    snap: RwLock<Option<txdb::Snapshot>>,
    snap_error: RwLock<Option<String>>,
    snap_wanted: Notify,
    events: broadcast::Sender<Ev>,
    running: Mutex<Option<fetch::Running>>,
    throttle: Mutex<auth::Throttles>,
    jobs: Mutex<std::collections::BTreeSet<String>>,
    secure: bool,
    /// Saved bank secrets, masked in every event sent to the browser (job and fetch logs).
    secrets: std::sync::RwLock<Vec<String>>,
    /// Sessions that typed the password again in the last 5 minutes: they may change secrets.
    elevated: Mutex<std::collections::HashMap<String, std::time::Instant>>,
    passcode_guard: Mutex<PasscodeGuard>,
    /// WebAuthn ceremonies in progress (5 minutes): id -> state
    pk_reg: Mutex<std::collections::HashMap<String, (std::time::Instant, webauthn_rs::prelude::PasskeyRegistration, String)>>,
    pk_auth: Mutex<std::collections::HashMap<String, (std::time::Instant, webauthn_rs::prelude::PasskeyAuthentication)>>,
}

type Shared = Arc<App>;

impl App {
    fn emit(&self, name: &'static str, mut data: Value) {
        let secrets = self.secrets.read().map(|s| s.clone()).unwrap_or_default();
        if !secrets.is_empty() {
            mask(&mut data, &secrets);
        }
        let _ = self.events.send(Ev { name, data });
    }
    async fn reload_secrets(&self) {
        let v = fetch::secret_values(&self.cfg.read().await.banks);
        if let Ok(mut s) = self.secrets.write() {
            *s = v;
        }
    }
}

/// Replace every secret value inside the strings of `v` with ••••.
fn mask(v: &mut Value, secrets: &[String]) {
    match v {
        Value::String(s) => {
            for x in secrets {
                if s.contains(x.as_str()) {
                    *s = s.replace(x.as_str(), "••••");
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| mask(x, secrets)),
        Value::Object(o) => o.values_mut().for_each(|x| mask(x, secrets)),
        _ => {}
    }
}

// ---- errors ---------------------------------------------------------------

struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

fn bad(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}

type ApiResult<T> = Result<T, ApiError>;

// ---- main -----------------------------------------------------------------

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg_path = config::config_path();
    match args.first().map(String::as_str) {
        Some("setup") => setup(&cfg_path),
        // penniwise with-secrets <bank> <command…>: run a fetcher with its bank's saved secrets in its
        // environment (the widget starts fetchers this way)
        Some("with-secrets") => with_secrets(&args[1..]),
        None | Some("serve") => serve(cfg_path).await,
        Some("--version") => println!("penniwise {VERSION}"),
        Some(other) => {
            eprintln!("unknown command {other}. Use: penniwise [serve|setup|--version]");
            std::process::exit(2);
        }
    }
}

fn with_secrets(args: &[String]) {
    use std::os::unix::process::CommandExt;
    if args.len() < 2 {
        eprintln!("usage: penniwise with-secrets <bank> <command> [args…]");
        std::process::exit(2);
    }
    let mut c = std::process::Command::new(&args[1]);
    c.args(&args[2..]);
    match secrets::load() {
        Ok(mut s) => {
            for (k, v) in s.remove(&args[0]).unwrap_or_default() {
                c.env(k, v);
            }
        }
        Err(e) => eprintln!("pennywise: the saved bank secrets could not be read ({e}); starting without them"),
    }
    let e = c.exec();
    eprintln!("could not start {}: {e}", args[1]);
    std::process::exit(127);
}

fn setup(path: &std::path::Path) {
    let mut cfg = Config::load(path).unwrap_or_else(|_| Config::first_run());
    let password = match std::env::var("PENNIWISE_PASSWORD") {
        Ok(p) if !p.is_empty() => p,
        _ => {
            let a = rpassword::prompt_password("New password: ").expect("read password");
            let b = rpassword::prompt_password("Same password again: ").expect("read password");
            if a != b || a.len() < 8 {
                eprintln!("The passwords differ or are shorter than 8 characters. Nothing changed.");
                std::process::exit(1);
            }
            a
        }
    };
    cfg.password_hash = auth::hash_password(&password);
    cfg.session_secret = auth::new_secret();
    if let Err(e) = cfg.save(path) {
        eprintln!("cannot save {}: {e}", path.display());
        std::process::exit(1);
    }
    println!("Saved {}", path.display());
    println!("Data folder: {}", cfg.txdb_home.display());
    println!("Banks found: {}", cfg.banks.iter().map(|b| b.id.as_str()).collect::<Vec<_>>().join(", "));
    println!("Start it with `penniwise`, then open http://<this-pc>:{}", cfg.listen.rsplit(':').next().unwrap_or("8787"));
}

async fn serve(cfg_path: PathBuf) {
    let cfg = Config::load(&cfg_path).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    if cfg.password_hash.is_empty() || cfg.session_secret.is_empty() {
        eprintln!("No password set. Run `penniwise setup` first.");
        std::process::exit(1);
    }
    let txdb = txdb::Txdb::new(cfg.txdb_home.clone(), cfg.python.clone());
    let listen = cfg.listen.clone();
    let tls = cfg.tls_cert.clone().zip(cfg.tls_key.clone());
    let tls_listen = cfg.tls_listen.clone().filter(|_| tls.is_some());
    let (events, _) = broadcast::channel(2048);
    let app = Arc::new(App {
        cfg_path,
        secure: tls.is_some(),
        cfg: RwLock::new(cfg),
        txdb,
        snap: RwLock::new(None),
        snap_error: RwLock::new(None),
        snap_wanted: Notify::new(),
        events,
        running: Mutex::new(None),
        throttle: Mutex::new(auth::Throttles::default()),
        jobs: Mutex::new(Default::default()),
        secrets: std::sync::RwLock::new(Vec::new()),
        elevated: Mutex::new(Default::default()),
        passcode_guard: Mutex::new(PasscodeGuard::default()),
        pk_reg: Mutex::new(Default::default()),
        pk_auth: Mutex::new(Default::default()),
    });
    for b in &app.cfg.read().await.banks {
        fetch::fix_env_perms(&b.dir);
        match fetch::migrate_secrets(b) {
            Ok(0) => {}
            Ok(n) => println!("{}: {n} secret(s) moved from .env into the encrypted store", b.id),
            Err(e) => eprintln!("{}: secrets not moved: {e}", b.id),
        }
    }
    app.reload_secrets().await;

    tokio::spawn(snapshot_loop(app.clone()));
    app.snap_wanted.notify_one();
    let _watcher = start_watcher(app.clone()).await;
    tokio::spawn(midnight_loop(app.clone()));

    let router = routes(app.clone());
    let addr: std::net::SocketAddr = listen.parse().expect("listen address like 0.0.0.0:8787");
    let serve_tls = |addr: std::net::SocketAddr, cert: PathBuf, key: PathBuf, router: Router| async move {
        let rustls = axum_server::tls_rustls::RustlsConfig::from_pem_file(cert, key).await.expect("TLS files");
        println!("penniwise {VERSION} on https://{addr}");
        // one port: TLS goes on; a plain http:// request on it is sent to https:// (else the browser shows
        // the TLS reply as garbage text)
        let acceptor = axum_server::tls_rustls::RustlsAcceptor::new(rustls).acceptor(HttpToHttps);
        axum_server::bind(addr)
            .acceptor(acceptor)
            .serve(router.into_make_service_with_connect_info::<std::net::SocketAddr>())
            .await
            .unwrap();
    };
    let serve_http = |addr: std::net::SocketAddr, router: Router| async move {
        println!("penniwise {VERSION} on http://{addr}");
        let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
        axum::serve(listener, router.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap();
    };
    // With a certificate: HTTPS only, on `listen`. No plain-HTTP port (`tls_listen` is no longer used).
    match tls {
        Some((cert, key)) => {
            if let Some(tl) = tls_listen {
                println!("tls_listen ({tl}) is not used any more: HTTPS runs on {addr}");
            }
            let router = router.layer(axum::middleware::map_response(|mut r: Response| async move {
                r.headers_mut().insert("strict-transport-security", HeaderValue::from_static("max-age=31536000"));
                r
            }));
            serve_tls(addr, cert, key, router).await
        }
        None => serve_http(addr, router.layer(axum::Extension(PlainHttp))).await,
    }
}

fn routes(app: Shared) -> Router {
    let api = Router::new()
        .route("/snapshot", get(snapshot))
        .route("/events", get(events))
        .route("/txdb", post(txdb_write))
        .route("/about", get(about))
        .route("/developer", post(developer))
        .route("/banks", get(banks))
        .route("/bank-order", post(bank_order))
        .route("/banks/{id}", post(bank_save).delete(bank_remove))
        .route("/banks/{id}/env", post(bank_env))
        .route("/banks/{id}/install", post(bank_install))
        .route("/fetch/otp", post(fetch_otp))
        .route("/fetch/cancel", post(fetch_cancel))
        .route("/fetch/{id}", post(fetch_start))
        .route("/fetch/{id}/qr", get(fetch_qr))
        .route("/receipts/{id}/image", get(receipt_image))
        .route("/receipts/{id}/items/{line}/photo", get(item_photo))
        .route("/receipts/{id}/item-photos", post(item_photos_find))
        .route("/receipts/upload", post(receipt_upload).layer(axum::extract::DefaultBodyLimit::max(25 * 1024 * 1024)))
        .route("/receipts/scan", post(receipt_scan))
        .route("/cashew/sync", post(cashew_sync))
        .route("/receipts/pending", get(receipt_pending))
        .route("/receipts/pending/remove", post(receipt_pending_remove))
        .route("/receipts/pending/image", get(receipt_pending_image))
        .route("/receipts/reader", get(receipt_reader))
        .nest("/dev", dev_routes(app.clone()))
        .route("/logout", post(logout))
        .route("/calendar", get(calendar_get).post(calendar_set))
        .route("/reauth", post(reauth))
        .route("/password", post(password_set))
        .route("/passcode", post(passcode_set))
        .route("/passkey/register/start", post(pk_register_start))
        .route("/passkey/register/finish", post(pk_register_finish))
        .route("/passkeys", get(pk_list))
        .route("/passkeys/{id}", axum::routing::delete(pk_remove))
        .route("/device-key", post(device_key))
        .route("/sign-out-all", post(sign_out_all))
        .route("/cashew/accounts", get(cashew_accounts))
        .route("/cashew/reconcile", get(cashew_reconcile))
        .layer(middleware::from_fn_with_state(app.clone(), require_login))
        .layer(middleware::from_fn(same_origin))
        .route("/calendar.ics", get(calendar_feed))
        .route("/session", get(session))
        .route("/client-log", post(client_log).layer(axum::extract::DefaultBodyLimit::max(8 * 1024)))
        .route("/login", post(login))
        .route("/passkey/login/start", post(pk_login_start))
        .route("/passkey/login/finish", post(pk_login_finish));
    Router::new()
        .nest("/api", api)
        .fallback(static_file)
        // HTTP/2 sends the host as :authority, not a Host header: put it back, so passkeys and the
        // same-site check see the name the page was opened by
        .layer(middleware::map_request(|mut req: Request| async move {
            if !req.headers().contains_key(header::HOST) {
                if let Some(a) = req.uri().authority().map(|a| a.to_string()) {
                    if let Ok(v) = HeaderValue::from_str(&a) {
                        req.headers_mut().insert(header::HOST, v);
                    }
                }
            }
            req
        }))
        .layer(CompressionLayer::new().br(true).gzip(true))
        .with_state(app)
}

/// Developer modules mount here. While developer mode is off, every path
/// answers 404, as if it did not exist.
fn dev_routes(app: Shared) -> Router<Shared> {
    Router::new()
        .route("/modules", get(dev_modules))
        .layer(middleware::from_fn_with_state(app, require_developer))
}

// ---- calendar feed (BC8) --------------------------------------------------

/// The calendar link holds a secret token: it is sent once, when it is made or replaced, and only its last
/// 4 letters after that.
async fn calendar_get(State(app): State<Shared>) -> Json<Value> {
    let cfg = app.cfg.read().await;
    let on = !cfg.calendar_token.is_empty();
    let hint = if on { cfg.calendar_token.chars().rev().take(4).collect::<String>().chars().rev().collect::<String>() } else { String::new() };
    Json(json!({ "enabled": on, "token": Value::Null, "tokenHint": hint, "amounts": cfg.calendar_amounts }))
}

#[derive(Deserialize)]
struct CalendarBody {
    enabled: Option<bool>,
    rotate: Option<bool>,
    amounts: Option<bool>,
}

async fn calendar_set(
    State(app): State<Shared>,
    plain: Option<axum::Extension<PlainHttp>>,
    headers: HeaderMap,
    Json(body): Json<CalendarBody>,
) -> ApiResult<Json<Value>> {
    let makes = body.enabled == Some(true) || body.rotate == Some(true);
    if plain.is_some() && makes {
        return Err(ApiError(StatusCode::FORBIDDEN, "Open pennywise over https to make a calendar link.".into()));
    }
    if makes {
        need_elevated(&app, &headers).await?;
        audit("calendar link made", "calendar_token");
    }
    {
        let mut cfg = app.cfg.write().await;
        if let Some(on) = body.enabled {
            cfg.calendar_token = if on { auth::new_secret() } else { String::new() };
        }
        if body.rotate == Some(true) && !cfg.calendar_token.is_empty() {
            cfg.calendar_token = auth::new_secret();
        }
        if let Some(a) = body.amounts {
            cfg.calendar_amounts = a;
        }
        cfg.save(&app.cfg_path).map_err(bad)?;
    }
    let mut v = calendar_get(State(app.clone())).await.0;
    if makes {
        v["token"] = json!(app.cfg.read().await.calendar_token);   // this once
    }
    Ok(Json(v))
}

#[derive(Deserialize)]
struct FeedQuery {
    token: Option<String>,
}

async fn calendar_feed(State(app): State<Shared>, axum::extract::Query(q): axum::extract::Query<FeedQuery>) -> Response {
    let (token, amounts) = {
        let cfg = app.cfg.read().await;
        (cfg.calendar_token.clone(), cfg.calendar_amounts)
    };
    let given = q.token.unwrap_or_default();
    if token.is_empty() || !auth::same_secret(&token, &given) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let snap = app.snap.read().await.clone();
    let Some(snap) = snap else { return StatusCode::SERVICE_UNAVAILABLE.into_response() };
    let v: Value = serde_json::from_slice(&snap.body).unwrap_or(Value::Null);
    let stamp = chrono_stamp();
    (
        [(header::CONTENT_TYPE, "text/calendar; charset=utf-8"), (header::CACHE_CONTROL, "no-cache")],
        calendar::ics(&v, amounts, &stamp),
    )
        .into_response()
}

/// The ISO date `n` days ago (UTC is close enough for a 60-day window).
fn days_ago(n: i64) -> String {
    let s = chrono_stamp_at(-n * 86_400);
    format!("{}-{}-{}", &s[0..4], &s[4..6], &s[6..8])
}

/// Now as an iCalendar UTC stamp, `YYYYMMDDTHHMMSSZ`, without a date crate.
fn chrono_stamp() -> String {
    chrono_stamp_at(0)
}

fn chrono_stamp_at(offset_secs: i64) -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64 + offset_secs;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

// ---- auth -----------------------------------------------------------------

// ---- security: password again before secrets, audit log -----------------------------------

const ELEVATED_FOR: Duration = Duration::from_secs(300);

/// A secret change needs the password typed again in the last 5 minutes (POST /api/reauth).
async fn need_elevated(app: &Shared, headers: &HeaderMap) -> ApiResult<()> {
    let tok = auth::cookie_from(headers).unwrap_or_default();
    let mut el = app.elevated.lock().await;
    el.retain(|_, t| t.elapsed() < ELEVATED_FOR);
    if el.contains_key(&tok) {
        Ok(())
    } else {
        Err(ApiError(StatusCode::FORBIDDEN, "reauth: type your password again to change this".into()))
    }
}

/// One line per security event (time, action, which setting): never a value. ~/.local/state/penniwise/audit.log, 0600.
/// An error a page hit (the phone's browser), so it can be read on the PC:
/// ~/.local/state/penniwise/client-errors.log, 0600, at most 1 MB (then it stops growing).
async fn client_log(headers: HeaderMap, body: axum::body::Bytes) -> StatusCode {
    use std::io::Write;
    let Some(home) = std::env::var_os("HOME") else { return StatusCode::NO_CONTENT };
    let path = PathBuf::from(home).join(".local/state/penniwise/client-errors.log");
    if std::fs::metadata(&path).map(|m| m.len() > 1_000_000).unwrap_or(false) {
        return StatusCode::NO_CONTENT;
    }
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").chars().take(160).collect::<String>();
    let text = String::from_utf8_lossy(&body).replace(['\n', '\r'], " ");
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut o = std::fs::OpenOptions::new();
    o.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(mut f) = o.open(&path) {
        let _ = writeln!(f, "unix:{when}  {ua}  {text}");
    }
    StatusCode::NO_CONTENT
}

fn audit(action: &str, what: &str) {
    use std::io::Write;
    let path = match std::env::var_os("PENNIWISE_AUDIT") {
        Some(p) => PathBuf::from(p),
        None => {
            let Some(home) = std::env::var_os("HOME") else { return };
            PathBuf::from(home).join(".local/state/penniwise/audit.log")
        }
    };
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let mut o = std::fs::OpenOptions::new();
    o.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    if let Ok(mut f) = o.open(&path) {
        let t = chrono_now();
        let _ = writeln!(f, "{t}  {action}  {what}");
    }
}

fn chrono_now() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("unix:{s}")
}

#[derive(Deserialize)]
struct ReauthBody {
    #[serde(default)]
    password: String,
    #[serde(default)]
    passcode: String,
}

async fn reauth(
    State(app): State<Shared>,
    axum::extract::ConnectInfo(peer): axum::extract::ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<ReauthBody>,
) -> ApiResult<Json<Value>> {
    let addr = peer.ip().to_string();
    check_secret(&app, &addr, body.password, body.passcode).await?;
    let tok = auth::cookie_from(&headers).unwrap_or_default();
    app.elevated.lock().await.insert(tok, std::time::Instant::now());
    audit("password checked", &addr);
    Ok(Json(json!({ "ok": true, "seconds": ELEVATED_FOR.as_secs() })))
}

#[derive(Deserialize)]
struct PasswordBody {
    password: String,
}

/// A new password. The session secret changes too, so every other browser is signed out.
async fn password_set(
    State(app): State<Shared>,
    plain: Option<axum::Extension<PlainHttp>>,
    headers: HeaderMap,
    Json(body): Json<PasswordBody>,
) -> ApiResult<Response> {
    if plain.is_some() {
        return Err(ApiError(StatusCode::FORBIDDEN, "Open pennywise over https to change the password.".into()));
    }
    need_elevated(&app, &headers).await?;
    if body.password.chars().count() < 8 {
        return Err(bad("Use at least 8 characters."));
    }
    let pw = body.password;
    let hash = tokio::task::spawn_blocking(move || auth::hash_password(&pw)).await.map_err(|e| bad(e.to_string()))?;
    let mut cfg = app.cfg.write().await;
    cfg.password_hash = hash;
    cfg.session_secret = auth::new_secret();
    cfg.save(&app.cfg_path).map_err(bad)?;
    app.elevated.lock().await.clear();
    audit("password changed", "password_hash, session_secret");
    let cookie = auth::set_cookie(&auth::issue(&cfg.session_secret), app.secure);
    Ok(([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response())
}

/// Sign out every browser and phone: a new session secret; this browser gets a new cookie.
async fn sign_out_all(State(app): State<Shared>, headers: HeaderMap) -> ApiResult<Response> {
    need_elevated(&app, &headers).await?;
    let mut cfg = app.cfg.write().await;
    cfg.session_secret = auth::new_secret();
    cfg.save(&app.cfg_path).map_err(bad)?;
    app.elevated.lock().await.clear();
    audit("signed out everywhere", "session_secret");
    let cookie = auth::set_cookie(&auth::issue(&cfg.session_secret), app.secure);
    Ok(([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response())
}

/// Does Cashew match the banks? Per account the gap and the rows behind it (txdb cashew-reconcile).
async fn cashew_reconcile(State(app): State<Shared>) -> ApiResult<Json<Value>> {
    if !app.cfg.read().await.module_on("cashew") {
        return Err(bad("Cashew is not turned on in Settings (developer mode)."));
    }
    let out = app.txdb.run(&["cashew-reconcile".to_string()]).await.map_err(bad)?;
    serde_json::from_slice::<Value>(&out).map(Json).map_err(|e| bad(e.to_string()))
}

/// Each bank account and the Cashew account its rows go to (txdb cashew-accounts).
async fn cashew_accounts(State(app): State<Shared>) -> ApiResult<Json<Value>> {
    if !app.cfg.read().await.module_on("cashew") {
        return Err(bad("Cashew is not turned on in Settings (developer mode)."));
    }
    let out = app.txdb.run(&["cashew-accounts".to_string()]).await.map_err(bad)?;
    serde_json::from_slice::<Value>(&out).map(Json).map_err(|e| bad(e.to_string()))
}

/// Looks at the first byte of a connection: a TLS handshake (0x16) goes on to TLS; anything else is a plain
/// HTTP request, answered with a redirect to the same address over https and closed.
#[derive(Clone, Copy)]
struct HttpToHttps;

impl<S: Send + 'static> axum_server::accept::Accept<tokio::net::TcpStream, S> for HttpToHttps {
    type Stream = tokio::net::TcpStream;
    type Service = S;
    type Future = std::pin::Pin<Box<dyn std::future::Future<Output = std::io::Result<(Self::Stream, Self::Service)>> + Send>>;

    fn accept(&self, stream: tokio::net::TcpStream, service: S) -> Self::Future {
        Box::pin(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut first = [0u8; 1];
            let n = tokio::time::timeout(Duration::from_secs(10), stream.peek(&mut first)).await
                .map_err(|_| std::io::Error::new(std::io::ErrorKind::TimedOut, "no data"))??;
            if n == 1 && first[0] == 0x16 {
                return Ok((stream, service));
            }
            let mut stream = stream;
            let mut buf = vec![0u8; 8192];
            let mut len = 0;
            while len < buf.len() {
                let r = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut buf[len..])).await.unwrap_or(Ok(0))?;
                if r == 0 { break; }
                len += r;
                if buf[..len].windows(4).any(|w| w == b"\r\n\r\n") { break; }
            }
            let head = String::from_utf8_lossy(&buf[..len]);
            let path = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).filter(|p| p.starts_with('/')).unwrap_or("/");
            let host = head.lines().find_map(|l| l.strip_prefix("Host:").or_else(|| l.strip_prefix("host:"))).map(str::trim).unwrap_or("");
            let ok_host = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || ".:-[]".contains(c));
            let resp = if ok_host {
                format!("HTTP/1.1 308 Permanent Redirect\r\nLocation: https://{host}{path}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            } else {
                "HTTP/1.1 400 Bad Request\r\nContent-Length: 22\r\nConnection: close\r\n\r\nUse https:// instead.\n".to_string()
            };
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.shutdown().await;
            Err(std::io::Error::new(std::io::ErrorKind::Other, "plain http: sent to https"))
        })
    }
}

// ---- passkeys ---------------------------------------------------------------------------------

fn host_of(h: &HeaderMap) -> String {
    h.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("").to_string()
}
async fn wa(app: &Shared, h: &HeaderMap) -> ApiResult<webauthn_rs::Webauthn> {
    let ph = app.cfg.read().await.passkey_host.clone();
    passkey::webauthn(&ph, &host_of(h)).ok_or_else(|| {
        bad(if ph.is_empty() { "Passkeys are off: set passkey_host in the config.".to_string() }
            else { format!("Passkeys work at https://{ph}:8787 (browsers refuse them on an IP address).") })
    })
}
fn new_id() -> String {
    auth::new_secret()[..24].to_string()
}

#[derive(Deserialize)]
struct PkRegStart {
    name: String,
}

async fn pk_register_start(State(app): State<Shared>, headers: HeaderMap, Json(b): Json<PkRegStart>) -> ApiResult<Json<Value>> {
    need_elevated(&app, &headers).await?;
    let w = wa(&app, &headers).await?;
    let mut f = passkey::load();
    let user = *f.user.get_or_insert_with(webauthn_rs::prelude::Uuid::new_v4);
    passkey::save(&f).map_err(bad)?;
    let exclude: Vec<_> = f.passkeys.iter().map(|p| p.cred.cred_id().clone()).collect();
    let (challenge, state) = w.start_passkey_registration(user, "me", "pennywise", Some(exclude)).map_err(|e| bad(e.to_string()))?;
    let id = new_id();
    let mut m = app.pk_reg.lock().await;
    m.retain(|_, v| v.0.elapsed() < Duration::from_secs(300));
    let name = b.name.trim().chars().take(40).collect::<String>();
    m.insert(id.clone(), (std::time::Instant::now(), state, if name.is_empty() { "Passkey".into() } else { name }));
    Ok(Json(json!({ "id": id, "options": challenge })))
}

#[derive(Deserialize)]
struct PkFinish {
    id: String,
    credential: Value,
    #[serde(default)]
    device: String,
}

async fn pk_register_finish(State(app): State<Shared>, headers: HeaderMap, Json(b): Json<PkFinish>) -> ApiResult<Json<Value>> {
    need_elevated(&app, &headers).await?;
    let w = wa(&app, &headers).await?;
    let (_, state, name) = app.pk_reg.lock().await.remove(&b.id).ok_or_else(|| bad("This passkey request ran out. Try again."))?;
    let cred: webauthn_rs::prelude::RegisterPublicKeyCredential = serde_json::from_value(b.credential).map_err(|e| bad(e.to_string()))?;
    let pk = w.finish_passkey_registration(&cred, &state).map_err(|e| bad(format!("The passkey was not accepted: {e}")))?;
    let mut f = passkey::load();
    let id = new_id();
    f.passkeys.push(passkey::Stored { id: id.clone(), name: name.clone(), added: chrono_now(), cred: pk });
    passkey::save(&f).map_err(bad)?;
    audit("passkey added", &name);
    Ok(Json(json!({ "ok": true, "id": id })))
}

async fn pk_login_start(State(app): State<Shared>, headers: HeaderMap) -> ApiResult<Json<Value>> {
    let w = wa(&app, &headers).await?;
    let f = passkey::load();
    let creds: Vec<_> = f.passkeys.iter().map(|p| p.cred.clone()).collect();
    if creds.is_empty() {
        return Err(bad("No passkey is set up yet."));
    }
    let (challenge, state) = w.start_passkey_authentication(&creds).map_err(|e| bad(e.to_string()))?;
    let id = new_id();
    let mut m = app.pk_auth.lock().await;
    m.retain(|_, v| v.0.elapsed() < Duration::from_secs(300));
    m.insert(id.clone(), (std::time::Instant::now(), state));
    Ok(Json(json!({ "id": id, "options": challenge })))
}

/// A passkey login: sets the session, and (as the password check) allows secret changes for 5 minutes.
async fn pk_login_finish(
    State(app): State<Shared>,
    axum::extract::ConnectInfo(peer): axum::extract::ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(b): Json<PkFinish>,
) -> ApiResult<Response> {
    let addr = peer.ip().to_string();
    {
        let t = app.throttle.lock().await;
        if let Some(wait) = t.wait_left(&addr) {
            return Err(ApiError(StatusCode::TOO_MANY_REQUESTS, format!("Too many tries. Wait {} s.", wait.as_secs() + 1)));
        }
    }
    let w = wa(&app, &headers).await?;
    let (_, state) = app.pk_auth.lock().await.remove(&b.id).ok_or_else(|| bad("This passkey request ran out. Try again."))?;
    let cred: webauthn_rs::prelude::PublicKeyCredential = serde_json::from_value(b.credential).map_err(|e| bad(e.to_string()))?;
    let res = match w.finish_passkey_authentication(&cred, &state) {
        Ok(r) => r,
        Err(e) => {
            app.throttle.lock().await.fail(&addr);
            audit("passkey refused", &addr);
            return Err(ApiError(StatusCode::UNAUTHORIZED, format!("The passkey was not accepted: {e}")));
        }
    };
    let mut f = passkey::load();
    let mut used = String::new();
    for p in f.passkeys.iter_mut() {
        if p.cred.cred_id() == res.cred_id() {
            p.cred.update_credential(&res);
            used = p.name.clone();
        }
    }
    let _ = passkey::save(&f);
    app.throttle.lock().await.ok(&addr);
    let cfg = app.cfg.read().await;
    let token = auth::issue(&cfg.session_secret);
    app.elevated.lock().await.insert(token.clone(), std::time::Instant::now());
    audit("passkey login", &used);
    let mut out = json!({ "ok": true });
    if !b.device.is_empty() {
        out["deviceKey"] = json!(passkey::device_key(&b.device).map_err(bad)?);
    }
    Ok(([(header::SET_COOKIE, auth::set_cookie(&token, app.secure))], Json(out)).into_response())
}

async fn pk_list(State(app): State<Shared>) -> Json<Value> {
    let ph = app.cfg.read().await.passkey_host.clone();
    let f = passkey::load();
    Json(json!({ "host": ph, "passkeys": f.passkeys.iter().map(|p| json!({ "id": p.id, "name": p.name, "added": p.added })).collect::<Vec<_>>() }))
}

async fn pk_remove(State(app): State<Shared>, headers: HeaderMap, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    need_elevated(&app, &headers).await?;
    let mut f = passkey::load();
    let before = f.passkeys.len();
    f.passkeys.retain(|p| p.id != id);
    if f.passkeys.len() == before {
        return Err(bad("No such passkey."));
    }
    passkey::save(&f).map_err(bad)?;
    audit("passkey removed", &id);
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct DeviceBody {
    device: String,
}
/// The key that opens this device's saved data with a passkey (logged in only).
async fn device_key(Json(b): Json<DeviceBody>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "key": passkey::device_key(&b.device).map_err(bad)? })))
}

/// Set on requests that came in on the plain-HTTP listener while HTTPS also runs.
#[derive(Clone, Copy)]
struct PlainHttp;

/// A write (POST, DELETE, …) must come from pennywise's own pages: a browser sends Origin and Sec-Fetch-Site,
/// and a request another site makes the browser send is refused (on top of the SameSite=Strict cookie).
async fn same_origin(req: Request, next: Next) -> Response {
    let m = req.method();
    if m == axum::http::Method::GET || m == axum::http::Method::HEAD || m == axum::http::Method::OPTIONS {
        return next.run(req).await;
    }
    let h = req.headers();
    if h.get("sec-fetch-site").and_then(|v| v.to_str().ok()).is_some_and(|v| v == "cross-site") {
        return ApiError(StatusCode::FORBIDDEN, "cross-site request".into()).into_response();
    }
    if let (Some(origin), Some(host)) = (h.get(header::ORIGIN).and_then(|v| v.to_str().ok()), h.get(header::HOST).and_then(|v| v.to_str().ok())) {
        let o = origin.split("://").nth(1).unwrap_or(origin);
        if o != host {
            return ApiError(StatusCode::FORBIDDEN, "request from another site".into()).into_response();
        }
    }
    next.run(req).await
}

async fn require_login(State(app): State<Shared>, req: Request, next: Next) -> Response {
    let ok = match auth::cookie_from(req.headers()) {
        Some(t) => auth::valid(&app.cfg.read().await.session_secret, &t),
        None => false,
    };
    if ok { next.run(req).await } else { ApiError(StatusCode::UNAUTHORIZED, "log in first".into()).into_response() }
}

async fn require_developer(State(app): State<Shared>, req: Request, next: Next) -> Response {
    if app.cfg.read().await.developer.enabled { next.run(req).await } else { StatusCode::NOT_FOUND.into_response() }
}

async fn session(State(app): State<Shared>, headers: HeaderMap) -> Json<Value> {
    let cfg = app.cfg.read().await;
    let logged_in = auth::cookie_from(&headers).is_some_and(|t| auth::valid(&cfg.session_secret, &t));
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    let here = passkey::webauthn(&cfg.passkey_host, host).is_some();
    Json(json!({ "loggedIn": logged_in, "passcode": !cfg.passcode_hash.is_empty(),
                 "passkey": here && !passkey::load().passkeys.is_empty(), "passkeyHere": here,
                 "passkeyHost": cfg.passkey_host }))
}

#[derive(Deserialize)]
struct LoginBody {
    #[serde(default)]
    password: String,
    #[serde(default)]
    passcode: String,
}

/// Wrong passcodes: 6 digits are few, so they are counted for the whole server. 5 in a row: wait 10
/// minutes. 10 in a day: passcode login is off until a login with the password.
#[derive(Default)]
struct PasscodeGuard {
    in_row: u32,
    day: Vec<std::time::Instant>,
    wait_until: Option<std::time::Instant>,
    off: bool,
}

impl PasscodeGuard {
    fn check(&mut self) -> Result<(), String> {
        if self.off {
            return Err("Passcode login is off after too many wrong tries. Log in with the password.".into());
        }
        if let Some(t) = self.wait_until {
            if t > std::time::Instant::now() {
                return Err(format!("Too many wrong passcodes. Wait {} min.", (t - std::time::Instant::now()).as_secs() / 60 + 1));
            }
        }
        Ok(())
    }
    fn fail(&mut self) {
        let now = std::time::Instant::now();
        self.in_row += 1;
        self.day.retain(|t| now.duration_since(*t) < Duration::from_secs(86400));
        self.day.push(now);
        if self.in_row >= 5 {
            self.wait_until = Some(now + Duration::from_secs(600));
            self.in_row = 0;
        }
        if self.day.len() >= 10 {
            self.off = true;
        }
    }
    fn ok(&mut self) {
        self.in_row = 0;
    }
}

/// The password or the passcode, checked with the throttles. Ok(true) = right.
async fn check_secret(app: &Shared, addr: &str, password: String, passcode: String) -> ApiResult<()> {
    let use_code = password.is_empty() && !passcode.is_empty();
    let mut throttle = app.throttle.lock().await;
    if let Some(wait) = throttle.wait_left(addr) {
        return Err(ApiError(StatusCode::TOO_MANY_REQUESTS, format!("Too many tries. Wait {} s.", wait.as_secs() + 1)));
    }
    if use_code {
        app.passcode_guard.lock().await.check().map_err(|e| ApiError(StatusCode::TOO_MANY_REQUESTS, e))?;
    }
    let cfg = app.cfg.read().await;
    let (hash, secret) = if use_code { (cfg.passcode_hash.clone(), passcode) } else { (cfg.password_hash.clone(), password) };
    drop(cfg);
    if hash.is_empty() {
        return Err(ApiError(StatusCode::UNAUTHORIZED, "No passcode is set. Log in with the password.".into()));
    }
    let ok = tokio::task::spawn_blocking(move || auth::verify_password(&hash, &secret)).await.unwrap_or(false);
    if !ok {
        let n = throttle.fail(addr);
        if use_code {
            app.passcode_guard.lock().await.fail();
        }
        eprintln!("wrong {} from {addr} ({n} in a row)", if use_code { "passcode" } else { "password" });
        audit(if use_code { "wrong passcode" } else { "wrong password" }, addr);
        return Err(ApiError(StatusCode::UNAUTHORIZED, if use_code { "Wrong passcode." } else { "Wrong password." }.into()));
    }
    throttle.ok(addr);
    let mut g = app.passcode_guard.lock().await;
    if use_code { g.ok() } else { *g = PasscodeGuard::default() }   // the password clears every passcode block
    Ok(())
}

#[derive(Deserialize)]
struct PasscodeBody {
    passcode: String,
}

/// Set the 6-digit passcode (needs the password or passcode again).
async fn passcode_set(State(app): State<Shared>, headers: HeaderMap, Json(body): Json<PasscodeBody>) -> ApiResult<Json<Value>> {
    need_elevated(&app, &headers).await?;
    let p = body.passcode.trim().to_string();
    if p.len() != 6 || !p.chars().all(|c| c.is_ascii_digit()) {
        return Err(bad("The passcode is 6 digits."));
    }
    let hash = tokio::task::spawn_blocking(move || auth::hash_password(&p)).await.map_err(|e| bad(e.to_string()))?;
    let mut cfg = app.cfg.write().await;
    cfg.passcode_hash = hash;
    cfg.save(&app.cfg_path).map_err(bad)?;
    *app.passcode_guard.lock().await = PasscodeGuard::default();
    audit("passcode set", "passcode_hash");
    Ok(Json(json!({ "ok": true })))
}

async fn login(
    State(app): State<Shared>,
    axum::extract::ConnectInfo(peer): axum::extract::ConnectInfo<std::net::SocketAddr>,
    Json(body): Json<LoginBody>,
) -> ApiResult<Response> {
    let addr = peer.ip().to_string();
    check_secret(&app, &addr, body.password, body.passcode).await?;
    let cfg = app.cfg.read().await;
    let cookie = auth::set_cookie(&auth::issue(&cfg.session_secret), app.secure);
    Ok(([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response())
}

async fn logout() -> Response {
    ([(header::SET_COOKIE, auth::clear_cookie())], Json(json!({ "ok": true }))).into_response()
}

// ---- snapshot -------------------------------------------------------------

/// Rebuilds the snapshot whenever asked, coalescing bursts of requests.
async fn snapshot_loop(app: Shared) {
    loop {
        app.snap_wanted.notified().await;
        tokio::time::sleep(Duration::from_millis(120)).await;
        let cfg = app.cfg.read().await.clone();
        match app.txdb.snapshot(|m| cfg.module_on(m)).await {
            Ok(s) => {
                let changed = app.snap.read().await.as_ref().map(|old| old.etag != s.etag).unwrap_or(true);
                let etag = s.etag.clone();
                *app.snap.write().await = Some(s);
                *app.snap_error.write().await = None;
                if changed {
                    app.emit("snapshot", json!({ "etag": etag }));
                }
            }
            Err(e) => {
                eprintln!("snapshot failed: {e}");
                *app.snap_error.write().await = Some(e.clone());
                app.emit("snapshot-error", json!({ "error": e }));
            }
        }
    }
}

#[derive(Deserialize)]
struct SnapQuery {
    part: Option<String>,
}

async fn snapshot(
    State(app): State<Shared>,
    headers: HeaderMap,
    axum::extract::Query(q): axum::extract::Query<SnapQuery>,
) -> ApiResult<Response> {
    let snap = app.snap.read().await.clone();
    let Some(snap) = snap else {
        let err = app.snap_error.read().await.clone().unwrap_or_else(|| "loading".into());
        return Err(ApiError(StatusCode::SERVICE_UNAVAILABLE, err));
    };
    if q.part.as_deref() == Some("summary") {
        let since = days_ago(60);
        let body = txdb::summary(&snap.body, &since).map_err(bad)?;
        return Ok((
            [(header::CONTENT_TYPE, HeaderValue::from_static("application/json")), (header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
            body,
        )
            .into_response());
    }
    let etag = HeaderValue::from_str(&snap.etag).unwrap();
    if headers.get(header::IF_NONE_MATCH) == Some(&etag) {
        return Ok((StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response());
    }
    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/json")),
            (header::ETAG, etag),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
        ],
        snap.body,
    )
        .into_response())
}

async fn events(State(app): State<Shared>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    // A client that fell behind (a receipt scan streams many lines) is told to reload the whole snapshot
    // ("resync") instead of silently losing events, the snapshot one among them.
    let events = BroadcastStream::new(app.events.subscribe()).map(|ev| {
        Ok(match ev {
            Ok(ev) => Event::default().event(ev.name).data(ev.data.to_string()),
            Err(_lagged) => Event::default().event("resync").data("{}"),
        })
    });
    // A named ping the page can see (a comment fires no event), so it can tell a dead stream from a quiet one.
    let pings = futures::stream::unfold((), |_| async {
        tokio::time::sleep(Duration::from_secs(15)).await;
        Some((Ok(Event::default().event("ping").data("{}")), ()))
    });
    let stream = events.merge(pings);
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(20)))
}

// ---- writes ---------------------------------------------------------------

#[derive(Deserialize)]
struct WriteBody {
    args: Vec<String>,
    /// Sent back in the `write-done` event, so the page can match it.
    #[serde(default)]
    write_no: u64,
}

async fn txdb_write(State(app): State<Shared>, Json(body): Json<WriteBody>) -> ApiResult<Json<Value>> {
    let result = app.txdb.write(&body.args).await;
    // `txn-category` does not touch data/.changed, so always rebuild.
    app.snap_wanted.notify_one();
    match result {
        Ok(()) => {
            app.emit("write-done", json!({ "writeNo": body.write_no, "ok": true }));
            Ok(Json(json!({ "ok": true })))
        }
        Err(e) => {
            app.emit("write-done", json!({ "writeNo": body.write_no, "ok": false, "error": e }));
            Err(bad(e))
        }
    }
}

// ---- about and developer mode ---------------------------------------------

async fn about(State(app): State<Shared>) -> Json<Value> {
    let cfg = app.cfg.read().await;
    Json(json!({
        "version": VERSION,
        "schema": app.txdb.schema_version(),
        "dataFolder": cfg.txdb_home,
        "reader": cfg.reader().is_some(),
        "developer": cfg.developer.enabled,
        "modules": if cfg.developer.enabled { json!(cfg.developer.modules) } else { json!({}) },
    }))
}

#[derive(Deserialize)]
struct DeveloperBody {
    enabled: Option<bool>,
    modules: Option<BTreeMap<String, bool>>,
}

/// Known developer modules. A new personal feature adds its name here.
const DEV_MODULES: &[&str] = &["cashew"];

async fn developer(State(app): State<Shared>, Json(body): Json<DeveloperBody>) -> ApiResult<Json<Value>> {
    let mut cfg = app.cfg.write().await;
    if let Some(on) = body.enabled {
        cfg.developer.enabled = on;
    }
    if let Some(mods) = body.modules {
        if !cfg.developer.enabled {
            return Err(ApiError(StatusCode::NOT_FOUND, "not found".into()));
        }
        for (k, v) in mods {
            if !DEV_MODULES.contains(&k.as_str()) {
                return Err(bad(format!("unknown module {k}")));
            }
            cfg.developer.modules.insert(k, v);
        }
    }
    cfg.save(&app.cfg_path).map_err(bad)?;
    let out = json!({ "developer": cfg.developer.enabled, "modules": cfg.developer.modules });
    drop(cfg);
    app.snap_wanted.notify_one();
    Ok(Json(out))
}

async fn dev_modules(State(app): State<Shared>) -> Json<Value> {
    let cfg = app.cfg.read().await;
    let list: Vec<Value> = DEV_MODULES
        .iter()
        .map(|m| json!({ "id": m, "on": cfg.developer.modules.get(*m).copied().unwrap_or(false) }))
        .collect();
    Json(json!(list))
}

// ---- banks ----------------------------------------------------------------

async fn banks(State(app): State<Shared>) -> Json<Value> {
    let cfg = app.cfg.read().await;
    let running = app.running.lock().await.as_ref().map(|r| r.bank.clone());
    let jobs = app.jobs.lock().await.clone();
    let mut kinds: Vec<_> = BANK_KINDS.iter().collect();
    kinds.sort_by_key(|k| cfg.bank_order.iter().position(|id| id == k.id).unwrap_or(usize::MAX));
    let list: Vec<Value> = kinds
        .into_iter()
        .map(|k| {
            let bank = cfg.bank(k.id);
            json!({
                "id": k.id,
                "label": k.label,
                "txdb": k.txdb,
                "login": k.login,
                "configured": bank.is_some(),
                "dir": bank.map(|b| b.dir.clone()),
                "dirOk": bank.is_some_and(|b| b.dir.join("src").exists()),
                "installed": bank.is_some_and(|b| b.dir.join(".venv/bin/python").exists()),
                "env": bank.map(|b| json!(fetch::env_view(b, k))).unwrap_or(json!([])),
                "status": bank.map(fetch::read_status).unwrap_or(Value::Null),
                "running": running.as_deref() == Some(k.id),
                "installing": jobs.contains(&format!("install:{}", k.id)),
            })
        })
        .collect();
    // where the key of the encrypted bank passwords is kept: "keyring" (the desktop keyring) or "file"
    Json(json!({ "banks": list, "running": running, "secretsKey": secrets::key_place() }))
}

#[derive(Deserialize)]
struct OrderBody {
    ids: Vec<String>,
}

/// AN7: the order banks show in, kept on the server so every device uses it.
async fn bank_order(State(app): State<Shared>, Json(body): Json<OrderBody>) -> ApiResult<Json<Value>> {
    let mut ids: Vec<String> = Vec::new();
    for id in body.ids {
        if bank_kind(&id).is_none() {
            return Err(bad(format!("unknown bank {id}")));
        }
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let mut cfg = app.cfg.write().await;
    cfg.bank_order = ids.clone();
    cfg.save(&app.cfg_path).map_err(bad)?;
    Ok(Json(json!({ "ok": true, "order": ids })))
}

#[derive(Deserialize)]
struct BankBody {
    dir: PathBuf,
}

async fn bank_save(State(app): State<Shared>, Path(id): Path<String>, Json(body): Json<BankBody>) -> ApiResult<Json<Value>> {
    bank_kind(&id).ok_or_else(|| bad("unknown bank"))?;
    if !body.dir.join("src").join("main.py").exists() {
        return Err(bad(format!("{} does not look like a fetcher folder (no src/main.py)", body.dir.display())));
    }
    let mut cfg = app.cfg.write().await;
    cfg.banks.retain(|b| b.id != id);
    cfg.banks.push(Bank { id, dir: body.dir });
    cfg.save(&app.cfg_path).map_err(bad)?;
    Ok(Json(json!({ "ok": true })))
}

async fn bank_remove(State(app): State<Shared>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let mut cfg = app.cfg.write().await;
    cfg.banks.retain(|b| b.id != id);
    cfg.save(&app.cfg_path).map_err(bad)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct EnvBody {
    values: BTreeMap<String, String>,
}

async fn bank_env(
    State(app): State<Shared>,
    plain: Option<axum::Extension<PlainHttp>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<EnvBody>,
) -> ApiResult<Json<Value>> {
    need_elevated(&app, &headers).await?;
    let cfg = app.cfg.read().await;
    let bank = cfg.bank(&id).ok_or_else(|| bad("add the bank first"))?;
    let kind = bank_kind(&id).ok_or_else(|| bad("unknown bank"))?;
    if plain.is_some() {
        return Err(ApiError(StatusCode::FORBIDDEN, "Open pennywise over https (port of tls_listen) to change bank passwords.".into()));
    }
    fetch::write_env(bank, kind, &body.values).map_err(bad)?;
    audit("bank settings saved", &format!("{id}: {}", body.values.keys().cloned().collect::<Vec<_>>().join(", ")));
    let view = fetch::env_view(bank, kind);
    drop(cfg);
    app.reload_secrets().await;
    Ok(Json(json!({ "ok": true, "env": view })))
}

async fn bank_install(State(app): State<Shared>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let bank = app.cfg.read().await.bank(&id).cloned().ok_or_else(|| bad("add the bank first"))?;
    let kind = bank_kind(&id).ok_or_else(|| bad("unknown bank"))?;
    let job = format!("install:{id}");
    if !app.jobs.lock().await.insert(job.clone()) {
        return Err(bad("the install already runs"));
    }
    let app2 = app.clone();
    tokio::spawn(async move {
        let mut result = Ok(());
        for step in fetch::install_steps(kind) {
            let a = app2.clone();
            let j = job.clone();
            result = fetch::run_step(&bank.dir, &step, |line| a.emit("job", json!({ "job": j, "line": line }))).await;
            if result.is_err() {
                break;
            }
        }
        app2.jobs.lock().await.remove(&job);
        let (ok, error) = match result {
            Ok(()) => (true, None),
            Err(e) => (false, Some(e)),
        };
        app2.emit("job-done", json!({ "job": job, "ok": ok, "error": error }));
    });
    Ok(Json(json!({ "ok": true, "job": format!("install:{id}") })))
}

// ---- fetching -------------------------------------------------------------

async fn fetch_start(State(app): State<Shared>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let cfg = app.cfg.read().await.clone();
    let bank = cfg.bank(&id).cloned().ok_or_else(|| bad("this bank is not set up"))?;
    let kind = bank_kind(&id).ok_or_else(|| bad("unknown bank"))?;
    let mut running = app.running.lock().await;
    if let Some(r) = running.as_ref() {
        return Err(bad(format!("{} is fetching. One fetch runs at a time.", r.bank.to_uppercase())));
    }
    let (run, mut child) = fetch::start(&bank, &cfg.txdb_home).map_err(bad)?;
    *running = Some(run);
    drop(running);
    app.emit("fetch-start", json!({ "bank": id }));

    let app2 = app.clone();
    let txdb_name = kind.txdb.to_string();
    tokio::spawn(async move {
        let status = child.wait().await;
        *app2.running.lock().await = None;
        let last = app2.txdb.run(&["last-run".to_string(), txdb_name]).await.ok();
        let last: Value = last.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        app2.emit("fetch-done", json!({
            "bank": id,
            "exit": status.ok().and_then(|s| s.code()),
            "lastRun": last,
            "status": fetch::read_status(&bank),
        }));
        // A bill added before its bank row arrives is filed only by this run.
        run_auto_link(app2.clone()).await;
        app2.snap_wanted.notify_one();
    });
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct OtpBody {
    code: String,
}

async fn fetch_otp(State(app): State<Shared>, Json(body): Json<OtpBody>) -> ApiResult<Json<Value>> {
    let mut running = app.running.lock().await;
    let run = running.as_mut().ok_or_else(|| bad("no fetch is running"))?;
    fetch::send_otp(run, &body.code).await.map_err(bad)?;
    Ok(Json(json!({ "ok": true })))
}

async fn fetch_cancel(State(app): State<Shared>) -> ApiResult<Json<Value>> {
    let bank = app.running.lock().await.as_ref().map(|r| r.bank.clone()).ok_or_else(|| bad("no fetch is running"))?;
    let cfg = app.cfg.read().await;
    let bank = cfg.bank(&bank).ok_or_else(|| bad("unknown bank"))?;
    fetch::cancel(bank).map_err(bad)?;
    Ok(Json(json!({ "ok": true })))
}

/// The login QR the fetcher wrote. Only served while that bank fetches.
async fn fetch_qr(State(app): State<Shared>, Path(id): Path<String>) -> ApiResult<Response> {
    let cfg = app.cfg.read().await;
    let bank = cfg.bank(&id).ok_or_else(|| bad("unknown bank"))?;
    let status = fetch::read_status(bank);
    let qr = status.get("qr").and_then(Value::as_str).filter(|s| !s.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| fetch::output_dir(bank).join("qr.png"));
    let qr = if qr.is_absolute() { qr } else { bank.dir.join(qr) };
    if !qr.starts_with(&bank.dir) {
        return Err(bad("QR outside the fetcher folder"));
    }
    let bytes = tokio::fs::read(&qr).await.map_err(|_| ApiError(StatusCode::NOT_FOUND, "no QR now".into()))?;
    Ok(([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "no-store")], bytes).into_response())
}

// ---- receipts (shop bills) ------------------------------------------------

fn valid_receipt_id(id: &str) -> bool {
    id.len() < 80 && id.starts_with("rcpt-") && id[5..].chars().all(|c| c.is_ascii_hexdigit())
}

#[derive(Deserialize)]
struct ImageQuery {
    /// "1" or "true" asks for the thumbnail.
    #[serde(default)]
    thumb: Option<String>,
}

/// The receipt photo: the stored file, or the copy kept in the database
/// (exported once to a cache file).
async fn receipt_image(
    State(app): State<Shared>,
    Path(id): Path<String>,
    axum::extract::Query(q): axum::extract::Query<ImageQuery>,
) -> ApiResult<Response> {
    if !valid_receipt_id(&id) {
        return Err(bad("bad receipt id"));
    }
    let data = app.txdb.data_dir();
    let (stored, thumb) = app.txdb.receipt_paths(&id).ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "no such receipt".into()))?;
    let want_thumb = matches!(q.thumb.as_deref(), Some("1") | Some("true"));
    let pick = if want_thumb && !thumb.is_empty() { thumb } else { stored };
    let mut file = data.join(&pick);
    if pick.is_empty() || !file.starts_with(&data) || !file.is_file() {
        let cache = std::env::temp_dir().join("penniwise-receipts");
        let _ = std::fs::create_dir_all(&cache);
        file = cache.join(format!("{id}.jpg"));
        if !file.is_file() {
            app.txdb
                .run(&["receipt-image-export".into(), id.clone(), file.to_string_lossy().into()])
                .await
                .map_err(|_| ApiError(StatusCode::NOT_FOUND, "this bill has no photo".into()))?;
        }
    }
    let bytes = tokio::fs::read(&file).await.map_err(|_| ApiError(StatusCode::NOT_FOUND, "photo missing".into()))?;
    let mime = mime_guess::from_path(&file).first_or(mime_guess::mime::IMAGE_JPEG);
    Ok(([(header::CONTENT_TYPE, mime.to_string()), (header::CACHE_CONTROL, "private, max-age=86400".into())], bytes).into_response())
}

/// One bill line's product photo (PNG), cropped from the bill's screenshot.
/// The browser keeps it but asks again each time (ETag: a hash of the PNG), so a re-crop shows at once.
async fn item_photo(State(app): State<Shared>, Path((id, line)): Path<(String, i64)>, headers: HeaderMap) -> ApiResult<Response> {
    if !valid_receipt_id(&id) {
        return Err(bad("bad receipt id"));
    }
    let png = app.txdb.item_photo(&id, line).ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "no photo for this line".into()))?;
    let etag = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        png.hash(&mut h);
        HeaderValue::from_str(&format!("\"{:016x}\"", h.finish())).unwrap()
    };
    if headers.get(header::IF_NONE_MATCH) == Some(&etag) {
        return Ok((StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response());
    }
    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("image/png")),
            (header::ETAG, etag),
            (header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache")),
        ],
        png,
    )
        .into_response())
}

/// Looks for the product photos of one bill again (txdb item-photos <id>).
async fn item_photos_find(State(app): State<Shared>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    if !valid_receipt_id(&id) {
        return Err(bad("bad receipt id"));
    }
    let out = app.txdb.run(&["item-photos".into(), id]).await.map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    app.snap_wanted.notify_one();
    let v: Value = serde_json::from_slice(&out).unwrap_or(Value::Null);
    let found = v.as_array().and_then(|a| a.first()).and_then(|r| r["found"].as_u64()).unwrap_or(0);
    Ok(Json(json!({ "found": found, "skipped": v.get("skipped") })))
}

async fn receipt_reader(State(app): State<Shared>) -> Json<Value> {
    let cfg = app.cfg.read().await;
    let jobs = app.jobs.lock().await;
    Json(json!({ "reader": cfg.reader().is_some(), "inbox": cfg.inbox(), "scanning": jobs.contains("scan") }))
}

/// Saves one photo (raw body; name in `x-filename`) into the inbox, then
/// starts a scan when the receipt reader is set up.
async fn receipt_upload(State(app): State<Shared>, headers: HeaderMap, body: axum::body::Bytes) -> ApiResult<Json<Value>> {
    let kind = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("");
    let ext = match kind {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        _ => return Err(bad("send a JPEG, PNG or WebP photo")),
    };
    if body.len() < 100 {
        return Err(bad("the photo is empty"));
    }
    let inbox = app.cfg.read().await.inbox();
    tokio::fs::create_dir_all(&inbox).await.map_err(|e| bad(e.to_string()))?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let name = format!("penniwise-{stamp}.{ext}");
    let path = inbox.join(&name);
    tokio::fs::write(&path, &body).await.map_err(|e| bad(e.to_string()))?;
    let started = start_scan(app.clone()).await;
    Ok(Json(json!({ "ok": true, "file": name, "scanning": started })))
}

/// The photos in the inbox the next scan would read (receipt-ledger-stitcher `pending`), each with
/// `problem` set when the file is cut off. `scanning` says whether a scan runs now.
async fn receipt_pending(State(app): State<Shared>) -> ApiResult<Json<Value>> {
    let (reader, inbox) = {
        let cfg = app.cfg.read().await;
        (cfg.reader(), cfg.inbox())
    };
    let scanning = app.jobs.lock().await.contains("scan");
    let Some(reader) = reader else { return Ok(Json(json!({ "photos": [], "scanning": false }))) };
    let out = tokio::process::Command::new(reader.join(".venv/bin/python"))
        .args(["-m", "src.main", "pending", "--folder"])
        .arg(&inbox)
        .current_dir(&reader)
        .output()
        .await
        .map_err(|e| bad(e.to_string()))?;
    let photos: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| json!([]));
    Ok(Json(json!({ "photos": photos, "scanning": scanning })))
}

#[derive(Deserialize)]
struct PendingRemove {
    name: String,
}

/// A waiting photo that cannot be read (a cut-off upload): removed from the inbox. Only a plain file
/// name inside the inbox is accepted.
async fn receipt_pending_remove(State(app): State<Shared>, Json(body): Json<PendingRemove>) -> ApiResult<Json<Value>> {
    let name = body.name;
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.starts_with('.') {
        return Err(bad("Not a photo name."));
    }
    let path = app.cfg.read().await.inbox().join(&name);
    tokio::fs::remove_file(&path).await.map_err(|e| bad(e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct PendingImage {
    name: String,
}

/// One photo still waiting in the inbox, for the photo grid. Only a plain image file name inside the
/// inbox is served (the same checks as pending/remove).
async fn receipt_pending_image(
    State(app): State<Shared>,
    axum::extract::Query(q): axum::extract::Query<PendingImage>,
) -> ApiResult<Response> {
    let name = q.name;
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.starts_with('.') {
        return Err(bad("Not a photo name."));
    }
    let inbox = app.cfg.read().await.inbox();
    let path = inbox.join(&name);
    let mime = mime_guess::from_path(&path).first_or_octet_stream();
    if mime.type_() != mime_guess::mime::IMAGE || !path.starts_with(&inbox) {
        return Err(bad("Not a photo."));
    }
    let bytes = tokio::fs::read(&path).await.map_err(|_| ApiError(StatusCode::NOT_FOUND, "photo missing".into()))?;
    Ok(([(header::CONTENT_TYPE, mime.to_string()), (header::CACHE_CONTROL, "no-store".into())], bytes).into_response())
}

#[derive(Deserialize, Default)]
struct CashewSyncBody {
    /// One transaction id: send only that payment (also when tracked: a changed split replaces its old rows).
    #[serde(default)]
    only: Option<String>,
}

/// Sends to Cashew from this PC (txdb cashew-chromium sync, the same as the widget's sync button). Runs as the
/// "cashew" job: its lines stream as `job` events and `job-done` ends it. Developer mode with Cashew only.
async fn cashew_sync(State(app): State<Shared>, Json(body): Json<CashewSyncBody>) -> ApiResult<Json<Value>> {
    let (home, python, on) = {
        let cfg = app.cfg.read().await;
        (cfg.txdb_home.clone(), cfg.python.clone(), cfg.module_on("cashew"))
    };
    if !on {
        return Err(bad("Cashew is not turned on in Settings (developer mode)."));
    }
    let only = body.only.filter(|s| !s.is_empty());
    if let Some(id) = &only {
        // one id, or a transfer's two leg ids joined by a comma
        if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '~' || c == ',') {
            return Err(bad("Not a transaction id."));
        }
    }
    if !app.jobs.lock().await.insert("cashew".into()) {
        return Ok(Json(json!({ "ok": true, "running": true })));
    }
    let app2 = app.clone();
    tokio::spawn(async move {
        let mut step = vec![python, home.join("bin").join("txdb").to_string_lossy().into(), "cashew-chromium".into(),
                            "sync".into(), "--send".into(), "--json".into()];
        if let Some(id) = only {
            step.push(format!("--only={id}"));
        }
        let a = app2.clone();
        // the last JSON line is the sync's result (--json): it says what is still not in Cashew, and why
        let last = std::sync::Arc::new(std::sync::Mutex::new(None::<Value>));
        let l2 = last.clone();
        let result = fetch::run_step(&home, &step, |line| {
            if line.starts_with('{') {
                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                    *l2.lock().unwrap() = Some(v);
                    return;
                }
            }
            a.emit("job", json!({ "job": "cashew", "line": line }))
        }).await;
        let res = last.lock().unwrap().take();
        let not_in = res.as_ref().and_then(|v| v.get("notInCashew").cloned()).unwrap_or(Value::Null);
        app2.jobs.lock().await.remove("cashew");
        app2.snap_wanted.notify_one();
        let sync_error = res.as_ref().and_then(|v| v.get("error")).and_then(|e| e.as_str()).map(str::to_string);
        let (ok, error) = match result {
            Ok(()) => (true, None),
            Err(e) => (false, Some(sync_error.unwrap_or(e))),
        };
        app2.emit("job-done", json!({ "job": "cashew", "ok": ok, "error": error, "notInCashew": not_in }));
    });
    Ok(Json(json!({ "ok": true, "running": true })))
}

async fn receipt_scan(State(app): State<Shared>) -> ApiResult<Json<Value>> {
    if app.cfg.read().await.reader().is_none() {
        return Err(bad("The receipt reader is not set up on this PC."));
    }
    Ok(Json(json!({ "ok": true, "scanning": start_scan(app).await })))
}

/// Runs the receipt reader over the inbox (one scan at a time), then links
/// what it can. Output lines stream as `job` events with job "scan".
async fn start_scan(app: Shared) -> bool {
    let (reader, inbox) = {
        let cfg = app.cfg.read().await;
        (cfg.reader(), cfg.inbox())
    };
    let Some(reader) = reader else { return false };
    if !app.jobs.lock().await.insert("scan".into()) {
        return true;
    }
    tokio::spawn(async move {
        let steps = vec![
            vec![".venv/bin/python".to_string(), "-m".into(), "src.main".into(), "scan".into(), "--method".into(), "H-vision-llm-gemma".into(), "--folder".into(), inbox.to_string_lossy().into()],
            vec![".venv/bin/python".to_string(), "-m".into(), "src.main".into(), "auto-link".into()],
        ];
        let mut result = Ok(());
        for step in steps {
            let a = app.clone();
            result = fetch::run_step(&reader, &step, |line| a.emit("job", json!({ "job": "scan", "line": line }))).await;
            if result.is_err() {
                break;
            }
        }
        if result.is_ok() {
            // New bills: fill in what the reader missed so each adds up (txdb receipt-balance).
            if let Err(e) = app.txdb.write(&["receipt-balance".to_string(), "--all".to_string()]).await {
                eprintln!("receipt-balance after scan failed: {e}");
            }
        }
        // New bills, also after a failed step (bills read before it are stored): crop each line's product
        // photo (txdb item-photos; skipped when prodcrop is missing).
        if let Err(e) = app.txdb.write(&["item-photos".to_string(), "--all".to_string()]).await {
            eprintln!("item-photos after scan failed: {e}");
        }
        app.jobs.lock().await.remove("scan");
        app.snap_wanted.notify_one();
        let (ok, error) = match result {
            Ok(()) => (true, None),
            Err(e) => (false, Some(e)),
        };
        app.emit("job-done", json!({ "job": "scan", "ok": ok, "error": error }));
    });
    true
}

/// Files bills against bank rows (receipt-ledger-stitcher `auto-link`). Runs after every
/// fetch and after every new bill (the scan job), never on a timer.
async fn run_auto_link(app: Shared) {
    let Some(reader) = app.cfg.read().await.reader() else { return };
    if !app.jobs.lock().await.insert("auto-link".into()) {
        return;
    }
    let step = vec![".venv/bin/python".to_string(), "-m".into(), "src.main".into(), "auto-link".into()];
    if let Err(e) = fetch::run_step(&reader, &step, |_| {}).await {
        eprintln!("auto-link failed: {e}");
    }
    app.jobs.lock().await.remove("auto-link");
    app.snap_wanted.notify_one();
}

// ---- file watching --------------------------------------------------------

/// Watches `data/.changed` (any DB write) and every bank's `output/` folder
/// (status files and the QR). Files are replaced by rename, so the folders
/// are watched, not the files.
async fn start_watcher(app: Shared) -> Option<notify::RecommendedWatcher> {
    use notify::{RecursiveMode, Watcher};
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<PathBuf>();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        // Only real writes. Reading a status file raises an access event,
        // and answering that with another read made an endless loop.
        if let Ok(ev) = res {
            if is_write(&ev.kind) {
                for p in ev.paths {
                    let _ = tx.send(p);
                }
            }
        }
    })
    .ok()?;
    let cfg = app.cfg.read().await.clone();
    let data_dir = app.txdb.data_dir();
    if let Err(e) = watcher.watch(&data_dir, RecursiveMode::NonRecursive) {
        eprintln!("cannot watch {}: {e}", data_dir.display());
    }
    let mut outputs: Vec<(PathBuf, Bank)> = Vec::new();
    for b in &cfg.banks {
        let out = fetch::output_dir(b);
        let _ = std::fs::create_dir_all(&out);
        if watcher.watch(&out, RecursiveMode::NonRecursive).is_ok() {
            outputs.push((out, b.clone()));
        }
    }
    let changed = app.txdb.changed_file();
    tokio::spawn(async move {
        while let Some(first) = rx.recv().await {
            // Collect a burst (a fetcher writes temp file, rename, QR) and
            // answer it once per bank, at most every 150 ms.
            let mut paths = vec![first];
            tokio::time::sleep(Duration::from_millis(150)).await;
            while let Ok(p) = rx.try_recv() {
                paths.push(p);
            }
            if paths.iter().any(|p| *p == changed) {
                app.snap_wanted.notify_one();
            }
            for (out, bank) in &outputs {
                let status_file = bank_kind(&bank.id).map(|k| k.status_file).unwrap_or("");
                let hit = paths.iter().any(|p| {
                    p.parent() == Some(out.as_path())
                        && matches!(p.file_name().and_then(|n| n.to_str()), Some(n) if n == status_file || n == "qr.png")
                });
                if hit {
                    app.emit("fetch-status", json!({ "bank": bank.id, "status": fetch::read_status(bank) }));
                }
            }
        }
    });
    Some(watcher)
}

/// A file was written, created, renamed or removed (not just read).
fn is_write(kind: &notify::EventKind) -> bool {
    use notify::event::{AccessKind, AccessMode, ModifyKind};
    use notify::EventKind;
    match kind {
        EventKind::Create(_) | EventKind::Remove(_) => true,
        EventKind::Modify(ModifyKind::Metadata(_)) => false,
        EventKind::Modify(_) => true,
        EventKind::Access(AccessKind::Close(AccessMode::Write)) => true,
        _ => false,
    }
}

#[cfg(test)]
mod watch_tests {
    use super::is_write;
    use notify::event::{AccessKind, AccessMode, CreateKind, DataChange, ModifyKind};
    use notify::EventKind;

    #[test]
    fn reads_do_not_count_as_writes() {
        assert!(!is_write(&EventKind::Access(AccessKind::Open(AccessMode::Read))));
        assert!(!is_write(&EventKind::Access(AccessKind::Close(AccessMode::Read))));
        assert!(is_write(&EventKind::Access(AccessKind::Close(AccessMode::Write))));
        assert!(is_write(&EventKind::Modify(ModifyKind::Data(DataChange::Any))));
        assert!(is_write(&EventKind::Create(CreateKind::File)));
    }
}

/// Tells the pages when the local day changes ("Today", "This month", bills).
async fn midnight_loop(app: Shared) {
    let mut last = local_date();
    loop {
        tokio::time::sleep(Duration::from_secs(30)).await;
        let now = local_date();
        if now != last {
            last = now.clone();
            app.emit("day-changed", json!({ "date": now }));
        }
    }
}

fn local_date() -> String {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        format!("{:04}-{:02}-{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday)
    }
}

// ---- static files ---------------------------------------------------------

async fn static_file(req: Request) -> Response {
    let path = req.uri().path().trim_start_matches('/');
    let (file, path) = match Web::get(path) {
        Some(f) if !path.is_empty() => (f, path.to_string()),
        // Every app route falls back to the SPA shell.
        _ => match Web::get("index.html") {
            Some(f) => (f, "index.html".to_string()),
            None => return (StatusCode::NOT_FOUND, "web app not built: run `just web`").into_response(),
        },
    };
    let mime = mime_guess::from_path(&path).first_or_octet_stream();
    let cache = if path.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    Response::builder()
        .header(header::CONTENT_TYPE, mime.as_ref())
        .header(header::CACHE_CONTROL, cache)
        .header("X-Content-Type-Options", "nosniff")
        .header("Referrer-Policy", "no-referrer")
        .body(Body::from(file.data.into_owned()))
        .unwrap()
}

# pennywise

Every bank and card transaction in one private place. Self-hosted: it runs on your own PC, reads your banks through local fetchers, and you open it in the browser on the PC or on your phone over home Wi-Fi.

- What it does, feature by feature: [FEATURES.md](FEATURES.md)
- Scope, developer mode, design system and phases: [ROADMAP.md](ROADMAP.md)
- Product notes: [PRODUCT.md](PRODUCT.md)

## Parts

| Folder | What |
|--------|------|
| `server/` | Rust (`axum`) server: login, snapshot API, live events (SSE), bank-fetch control. The web app is built into the binary. |
| `web/` | Svelte 5 single-page app, in the look of the `home.transactions` widget. |
| `scripts/sync-model.mjs` | Copies the widget's `Model.js` (money, dates, bills, filters) into `web/src/lib/model/widget.js`, keeping only what the app uses. |

The data lives in a `txdb` folder (`txdb/`, `bin/txdb`, `data/transactions.db`). Today that is the widget repo; see ROADMAP §5.

## Build

Tools come from `mise.toml` (Rust, Bun, just).

```bash
mise install
just model     # only after Model.js changes in the widget
just build     # web app, then the release binary
```

## Run

```bash
ln -s "$PWD/server/target/release/penniwise" ~/.local/bin/penniwise   # once
penniwise setup     # password, data folder, banks found in ~/Work
penniwise           # serves on 0.0.0.0:8787
```

Open `http://<this-pc>:8787` on the PC or the phone. The settings live in `~/.config/penniwise/config.toml` (mode 600).

To install it as an app on the phone, the page needs HTTPS. Make a certificate with `mkcert` (or use `tailscale serve`), then set `tls_cert` and `tls_key` in the config.

### Start at login (optional)

```bash
mkdir -p ~/.config/systemd/user
cat > ~/.config/systemd/user/penniwise.service <<'EOF'
[Unit]
Description=penniwise

[Service]
ExecStart=%h/.local/bin/penniwise
Restart=on-failure

[Install]
WantedBy=default.target
EOF
systemctl --user enable --now penniwise
```

## Banks

Open Banks in Settings. Point each bank at its fetcher folder, type the login fields (saved in that fetcher's `.env`, mode 600, never sent back to the page), and press Install (`uv venv`, requirements, Playwright Chromium). HDFC logs in with the customer ID, password and SMS OTP when both are set; without them, by QR scan. ICICI logs in with a QR scan. Axis and SBI ask for an OTP in the page.

## Developer mode

Open About in Settings and tap the version line 7 times. It shows the owner's personal modules (Cashew sync first). While it is off, every `/api/dev/*` path answers 404.

## Develop

```bash
just serve     # server on :8787
just dev       # web dev server with hot reload, /api proxied to :8787
just check     # svelte-check
just test      # cargo test (+ web tests)
```

The font is JetBrains Mono Nerd Font (SIL Open Font License), subset to the glyphs the app uses.

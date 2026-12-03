# pennywise roadmap

This file says **what pennywise builds, for whom, and in which order**.
`FEATURES.md` is the reference list of every widget feature and stays unchanged. This file refers to it by section number (for example "F10.7" = FEATURES.md section 10.7).

---

## 1. Product scope

- **Self-hosted.** Each person installs pennywise on their own PC. One user per install. Bank logins and data never leave that machine.
- **Access:** the PC's browser, plus the phone on the same home network as an installed PWA (F16.2).
- **Banks supported:** the banks that have a fetcher today: **HDFC, Axis, SBI, ICICI**. A new bank means a new fetcher that writes the same `txdb` shape.
- **Look:** the same UI and theme as the `home.transactions` widget. Minimal, functional, responsive (section 6).
- **Not now:** PORTFOLIO (INDmoney), hosting for many users, access from the internet.

---

## 2. Common features and developer features

Every feature is in one of three groups.

| Group | Who sees it | Rule |
|-------|-------------|------|
| **Common** | everyone | Works on a fresh install with only Python, uv and the fetchers |
| **Optional** | everyone, after setup | Needs an extra program (Ollama). Off until Settings finds it |
| **Developer** | only in developer mode | Personal to the owner's own setup (section 3) |

### 2.1 Map of FEATURES.md sections

| FEATURES.md | Feature | Group | Notes |
|-------------|---------|-------|-------|
| F2.1 | Login | Common | |
| F2.2 | Header, sync badge, bill-due `!` | Common | The badge counts rows **not reviewed** (2.2) |
| F2.3 | Tabs | Common | PORTFOLIO tab hidden (not a placeholder) until it exists |
| F2.4 | Theme | Common | Section 6 |
| F2.5 | Push notifications | Common | Cashew lines are developer only |
| F2.6, F2.7 | Open/close rules, offline state | Common | |
| F3 | Month summary, account balances | Common | |
| F4 | Fetching (Fetch all, chips, status, OTP, QR, Cancel) | Common | Fetch all covers only the banks set up in Settings |
| F5 | BILLS, limit pools, bill rows, Mark as paid, reminder | Common | |
| F6.1 | RECENT header | Common | `N TO SYNC` becomes `N TO REVIEW` (2.2) |
| F6.2 | Selection mode | Common | With bulk `Review` / `Unreview` (2.2) |
| F7.2 | Recurring drawer | Developer | Reads recurring rows from Cashew |
| F7.3 | Receipts drawer | Common | Photo upload and manual bill. AI reading is Optional |
| F8 | Cashew sync control | Developer | `dev.cashew` |
| F9 | Search and filters | Common | The `Tracked` chip becomes `Reviewed` |
| F10.1 | Row layout | Common | The Cashew mark is developer only |
| F10.2–F10.4 | Row actions, keys, info card | Common | |
| F10.5 | Category rules | Common | Generic default rules plus the user's own rules. Personal rules are developer only (2.3) |
| F10.6 | Peek cards | Common | |
| F10.7 | Edit panel: name, category, note, bill lines, link a bill | Common | `✦ AI` is Optional |
| F10.8 | Refund controls | Common | `In Cashew:` mode line is developer only |
| F10.9 | Details panel | Common | |
| F11 | Transfers | Common | |
| F12 | List behaviour | Common | |
| F13 | Cashew page | Developer | `dev.cashew` |
| F13.8 | AI category guess | Optional | Moves out of the Cashew page into the row edit panel and a bulk "Guess categories" action |
| F14 | Bill viewer | Common | `Reparse with AI` is Optional |
| F15 | Keys, formats, saving | Common | |
| F16.1–F16.6 | Responsive, PWA, share target, deep links, accessibility | Common | |
| F16.7 | Export CSV, print | Common (later) | |
| F16.8 | Hyprland keybind, bar widget | Developer | Omarchy-only |
| F17 | Server jobs | Common | Cashew jobs are developer only |

### 2.2 "Reviewed" replaces "tracked" for normal users

In the widget, "tracked" means "Cashew already has this row". Normal users have no Cashew, so for them:
- Each row has a **Reviewed** mark. It means "I have looked at this row". It uses the same `tracked` table.
- A click on the row's mark, or `R` on a focused row, toggles it.
- Selection mode gets `Review (N)` and `Unreview (N)`.
- The header badge and `RECENT · N TO REVIEW` count rows not reviewed.
- The filter chip reads `Reviewed`, then `Not reviewed`, then any.
- In developer mode with `dev.cashew` on, the Cashew sync owns the mark again, and the manual toggle is hidden (F8.5).

### 2.3 What is personal today (developer only)

- The Cashew control, the Cashew page, the Cashew marks and "tracked = in Cashew" (F8, F13).
- Recurring rows, because they are read from Cashew (F7.2).
- Zen browser tabs (`zen_tabs.py`) and the Cashew Chromium profile (`cashew_chromium.py`).
- The KDE Connect share folder as the photo intake (`/run/media/pc/MY Drive/KDE Share`). Normal users upload photos in the app instead (F16.3).
- `ACCOUNT_MAP` in `cashew.py` and the recategorise tools (`cashew_recat.py`).
- The HDFC savings default category `Friend Settlement` / `Split Paid`.
- Personal category rules in `txdb/cashew_rules.json` (for example a named rent payee or a salary source).
- The Hyprland keybind and the Omarchy bar widget (F16.8).
- PORTFOLIO with INDmoney, when it is built.

---

## 3. Developer mode

### 3.1 Unlock
1. Open **About** in **Settings**.
2. Tap or click the version line (`penniwise 0.1.0 · schema v26`) **7 times** within 5 seconds.
   - Taps 1–3: nothing shows.
   - Taps 4–6: a toast shows `3 more taps…`, `2 more taps…`, `1 more tap…`.
   - Tap 7: the toast shows `Developer mode on`.
3. When it is already on, the taps show `Developer mode is already on`.

### 3.2 Behaviour
- The flag is stored on the server (`config.toml`, `[developer] enabled = true`), so it applies to every device.
- A **Developer** section appears in Settings:
  - One toggle for each developer module. The first module is `dev.cashew` (Cashew sync).
  - Each module shows its own settings (for `dev.cashew`: the Cashew state file path and the Chromium profile path).
  - `Turn off developer mode`.
- While developer mode is off:
  - The server answers `404 Not Found` on every `/api/dev/*` endpoint.
  - The snapshot leaves out developer-only fields (`inCashew`, `inCashewDays`, `recurring`, `recurringError`).
  - The UI renders none of the developer features, and does not even load their code (separate JS chunks).
- Developer mode is not a security boundary. It hides personal features. It is not meant to keep someone out.

### 3.3 Module contract (for features added later)
Each developer module is one folder on each side:
- Server: `server/src/dev/<name>.rs`. It gives its routes (mounted under `/api/dev/<name>/`), its background jobs, and the snapshot fields it adds.
- Web: `web/src/lib/dev/<name>/`. It gives its UI parts and the "slots" where they appear (header, chip line, row marks, settings).
- A module is listed in one registry file on each side. A new personal feature needs only a new module and one registry line.

---

## 4. Bank fetchers (reuse the existing scripts)

The fetchers in `/run/media/pc/MY Drive/Projects/finance-fetchers/` stay as they are. pennywise starts them, watches them and talks to them, exactly as the widget does (F4).

### 4.1 Settings, Banks
- **Add bank:** pick HDFC, Axis, SBI or ICICI, then pick the fetcher folder.
- **Login fields:** the form fields come from that fetcher's `.env.example`:
  - HDFC: optional `HDFC_CUSTOMER_ID`. Login is a QR scan. The URLs and the account id fill themselves in.
  - SBI: `SBI_USERNAME`, `SBI_PASSWORD`. Fallback for the card: `SBICARD_USERNAME`, `SBICARD_PASSWORD`.
  - Axis: customer id, password, and the security-question answers.
  - ICICI: login is a QR scan, so nothing is needed.
- The server writes the values into the fetcher's `.env` with file mode 600.
- Saved secrets are **never sent back** to the page. The form shows `•••• saved` and a `Change` button.
- **Install:** runs these in the fetcher folder, with live output in the page:
  1. `uv venv`
  2. `uv pip install -r requirements.txt` (SBI needs `--torch-backend=cpu`)
  3. `.venv/bin/python -m playwright install chromium`
- **Test:** runs a fetch and shows the result.
- **Remove bank:** removes it from pennywise only. The fetcher folder and its data stay.

### 4.2 Data folder for each install
- Fetchers import `txdb` and write to the folder in `TXDB_HOME`.
- pennywise starts each fetcher with `TXDB_HOME` set to its own `txdb_home`, so a new user gets their own database.
- On the owner's PC, `txdb_home` points to the widget repo, so the widget and pennywise share one database during the move.

### 4.3 Install for a new user (target)
1. Install the system tools: Python 3, uv, Chromium dependencies for Playwright, and optionally Ollama.
2. Download the pennywise binary (or build it with `just build`).
3. Clone the fetchers they need.
4. Run `penniwise setup`. It asks for a password, a port and the data folder, then writes `~/.config/penniwise/config.toml`.
5. Open `https://<pc>:<port>` and add banks in Settings.

---

## 5. Data and `txdb`

- **Phase 1:** `txdb_home` in the config points to a folder that holds `txdb/`, `bin/txdb` and `data/`. On the owner's PC that is the widget repo. A new user's database is created by the `txdb` migrations on first run.
- **Phase 2:** copy `txdb` into `penniwise/py/txdb`, so pennywise no longer needs the widget repo:
  - Split `cashew_rules.json` into `rules.default.json` (generic rules, shipped) and a user rules file (edited in Settings, Categories).
  - Rename `cashew_categories.json` to `categories.json`. The category list is generic.
  - Move the personal code (`cashew_*.py`, `zen_tabs.py`, the HDFC default) behind the developer modules.
  - Python `txdb` stays the only owner of the schema (F1.5).

---

## 6. Design system (copied from the widget)

> **Superseded by UI v2 (2026-11-20).** The owner asked for a new Cashew-inspired UI; the widget look below is kept only as history. The current system is in `DESIGN.md`.

Values are taken from the widget code and the active Omarchy theme `matte-black`. **dp** = design px, the widget's own unit. On screen, 1 dp = `--scale` px. The default `--scale` is 1.667, which matches the owner's `base-size = 20`.

### 6.1 Colours (dark, default)

| Token | Value | Use |
|-------|-------|-----|
| `--bg` | `#121212` | page and panels |
| `--fg` | `#bebebe` | text |
| `--accent` | `#e68e0d` | active chips, focus border of inputs, links, transfer tone |
| `--debit` | `#D35F5F` | money out, unpaid bills, badges |
| `--credit` | `#3ea34d` | money in, paid bills |
| `--pending` | `#D9A441` | pending rows, "bill sent", ongoing spend |
| `--accent-text` | `#c8b292` | labels of active chips |
| `--dim-1` | `#929292` | day headers |
| `--dim-2` | `#888888` | section headers |
| `--dim-3` | `#7f7f7f` | balance line under amounts |
| `--dim-4` | `#5f5f5f` | placeholders, disabled |
| `--track` | `#3f3f3f` | limit-bar track |
| `--mark-bill` / `--mark-note` / `--mark-refund` | `#3fb950` / `#58a6ff` / `#a371f7` | row marks |

Brand colours are kept from the widget logos: HDFC `#FE0000` / `#003397`, Axis `#97144D` / `#C12A7B`, ICICI `#BE2A2A` / `#EF7F1A`, SBI `#22409A`, Mastercard `#EB001B` / `#F79E1B`, RuPay `#F47920` / `#008C44`, Visa `#1A1F71`.

### 6.2 Surfaces and states (all fg-based, like the widget)

| State | Fill | Border |
|-------|------|--------|
| normal control | fg 4% | 1px fg 40% |
| hover | fg 8% | 1px fg 25% |
| keyboard focus | fg 8% | 1px fg 25% |
| selected | fg 18% | none |
| pressed | fg 22% | — |
| text selection | fg 35% | — |
| separator | 1px fg 12% | — |
| chip idle / hover / active / active hover | fg 6% / fg 13% / accent 20% / accent 24% | none |
| selected row | accent 16% | — |
| tone pill | tone 22% | — |
| account pill | fg 12% | — |

### 6.3 Light theme
- The same roles with light values: bg `#f6f6f4`, fg `#2a2a2a`, the same accent, debit `#c0392b`, credit `#2e7d32`, pending `#b7791f`.
- The states keep the same fg-based percentages.
- Optional: **Import Omarchy theme** reads `~/.local/state/omarchy/current/theme/colors.toml` and maps it to the tokens.

### 6.4 Type
- One family everywhere: **JetBrainsMono Nerd Font**, served by pennywise as a woff2 file (a subset with Latin, ₹ and the Nerd Font glyphs used), with `monospace` as the fallback.
- Sizes in dp: caption 10, body 12, subtitle 13, title 14. The pills use caption − 1.
- Weight: bold (700) or regular only.
- Labels such as `BILLS`, `RECENT` and the pills are typed in capitals. CSS `text-transform` is not used.

| Role | Size | Weight | Colour |
|------|------|--------|--------|
| Section header | caption | bold | `--dim-2` |
| Row title | subtitle | bold | `--fg`, ellipsis |
| Secondary line, account pill | caption | regular | `--fg` |
| Amount | subtitle | bold | direction colour |
| Balance under amount | caption | regular | `--dim-3` |
| Day header | caption | bold (date) / regular (total) | `--dim-1` |
| Month summary | caption | bold | debit / credit |
| Search input | body | regular | placeholder `--dim-4` |

### 6.5 Shape and spacing (dp)

| Element | Spec |
|---------|------|
| Main column | width 360, padding 14, gap between sections 8 |
| Corner radius | 4 px, **not scaled** (from Hyprland rounding) |
| Transaction / bill row | height 52, side padding 12, radius 4 |
| Row gaps | 2 inside a day, 8 before a day header, 4 after it |
| Avatar | 36 circle, 1.5 px ring at 85% of the direction colour, no fill, glyph at title size |
| Sub-badge | 16 circle, bg fill, same ring, offset −5 / −4 |
| Mark tile | 20, radius 5, fg 6% (hover 14%), icon 16 |
| Pills | radius 4, padding 5 × 2 |
| Filter chip | height 26, full pill, padding 7 |
| Drawer chip | height 24, radius 8 |
| Tab | height 22, radius 4 |
| Search / amount input | height 28, radius 8, fg 6% (focus fg 12% + 1 px accent border), left padding 12 |
| Text button | height 26, accent bold caption |
| Icon button | 24, transparent, hover fg 8% |
| Bank logo button | 16 circle, pressed scale 0.8, disabled 35% opacity, spins while loading |
| Limit bar | track 4, rounded |
| Checkbox | 16, radius 3 |

### 6.6 Motion
- Easing: `cubic-bezier(.23, 1, .32, 1)`.
- Colour 100 ms, opacity 80 ms, height 120–200 ms, scale 120 ms, checkmark 160 ms.
- Row hover (narrow screens, below 1100 px): the content makes 62 dp of room on the right in 140 ms to show `i` and `✎`; the name and avatar do not move, so no letters are cut. Wide screens show no hover buttons: the side panel has DETAILS / EXPLAIN / EDIT. (Owner's choice, 2026-11-20; the widget's slide clipped the first letters.)
- Panels open with opacity 0 to 1 and scale 0.97 to 1 (180 ms in, 120 ms out).
- Spinners: 900 ms per turn, linear.
- `prefers-reduced-motion`: no slide, scale or fade.

### 6.7 Icons
- Category icons: Nerd Font glyphs from the category list (`icon`, `subIcons` in `cashew_categories.json`).
- Fallback avatar glyphs: `⇄` transfer, `↓` / `↑` without a category.
- UI glyphs: `󰄹` select, `󰈳` filter, `✎` edit, `▾ ▸ ▴` disclosure, `×` close.
- Row marks: SVG from `TxnMark.qml` and `icons/bill.svg`, `note.svg`, `both.svg`, `refund.svg` (24-unit grid, 1.6 stroke, round caps).
- Bank and card marks: SVG ports of `HdfcLogo.qml`, `AxisLogo.qml`, `SbiLogo.qml`, `IciciLogo.qml`, `BrandMark.qml`.

### 6.8 Layout
- The page keeps the widget's order from top to bottom:
  1. Tabs
  2. Month summary + Fetch all
  3. Bank chips, fetch status, OTP / QR
  4. BILLS
  5. RECENT header
  6. Chip line and drawer
  7. Filter bar
  8. Transaction list
- **Phone (< 640 px):** the widget column at full width, with 16 px side margins. Pickers, peeks and the filter panel open as bottom sheets.
- **Tablet (640–1024 px):** the same column, centred, at most 360 dp wide.
- **Desktop (> 1024 px):** the same column on the left, and a side panel on the right for row details, the edit panel and the bill viewer. The list stays in place while you edit.
- Touch targets are at least 44 px on touch screens. Rows already reach this (52 dp).

---

## 7. Build phases

### Phase 1: MVP (common P0)
- Project scaffold: Rust server, Svelte web app, `justfile`, `.mise.toml`, git.
- `penniwise setup`, login, config file.
- Snapshot read with cache and ETag. SSE live updates. Write queue over `bin/txdb`.
- BANK page:
  - Month summary and account balances (F3).
  - Bank chips and the fetch flow: status, OTP boxes, QR card, Cancel (F4).
  - BILLS: header totals, limit bar and pools, bill rows, expanded fields, Mark as paid (F5).
  - RECENT header with `N TO REVIEW`, and selection with Review / Unreview (F6, 2.2).
  - Virtual list with day headers and day totals (F12).
  - Transaction row with details, info card and keys (F10.1–F10.4, F10.9).
  - Transfer card (F11).
  - Search and filters (F9).
  - Edit panel: rename, note, category picker (F10.7, without AI).
- Settings: Banks (4.1), Appearance (theme, scale), About with the developer gesture (3.1).
- PWA: manifest, service worker, offline read.

### Phase 2: common P1
- Refund controls (F10.8).
- Receipts drawer, photo upload, share target, manual bill, bill viewer (F7.3, F14, F16.3).
- Peek cards (F10.6), bill lines from a note.
- Push notifications (F2.5), bill-due reminder (F5.5).
- Optional AI features with Ollama (F13.8, F14 reparse).
- Copy `txdb` into pennywise, the rules editor (section 5).

### Phase 3: developer modules
- `dev.cashew`: sync control, Cashew marks, Cashew page, recurring drawer (F7.2, F8, F13).
- Hyprland keybind helper (F16.8).

### Later
- PORTFOLIO (as a developer module first, then common if it is made generic).
- Export CSV and print (F16.7).
- More banks, when someone writes a fetcher.

---

## 8. Done when (Phase 1)
- The month summary, the BILLS totals and the day totals match the widget to the paisa on the same database.
- The page opens from the service-worker cache in under 300 ms on the phone.
- JS on first load is under 60 KB gzip.
- A fetch with a QR (HDFC) and with an OTP (Axis or SBI) works from the page, and Cancel stops it.
- The developer gesture turns developer mode on, and `/api/dev/*` answers 404 while it is off.
- Screenshots of the page and the widget side by side look like the same design.

## 9. Product photos on bill lines

Done: `txdb item-photos` crops each bill line's product photo from the bill's screenshot with
prodcrop (receipt-ledger-stitcher/prodcrop) into `receipt_item_photos`. It runs after every scan.
The split page and the bill slip show the photo before the line's name.

Later:
- Upscale the crops (the stored screenshots are compressed to 1600 px, so photos are small).
- Better accuracy: photos cut off at the screen's edge; bill lines whose name Tesseract cannot
  read on the screenshot (small grey text) get no photo.

Done (2026-12-03): Mirage (Cactus Compute, on-device) object boxes go into prodcrop (`--mirage`).
They add photos the pixel search missed (a pale bottle, a photo with a printed label) and drop
pixel boxes Mirage calls a logo, text or button. Only "icon / picture / photo" names count, and
only boxes at least a tenth of the screen wide. Tesseract still reads the text.

Todo:
- Discounts as values on a bill line: "buy one get one" and free items. Keep the line with
  amount 0 and its MRP in `original_paise`, and show them on the split page (today a line with
  amount 0 is left out of the split).

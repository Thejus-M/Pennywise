# penniwise — feature specification

penniwise is the `home.transactions` Omarchy bar widget rebuilt as a fast, responsive website. It shows real bank transactions, credit-card bills, receipts, transfers, refunds and the Cashew budget sync, on the desktop and on the phone.

- Source widget: `/run/media/pc/MY Drive/Projects/omarchy-plugins/home.transactions` (v0.6.1, schema v26).
- Feature state taken from the widget code and git history up to commit `5e28bdb` (2026-11-19).
- Out of scope for now: the PORTFOLIO tab (INDmoney). The tab strip keeps a placeholder for it.

**Priority tags**

| Tag | Meaning |
|-----|---------|
| **P0** | MVP. The website is not usable without it. |
| **P1** | Parity with the widget. Needed before the widget can be retired. |
| **P2** | Web-only improvement or later idea. |

---

## Contents

1. [Goals, scope and architecture](#1-goals-scope-and-architecture)
2. [App shell](#2-app-shell)
3. [Month summary](#3-month-summary)
4. [Fetching bank data](#4-fetching-bank-data)
5. [BILLS (credit cards)](#5-bills-credit-cards)
6. [RECENT header and selection](#6-recent-header-and-selection)
7. [Drawer: Recurring and Receipts](#7-drawer-recurring-and-receipts)
8. [Cashew sync control](#8-cashew-sync-control)
9. [Search and filters](#9-search-and-filters)
10. [Transaction row](#10-transaction-row)
11. [Transfers](#11-transfers)
12. [Transaction list behaviour](#12-transaction-list-behaviour)
13. [Cashew page](#13-cashew-page)
14. [Bill (receipt) viewer](#14-bill-receipt-viewer)
15. [Global rules: keys, formats, saving](#15-global-rules-keys-formats-saving)
16. [Web-only additions](#16-web-only-additions)
17. [Server-side jobs](#17-server-side-jobs)
18. [Open items carried over from the widget](#18-open-items-carried-over-from-the-widget)
19. [Out of scope](#19-out-of-scope)
20. [Appendix A: API map](#appendix-a-api-map)
21. [Appendix B: snapshot shape](#appendix-b-snapshot-shape)

---

## 1. Goals, scope and architecture

### 1.1 Goals

- **Very fast.** The page opens instantly from cache. Every click answers in under 100 ms.
- **Responsive.** One codebase works from a 360 px phone to a wide desktop screen.
- **Same truth as the widget.** Same database, same rules, same numbers. The widget and the website can run side by side during the move.
- **Private.** One user, home LAN only, login required.

### 1.2 Performance budgets (P0)

| Metric | Budget |
|--------|--------|
| JS on first load (gzip) | < 60 KB (hard limit 100 KB) |
| CSS on first load (gzip) | < 15 KB |
| Time to interactive, phone on LAN, cold | < 1 s |
| Time to interactive, from service-worker cache | < 300 ms |
| `GET /api/snapshot`, server time | < 20 ms when cached, < 150 ms full rebuild |
| Scroll | 60 fps with 2,000+ rows (virtual list) |
| Live update, DB write to screen | < 500 ms |
| Server memory | < 30 MB |

### 1.3 Devices

- Desktop: Chromium, Zen and Firefox, mouse and full keyboard.
- Phone: Android Chrome, installed as a PWA, touch only.
- Breakpoints: `< 640 px` phone, `640–1024 px` tablet, `> 1024 px` desktop (two-column layout: list plus a side panel for details).

### 1.4 Stack

| Layer | Choice | Why |
|-------|--------|-----|
| Frontend | Svelte 5 + SvelteKit (`adapter-static`, SPA), TypeScript, Vite | Smallest JS, no virtual DOM, fast updates |
| Package manager | Bun | Fast install and scripts |
| Styling | Plain CSS with design tokens (CSS variables), light and dark | Zero runtime cost |
| Long lists | `@tanstack/svelte-virtual` | 60 fps with thousands of rows |
| PWA | `vite-plugin-pwa` (Workbox) | Install, offline cache, share target |
| Icons | Inline SVG sprite | No icon font download |
| Charts (later) | `uPlot` | Small and fast |
| Backend | Rust: `axum` + `tokio` | One small, fast binary |
| HTTP extras | `tower-http` (brotli/gzip, ETag, cache headers) | Fewer bytes on the wire |
| Static files | `rust-embed` (frontend built into the binary) | One file to run |
| Live updates | Server-Sent Events + `notify` file watcher | Push, no polling from the page |
| Auth | `argon2` password hash + signed session cookie | Enough for one user on LAN |
| Shared types | `ts-rs` (TypeScript types from Rust structs) | Frontend and backend cannot drift |
| Push | `web-push` crate | Phone notifications |
| Database | SQLite (`data/transactions.db`, WAL), `rusqlite` with `bundled` | Same file the fetchers write; no network hop |
| HTTPS on LAN | `mkcert` + `axum-server` with `rustls` (option: `tailscale serve`) | PWA and service worker need HTTPS |
| Kept in Python | `txdb` writes and migrations, bank fetchers, receipt reader, Ollama calls | Reuse working, tested code |
| Tests | `cargo test` + `insta`; `vitest`; Playwright (desktop and phone sizes); parity test against `txdb snapshot` | Same output as the widget |
| Dev tools | `just`, `bacon` | Simple tasks, fast rebuild |
| Run | systemd `--user` service | Starts at login |

Why not a full-Rust UI (Leptos, Dioxus, Yew)? A WASM bundle is 200–500 KB and starts slower on a phone. Svelte ships about 10x less code for the same UI.

### 1.5 Architecture rules (P0)

1. **One schema owner.** Python `txdb/db.py` owns the migrations. The Rust server only reads `PRAGMA user_version` and refuses to start on a version it does not know.
2. **Reads in Rust.** The server builds the snapshot from SQLite directly. Until the Rust snapshot passes the parity test, it may call `bin/txdb snapshot` and cache the result.
3. **Writes through `bin/txdb` first.** Each widget write command becomes one `POST` that runs `python3 bin/txdb <cmd> <args...>` as an argument list (no shell). Commands move to Rust one by one, each with a parity test.
4. **One write at a time.** The server keeps a write queue, the same as the widget's `root.txdb()` queue.
5. **Live change signal.** The server watches `data/.changed` and the fetchers' `output/*fetch-status.json` files and pushes events over SSE.
6. **Config in one file.** All paths (DB, fetchers, KDE Share, Backup, state folder) come from one config file, not from code.

### 1.6 Non-goals

- No multi-user accounts.
- No access from the internet (only an optional Tailscale setup).
- No change to the bank fetchers' scraping logic.
- No new database engine.

---

## 2. App shell

### 2.1 Login (P0)
- One password, set on first run with `penniwise set-password`. It is stored as an argon2 hash in the config file.
- Session cookie: `HttpOnly`, `Secure`, `SameSite=Strict`, 30 days, renewed on use.
- Lockout: 5 wrong tries cause a 1-minute wait, and the wait doubles on each further failure.
- "Log out" in the menu. "Log out all devices" rotates the session key.

### 2.2 Header (P0)
- penniwise logo and name (left).
- **Sync badge** (replaces the bar icon's bottom-right red badge): the untracked-row count, excluding rows on a closed card. It shows `9+` above 9.
- **Bill-due mark** (replaces the bar icon's top-right `!`): a red `!` while any card bill is unpaid and due.
- **Fetch all** button (see 4.1).
- Menu: theme (System / Light / Dark), notifications on/off, log out, about (version, schema version, last snapshot time).

### 2.3 Tabs (P0)
- **BANK** tab, with a badge for the untracked count.
- **PORTFOLIO** tab placeholder: disabled, with the label "Coming later".
- Left/Right on the focused tab strip switch tabs. The tab is in the URL (`/bank`, `/portfolio`).

### 2.4 Theme (P0)
- Light and dark from CSS tokens. The default follows the system.
- Colour roles: debit red, credit green, warning amber, accent, dim text, surface, border.
- Card brand colours (Mastercard, RuPay) and bank marks (HDFC, Axis, SBI, ICICI) as SVG, ported from `HdfcLogo.qml`, `AxisLogo.qml`, `SbiLogo.qml`, `IciciLogo.qml`, `BrandMark.qml`.

### 2.5 Notifications (P1)
Web Push replaces `omarchy-notification-send`. Each type can be turned off in the menu.

| Event | Title | Body |
|-------|-------|------|
| Fetch done, new rows | `HDFC: N new transactions` | `N saved in total` |
| Fetch done, nothing new | `HDFC: no new transactions` | `N saved in total` |
| Fetch finished (no row info) | `HDFC fetch finished` | — |
| Fetch failed | `HDFC fetch failed` | the error line; desktop adds `See output/widget-fetch.log` |
| Fetch cancelled | none | — |
| Bill due | `Bill due: <card>` | `••last4 · ₹X · pay by <date> (<n>d) · <status>` |
| Data refresh failed | `Transactions: data not refreshed` | the error line, once per failure run |
| Cashew sync | `Cashew synced` / `Cashew sync failed` | counts or the error |

- A bill-due notice fires at most once per card per calendar day (`txdb bill-notified <acct> <date>`).

### 2.6 Open, close and refresh behaviour (P0)
- On page open or tab focus: scroll RECENT to the top, refresh "today", and get the snapshot (ETag, so no body when nothing changed).
- The widget's "on popup close" rules become "on leaving the BANK page or after 10 minutes in the background":
  - Collapse the filter panel.
  - Close an open info card.
  - Mark new transfers as seen (`txdb transfers-mark-seen`).

### 2.7 Connection state (P0)
- A thin top bar shows "Offline · showing data from <time>" when the server is not reachable.
- In offline mode the data is read-only. Edit controls are disabled, with the tooltip "Needs the server".
- After the SSE stream drops, the page reconnects with backoff (1 s, 2 s, 5 s, 10 s).

---

## 3. Month summary

### 3.1 Summary line (P0)
- Text: `November: -₹5,632.10 spent` (red) and `+₹0.00 in` (green).
- Computed over all transactions of the current local month, not over the filtered list. Search and filters do not change it.
- **Spent** is net of linked refunds: a refund linked to a purchase lowers spent.
- Transfers between own accounts count as neither spending nor income.
- The month is the local (IST) month, and it changes at local midnight on the 1st.

### 3.2 Account balances (P1)
- One line for each checking or savings account: `Savings ••7367: ₹21,524.34`, with exact paise.
- The lines wrap as a flow when there are several accounts.

---

## 4. Fetching bank data

### 4.1 Fetch all (P0)
- A round `⟳` button in the header. It spins for the whole chain.
- It fetches HDFC, Axis, SBI, ICICI and INDmoney, one after the other.
- Tooltip: `Fetch all (HDFC, Axis, SBI, ICICI, INDmoney)`; while it runs: `Fetching all…`.
- Each bank in the chain still asks for its own QR or OTP when needed.

### 4.2 Bank chips (P0)
- One chip for each bank, on one line: the bank logo plus a figure.
- **The logo is the reload button.** Click it, or Tab to it and press Enter, to fetch that bank.
- Figure:
  - Savings banks: the balance rounded to the rupee, or `no balance yet`.
  - ICICI (card only): `₹X due`, `₹X in credit` or `no dues`.
- Tooltips:
  - HDFC: `Fetch HDFC data (opens browser, scan QR)`
  - Axis: `Fetch Axis data (asks for the OTP here)`
  - SBI: `Fetch SBI data (asks for the OTP here)`
  - ICICI: `Fetch ICICI data (scan QR)`
- The figure shortens (elides) before the line wraps. The logos are the last thing to shrink.
- **Only one fetch runs at a time.** The other chips are greyed out and disabled while one runs.
- Phone: the chips scroll sideways in one row.

### 4.3 Fetch status line (P0)
- While a fetch runs: `BANK: <message>` from `output/<bank>-fetch-status.json`. The text is red on error.
- A **Cancel** button next to it.
- Status file shape: `{stage, message, qr, card, step, updated}`. Stages include `qr-ready`, `otp-needed`, `error`, `cancelled`.
- The server pushes each change of the file over SSE (`fetch-status` event).

### 4.4 OTP entry (P0) — Axis, SBI
- One box per digit (6 boxes).
- Typing moves to the next box. Backspace on an empty box moves back.
- Pasting a code fills all the boxes.
- The code is sent when all boxes are full, or on Enter.
- The server writes `code + "\n"` to the fetch process stdin.
- Phone: `inputmode="numeric"` and `autocomplete="one-time-code"`, so Android can offer the SMS code.

### 4.5 QR login (P0) — HDFC, ICICI
- A QR card with the text `Scan with your phone to continue`.
- The image comes from the `qr` path in the status file and is reloaded each time `updated` changes (the bank redraws the code).
- **Phone case:** you cannot scan a code shown on the same phone. The QR card also shows a note: "Open this page on the PC to scan, or approve in the bank app if it offers that."
- The QR image is deleted when login ends or is cancelled.

### 4.6 Cancel (P0)
- The server reads `output/fetch.pid`, checks that `/proc/<pid>/cmdline` contains `src.main`, and sends `SIGTERM` to the whole process group.
- It deletes `qr.png` and writes a `cancelled` status atomically.
- No notification is sent for a cancel.

### 4.7 After a fetch (P1)
- The server reads `txdb last-run <BANK>` and sends the result notification (2.5).
- It runs the receipt `auto-link` job, so bills are linked to the new transactions.
- The snapshot reloads through the `.changed` signal.

### 4.8 Launch details (P0, server)
- Each fetcher runs as `setsid` with `.venv/bin/python -m src.main`, in its own folder (`TXDB_WORK`), with output to `output/widget-fetch.log`.
- The command is an argument list, not `bash -c "cd '…'"`. This fixes the space-in-path issue from the widget (to-do #23).
- Fetcher folders: `hdfc-statement-fetcher`, `axis-statement-fetcher`, `sbi-statement-fetcher`, `icici-statement-fetcher`, `indmoney-portfolio-fetcher`.

---

## 5. BILLS (credit cards)

### 5.1 Section header (P0)
- `BILLS ▸` when folded, `BILLS ▾` when open. The section starts **folded**.
- A click or Enter on the header folds or opens it. The fold state is saved for each device (local storage).
- The totals are on the header line and always visible:
  - `to pay ₹16,600.77` in red: the sum over cards that are not marked paid. When the sum is 0 it reads `nothing to pay` in green.
  - `· building ₹3,127` in grey: this cycle's spend that goes into next month's bills.

### 5.2 Credit-limit bar (P1)
- One line: `limit ₹20,374 / ₹2,68,000` and a percent, then `▾`/`▴`.
- Before any fetch has read the limit: `limit not read yet`. The bar keeps its height, so nothing jumps.
- One coloured segment for each card: accent, then the same accent at 55%, and so on.
- A key on one row: `HDFC 0220 8%  7462 8%`. The bank name appears once for cards of the same bank.
- Utilisation colour: green under 30%, amber from 30%, red over 50%.
- A very small bucket still gets at least 1 px, so it never looks missing.
- A click, Enter or Space opens the **per-pool strips**. Left/Right also close and open them.
  - One strip for each **pool**. HDFC's two cards share one pool, and ICICI has its own (`Model.creditLimitPools`).
  - A pool with more available than its limit is in credit: `₹40 in credit of ₹1,30,000 limit`.
  - Otherwise: `limit ₹u of ₹L used`, with a key `••0220 ₹19,132   ••7462 ₹1,241`.
  - A bank whose cards report different totals is split into one pool per card, never averaged.

### 5.3 Bill row (P0)
- **Line 1:**
  - The bill amount with a small `bill` tag.
  - The "so far" spend of this cycle (yellow while it grows), or `no spend yet` when the spend rounds to 0.
  - A state pill on the right.
- **State pills and colours:**

| Pill | When | Colour |
|------|------|--------|
| `NOT PAID` | a generated bill is still owed | red |
| `OVERDUE` | the due date has passed and the bill is still owed | red |
| `BILL SENT` | the statement is out, and the payment is not due yet | amber |
| `BILL PAID` | nothing is owed on the last bill, or marked paid by hand | green |
| `IN CREDIT` | the bank owes you | green |

- The state is computed from the numbers, not from the bank's own "FULLY PAID" / "PARTIALLY PAID" text. That text is often wrong.
- **Line 2:** `HDFC ••1234 · ` plus one of:
  - `due 02-Dec (5d)`, `due 02-Dec (today)`, or `due 02-Dec (3d late)`, then `· min ₹…`. The due text is red at 3 days or less.
  - `closes 05-Dec`
  - `paid ₹… · 18-Nov`
  - `the card holds this for you`
  - `marked paid · bank still asks ₹X`
  - `no bill due`
- A card brand mark (Mastercard or RuPay) is shown when the card name contains that network.
- The layout has three fixed columns. Only the card name shortens; the figures and the state are never squeezed out.

### 5.4 Bill row expanded (P1)
- Click, Enter, Space or Right expands the row. Left or another click collapses it.
- Shows the bank's mark and these fields, each only when it has a value:
  - Last bill, Paid into card, Paid, bank not updated, Left to pay, In credit
  - Last bill closed, Minimum due, Pay by, Next bill closes, Bill so far
  - Total outstanding, Unsettled / loans
  - Limit, Available, Used, with "shared with 1 other card" for a pooled limit
  - Last payment, Status (the bank's raw text)
- The button **`Mark as paid`** / **`Mark as unpaid`** runs `txdb bill-paid <acct> 1|0`. It is a manual override for "I paid through another channel and the bank has not caught up". It also drives the bill-due mark and reminder.
- Maths (from `Model.billParts`): `last statement − credits + purchases + unsettled = total outstanding`. Unsettled purchases count as this cycle's spend, not the bill.

### 5.5 Bill-due reminder (P1)
- While any card is unpaid, the header shows the red `!` (2.2).
- Push notification at most once per card per local calendar day (2.5).
- The date is the local date (`Model.todayIso()`), never UTC.

---

## 6. RECENT header and selection

### 6.1 Title (P0)
- `RECENT · NOT REFRESHED` when the last snapshot load failed. This also sends one notification (2.5).
- `RECENT · N TO SYNC`, where N equals the sync badge. Before the first sync check returns, N is the untracked count.
- `RECENT` otherwise.
- A click on `N TO SYNC` sets the Tracked filter to `Not tracked`. A second click sets it back to any.

### 6.2 Selection mode (P1)
- A select button (`󰄹`) with the tooltip `Select transactions` / `Done selecting`.
- Turning it on shows a checkbox on each row and moves focus into the list.
- Header actions: `Select all` / `Clear`. These act only on the rows that match the current filters.
- `X` or Space toggles the focused row.
- Leaving selection mode clears the selection.
- Track / Untrack in bulk is **hidden**, because tracked now means "in Cashew" and only the sync sets it (8.5). Selection stays for later bulk actions (P2: bulk category, bulk note, bulk export).
- Phone: a long press on a row starts selection mode.

---

## 7. Drawer: Recurring and Receipts

### 7.1 Chip line (P1)
- A line under the RECENT header, with two tab chips on the left and the Cashew control on the right (section 8).
- **`Recurring n`**: n = active series.
  - An amber dot means a series is "not seen in bank".
  - Tooltip: `3 active · ₹2,400 / month · 1 not seen in bank`.
- **`Receipts n`**: n = bills still to link.
  - Tooltip: `N to link · M linked`.
- A chip is dimmed when its count is 0.
- A click toggles that drawer. Only one drawer is open at a time. The open drawer is saved with the filter state.

### 7.2 Recurring drawer (P1)
- Tool line: `N ACTIVE · ₹X / MONTH` and an `Ended (n)` / `Hide ended` link.
- Empty texts: `No recurring payments in Cashew`, `No active recurring payments`.
- Data: the snapshot's `recurring` list, read from Cashew (`cashew_recurring`). `recurringError` shows as a red line.
- **Row:**
  - A category ring with a subcategory badge, and the title.
  - Line 2: `next 02-Dec · every 3 months · Axis`, or `ended · last 17-Oct`.
  - Right: the amount over a pill: `PAID`, `NOT SEEN`, `TODAY`, `TOMORROW`, `IN 2D`, `ENDED`. Far dates show in grey: `in 12d` or `waiting`.
  - `NOT SEEN` (late) shows only after a fresh bank fetch. Matching allows 7 days for recurring rows.
- Sort: late first, then due (soonest first), then paid, then ended.
- A click, Enter or Space shows a detail line: `Axis · every month · 15 payments · last 17-Oct · Investments › Mutual Funds`.
- The rows are read-only.

### 7.3 Receipts drawer (P1)
- Tool line:
  - `N TO LINK · M LINKED`.
  - `󰎞` button: `Show the linked bills (n)` / `Hide the linked bills`.
  - `+` button: `Import new photos from <dir>`. It runs the receipt reader `scan` and shows a closable box with the live output, streamed over SSE.
- Empty text: `No receipts to link · N linked hidden`.
- **Row:**
  - A ring in the state colour around the category icon. States: `to link`, `check` (needs review), `filed`, `cash`, `ignored`.
  - The title, a subtitle `· date · items · GST`, and the total.
  - A click on the ring opens the bill viewer (section 14).
  - Expanded: a thumbnail (opens the viewer) and a mini bill (the first lines and the total).

---

## 8. Cashew sync control

Cashew (`https://budget-track.web.app/`) is the budget app. penniwise keeps it in step with the bank data.

### 8.1 The control (P1)
One chip with two parts, on the right of the chip line (7.1).

**Sync part (glyph + badge):**

| State | Glyph | Clickable | Tooltip |
|-------|-------|-----------|---------|
| Up to date | green check | no | `Cashew is up to date (N rows need a category). Nothing to sync.` |
| Rows waiting | amber sync mark with a number | yes | `N rows not in Cashew yet, E edited rows (X wait for a category or for the bank to settle) (T transfers), K notes for rows Cashew has, C balance corrections. Click: send them to Cashew and sync (no window).` plus `N more need a category first.` |
| Fix waiting | amber `fix` | no | `A category fix file waits for its import in Cashew…` |
| Error | red `!` | yes (retry) | `Sync: <error>` |
| Checking | spinner | no | `Checking…` |
| Syncing | spinner | no | `Syncing with Cashew (no window): <last log line>` |

**Cashew part:** opens the Cashew page (section 13).
- Tooltip `Send N transactions to Cashew`, or `All caught up. Open to review categories, AI guesses, or past links.`

### 8.2 Click to sync (P1)
- Runs `txdb cashew-chromium sync --send --json` on the server, with no visible window. Its output is `{signedIn, added, updated, tracked, driveCalls}`.
- Then runs `txdb cashew-sync --chromium` again to recount.
- After the run, the tooltip starts with one of:
  - `Last sync: N rows sent, synced with Google Drive`
  - `Last sync: N rows sent, but Cashew made no Drive calls`
  - `Last sync failed: …`
- Notification: `Cashew synced` / `Cashew sync failed`.
- The live log lines stream over SSE.

### 8.3 Automatic sync check (P1, server)
The server runs these checks and pushes the result. The page itself does not poll.

| Trigger | Action |
|---------|--------|
| Every 5 s | `txdb cashew-stamp` (IndexedDB file times and sizes) |
| Stamp changed | `txdb cashew-sync --chromium`, about 3 s later |
| Transactions changed (`.changed`) | `txdb cashew-sync --chromium` after 8 s |
| An edit (note, rename, bill, category) | `txdb cashew-sync --chromium` after 3 s |
| Safety net | every 5 minutes |

### 8.4 Sync result fields (P1)
`{pending, pendingIds, untracked, edits, editedIds, rows, transfers, notes, corrections, waitingCategory, inCashewIds, path, base, skipped, autoTrack, directOn}` or `{error}`, or `recatWaiting` when a recategorise import still waits.

### 8.5 Tracked means "in Cashew" (P0 rule)
- A row is **tracked** when Cashew has it. Only the sync sets the `tracked` table.
- There is no manual track or untrack: a row click does not toggle tracked, and the expanded checkbox only displays the state.
- `txdb set-tracked` and `set-tracked-many` stay in `txdb` for the sync itself. penniwise has no endpoint for them.
- **In Cashew** match: same local day, same amount in paise, same account name. Each Cashew row matches one bank row only. Days may differ by up to 4 (7 for recurring rows).
- **Needs sync** = `pendingIds`. **Edited since sync** = `editedIds`. **Waiting for a category** = `waitingCategory` (`askAi`, `Uncategorized`, or a warning).

---

## 9. Search and filters

### 9.1 Search (P0)
- A search box. Placeholder: `Search merchant or note`.
- `/` or Ctrl+F focuses it from anywhere.
- It applies 150 ms after the last key press, or at once on Enter. Enter also moves focus into the list.
- It matches, case- and accent-insensitive:
  - The merchant or display name, and the raw text.
  - The amount in any form: `3200`, `3,200`, `3200.00`.
  - The category and subcategory.
  - The user's note and the UPI remark.
  - The linked bill's merchant and item text.
- The search text is not saved. It clears when the page reloads.
- The search text is in the URL (`?q=`), so a search can be bookmarked (P2).

### 9.2 Filter toggle and chips (P0)
- A `Filter` button with a count of active filters and `▾`/`▴`. An accent dot shows when any filter is not at its default.
- **Active-chip row:** one chip per active filter. A click or right-click on a chip removes that filter. Then `X of Y rows` and `Clear all`.
- Ctrl+Backspace clears all filters.
- Phone: the filter panel opens as a bottom sheet.

### 9.3 Filter panel (P0 unless marked)
- **Accounts:** one chip per account, with the bank logo and the last 4 digits. Multi-select. The list comes from the data, not from code. Alt+1..6 toggle the first six.
- **Show row:**
  - `In` and `Out` (direction).
  - Cycling chips:
    - `Tracked` → `Not tracked` → any.
    - `Transfers` → `Transfers only` → `No transfers` (P1).
    - `Pending` → `Settled only` (P1).
    - `Bill` → `Has bill` → `No bill`. Shown only when bills exist (P1).
    - `Refunds` → `Needs refund link` (P1).
- **Amount:** `Min` and `Max` fields.
  - The mouse wheel steps the value; Shift gives a bigger step. Touchpad scroll is handled smoothly.
  - Input understands `k` (thousand), `l`, `lac`, `lakh`, `cr`, `crore` and `m`. Example: `1.5l` = 1,50,000.
  - `0` is a valid bound, and its chip shows `≥ ₹0`.
- **Date:**
  - A `‹ month ›` stepper, which also takes the mouse wheel: `All months` / `Nov 2026` / `Last 30 days`. It walks between the first and last month in the data.
  - Chips: `30d`, `This month`, `Period…`.
  - **Period calendar** (P1): Monday first, today underlined. Prompts: `Pick the first day`, then `Now pick the last day`. Buttons `Clear` and `Done`. A period and a month replace each other.
- **Footer:** `N of M rows shown` and `Esc to close`.

### 9.4 Saved filter state (P0)
- Saved for each device in local storage (in the widget: `~/.local/state/omarchy/transactions-filter.json`).
- Saved: accounts, direction, tracked, transfers, pending, bill, refunds, amount, open drawer.
- Not saved: search text, month, period.
- A saved account that no longer exists is dropped on load.
- The filter state is also in the URL, so a filtered view can be shared between devices (P2).

### 9.5 Filters and transfers (P0 rule)
- A filter never splits a transfer. If one leg matches, the transfer card shows as one card. The day total stays correct.

---

## 10. Transaction row

### 10.1 Layout (P0)
- **Avatar ring** in the direction colour (red debit, green credit), with the category icon and a subcategory badge.
  - Without a category: a dimmed `↓` or `↑`. A transfer leg shows `⇄`.
  - Tooltip: `Category › Subcategory`.
  - A click on the ring expands the details (10.9).
- **Title:** the display name (rename, or the parsed counterparty, or the raw text). For HDFC UPI rows the name is shown, not the whole UPI id.
- **Marks after the title:**
  - **Cashew mark (P1):**
    - Green check: `In Cashew`, or `In Cashew (N days off)`.
    - Amber sync mark: `Edited: press sync to send the change to Cashew`.
    - Amber sync mark: `Not in Cashew yet: press sync`, with `(goes once the bank settles it)` or `(needs a category first)`.
  - **Bill/note mark (P1)** (`TxnMark.qml`, icons `bill.svg`, `note.svg`, `both.svg`):
    - Bill (green), note (accent) or both.
    - Tooltip: `Bill: <title> — open` or `Note: …`.
    - A click opens the peek (10.6).
  - **Refund mark (P1)** (`refund.svg`):
    - Tooltip: `Refund of X · 02-Nov · ₹3,816`, `Refunded ₹…`, `Refunded ₹a of ₹b`, or `Refund pending`.
    - A click expands the row.
- **Line 2:** the card network mark, the bank logo, a `ONE LEG SHOWN` tag for a lone transfer leg, and the account pill.
- **Right:** the amount (red debit, green credit), and under it a dim `bal ₹6,016.89`. When there is no balance, the line is hidden.
- **Closed card:** the row is dimmed and shows `closed card`.
- **Pending:** an unsettled card row shows a `pending` tag.

### 10.2 Row actions (P0)
- **Desktop hover or focus:** the row slides left to show two buttons:
  - `✎` with the tooltip `Edit name, add a note or a bill`.
  - `i` with the tooltip `Explain`.
- **Phone:** swipe left to show `✎` and `i`. A tap on the row expands the details.

### 10.3 Row keys (P0)

| Key | Action |
|-----|--------|
| Up / Down | Move between rows |
| Right / Left | Expand / collapse details |
| F2 | Open the edit panel |
| I | Open the info card |
| Esc | Close the info card or edit panel |
| X or Space | Toggle selection (selection mode only) |
| Enter | Expand details |

### 10.4 Info card ("Explain") (P1)
Fields, each only when it has a value:
- Counterparty
- Account
- Note, or `none · ✎ to write one`
- Remark, only when it differs from the note
- Category, with its source: `(from the note)`, `(HDFC default)`, `(taught for this payee)`, `(this transaction only)`, `(from the bill)`, `(rule)`, or `(the AI reads the note when the Cashew window opens)`
- Statement (raw text)
- Reference (UPI reference number), in groups of four digits
- Status: `Tracked` / `Not tracked`, and `Receipt: …`

### 10.5 Category rules (P0, server)
First match wins (`cashew.choose_category`):
1. The category set on this one transaction (`--only-this`).
2. The user's category on the linked bill.
3. The category taught for this payee (group key).
4. A category inside the payee's given name (example: `Petrol-RIVERSIDE FUELS` → Transport › Petrol).
5. The bill's model category.
6. A regex rule in `txdb/cashew_rules.json`. A rule that matches the note outranks the payee.
7. The HDFC savings default (`Friend Settlement` / `Split Paid`).
8. `Uncategorized › Unknown`. A note that no rule matches sets `askAi`.

`Uncategorized › Miscellaneous` counts as a chosen category: no "needs category" warning.
The category list is `txdb/cashew_categories.json`: 26 categories with type (expense/income), subcategories, icon and colour.

### 10.6 Peek cards (P1)
- They fade in and stack (two cards at most).
- **Note card:** an amber hairline and the caption `NOTE`, or `REMARK` when the UPI remark stands in for a note.
- **Bill slip:** a dotted perforation, monospace text, the title, `date · time`, the first 4 items, `+ N more`, a dashed rule and `TOTAL`.
- Actions: `Open bill`, `Edit note` / `Add note`.
- Desktop: a popover next to the mark. Phone: a bottom sheet.

### 10.7 Edit panel (P0)
Opens in place under the row (desktop: or in the side panel).

- **Name field:** Enter saves, Esc cancels.
  - The rename is keyed by group key, not by the transaction id: `UPI|<BANK>|<NAME>` (`txdb/keys.py`).
  - It applies to every past **and future** transaction from that counterparty **on that bank**.
  - The VPA is not part of the key, so one person is one group per bank.
  - A row that cannot be parsed keeps a bank-prefixed key, because its text is its only identity.
  - Command: `txdb rename <groupKey> [name]`. An empty name removes the rename.
- **Category (P0):**
  - Text: `Category: X › Y` or `Choose category`.
  - Buttons: `✦ AI` (it becomes `Stop Ns` while it runs), the scope toggle `☑ All from this payee` / `☐ This one only`, and `Clear`.
  - AI answer: `AI suggests: …` with `Accept` / `Discard`, or `The model gave no category.` / `AI failed (n)`.
  - **Picker:** a 4-column grid of ring tiles (`✦` marks the AI pick). Then `‹ Back`, `Just <Main>`, and a 3-column grid of subcategories.
  - Expense or income categories follow the amount's sign.
  - There is no picker on a transfer.
  - Command: `txdb txn-category <txnId> <cat> [sub] [--only-this]`.
- **Note:**
  - A text area. It starts with the UPI remark. The note is saved only if you changed it.
  - Command: `txdb txn-note <txnId> [text]`.
  - The note decides the category when a rule matches it.
- **Bill lines:**
  - `Item` / `Qty` / `Price` rows with `×`, and `+ Item`.
  - A check line: `Items ₹x · transaction ₹y`, green when they match.
  - Command: `txdb note-bill <txnId> <text>`.
- **Link a bill:** up to 12 unlinked bills to pick from (`txdb receipt-link`). `Hide bills` closes the list.
- **Buttons:** `Save` / `Save bill`, `Cancel`, `Open bill`.

### 10.8 Refund controls (P1)
- **On a credit that is not linked:**
  - `Link to purchase`: candidates look like `02-Nov  Amazon  ₹3,816 · 92% · bill: …`. A 100% match is highlighted.
    - `Show every purchase of the last 90 days`.
    - Empty: `No purchase looks like the one this credit gives back.`
    - Command: `txdb refund-link <refundId> <origId>`.
  - `Original not in my data`, with a `What was it? (optional)` field and `Link` (`txdb refund-link <refundId> - [note]`).
  - `Not a refund` / `Allow as a refund` (`txdb refund-not` / `txdb refund-restore`).
- **On a linked refund:**
  - `Unlink refund` (`txdb refund-unlink`).
  - `Bill of that purchase: … [Open bill]`.
  - `In Cashew:` mode: `Income: same category` (default), `Net against purchase`, `Lent (manual)`. Lent adds a help text. Command: `txdb refund-mode <id> income|skip|lent`.
- **On a purchase:**
  - `Return pending` / `Clear pending` (`txdb refund-expect <origId> [amt] [note]` / `txdb refund-unexpect`).
- **Matching rules (server):**
  - A credit undoes an earlier debit within 90 days.
  - A shared UPI reference is certain.
  - Exact amount, same merchant, same card and no other candidate links automatically.
  - Anything else is only a suggestion.
  - After each fetch, links are re-pointed by fingerprint (`refunds.heal`) and verified.
- Refund state on a purchase: `full`, `partial` or `pending`.

### 10.9 Details panel (P0)
Each line only when it has a value:
- `Raw: …` (the text before any rename)
- Full date · full account name
- `Note: …`
- The refund line
- `Remark: …`
- `BILL · <title>` with a mini bill
- `Looks like one side of a transfer. [Treat as a transfer]`
- `Balance after this transaction: ₹…`, with `· worked out, not read from the statement` when `balanceDerived` is set
- `Tracked (already recorded elsewhere)` / `Not tracked yet` (read-only)

---

## 11. Transfers

### 11.1 Detection (P0, server)
Transfers are money moved between the user's own accounts. They are worked out live from the data (`txdb/transfers.py`), in this order:

| Rule | Tag | Meaning |
|------|-----|---------|
| `ref` | `SAME REFERENCE` | The same 12-digit UPI reference on two accounts, with opposite amounts |
| `card` | `CARD BILL` | A bank debit matched to a card-bill payment within 3 days. The match must be unambiguous both ways |
| `self` | `OWN NAME` | The counterparty is the user. The user's name is learned from the pairs found above |
| `self` pairs | `OWN NAME` | Two `self` rows in different accounts within a day, with opposite amounts |
| one side | `ONE SIDE MISSING` | Only one leg is in the data; the other bank is read from the statement text |

- UPI Lite top-ups are transfers to `Gpay UPI Lite`.

### 11.2 Transfer card (P0)
- One card instead of two rows: `Transfer` with the tag, 3 certainty dots, and `NEW` when the match is new.
- `From pill → to pill`. A missing side gets a dashed amber frame with the bank name in italics.
- The amount has no sign.
- Transfers count as neither spending nor income, and are left out of the day totals.
- **Expanded:**
  - OUT and IN legs, each with `balance after: …`.
  - `Not counted as spending or income.`
  - `Not a transfer` (`txdb transfer-split <ids>`). A split pair shows two normal rows and can be restored (`txdb transfer-restore <ids>`).
- **Info card:** Matched by, Matched on, OUT, IN, Why, and `Next step: Fetch X again…` for a missing side.
- `NEW` marks are cleared by `txdb transfers-mark-seen` (2.6).

---

## 12. Transaction list behaviour

### 12.1 Day groups (P0)
- One header per local calendar day:
  - `Today · Wednesday, 18-Nov`
  - `Yesterday · Tuesday, 17-Nov`
  - `Saturday, 14-Nov`
  - Older than this year: `Saturday, 14-Nov-25`
- The weekday always shows.
- Each header shows the day's net total, without transfers. The total is hidden when it is 0.
- The header sticks to the top while you scroll that day.

### 12.2 Virtual list (P0)
- All rows go into one virtual list. Only the visible rows are in the DOM.
- This replaces the widget's "newest 120, then `Show older (N more)` adds 150". It fixes widget to-do #11.
- Row heights are measured, so expanded rows work.
- The scroll position is kept when the data reloads.

### 12.3 Empty and error states (P0)
- `Nothing pending.` when the filter shows nothing to sync.
- `No matches for: a, b` with `Clear all`.
- `No transactions yet. Fetch a bank to start.` on an empty database.
- A row with no date goes to a group `No date`, at the end. It never breaks the list.

### 12.4 Loading (P0)
- First load: skeleton rows (grey shapes, no spinner).
- Later reloads: no visible change until the new data is ready, then a diff update (no flicker, no scroll jump).

---

## 13. Cashew page

In the widget this is a large window. In penniwise it is a full page at `/cashew` (desktop: a wide table; phone: cards).

### 13.1 Header (P1)
- `Cashew links`, and `Results · g guessed / s sent`.
- The sync button (same states as 8.1).
- `Options ▾`, `Minimise`, `Close`.
- **Minimise** turns the page into a small floating card that stays on the BANK page (13.10).

### 13.2 Options (P1)
- `Oldest first`
- `After adding: mark as tracked` / `keep untracked`
- `Write into Cashew while Zen is closed: on/off` (experimental, `cashew_direct`)
- `AI for remarks: on/off`
- `Guessed only`
- `Accept guesses · n`

### 13.3 Filter bar (P1)
- The same filter bar as the main list (section 9), sharing the same filter state.

### 13.4 Duplicate warnings (P1)
- `Cashew could not be read (…)…`
- `Not checked for duplicates (Cashew has no account named …)`

### 13.5 Table header and toolbar (P1)
- Select-all checkbox (all / some / none).
- Title: `TRANSACTIONS` or `ROWS WITH NO CATEGORY`.
- Totals: `n of m selected · income ₹… · expense ₹… · k transfers`.
- Toolbar:
  - `Needs category · n` / `All categorised`.
  - `Mark n already in Cashew as tracked`.
  - `Categorise next (N)` (the `N` key jumps to the next row without a category).
  - One AI slot that moves through steps:
    1. `✦ AI categories · n`
    2. `■ Stop` (then `■ Click again to stop`)
    3. `✓ Confirm n AI categories` and `Review`

### 13.6 Day sections and rows (P1)
- Day header: a checkbox, `Sunday, 15-Nov` and the day's net total.
- **Row, line 1:**
  - A checkbox.
  - The category icon (opens the picker).
  - An editable title.
  - An account chip. `No account` shows a warning.
  - A category chip: `Choose category` or `✦ Cat › Sub`. Hovering `✦` shows `Guessed by the local model: check it`.
  - The note's first line, or `+ note`.
- **Row, line 2:**
  - An editable amount: `▴/▾ ₹1,234.50`.
  - An editable date.
  - `✎` (`Edit note`) and `󰋽` (`Where this row came from`).
- **"Where this row came from"** shows `Raw: …` and the "Look" line, for example:
  - `Goes in as expense ₹… · Cat · Account · link i of n`
  - `Already in Cashew: not sent again.`
  - `Not sent: netted against its purchase.`
- Rows already in Cashew are dimmed.
- A transfer is one card: `out → in`.

### 13.7 In-card picker (P1)
- Title: `Category for <title>`, `Note for <title>` or `Account for <title>`.
- `No subcategory` option.
- Note editor: a counter `n / 500`. Ctrl+Enter saves. `Save` / `Cancel`.

### 13.8 AI guess (P1)
- Runs `txdb cashew-guess` with the rows on stdin. The server streams the NDJSON lines to the page, so guesses fill in live.
- Model: `gemma4:e2b` on Ollama at `127.0.0.1:11434`. 3 workers, batches of 8, 300 s timeout.
- Every answer is checked against the real category list and the amount's sign. An unknown category is rejected. An invalid subcategory is dropped and the category kept.
- The AI reads the UPI remark, the user's note and the linked bill (merchant, items, time, meal, the user's category).
- **GUESS RESULTS:** filters `All` / `Guessed` / `No guess`; `Accept all`, `Revert all`, `Raw output`, `Close`.
- Per row: `Members`, `Revert`, `Accept` / `Apply to all n`, `View`.
- Summary line per batch: sent, batches, seconds, model.

### 13.9 Links pane (P2)
- `‹` / `›` folds the pane.
- `LINKS`, the AI warning with `Review guessed` and `I checked them · accept all`.
- `Warnings · n`.
- `SAVE STRAIGHT INTO CASHEW` with `Check now`.
- Notes about linked refunds.
- The old link-send progress card and the transfer pages are hidden in the widget. Do not port them.

### 13.10 Minimised card (P1)
- A draggable `⠿ Cashew` card. Its position is saved for each device.
- It shows `N rows to import`, `M need a category`, the model-run lines (`✦ AI categories · …`, `Reading new bills`, `Reparsing …`) and the sync button.
- Phone: a small bar above the bottom edge instead of a draggable card.

### 13.11 Keys (P1)
- Esc closes the picker, then the results, then the page (back to BANK).
- In minimised mode, Esc expands the card.
- `N`: categorise next.

---

## 14. Bill (receipt) viewer

A full-screen page at `/bill/<id>`.

### 14.1 Navigation (P1)
- `<` / `>` buttons or Left/Right go to the previous and next bill.
- `Close (Esc)`.
- `Minimise: keep this bill in the corner`: a draggable card with previous/next.
- Phone: swipe left and right between bills.

### 14.2 Photo (P1)
- Zoom up to 24x, around the cursor or the pinch point.
  - Desktop: Ctrl + wheel or middle button + wheel zooms; the wheel alone scrolls.
  - Phone: pinch to zoom, double tap to zoom in or reset.
- A minimap square at the top right while zoomed.
- Buttons: `−`, `+`, `⟳` (`Rotate 90°`), `⊙` (`Reset zoom`). Rotation adds to the rotation the reader found, and resets per bill.
- The photo comes from the database copy when the original file is gone (`txdb receipt-image-export`).

### 14.3 Toolbar (P1)
| Button | Command |
|--------|---------|
| Show / Hide the bill | (view only) |
| Add or remove products | toggles the editing fields |
| Recalculate and verify | `txdb receipt-recalc verify` |
| Link / Unlink / Cancel linking | `txdb receipt-link` / `receipt-unlink` |
| Paid in cash | `txdb receipt-cash` |
| Not a bill | `txdb receipt-ignore` |
| Reparse with AI | receipt reader `reparse-one <id> --method H-vision-llm-gemma` |
| Photo info | (view only) |
| Remove (click twice) | `txdb receipt-remove`. The first click arms it for about 3.5 s |

### 14.4 Link picker (P1)
- `Pick the transaction this bill paid for`.
- The rows look like transaction rows. A green tick marks the same amount on the bill's date, with the match reasons.
- `No transactions on this date.`
- `NEARBY DAYS` and `Show nearby days (±3)`.
- After linking: a short "just linked" flash.

### 14.5 Category chip (P1)
- Above the bill. The picker shows expense categories only, with `‹ Back`, `Just X`, sub icons and a suggested mark.
- `clear my choice`.
- Command: `txdb receipt-set-category`. The user's category always wins over the model's.

### 14.6 Editable fields (P1)
- Shop name, `via Swiggy, Zomato…` (platform), Order id.
- Date `02-Nov-26` and time `8:15 PM`.
  - Bad input: `Date needs a form like 25-Jun-26 or 25/06/26`, or `… needs a plain number`.
- Item table `ITEM / QTY / RATE / GST% / AMOUNT`, with a new-product row (`receipt-edit-item`, `receipt-add-item`, `receipt-delete-item`).
- Charges, with `free` / `was` for a struck-through free charge, and `+ Add free` (`receipt-add-fee`, `receipt-edit-fee`, `receipt-delete-fee`).
- Discount, round off, number of items, payment method (`receipt-edit`).
- Taxes: `CGST + SGST` (split) or `IGST` (`receipt-add-tax`, `receipt-edit-tax`).
- A toggle for all fields in edit mode, or click one value to edit it.

### 14.7 Checks (P1)
- `✓ BALANCED — figures add up`, or `Use computed total` (`txdb receipt-use-computed`).
- `You saved ₹…`.
- `! warnings`, one line each.
- `Needs review` flag (`txdb receipt-review`).

### 14.8 Other (P1)
- `PHOTO INFO`: taken date, camera, size, source.
- `󰌷 LINKED` badge.
- AI output folds to `AI output · click to show` when the read is done.
- The bill reloads in place when a reparse finishes while it is open.

---

## 15. Global rules: keys, formats, saving

### 15.1 Keyboard map (P0)
| Key | Action |
|-----|--------|
| `/` or Ctrl+F | Focus search |
| Alt+1..6 | Toggle the first six accounts |
| Ctrl+Backspace | Clear all filters |
| Tab / Shift+Tab | Move between controls; every control shows a focus ring |
| Enter / Space | Activate |
| Up / Down | Move between rows in a section |
| Left / Right | Collapse / expand a row; switch tabs on the tab strip |
| F2 | Edit the focused row |
| I | Info card |
| X | Toggle selection |
| N | Categorise next (Cashew page) |
| Esc | See 15.2 |
| `?` | Show the keyboard help (P2) |

### 15.2 Esc order (P0)
1. Close an open picker, peek or info card.
2. Clear the search text.
3. Close the filter panel.
4. Leave a sub-page (Cashew, bill viewer) and go back to BANK.

### 15.3 Dates and times (P0)
- One date format everywhere: `02-Nov`. Add the year (`02-Nov-25`) only when it is not this year.
- 12-hour times: `8:15 PM`. Time input accepts `8.15pm`, `8:15 pm` and `20:15`.
- All dates use the local (IST) day, never UTC.
- **Midnight rollover:** a timer moves "today" at local midnight. It updates the day headers, `30d`, `This month`, the month summary and the bill reminders.
- New Year: the year suffix rules update at local midnight on 1 January.

### 15.4 Amounts (P0)
- Money is stored as integer paise. The API sends paise (integers) and the page formats them.
- Indian grouping everywhere: `₹1,00,000`. Paise are shown only when not zero, except where exact paise are needed (balances, bill fields).
- No `-₹0`: a value that rounds to 0 shows `₹0` with no sign.
- A missing currency shows `₹`, never a blank.
- Fix from the widget: the Cashew window used Western grouping and always 2 decimals (`cashewMoney`). penniwise uses one formatter for all money.

### 15.5 Saving (P0)
- **Optimistic:** an edit shows on screen at once.
- **Rollback:** a failed save is undone on screen, with a toast `Could not save: <error>` and `Retry`.
- **Ordering:** every write gets a write number. A snapshot that started before a write finished is thrown away, so old data never undoes a new edit (widget `writeEpoch`). This also fixes widget to-do #4 (drifting "own write" counter).
- **Queue:** writes go to the server one at a time, in order.

---

## 16. Web-only additions

### 16.1 Responsive layout (P0)
- **Phone:** one column. Filters in a bottom sheet. Pickers and peeks in bottom sheets. Swipe actions on rows. A sticky top bar with search.
- **Tablet:** one column with wider rows.
- **Desktop:** two columns. The list is on the left, and the details/edit side panel is on the right. The list stays in place while you edit.
- Touch targets are 44 px or more on touch devices.
- Respect `prefers-reduced-motion`: no slide or fade animations.

### 16.2 PWA (P0)
- Web app manifest: name `penniwise`, icons, theme colours, `display: standalone`.
- Service worker:
  - Caches the app shell (cache first).
  - Keeps the last snapshot (stale-while-revalidate), so the app opens instantly and works read-only offline.
- Install prompt hint in the menu.

### 16.3 Share target for receipt photos (P1)
- penniwise is a share target on Android. Share a bill photo from the camera or gallery to penniwise.
- The server saves the photo into the receipt intake folder and runs `scan`.
- This replaces the KDE Connect share folder (`/run/media/pc/MY Drive/KDE Share`) as the main way to send bills.
- The upload shows progress, and the bill opens when it has been read.

### 16.4 Camera capture (P2)
- `Take photo of bill` button on the Receipts drawer (`<input type="file" accept="image/*" capture="environment">`).

### 16.5 Deep links (P1)
- `/bank`, `/bank?q=…&acct=…&month=…`, `/txn/<id>`, `/bill/<id>`, `/cashew`.
- The Back button works for every sub-view (details, pickers, sub-pages).

### 16.6 Accessibility (P0)
- Every control is a real button, link or input, with an accessible name.
- Visible focus ring on every control.
- ARIA live region for toasts and sync state.
- Contrast at WCAG AA in both themes.
- Colour is never the only signal: pills and marks also carry text or a glyph.

### 16.7 Export (P2)
- Export the filtered list as CSV.
- Print view for one month.

### 16.8 Desktop integration (P2)
- A Hyprland keybind opens the PWA window (replaces `omarchy-shell home.transactions toggle`).
- Optional: keep the bar widget, reduced to an icon with the two badges, that opens penniwise.

---

## 17. Server-side jobs

These ran inside the widget. In penniwise the Rust server runs them, so they work even when no page is open.

| Job | When | Command |
|-----|------|---------|
| Snapshot cache rebuild | on `.changed` | `txdb snapshot` (later: Rust) |
| Fetch status watch | on file change | `output/*fetch-status.json` |
| Cashew stamp | every 5 s | `txdb cashew-stamp` |
| Cashew sync check | see 8.3 | `txdb cashew-sync --chromium` |
| Receipt auto-link | 1 min after start, then every 30 min, and after each fetch | receipt reader `auto-link` |
| Receipt compress | 1 min after start, then every 30 min | receipt reader `compress-linked` |
| Bill-due check | at start, at local midnight, after each fetch | sends push (2.5) |
| Midnight tick | local midnight | pushes a `day-changed` event |
| Backup | after each successful fetch (in `txdb`) | `data/backups`, 14 kept |

- Receipt reader: `/home/pc/Work/receipt-ledger-stitcher`, `.venv/bin/python -m src.main`.
- Every job logs to the server log with a run id. A failed job shows in the menu under "Server status" (P2).

---

## 18. Open items carried over from the widget

From `/run/media/pc/MY Drive/Docs/Notes/widget-todo-2026-11-19.md`:

- **#4** "Own write" counter drift: solved by the write number (15.5).
- **#11** List not virtualised: solved by the virtual list (12.2).
- **#19** PORTFOLIO tab shows a red `!` without a clear reason: carry over when PORTFOLIO is built.
- **#20** SBI card reads `₹0 bill · ₹12,223 so far`: confusing label. Decide a clearer text for a card with no bill but spend this cycle, for example `no bill yet · ₹12,223 this cycle`.
- **#23** Commands as `bash -c "cd '…'"`: solved by argument lists (4.8).
- **#29 / #31** Hard-coded `/home/pc/Work/...` paths: solved by the config file (1.5).
- Missing tests to write for penniwise: amount formatting (−0, null currency, crore input), date helpers at midnight / New Year / undefined, month summary in IST on the 1st, transfers after filters, filter save/restore round trip, amount input limits, chip add/remove symmetry, the write queue and rollback.

Hard-coded values in `txdb` to move into config later: `ACCOUNT_MAP` in `cashew.py`, the user's name regex in `cashew_recat.py`, the Ollama URL and model, the Chromium profile path.

---

## 19. Out of scope

- PORTFOLIO tab (INDmoney): net worth, allocation, holdings, activity, insight lines. Planned for a later phase.
- Access from the internet without Tailscale.
- More than one user.
- Changes to the bank fetchers, the receipt reader or the Cashew app.
- The old Cashew link builder (`cashew-links`, `cashew-fix`, `cashew-twins`): obsolete in the widget.

---

## Appendix A: API map

All endpoints need a session cookie, except `/login`. JSON in and out. Money in paise.

### Read
| Method | Path | Source |
|--------|------|--------|
| GET | `/api/snapshot` | `txdb snapshot` (ETag; `304` when unchanged) |
| GET | `/api/last-run/:bank` | `txdb last-run` |
| GET | `/api/cashew/draft` | `txdb cashew-draft` |
| GET | `/api/cashew/tabs` | `txdb cashew-tabs` |
| GET | `/api/receipts/:id/image` | `txdb receipt-image-export` (cached file) |
| GET | `/api/events` | SSE stream (see below) |

### Write (each runs one `bin/txdb` command through the write queue)
| Method | Path | Command |
|--------|------|---------|
| POST | `/api/txn/:id/note` | `txn-note` |
| POST | `/api/txn/:id/category` | `txn-category [--only-this]` |
| POST | `/api/txn/:id/bill-lines` | `note-bill` |
| POST | `/api/rename` | `rename <groupKey> [name]` |
| POST | `/api/account/:id/name` | `account-name` |
| POST | `/api/bill/:acct/paid` | `bill-paid` |
| POST | `/api/bill/:acct/notified` | `bill-notified` (server only) |
| POST | `/api/transfers/split` / `restore` / `mark-seen` | `transfer-split`, `transfer-restore`, `transfers-mark-seen` |
| POST | `/api/refund/link` / `unlink` / `not` / `restore` / `mode` / `expect` / `unexpect` | `refund-*` |
| POST | `/api/receipt/:id/<action>` | `receipt-link`, `-unlink`, `-cash`, `-ignore`, `-remove`, `-review`, `-edit`, `-edit-item`, `-add-item`, `-delete-item`, `-add-fee`, `-edit-fee`, `-delete-fee`, `-add-tax`, `-edit-tax`, `-recalc`, `-use-computed`, `-set-category` |
| POST | `/api/receipts/upload` | saves the photo, runs `scan` |
| POST | `/api/receipt/:id/reparse` | receipt reader `reparse-one` |
| POST | `/api/cashew/sync` | `cashew-chromium sync --send --json`, then `cashew-sync --chromium` |
| POST | `/api/cashew/guess` | `cashew-guess` (NDJSON stream) |
| POST | `/api/cashew/file` | `cashew-file` |
| POST | `/api/cashew/wait` | `cashew-count`, then `cashew-wait <n>` (NDJSON progress while Cashew imports) |
| POST | `/api/refund/verify` | `refund-verify` (JSON report) |
| POST | `/api/fetch/:bank` | start a fetcher |
| POST | `/api/fetch/all` | start the chain |
| POST | `/api/fetch/otp` | write the code to the fetcher stdin |
| POST | `/api/fetch/cancel` | cancel by process group |
| POST | `/login`, `/logout` | session |

### SSE events (`/api/events`)
| Event | Data |
|-------|------|
| `snapshot-changed` | new ETag; the page then GETs `/api/snapshot` |
| `fetch-status` | `{bank, stage, message, qr, card, step, updated}` |
| `cashew-sync` | the sync result (8.4) or the live log line |
| `job-output` | `{job, line}` for scan, reparse, AI guess |
| `day-changed` | the new local date |
| `write-done` | `{writeNo, ok, error?}` |

---

## Appendix B: snapshot shape

Top-level keys from `txdb/queries.py::snapshot` (portfolio keys left out):

`transactions`, `transfers`, `lastFetched {bank: finished_at}`, `balances[]`, `cardOverviews[]`, `accounts[]`, `bills {last4: {markedPaid, notifiedDate?}}`, `accountNames {last4: name}`, `txnNotes {id: note}`, `recurring[]`, `recurringError`, `merchantNames {groupKey: name}`, `receipts[]`, `receiptCategories {rid: {category, subcategory, source}}`, `refunds[]`, `refundNot[]`, `refundExpect[]`.

**Transaction fields:**
- Always: `id, date, merchant, amount, currency, bank, accountType, last4, accountId, status, source, rawStatementRowId, groupKey, counterparty, note, tracked, balance, balanceDerived`.
- Category: `category, subcategory, categoryBy, askAi`.
- Optional: `accountClosed, inCashew, inCashewDays, reference`.
- Transfer: `transferId, transferRole, transferPeerBank, transferSplitId, transferSelf, transferOther, transferSelfSplit`.
- Refund: `refundOf, refundMode, refundNote, refundNot, refundedBy[], refundedAmount, refundState`.

**Transfer:** `{id, outId, inId, amount, date, inDate, matchedBy, ref, certainty, outBank, inBank, matchedAt, isNew, split}`.

**Card overview:** the card-cycle fields plus `billingDay, statementDate, nextStatementDate, dueDate, paidSinceBill, paidSinceDate`.

**Receipt:** header fields, `items`, `taxes`, `fees`, image info (`storedPath`, `thumbPath`, `imageSaved`), link state, `needsReview`, `warnings`, and the linked transaction.

Size today: 543 transactions, 49 receipts, a 4.9 MB database. penniwise changes `amount` to integer paise in its own API, with the Python float kept only inside the parity test.

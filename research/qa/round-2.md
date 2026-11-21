# penniwise QA — round 2

- Date: 2026-11-21
- Build: release server at http://localhost:8787 with the round-1 fixes (up to 163a0f7).
- Tools: Playwright (Chromium, headless). Phone 390x844 and small phone 360x740 (is_mobile, touch, DPR 2). Desktop 1440x900 and mid 1000x800 (also 1240/1241). Dark and light.
- Covered: every drill-down into Transactions (desktop + phone), direct URL loads (9 forms, incl. reordered and broken queries), search typing, filter chips, back/forward, Export CSV (file checked, then deleted), heat strip on touch, status pill, scroll and fling on Home / Transactions / Insights (rows open and closed, after a search, after tab switches), filter sheet geometry, Receipts on phone (Back and Close in 5 orders, default tab), offline (only `/api/events` blocked; all `/api` blocked; API back), Bills paid and unpaid cards, cold load with slow snapshot and cached reload, page sweep (overflow, clipped text, tap targets, console errors) on all 7 pages x 4 sizes x 2 themes, `?` help, Ctrl+K palette, `h`, Month/FY, chart hover, row panel tabs (no save), all 55 bill slips added up, Accounts card rows, number cross-check between Home, Insights, Bills and Accounts.
- Not testable: review run Start/Skip/Stop with rows. The data has 0 rows to review, so a run ends at once with the "Review done" toast. Android Back and a real safe-area inset cannot be emulated here.
- Screenshots: `/run/media/pc/MY Drive/Projects/penniwise/.impeccable/review/v5/round-2/` (written `<shots>/` below).
- Scripts: `/tmp/claude-1000/-home-pc-Work/a8262041-4ec8-4030-a3e6-3339c31d401f/scratchpad/qa/r2/`.
- No data was changed. Console: no errors and no page errors in normal use. Only `ERR_ABORTED` on `/api/snapshot` when a navigation cancels the read, and the expected `ERR_FAILED` lines in the offline test.

Counts (new and reopened): high 1, medium 5, low 9, idea 4.

---

## Round 1 re-check

| id | result | note |
|---|---|---|
| R1-1 | fixed | 30+ drill-downs and URL loads on desktop and phone. `page.evaluate` answers in 0.002–0.02 s every time. URL matches the filter; reordered queries (`?q=a&dir=out`) are kept, not rewritten; broken values (`?min=abc&dir=sideways`) drop to `/transactions`. Back/forward restore the filter. Typing and Backspace in search update the URL each time. Export CSV works (11 rows + header for an 11-row filter). |
| R1-2 | fixed (headless) | Round-2 fixer (5319b6e): the page now gets view-transition-name only during a page swap (it made the whole page one isolated layer). The fling screenshots still show the blank band, but the DOM at those moments has rows from the top of the viewport and the tab bar at 779–844, so it is a raster/screenshot lag in headless Chromium, not a layout fault. Also checked: no backdrop-filter or will-change on the page, the tab bar is fixed outside any transformed parent, the status pill takes no room. Check on the real phone. No gaps, no overlap, no blank rows after flings to the end and back, with a row open, after a search, after tab switches (390 and 360). A blank top band and a missing tab bar show only in screenshots taken during a fling; they are back within about 1 s (`<shots>/fling-t0.png`…`fling-t5.png`). Still check on the real phone. |
| R1-3 | partly | Slip: fixed ("Subtotal" line, all 55 slips add up). The /receipts viewer side table still lists the same tax twice. See R2-9. |
| R1-4 | fixed | No "0%" labels. 3 slips show the "check the tax lines" hint (IGST with CGST/SGST). |
| R1-5 | fixed | Back after open returns to the list; Close then Back leaves Receipts; Back/Forward/Close; second receipt; deep link + Close; tab away and Back. All correct. |
| R1-6 | fixed | Paid card: no Pay by, no Mark as paid (phone and desktop). Unpaid cards show both. |
| R1-7 | fixed | Escape closes the filter sheet; sheet bottom = tab bar top (779 px at 844 high). Android Back not checked (not done by design). |
| R1-8 | partly | Hit area is 44 px tall on touch, two taps open a day, future days show only the tip. But the cells now draw 44 px tall and cover the chart. See R2-3. |
| R1-9 | partly | `.hit` items get a 44 px `::before`. Still small on phone: "excl. ₹X transfers" (155x15), row panel links (Add note, Edit bill, Open, Unlink, Reviewed, Explain, Edit: 18 px high). See R2-5. |
| R1-10 | fixed | Ellipsis on long category names. |
| R1-11 | partly | The pill floats and takes no room. Taps go through. But it covers the "penniwise" word mark on the phone header. See R2-10. |
| R1-12 | fixed | Only `/api/events` blocked: no "Offline". All `/api` blocked: one "Offline · showing saved data…" pill, saved rows shown, no second "offline" word. API back: pill goes away. |
| R1-13 | fixed | `h` three times: one toast. |
| R1-14 | fixed | Line wraps. |
| R1-15 | fixed | Not seen on touch. |
| R1-16 | fixed | — |
| R1-17 | fixed | — |
| R1-18 | fixed | "To link" on cold load and on in-app visit; tabs scroll sideways. |
| R1-19 | fixed | — |
| R1-20 | fixed | — |
| R1-21 | fixed | — |
| R1-22 | not fixed (by plan) | — |
| R1-23 | partly | HDFC link opens `?acct=…`. SBI also has mismatches but shows no link. See R2-11. |
| R1-24 | fixed | — |
| R1-25 | partly | Receipts page fixed. The row panel "Add photo" still has `capture="environment"`. See R2-12. |
| R1-26 | needs owner | Unchanged; top "Money in" is still the deposit closure. |
| R1-27 | fixed | — |

---

## New findings

### R2-1 Transactions has no filter controls between 900 and 1240 px; an active filter cannot be seen or cleared
- Severity: high
- Where: /transactions, window width 900–1240 px (laptop half screen, tablet landscape). Desktop layout.
- Steps: set the window to 1000x800. Open a category row on Home (or load `/transactions?dir=out&month=2026-10&cat=Food%20Out`).
- Expected: the active filters show (chips or the pane) with a way to clear them.
- Seen: the filters pane is `display: none` below 1241 px, and the desktop layout has no FilterBar. The list shows "24 of 546" with no chip, no "Clear all", no Out / month / category control. The filter also stays saved for the next visit. Only the search box works. At 1241 px the pane comes back.
- Screenshot: `<shots>/mid-filtered-no-ui.png`, `<shots>/sweep-mid-dark-transactions.png`
- Likely cause: `web/src/routes/transactions/+page.svelte:150-157` (`@media (max-width: 1240px) { .filters { display: none } }`) and the wide branch at `:76-111` has no `<FilterBar>`. `store.wide` is `min-width: 900px` (`web/src/lib/store.svelte.ts:201`). Show FilterBar (chips + sheet) in the center column under 1241 px.
- Status: fixed in 836af33 — from 900 to 1240 px a row under the search shows a Filters button (with count), one chip per filter and Clear all; the button opens the pane over the list (Escape or a tap outside closes it).

### R2-2 Category filter is invisible on the phone
- Severity: medium
- Where: /transactions and Home Recent, phone.
- Steps: Insights > tap "Food Out" (or Changed row, or palette "Category: …").
- Expected: a "Food Out" chip, counted in the Filter badge, removable on its own.
- Seen: only the "Nov 2026" chip; Filter badge says 1. Nothing says the list is one category. The phone filter sheet has no category control, so the only way out is "Clear all". The same hidden filter also limits Home Recent (it shares the filter). "37 of 546 rows" shows twice (chip row and count line).
- Screenshot: `<shots>/cat-drill-phone.png` (desktop for compare: `<shots>/cat-drill-desk.png`)
- Likely cause: `web/src/lib/sections/FilterBar.svelte:111-119` renders `store.filterChips` (from the widget model, which knows nothing of `store.category`) and `M.countActive(store.filter)` at `:30`. Add a category chip (remove = `store.category = ''`) and count it. Duplicate count: `FilterBar.svelte:117` and `routes/transactions/+page.svelte:121`.
- Status: fixed in 6c11c9f — the category is one more chip (tap removes only it) and counts in the Filter badge; Transactions prints the row count once. The phone sheet still has no category picker (needs owner: add one, or is the chip enough?).

### R2-3 Heat strip cells draw 44 px tall on touch and cover the spending chart
- Severity: medium (reopens R1-8)
- Where: Insights > Spending card, phone (any touch device), both themes.
- Steps: open /insights on the phone and look at the chart bottom.
- Expected: 14 px cells with a 44 px invisible hit area.
- Seen: the cells are 44 px colored bars. They sit over the lower part of the chart (the money-in dots and the line start) and read as a second bar chart. Future days stay small, so the strip looks uneven.
- Screenshot: `<shots>/heat-phone-armed-dark.png`, `<shots>/heat-phone-future.png`
- Likely cause: `web/src/lib/home/SpendingCard.svelte:337-350` sets `background-clip: content-box`, but the later `.cell.l1 … .l4` rules use the `background:` shorthand (`:351+`), which resets `background-clip` to `border-box` (computed value seen: `border-box`). Use `background-color` in the level rules, or draw the cell with a `::before`. With `.heat { margin-top: 0 }` the strip also moves up into the chart.
- Status: fixed in 27fc5a5 — level rules use background-color, so background-clip stays content-box: cells draw 14 px inside the 44 px hit area; the money-in and bill-due dots now sit next to the cells, not in the chart.

### R2-4 Insights is wider than a 360 px phone; the whole page zooms out
- Severity: medium
- Where: /insights at 360x740 (both themes).
- Steps: open /insights on a 360 px phone.
- Expected: no horizontal overflow.
- Seen: `innerWidth` becomes 381; the browser scales the page down, so all text is smaller, and the Fetch buttons in the Accounts card touch the right edge.
- Screenshot: `<shots>/insights-360.png`, `<shots>/sweep-small-light-insights.png`
- Likely cause: `web/src/lib/home/AccountsCard.svelte:48-70` table (5 columns, `white-space: nowrap` at `:240`) is 351 px wide inside the card padding. Hide the empty "Fetched" column on phone or let the account cell wrap.
- Status: fixed in d86e2ed — below 421 px the head reads "Balance", cells are tighter and the account name breaks before its number; Insights is 360 px wide at 360.

### R2-5 Small tap targets left on the phone (row panel links, transfers line)
- Severity: medium (reopens R1-9 in part)
- Where: phone row panel (Transactions, Home Recent); Insights KPI.
- Seen (w x h): Add note 55x18, Edit bill 44x18, Open 32x18, Unlink 36x18, Reviewed 79x18, Explain 43x18, Edit 24x18; "excl. ₹X transfers" 155x15. "Open" and "Unlink" sit about 20 px apart; Unlink changes data at once, so a mis-tap unlinks the bill.
- Screenshot: `<shots>/small-light-row-open.png`
- Likely cause: `web/src/lib/sections/RowPanel.svelte:258-282, 330` `.link` buttons have no `.hit`; `web/src/lib/home/KpiStrip.svelte:56` `.excl` has no `.hit`. Also consider a confirm or undo toast for Unlink.
- Status: fixed in 5b97ca4 — row panel links are 44 px tall on touch; Bill line is Open, Edit bill, then Unlink with extra space; Unlink needs a second tap within 4 s ("Tap again to unlink"); the KPI transfers line has a 44 px .hit area.

### R2-6 Heat strip: a stale armed day opens on the first tap
- Severity: low
- Where: Insights heat strip, touch.
- Steps: tap day 5 (tip shows day 5). Tap a future day (tip moves there). Tap day 5 again.
- Expected: the tip moves back to day 5 (first tap).
- Seen: day 5 opens Transactions at once, and day 5 stays highlighted while the tip shows the future day.
- Likely cause: `web/src/lib/home/SpendingCard.svelte:52-56`: the future-day branch sets `hover` but does not clear `armed`.
- Status: fixed in b808be6 — a tap on a future day clears the armed day.

### R2-7 Categories table: "Usual" column holds the change in percent
- Severity: low
- Where: Insights / desktop Home > Categories tab.
- Seen: header "Category | Spent | Usual | Share"; the "Usual" cells show "+25%", "new", "-60%".
- Likely cause: `web/src/lib/home/CategoriesCard.svelte:59` header text. Use "vs usual".
- Status: fixed in 6350947 — the header reads "vs usual".

### R2-8 Receipt viewer shows parser notes as user text; a USD amount shows as ₹
- Severity: low
- Where: /receipts, the "Receipt 19-Nov · check" item (a US stock deposit screen).
- Seen: warnings "no grand total could be read", "parts add to 0.00, the bill says 9.83 (9.83 not explained)". The image says $9.83, the list and header say ₹9.83. "no grand total could be read" also shows on receipts where Total is filled.
- Screenshot: `<shots>/rcpt-desk-3.png`, `<shots>/rcpt-desk-6.png`
- Likely cause: `web/src/lib/receipts/ReceiptView.svelte:126-128` prints `receipt.warnings` raw. The currency is parser data (txdb).
- Status: fixed in ed874e2 (notes) — the reader notes show in plain words; "no grand total" is left out once a total is set and the "parts add to" sum once the slip shows its gap. Not fixed: the USD amount shows as ₹ because txdb stores currency INR for it (needs owner: should the txdb parser read the currency from the image?).

### R2-9 Receipt viewer side table still counts the same tax twice
- Severity: low (reopens R1-3, second half)
- Where: /receipts, the outward-remittance receipt (no item lines).
- Seen: Subtotal, "Foreign Currency Conversion tax ₹X", "Tax ₹X", Total. The lines add up to X more than Total.
- Screenshot: `<shots>/rcpt-desk-6.png`
- Likely cause: `web/src/lib/receipts/ReceiptView.svelte:116-119` prints `fees` and then `receipt.tax`. Use `slipLines()` (or BillSlip) here too.
- Status: fixed in ed874e2 — a receipt with no item lines but a subtotal, fees or tax shows the bill slip; the tax already in the fee shows as "GST (in prices)" and the lines add up.

### R2-10 Floating status pill covers the phone header word mark
- Severity: low (follow-up to R1-11)
- Where: phone, every page, while "Showing saved data … updating…", "last 60 days", or "Offline".
- Seen: the pill (top 6–31 px, 296 px wide) lies over "penniwise". At 360 px it also reaches the settings icon area (taps pass through).
- Screenshot: `<shots>/cached-phone.png`
- Likely cause: `web/src/lib/shell/Activity.svelte` `.line { top: calc(6px + env(safe-area-inset-top)) }`. Put it under the header (about 60 px), or at the bottom above the tab bar.
- Status: fixed in 64fb332 — on the phone the pill floats just above the tab bar; on wide screens it stays at the top.

### R2-11 SBI balance mismatch has no "Check the rows" link
- Severity: low (reopens R1-23 in part)
- Where: /accounts, SBI card ("2 running-balance mismatches…", last message "Fetch cancelled").
- Seen: HDFC shows the link; SBI does not.
- Likely cause: `web/src/routes/accounts/+page.svelte:138` shows the link only when `st.message` matches /mismatch/. Use `f === 'mismatch'` (as at `:135`).
- Status: fixed in 908e696 — the link follows the mismatch state; SBI shows it.

### R2-12 Row panel "Add photo" still forces the camera
- Severity: low (reopens R1-25 in part)
- Where: phone row panel > Bill > Add photo.
- Likely cause: `web/src/lib/sections/RowPanel.svelte:279` `capture="environment"`.
- Status: fixed in 92abd34 — no capture attribute; the phone offers the gallery and the camera.

### R2-13 Command palette and More sheet: focus is not given back
- Severity: low
- Where: desktop Ctrl+K then Escape; phone More sheet.
- Seen: after Escape `document.activeElement` is BODY, not the element that had focus. The More sheet is a `div role="dialog"` with no `aria-modal` and no focus move.
- Likely cause: `web/src/lib/shell/CommandPalette.svelte:47-52`, `web/src/lib/shell/TabBar.svelte:37-41`.
- Status: fixed in ba2e07e — the palette gives focus back to the element that had it (BODY only when nothing had focus); the More sheet takes focus (aria-modal) and gives it back to More on Escape or a tap outside.

### R2-14 "Fetched" age differs between Home and Accounts
- Severity: low
- Where: desktop Home Accounts card shows HDFC "5h ago"; /accounts shows "Balance check failed · 4h ago" at the same minute.
- Likely cause: two sources (`store.lastFetched` vs the fetch status time); `web/src/lib/home/AccountsCard.svelte:67`, `web/src/routes/accounts/+page.svelte:133`.
- Status: fixed in 908e696 — one store clock (moves each minute and on return to the tab) feeds every "Nh ago" text and the freshness dots. Both pages already read the same lastFetched value, so the 1 h gap was a page rendered before the clock moved.

### R2-15 Top payee and Money in drill-downs ignore the month
- Severity: idea
- Where: Insights > Top payees / Money in > tap a row.
- Seen: the card is "this month", the drill-down is `?q=<name>` over all time, so the count and sum on Transactions differ from the card for repeat payees (for example GROW 5x this month vs all rows). Raw bank text (a remittance reference) is the top payee name.
- Likely cause: `web/src/lib/home/TopPayees.svelte:17-21` (no month in the filter).
- Status: fixed in 1edee84 — the drill-down sets the card month (or FY) and direction with the name search. Not fixed: raw bank text as the top payee name (needs owner: rename the payee, or should transfers to brokers group under one name?).

### R2-16 Unknown account in `?acct=` shows a raw key chip
- Severity: idea
- Where: cold load `/transactions?acct=zzz` on phone.
- Seen: chip "zzz", 0 rows. Accounts are not known yet on a cold load, so the key is kept.
- Likely cause: `web/src/lib/urlFilter.ts:51` (keep-all when `accountKeys` is empty); drop unknown keys once the snapshot is in.
- Status: fixed in 749b5c0 — once accounts load, an unknown ?acct= key is dropped (the list shows all rows, as for other broken values).

### R2-17 Row panel tabs have no selected state for screen readers
- Severity: idea
- Where: desktop row panel Details / Explain / Edit.
- Likely cause: `web/src/lib/sections/RowPanel.svelte:158-162` (class only; add `aria-pressed` or tab roles).
- Status: fixed in 92abd34 — Details, Explain and Edit carry aria-pressed.

### R2-18 Spending legend breaks between swatch and label on narrow cards
- Severity: idea
- Where: Insights Spending card at 360 px, light.
- Seen: the "this month" swatch ends line 1, its label starts line 2.
- Screenshot: `<shots>/sweep-small-light-insights.png`
- Likely cause: `web/src/lib/home/SpendingCard.svelte` legend; wrap each swatch + label in a `nowrap` span.
- Status: fixed in b808be6 — each swatch and its label sit in one nowrap span.

---

## Checked and fine
- Numbers agree: Home "to pay" = Bills "To pay" = Insights KPI = sum of the 3 unpaid cards; Cash in banks = sum of the 3 savings balances on Accounts; Insights "Food Out" spent = Transactions net for the same drill-down; Home hero spent/in = Insights KPIs.
- All 55 bill slips: TOTAL equals the lines (items or subtotal, discount, fees, tax not "in prices", round off) within ₹1; no "Items ₹0".
- Loading: skeleton (0.3 s) -> rows with "Showing the last 60 days" pill (1.4 s) -> full (5.5 s, pill gone). Reload shows saved rows in 0.25 s with "Showing saved data from just now · updating…". Time to first content on a warm server: 0.06–0.27 s on every page.
- No horizontal scroll at 390 px on any page, or at 360 px except Insights (R2-4); none at 1000 or 1440.
- `?` help traps focus in the dialog; `h` leaves no ₹ figure unblurred; chart tooltip stays inside the card at both edges; Month/FY and month arrows update the KPIs; desktop ↑ ↓ moves rows; resizing desktop <-> phone keeps the page responsive.

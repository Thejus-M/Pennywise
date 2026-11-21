# penniwise QA — round 1

- Date: 2026-11-21
- Build: release server at http://localhost:8787 (SvelteKit 3.4.0, Svelte 5).
- Tools: Playwright (Chromium, headless). Phone 390x844 (is_mobile, touch, DPR 2). Desktop 1440x900. Dark and light.
- Covered: Home (phone feed + desktop dashboard), Insights (phone), Transactions, Bills, Accounts (incl. Arrange, not moved), Receipts (list + viewer + bill slips), Settings (read only). Phone tab bar + More sheet, desktop rail, Ctrl+K palette, `?` help, `h` hide amounts, Month/FY switch and month arrows, card-title tabs, spending chart hover, heat strip tap, row panel (Details / Explain / Edit, no save), filter sheet, URL filters, Export CSV, back/forward, resize desktop <-> phone, cold load with slow `/api/snapshot`, cached load "updating…", offline (all `/api` aborted).
- Scroll checks: `scrollTo` steps, mouse wheel, CDP touch swipes with fling, a rAF monitor for blank list frames, before/after screenshot compare at the same scroll position.
- Screenshots: `/run/media/pc/MY Drive/Projects/penniwise/.impeccable/review/v5/round-1/` (written `<shots>/` below).
- Scripts: `/tmp/claude-1000/-home-pc-Work/a8262041-4ec8-4030-a3e6-3339c31d401f/scratchpad/qa/` (t1…t20).
- No data was changed. Every filter test ran in a new browser context (filters live in that context's localStorage only).

Counts: high 2, medium 7, low 12, idea 6.

---

### R1-1 Transactions page freezes for good after any filter change (infinite replaceState loop)
- Severity: high (blocker). This is very likely the owner's "UI is missing and does not come back".
- Where: /transactions, phone and desktop, both themes.
- Steps (each one freezes the tab):
  1. Open /transactions. Type one letter in the search box. Or tap Filter > "Out".
  2. Or: on Home (phone), type in the Recent search, then tap the Transactions tab.
  3. Or: open /transactions?dir=out, tap Home, then tap Transactions again.
  4. Or: on Insights, tap a day in the heat strip (goes to /transactions?from=…&to=…).
  5. Or: from /transactions, follow a link to /transactions?tracked=untracked.
  6. Or: load /transactions?dir=out&q=x directly (parameter order differs from the one the app writes).
- Expected: the list filters. The URL updates once.
- Seen: the main thread spins forever. The page stops painting and stops taking input. `page.evaluate` and screenshots time out. Reload with the same state can freeze again. A direct load of a URL that is already in the app's own canonical form (for example `/transactions?dir=out`, or `/transactions` with no saved filter) works, which hides the bug in a quick test.
- JS stack while frozen (CDP `Debugger.pause`, 3 samples): `set state` <- `ma` <- `dr` <- `ur` in `_app/immutable/chunks/Bk7sW_IT.js`. `ur` is SvelteKit's `replaceState`, `dr` is its shallow-navigation core. That is, `replaceState` runs again and again from a microtask loop.
- Screenshot: `<shots>/freeze-phone.png` and `<shots>/freeze-desk.png` could not be taken (time-out, which is the symptom). `<shots>/filter-sheet-phone.png` shows the sheet just before the "Out" tap froze the page.
- Likely cause: `web/src/routes/transactions/+page.svelte:27-32`.
  ```ts
  $effect(() => {
      if (!urlReady) return;
      const qs = filterToQuery(store.filter, store.category);
      if (qs === page.url.search.replace(/^\?/, '')) return;
      replaceState(qs ? `?${qs}` : page.url.pathname, page.state);
  });
  ```
  The effect reads `page.state` (passed as the 2nd argument). Each `replaceState` sets a new `page.state` object, so the effect runs again. When the comparison with `page.url.search` does not become true at once (shallow `replaceState` does not update `page.url` the way this code expects, or the order of query parameters differs), the effect calls `replaceState` again, forever. Fix ideas: wrap the `replaceState` call (and the `page.state` read) in `untrack`, compare against `location.search` (or a normalised form of the query), and keep a guard such as "last written qs" so the effect can write at most once per filter change. Also re-read the URL filter when the same route gets a new query (`afterNavigate`), because `onMount` does not run again for /transactions -> /transactions?x.
- Note: every drill-down goes through this path: heat-strip day, category rows, top payees, accounts card rows, KPI "To review", palette "Category: …" and "Search transactions for …", Recent "Start review". So most of the app's links into Transactions can freeze it.
- Status: fixed in 62f78c8 — last written query kept in a plain variable, order-free compare with location.search, replaceState in untrack with {}; URL re-read on mount and after every navigation. Browser check: search, Out chip, links, back/forward, direct ?dir=out&q=a all respond in < 0.01 s and the URL updates.

### R1-2 Scroll-and-return "missing UI" was not reproduced apart from R1-1
- Severity: high (needs a check on the real phone after R1-1 is fixed).
- Where: Home feed, /transactions, /insights, phone, dark and light.
- Steps: scroll far down and back with `scrollTo` steps, wheel, touch swipes with fling (to the end, about 41 000 px, and back). Open a row, scroll it out of view, come back, close it. Switch tabs and use browser back. Resize desktop <-> phone. Cold load with a slow full snapshot while scrolled deep.
- Expected / Seen: in headless Chromium all virtual rows were present on every probe. No gaps, no overlap, 0 blank frames on a rAF monitor during flings, screenshots identical before and after at the same scroll positions (`<shots>/home-phone-*.png`, `touch-*.png`, `mon-*.png`, `scen-*.png`, `resize-*.png`).
- Likely cause: the freeze in R1-1 matches the report ("missing and not coming back"). A frozen tab keeps its last painted frame. On a phone the compositor can still scroll that frame, and tiles that were never painted show blank. Residual risks in `web/src/lib/sections/TxnList.svelte` (guesses, not seen):
  - `scrollMargin` is read on a 1 s timer (`TxnList.svelte:51-65`). The sticky status pill (`routes/+layout.svelte:93-98`) enters and leaves the flow on every load, refresh, visibility change and SSE error. For up to 1 s the rows are offset by the pill height (about 30 px).
  - TanStack adjusts `scrollY` when rows above the viewport are measured. During a real touch fling these programmatic scrolls can stop the fling.
- Status: fixed in be361aa — scrollMargin is measured on body/parent resize, scroll and window resize (once a frame), no 1 s timer; also see R1-11 (pill no longer shifts the page). Headless scroll probe: no gaps or overlap. Re-check on the real phone.

### R1-3 Bill slip shows "Items ₹0" for bills with no item lines
- Severity: medium
- Where: row panel Bill section and /receipts viewer, all viewports. Affects 3 of 55 receipts (two foreign-remittance slips, one with a facilitation fee).
- Steps: open a receipt that has a subtotal and a fee or tax but no item lines.
- Expected: the first line shows the subtotal (the base that the code adds up).
- Seen: "Items ₹0", then the charge and GST lines, then a TOTAL that does not add up on screen.
- Likely cause: `web/src/lib/receipts/bill-lines.ts:110-114`. `base` uses `r.subtotal` when there are no items, but the "Items" line pushes `itemsSum` (0). Use `base` for that line and call it "Subtotal" when there are no items.
- Screenshot: `<shots>/rcpt-desk-OUTWARD.png` (viewer side table also lists the same ₹X as "Foreign Currency Conversion tax" and as "Tax", which reads as counted twice).
- Status: fixed in 54529c8 — with no item lines the first line is "Subtotal" with the base. Not fixed: the /receipts viewer side table that lists the same sum as two tax rows.

### R1-4 Bill slip prints "CGST 0% / SGST 0% / IGST 0%" (bad tax slabs shown as is)
- Severity: medium
- Where: bill slips, all viewports. 13 of 55 receipts have a slab with `rate: 0`. 2 have CGST + SGST + IGST in the same slab (not possible in GST). One grocery bill shows tax equal to about 70 % of the bill, marked "(in prices)".
- Steps: open the grocery receipt dated 05-Nov on /receipts.
- Expected: no "0%" labels when the rate is unknown. No IGST together with CGST/SGST. A slab whose tax is far above the bill is flagged, not shown as fact.
- Seen: three equal tax lines labelled 0 %, "(in prices)".
- Likely cause: `web/src/lib/receipts/bill-lines.ts:124-133` prints `t.rate / 2` and `t.rate` without a check. Parser data is wrong too (txdb receipt reader), but the slip should not print a 0 % rate.
- Screenshot: `<shots>/rcpt-desk-KUNNIL-slip.png`, `<shots>/rcpt-phone-KUNNIL-slip.png`
- Status: fixed in 54529c8 — no "0%" label when the rate is unknown; IGST with CGST/SGST, or tax above half the bill, shows a "check the tax lines" hint. The parser data itself (txdb receipt reader) is not changed.

### R1-5 Opening a receipt on the phone does not add a history entry; Back leaves the page
- Severity: medium
- Where: /receipts, phone.
- Steps: open /receipts from another page. Tap a receipt. Press the browser/Android Back button.
- Expected: Back closes the receipt and shows the list.
- Seen: Back leaves /receipts (in the test it went to the previous page / about:blank).
- Likely cause: `web/src/routes/receipts/+page.svelte:26` `goto(..., { replaceState: true })`. Use a push on phone (or shallow `pushState`).
- Status: fixed in 63a5ab1 — phone opens a receipt with a history push; Back (and the close button) returns to the list.

### R1-6 Paid credit card still shows "due today" and a "Mark as paid" button
- Severity: medium
- Where: /bills, phone and desktop; Home Bills card.
- Steps: look at the card whose state is "BILL PAID".
- Expected: no "Pay by … due today", no "Mark as paid" for a paid bill. Bill amounts agree.
- Seen: header "₹0 · paid ₹X", but the table says "Last bill ₹Y", "Pay by 21-Nov · due today", Status "Paid", and a "Mark as paid" button.
- Screenshot: `<shots>/sweep-phone-dark-bills.png`
- Likely cause: `web/src/routes/bills/+page.svelte` renders the button and "due" text without checking the paid state.
- Status: fixed in 8a9e26a — Pay by shows only while the bank asks for money; Mark as paid shows only then, or to undo a hand mark.

### R1-7 Phone filter sheet and More sheet do not close with Escape; filter sheet sits under the tab bar
- Severity: medium
- Where: Home and /transactions (Filter), More sheet, phone.
- Steps: open the More sheet, press Escape. Open Filter, look at the bottom.
- Expected: Escape (and Android Back) closes the sheet. The sheet bottom is above the tab bar.
- Seen: More sheet stays open after Escape. Filter panel (z-index 40) ends at the screen bottom; the tab bar (z-index 40, later in the DOM) covers its last ~65 px.
- Screenshot: `<shots>/phone-more-after-esc.png`, `<shots>/filter-sheet-phone.png`, `<shots>/home-filter-sheet-scrolled.png`
- Likely cause: `web/src/lib/shell/TabBar.svelte:164-171` (sheet), `web/src/lib/sections/FilterBar.svelte:365-377` (panel `bottom: 0`, no tab-bar offset).
- Status: fixed in 0d0ef24 + 79f3940 — Escape closes the More sheet and the filter sheet; the filter sheet now ends at the tab bar's top. Android Back does not close the sheets (no history entry): not done.

### R1-8 Heat strip day cells are 8x14 px tap targets on the phone
- Severity: medium
- Where: Insights spending card, phone.
- Expected: about 44 px targets (the cell can stay small, the hit area should not).
- Seen: 30 buttons of 8x14 px side by side. Hard to hit the right day. (Combined with R1-1, a mis-tap also freezes the app.)
- Likely cause: `web/src/lib/home/SpendingCard.svelte` heat strip buttons.
- Status: fixed in efcba37 — on touch each day has a 44 px tall hit area; first tap shows the day, a second tap on the same day opens it; future days only show the tip. Width stays about 8 px (30 days in 350 px).

### R1-9 Many other phone tap targets are under 44 px
- Severity: medium
- Where: phone, all pages.
- Seen (w x h px): Month 62x30, FY 39x30 (Insights); Bills "Details" 40x18; Accounts "Manage" 47x18; Recent search 260x36 and Filter 98x36; Receipts tabs 32 high; Settings segmented chips 36 high; Accounts "Check the rows in Transactions" 15 high, "Fetch log" 17 high.
- Likely cause: chip/link sizes in the cards; give them `min-height: 44px` or padding on phone.
- Status: fixed in 555dd73 (+ 63a5ab1 for Receipts tabs) — .hit grows to 44 px on coarse pointers; used on Details/Manage, Month/FY, chips, mismatch link, Fetch log; phone search and Filter are 44 px tall.

### R1-10 Category names are cut mid-letter in the "Changed" table (phone)
- Severity: low
- Where: Insights > Categories card > Changed, phone.
- Seen: "Friend Settlemen", "Balance Correctic" cut hard, no ellipsis.
- Screenshot: `<shots>/phone-ins-tab-Changed.png`
- Likely cause: `web/src/lib/home/CategoriesCard.svelte` name cell has `overflow: hidden` without `text-overflow: ellipsis` (or the number columns are too wide at 390 px).
- Status: fixed in 21f8bb0 — the name is in its own ellipsis span.

### R1-11 Sticky status pill covers the top row while scrolled
- Severity: low
- Where: all pages, phone, during "Showing the last 60 days · loading the rest…", "updating…", "Offline…".
- Seen: the pill floats over a day header / row at the top of the viewport, and its appearance pushes content down by about 30 px and back (layout shift, see R1-2).
- Screenshot: `<shots>/cold-home-partial-bottom.png`
- Likely cause: `web/src/routes/+layout.svelte:93-98` (`.activity` is sticky and in the flow). Consider `position: fixed` overlay with no layout space, or reserve the space.
- Status: fixed in b026d1a — the loading/updating/offline pill is fixed, takes no room, and taps go through it. The fetch bar (with buttons) stays in the flow.

### R1-12 "Offline" shown twice; SSE drop alone marks the app offline
- Severity: low
- Where: all pages when offline.
- Seen: header shows "offline" and the pill shows "Offline · showing saved data from …". Also `store.connect()` sets `offline = true` on any EventSource error (`web/src/lib/store.svelte.ts` `es.onerror`), so a phone that only lost the SSE stream (screen off, proxy timeout) shows "Offline" while the API works.
- Screenshot: `<shots>/offline-home.png`
- Status: fixed in f21232d — an SSE error asks /api/session before setting offline; the header word shows only when there is no saved data.

### R1-13 Toasts stack and cover content
- Severity: low
- Where: desktop Home, after pressing `h` twice.
- Seen: "Amounts hidden…" and "Amounts shown." both stay (4.5 s each) and cover the Recent table and Categories card. The second should replace the first.
- Screenshot: `<shots>/desk-month-prev.png`, `<shots>/desk-fy.png`
- Likely cause: `web/src/lib/store.svelte.ts` `toast()` always appends.
- Status: fixed in 2772803 — toast() takes a key; the h toggle replaces its last toast.

### R1-14 KPI sub-line clipped ("excl. ₹X trans…")
- Severity: low
- Where: desktop Home KPI strip, October and FY views.
- Screenshot: `<shots>/desk-month-prev.png`, `<shots>/desk-fy.png`
- Likely cause: `web/src/lib/home/KpiStrip.svelte` fixed cell width with ellipsis. Shorten to "excl. transfers ₹X" or wrap.
- Status: fixed in 1a9fcf1 — the transfers line wraps.

### R1-15 Hover background sticks on touch
- Severity: low
- Where: phone lists (rows, receipts).
- Seen: after a tap, the row under the last touch point keeps the hover fill (seen on a row after tapping "Explain").
- Screenshot: `<shots>/row-phone-explain.png`
- Likely cause: `web/src/lib/sections/TxnRow.svelte:132` `.row:hover` not wrapped in `@media (hover: hover)`.
- Status: fixed in efc3fa7 — row and receipt hover fills only under @media (hover: hover).

### R1-16 Explain copy refers to a pencil key that does not exist on the phone
- Severity: low
- Where: row panel > Explain, phone.
- Seen: "Note: none · ✎ to write one". There is no ✎ control there.
- Screenshot: `<shots>/row-phone-explain.png`
- Status: fixed in 8544ff4 — RowPanel shows "none · add one under Edit" (widget.js is generated, so not edited).

### R1-17 Accounts header buttons wrap to two lines on the phone
- Severity: low
- Where: /accounts, phone.
- Seen: "Set up banks" and "Fetch all" wrap; the row is crowded next to the title.
- Screenshot: `<shots>/sweep-phone-dark-accounts.png`
- Status: fixed in 749978f — header wraps; the buttons go under the title, one line each.

### R1-18 Receipts tab chips wrap ("All 55" alone on a 2nd line) and default tab depends on load order
- Severity: low
- Where: /receipts, phone (wrap); all (default tab).
- Seen: on a fresh load the tab is "All" although "To link" has 2; via in-app navigation it is "To link". `tab` is set once from `store.toLink` before the snapshot is ready.
- Likely cause: `web/src/routes/receipts/+page.svelte:15`.
- Screenshot: `<shots>/sweep-phone-dark-receipts.png`, `<shots>/sweep-desk-dark-receipts.png`
- Status: fixed in 63a5ab1 — the first tab is picked once the snapshot is in; phone tabs stay on one row (sideways scroll).

### R1-19 Amounts in the same list use mixed formats
- Severity: low
- Where: Accounts (phone), Insights accounts table.
- Seen: one card shows "₹X.15 due" with paise, the other cards show rounded "₹X due".
- Screenshot: `<shots>/sweep-phone-dark-accounts.png`
- Status: fixed in a0a0281 — card dues on Accounts in whole rupees (savings balances keep paise, as before).

### R1-20 Key help on desktop lists a phone-only key
- Severity: low
- Where: `?` help, desktop Home.
- Seen: "/ search (phone)" in the desktop help. Ctrl+K help text says "fetch" (fine), but there is no hint for Transactions keys on Home.
- Screenshot: `<shots>/desk-help.png`
- Status: fixed in 88963cd — the phone-only "/" line is gone from desktop help. No Transactions-keys hint added on Home.

### R1-21 Phone pages have no page title (Transactions, Settings)
- Severity: low
- Where: /transactions and /settings, phone.
- Seen: only the "penniwise" header and a back arrow; the page name is missing (Bills, Accounts, Receipts, Insights have an h1).
- Screenshot: `<shots>/row-phone-details.png`, `<shots>/settings-phone-light.png`
- Status: fixed in 5552efc — h1 on phone Transactions and Settings.

### R1-22 Home skeleton does not match the loaded layout (phone)
- Severity: idea
- Seen: skeleton shows two KPI boxes and grey cards; the loaded page shows a hero card, bank chips, Bills, Recent. Content jumps on load.
- Screenshot: `<shots>/cold-home-skeleton.png`, `<shots>/cold-home-partial.png`
- Status: not fixed — the skeleton needs a redesign to match the phone feed; not small.

### R1-23 "Check the rows in Transactions" shows all rows
- Severity: idea
- Where: /accounts, bank card with balance mismatches.
- Seen: the link calls `store.clearFilters()` and opens all 546 rows, not the mismatched rows of that bank. (With R1-1 fixed, it could filter to that account.)
- Likely cause: `web/src/routes/accounts/+page.svelte:124`.
- Status: fixed in 87704da — the link opens /transactions?acct=… for the accounts with balance problems (all of the bank's accounts if none is known). Also: a cold load of ?acct= keeps the accounts.

### R1-24 Bill with no lines shows a "₹X is not on the bill lines" gap
- Severity: idea
- Where: receipt with total only (no items, no subtotal).
- Seen: the slip shows only TOTAL and a gap equal to the whole total with "Make it add up". For an empty bill, "No items yet" reads better than a gap.
- Likely cause: `web/src/lib/receipts/BillSlip.svelte:43-48` / `bill-lines.ts` `gap`.
- Status: fixed in 54529c8 — a bill with a total and nothing else says "No items on this bill yet" (the Make it add up button stays).

### R1-25 Receipt add on phone forces the camera
- Severity: idea
- Where: /receipts "Add receipt", phone.
- Seen: `<input capture="environment" multiple>` opens the camera directly on Android; picking existing photos from the gallery is not offered.
- Likely cause: `web/src/routes/receipts/+page.svelte:59` input attributes. Offer two buttons (Camera / Gallery) or drop `capture`.
- Status: fixed in 63a5ab1 — capture attribute dropped; the phone offers camera or gallery.

### R1-26 "Money in" counts own deposit closure as income
- Severity: idea
- Where: Insights > Top payees > Money in; KPI "Money in".
- Seen: the top "Money in" payee is a term-deposit ("TD TO For …") credit, which is own money moving back. It makes "Money in" and "Net" look better than they are.
- Screenshot: `<shots>/phone-ins-tab-Money-in.png`
- Status: needs owner — should a term-deposit closure credit count as a transfer (own money) and leave Money in? That changes the totals and the txdb transfer rules.

### R1-27 Hide amounts also hides counts
- Severity: idea
- Where: desktop KPI strip with `h` on.
- Seen: "To review 0" is blurred (it is a row count, not money). Percentages stay visible (fine).
- Screenshot: `<shots>/desk-hidden.png`
- Status: fixed in dc62780 — the To review count is not blurred.

---

## Checked and fine
- No horizontal scroll at 390 px on any page; no console errors or page errors on normal use (only `ERR_ABORTED` for `/api/snapshot` when a navigation cancels the read).
- Hide amounts (`h`): no ₹ figure left unblurred on desktop Home.
- Totals: Bills "To pay" and "This cycle" equal the sum of the card rows; "Credit used" % matches used/limit; FY spent equals the sum of the month bars; 52 of 55 bill slips add up (the others are R1-3 and R1-24).
- Ctrl+K palette opens, filters, closes with Esc. `?` help opens and closes.
- Row panel Details / Explain / Edit open and close on phone and desktop; desktop ↑ ↓ moves and opens rows; focus ring is visible (2 px solid outline).
- Cold load: skeleton -> "Showing the last 60 days · loading the rest…" -> full list, rows stay in place at deep scroll when the full snapshot arrives. Cached load shows "Showing saved data from just now · updating…". Offline shows "Offline · showing saved data from just now".
- Accounts Arrange shows up/down controls (not moved).
- Not tested because of R1-1: Export CSV, filter chips on /transactions, back/forward with filters, review run Start/Stop. Re-test these in round 2.

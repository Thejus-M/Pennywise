# penniwise QA — round 3 (last)

- Date: 2026-11-21/22
- Build: release server at http://localhost:8787. Started on 836e318 (round-2 fixes + bill slip, category filter, row circle). During the run the server was restarted on d0ce8de (f588828, 11e7098, bb65be8, d0ce8de). Every finding below was checked again on d0ce8de.
- Tools: Playwright (Chromium, headless). Phone 390x844 and 360x740 (is_mobile, touch, DPR 2), also 375/400/414/420 wide for the Accounts card. Desktop 1440x900 and mid 1000x800. Dark and light.
- Covered: all round-2 fixes and the special re-check list; all 55 receipts on a 360 px phone (width and sums); the bookmyshow row on 360 and 390; category + subcategory filter on wide pane, mid overlay and phone sheet (every category and every subcategory count against the list); URL, reload, navigate away and back, chip x, Clear all; row circle in Recent, Transactions, Top payees, Categories card, filter list (glyphs checked against the font file); flings and slow scrolls on Home, Transactions, Transactions with a filter, Insights (row open, search, tab away and back); page sweep 7 pages x 4 sizes x 2 themes (overflow, clipped text, tap targets, console); Ctrl+K, `?`, `h`, Month/FY, Categories-card drill-downs (month and FY) against Transactions net, Top payees drill, Unlink arming, heat strip, status pill, More sheet focus.
- Not testable: review run with rows (0 rows to review). SBI mismatch link (no bank is in the mismatch state now). Real phone fling raster.
- Screenshots: `/run/media/pc/MY Drive/Projects/penniwise/.impeccable/review/v5/round-3/` (written `<shots>/` below).
- Scripts: `/tmp/claude-1000/-home-pc-Work/a8262041-4ec8-4030-a3e6-3339c31d401f/scratchpad/qa/r3/`.
- No data was changed. Unlink was tapped once only (arms it) and left to time out. Hide amounts was toggled and toggled back.
- Console: no errors and no page errors in normal use. The only errors came at the moment the server restarted (connection refused, chunk load).

Counts (new and reopened): high 1, medium 1, low 6, idea 4.

---

## Round 2 re-check

| id | result | note |
|---|---|---|
| R2-1 | fixed | 1000x800: Filters button with count (3), chips Out / Oct 2026 / Food Out, Clear all. The pane opens over the list (116–416 px, scrolls inside, 766 px tall of 800). Escape and a click outside close it; focus goes back to the Filters button. Small gap: focus does not move into the pane, see R3-8. |
| R2-2 | fixed | Category chip on the phone, now "Category › Sub"; counts in the Filter badge; the phone sheet has the category picker. |
| R2-3 | fixed | Cells 8x44 px hit area, 14 px drawn (`background-clip: content-box`). Dots sit outside the chart. |
| R2-4 | fixed | Accounts card at 360, 375, 390, 400, 414, 420: table inside the card, no page overflow. Side effect on desktop: header "Balanceor due", see R3-4. |
| R2-5 | fixed | Row panel links 44 px on touch. Unlink: one tap shows "Tap again to unlink"; it goes back to "Unlink" after 4 s, after closing the row, after opening another row (phone) and after moving to another row (desktop, click or arrow keys). The armed state never moves to a different row. |
| R2-6 | fixed | Tap day 4, tap a future day, tap day 4: stays on Insights (tip moves). Second tap opens `?from=…-04&to=…-04`. |
| R2-7 | not fixed (reopened); fixed in 6ecbaf6 | The fix changed the Changed tab. The Categories tab table still reads "Category / Spent / Usual / Share" with "+25%" in the Usual column. See R3-3. |
| R2-8 | fixed (notes) | Plain notes ("No line says Total, so the largest amount is used. Check it.", "No date on the bill, so the photo's time is used."). USD shown as ₹ still open (owner). |
| R2-9 | fixed | The outward-remittance receipt uses the bill slip. |
| R2-10 | fixed | Phone: pill at 640–665, tab bar top 675 (360x740). Desktop: top. While the phone filter sheet is open the pill is under the sheet (idea R3-12). |
| R2-11 | cannot check | No bank is in the mismatch state on the current data, so no link is expected. |
| R2-12 | fixed | No `capture` attribute on any file input. |
| R2-13 | fixed | More sheet: `aria-modal`, focus moves to the first link; Escape gives focus back to More. |
| R2-14 | fixed | Home and Accounts show the same ages at the same minute. |
| R2-15 | fixed | Top payee GROW opens `?q=GROW&dir=out&month=2026-11`, 5 rows (card says 5×). |
| R2-16 | fixed | `?acct=zzz` drops to `/transactions`, all rows. |
| R2-17 | fixed | Details / Explain / Edit carry `aria-pressed`. |
| R2-18 | fixed | — |
| R1-2 (html.vt) | fixed | `vt` class is on the root only during the swap (about 320 ms per page change), then removed. Flings: tab bar always at 675–740 (360x740), visible, opacity 1; no gaps or overlaps in the list; header comes back at the top. |

Special re-check list: mid-width overlay ok; page transitions ok; Unlink arming ok; heat strip on touch ok; Accounts card 360–420 ok; receipt viewer notes ok; More sheet focus ok; status pill above the tab bar ok; fling scroll ok (headless).

---

## New features check

### Bill slip (BillSlip.svelte)
- 55 receipts on a 360 px phone: no slip is wider than the screen; no element inside a slip goes past the slip or the screen; page width stays 360.
- bookmyshow row (360 dark, 390 light): the long cinema name and the long ticket item wrap; figures stay in the right column; slip 28–332 px at 360. Fixed. `<shots>/bms-small-dark-0.png`.
- Sums: 51 of 55 slips add up within ₹1 (items or subtotal, discount, fees, round off; "in prices" tax not added). The other 4 are known: 1 USD receipt with a gap and the "Make it add up" button (R2-8), 3 slips with the "These tax lines look wrong as read" note (IGST with CGST/SGST), 1 receipt with no items shows no slip.
- Problems: figures are not blurred by Hide amounts (R3-2); "₹112.50in prices" has no space (R3-4).

### Category + subcategory filter (CategoryFilter.svelte)
- Wide pane, mid overlay and phone sheet: pick a category, its subcategories open with counts, pick one. URL `?cat=Investments&sub=Mutual+Funds`. Phone chip "Investments › Mutual Funds". Reload keeps it; navigate to Bills and Back keeps it; chip x and Clear all clear both parts and the URL. Filter changes use replaceState, so Back after a pick leaves the page (same as other filters).
- Counts: for 19 of 20 categories and every subcategory, the count equals the rows shown (with no other filter). Uncategorized is wrong (R3-1).
- Counts do not follow the date or direction filter (R3-5).
- Touch: rows 44 px on the phone.

### Row circle (CatAvatar.svelte)
- All 98 category and subcategory glyphs are in the bundled mono font (no tofu). Only `⇄` (transfer) is not in the font; it renders from a fallback font (looks fine).
- Light and dark look right at 40 px (phone rows) and 26 px (filter list). At 20–22 px (desktop Recent table) the badge is a 10 px blob, see R3-9.

### Scroll
- 360x740 phone, Home / Transactions / Transactions with `cat=Food Out&sub=Lunch` / Insights: 25 hard flings down, 10 slow swipes up and down, 40 flings up; open a row mid-list and fling away and back; search while scrolled; tab away and Back. No gaps, no overlaps, tab bar always in place, header back at top. Nothing went missing.

---

## New findings

### R3-1 "Uncategorized" filter shows transfers and hides the rows that are really uncategorized
- Severity: high
- Where: /transactions category filter (wide pane, mid overlay, phone sheet); Home / Insights Categories card > Uncategorized drill-down.
- Steps: on desktop Home (Month), click "Uncategorized" in the Categories card. Or pick Uncategorized in the filter list.
- Expected: the rows that make up the card's Uncategorized spend; the list count equals the filter count (24).
- Seen: filter count says 24, the list shows 133 rows (all time). From the card (Nov), the list shows 8 rows, all of them transfers, with net +₹0, while the card says the category has a real spend. FY: card and net differ by 60%. Picking the subcategory "Miscellaneous" (count 2) still shows 133 rows.
- Screenshot: `<shots>/uncat-drill-desk.png`
- Likely cause: `web/src/lib/store.svelte.ts:185-189` filters `c === 'Uncategorized' ? !t.category : …`. That (a) keeps transfer rows, which have no category, and (b) drops rows whose category is literally "Uncategorized" (they exist, with subcategory "Miscellaneous"), and (c) ignores the subcategory. The counts in `web/src/lib/sections/CategoryFilter.svelte:14-24` skip transfers and fold both kinds together, so they disagree with the list. Use one rule in both places: `(t.category || 'Uncategorized') === c`, skip transfers, and apply `sub`.
- Status: fixed in f3c9a7d — one rule in `web/src/lib/categories.ts` for the list and the counts: transfers are in no category; no category and the word "Uncategorized" are both Uncategorized; the subcategory pick applies to it too. Vitest: `web/src/lib/categories.test.ts`. Browser check: see the fixer note at the end.

### R3-2 Hide amounts does not blur the bill slip
- Severity: medium (regression from the slip redesign 5ecab9a)
- Where: row panel Bill slip (Transactions, Home Recent), /receipts viewer; desktop and phone.
- Steps: press `h` (or Hide amounts in More). Open a row with a bill, or a receipt.
- Expected: every money figure blurred.
- Seen: all item amounts, Subtotal, tax, Total and the gap text ("₹X is not on the bill lines") stay readable. The rest of the page is blurred.
- Screenshot: `<shots>/hide-leak-desk-transactions.png`, `<shots>/hide-leak-desk-receipts.png`
- Likely cause: `web/src/lib/receipts/BillSlip.svelte:31,45,51` figures use `class="a"`, which the hide rule does not list (`web/src/lib/tokens.css:555` matches `.num, .amt, .bal, .money, …`). Add `num` (or `money`) to the `.a` spans, the qty x rate `<small>`, the "You saved" figure and the gap text.
- Status: fixed in 76c7357 — the hide rule in `web/src/lib/tokens.css` also takes `.slip .a`, `.slip .qty` and the gap text (hover shows them on desktop, as for other figures).

### R3-3 Categories table "Usual" column still holds the change in percent (R2-7 reopened)
- Severity: low
- Where: desktop Home and Insights > Categories tab.
- Seen: header "Category | Spent | Usual | Share"; the Usual cells show "+25%", "+333%", "new".
- Screenshot: `<shots>/sweep-desk-light-home.png`
- Likely cause: 6350947 changed the Changed-tab table (`web/src/lib/home/CategoriesCard.svelte:38`). The Categories-tab table is `CategoriesCard.svelte:58`. Change that `<th>` to "vs usual".
- Status: fixed in 6ecbaf6 — the Categories-tab header reads "vs usual". R2-7 is closed with it.

### R3-4 Missing spaces: "₹112.50in prices" and "Balanceor due"
- Severity: low
- Where: bill slip tax lines with tax inside the prices (3 receipts); desktop Accounts card header (Home and Insights).
- Seen: text content is exactly `"₹112.50in prices"` and `"Balanceor due"`.
- Screenshot: `<shots>/slip-small-39.png`, `<shots>/sweep-desk-light-home.png`
- Likely cause: Svelte 5 drops the leading space inside an element. `web/src/lib/receipts/BillSlip.svelte:45` `<small> {l.note}</small>` and `web/src/lib/home/AccountsCard.svelte:49` `<span class="roomy"> or due</span>`. Put the space outside the element (`{' '}<small>…`) or use a margin.
- Status: fixed in 351799c — the space is in an expression (`{' or due'}`, `{' ' + l.note}`). Same fix for " · balance after" (TransferRow) and " · worked out" (RowPanel).

### R3-5 Category counts ignore the date and direction filters
- Severity: low
- Where: category filter list, all layouts.
- Steps: open Food Out from the Nov Categories card.
- Expected: Food Out shows the count of rows the list will show (37).
- Seen: Food Out 78, Uncategorized 24, Investments 104 (all-time counts) while the list shows 37 / 8 / 11 for Nov. Subcategory counts are all-time too, so a pick can lead to "0 of 546".
- Likely cause: `web/src/lib/sections/CategoryFilter.svelte:11-27` counts `store.transactions` (comment says on purpose, so empty choices never show). Count over the rows after the other filter parts, and keep zero rows dimmed, or label the counts "all time".
- Status: fixed in 5013673 — counts come from the rows after every other filter part (`store.beforeCategory`), so a count equals the rows the pick shows. The current pick stays listed with 0 when nothing matches.

### R3-6 Categories card "Spent" differs from the Transactions net for categories with money in
- Severity: low (needs owner)
- Where: Home FY > Categories > Friend Settlement (and Uncategorized, R3-1).
- Seen: card spend and the drill-down net differ by about 50% for Friend Settlement in FY (other categories equal within ₹1). The card counts only money out; the Transactions header nets money in (friends paying back).
- Likely cause: `web/src/lib/insights.ts` `categorySpend` vs the net in `web/src/routes/transactions/+page.svelte:78`. Owner: should settlements in reduce the category spend, or should the drill-down show `dir=out`?
- Status: needs owner — not changed. Should money in (friends paying back) reduce the category spend on the card, or should the drill-down open with `dir=out`?

### R3-7 Receipts "Paid by" box splits the minus sign from the amount at 360 px
- Severity: low
- Where: /receipts viewer, 360 px phone.
- Seen: "-" at the end of line 1, "₹456" on line 2.
- Screenshot: `<shots>/slip-small-39.png`
- Likely cause: the amount in the Paid-by box in `web/src/lib/receipts/ReceiptView.svelte` can wrap; add `white-space: nowrap` to the amount.
- Status: fixed in 34232f0 — the amount in the Paid-by box is `nowrap` and does not shrink.

### R3-8 Mid-width filters pane: focus stays behind the pane
- Severity: low
- Where: /transactions at 900–1240 px.
- Steps: click Filters, press Tab.
- Expected: focus moves into the pane (or the pane is the next Tab stop).
- Seen: focus stays on the Filters button; Tab goes to the chips row under the open pane.
- Likely cause: `web/src/routes/transactions/+page.svelte:121-124` toggles `paneOpen` without moving focus. Focus the first control in `.filters.open` when it opens.
- Status: fixed in 63fdbd4 — opening the pane moves focus to its first control; closing gives it back to the Filters button.

### R3-9 Row circle badge is an unreadable dot at 20–22 px
- Severity: idea
- Where: desktop Home Recent table, Categories card, filter list subrows.
- Seen: the badge is about 10 px with a 5 px glyph, and covers almost half of the circle; the subcategory glyph is pushed to the top left.
- Screenshot: `<shots>/sweep-desk-light-home.png` (Recent column)
- Likely cause: `web/src/lib/ui/CatAvatar.svelte:31` shows the badge from `size >= 22`. Show it only from about 32 px, or draw a plain colour dot below that.
- Status: fixed in 2d8c1c9 — the badge shows from 32 px only (phone rows 40 px keep it; 20–26 px circles show the subcategory glyph alone).

### R3-10 Small tap targets left on the phone
- Severity: idea
- Where: header word mark link (118x26), Settings version button "penniwise 0.1.0 · schema …" (184x20).
- Likely cause: add `.hit` to both.
- Status: fixed in 2d8c1c9 — the header word mark and the Settings version button carry `.hit`.

### R3-11 Mono font is a fixed subset
- Severity: idea
- Where: `/fonts/jbm-nf-Regular.woff2` (541 glyphs).
- Seen: every current category glyph is in it, but `⇄` is not (fallback font), and a new icon picked in Cashew outside the subset would show as a box.
- Likely cause: subset made from today's list. Add `⇄` and re-subset when categories change (or build the subset from the category list).
- Status: not fixed — `⇄` (U+21C4) is not in JetBrains Mono Nerd Font itself (checked the system TTF with fontconfig), so a new subset cannot add it; the fallback font stays. Building the subset from the category list needs a font tool in the build (needs owner: worth it?).

### R3-12 Status pill hides under the phone filter sheet
- Severity: idea
- Where: phone, filter sheet open while "Showing saved data … updating…" shows.
- Seen: the pill is behind the sheet, so the user cannot see that the list is still updating.
- Screenshot: `<shots>/pill-small-sheet.png`
- Likely cause: z-index of `.line` in `web/src/lib/shell/Activity.svelte` vs the sheet.
- Status: not fixed — the sheet is inside the page stacking context (view-transition-name) and covers the bottom of the screen; lifting the pill over the sheet puts it over the sheet content. Left as an idea (needs owner: move the pill into the sheet, or leave it?).

---

## Checked and fine
- No horizontal scroll on any page at 360, 390, 1000, 1440 in both themes; no clipped text.
- Time to first content 0.06–0.7 s on every page.
- Categories card drill-downs (month and FY) equal the Transactions net within ₹1 for every category except Uncategorized (R3-1) and Friend Settlement (R3-6).
- Top payees drill keeps month and direction.
- Desktop Unlink arming never carries to another row.

# Built: phone dashboards and the P1 features

Written 2026-11-21. The plan is `research/FEATURE-PLAN.md` (§5.1, P1). Each item below is built, tested and committed in this repo. txdb changes live in the widget repo (`~/Work/omarchy-transactions`) and are not committed there; see "txdb changes" at the end.

The widget and pennywise read and write the same database (`<txdb_home>/data/transactions.db`). New tables are additive (schema v27), so the widget keeps working and ignores the new snapshot fields.

## Phone: every dashboard

| What | Where | How to use |
|------|-------|-----------|
| Bottom tab bar: Home, Insights, Transactions, Bills, More | `web/src/lib/shell/TabBar.svelte`, `routes/+layout.svelte` | Phones only (under 900 px). More holds Accounts, Receipts, Settings, Hide amounts, Theme and Fetch all. |
| Insights page with the KPI figures, spending chart, categories, top payees and accounts | `web/src/routes/insights/+page.svelte`; phone styles in `lib/home/*.svelte` | Insights tab. Home stays the same feed (month total, bank chips, bills, recent). On a big screen `/insights` goes to Home, which already shows all of it. |

## P1 features

| # | Feature | Where | How to use |
|---|---------|-------|-----------|
| AN1 | Red freshness dot when running balances do not add up; stale age setting | `lib/insights.ts` (`freshness`), `lib/store.svelte.ts` (`freshOf`), `lib/home/AccountsCard.svelte`, `routes/accounts`; txdb snapshot `balanceChecks` | Automatic. Settings > Appearance > "Bank is stale after". |
| TR2 | Review run | `lib/store.svelte.ts` (`startReview`, `reviewNext`), `lib/sections/ReviewBar.svelte`, `RowPanel.svelte` | R on Home, the To review tile, Start review (Recent card or phone Recent), or the command palette. Pick a category or Mark reviewed to move on; Skip; Stop or Esc. |
| CF2 | Usual pace line | `lib/insights.ts` (`usualMonthSpend`, `idealPace`), `lib/home/SpendingCard.svelte` | Dotted line on the spending chart: the median of the 3 months before, spread over the days. |
| AN2 | Reconcile and lock | `lib/ui/AccountLock.svelte`, `routes/accounts`, `TxnRow.svelte`; txdb `account-lock`, `ingest.py` | Accounts > lock beside a savings account. Locks up to the last day the balances check out. Locked rows show a lock. Click again to unlock (asks first). |
| IN1 | Financial-year view | `lib/insights.ts` (`fyOf`, `periodSummary`, …), `KpiStrip.svelte`, `SpendingCard.svelte`, `FiltersPane.svelte` | Month / FY switch on the KPI strip ("FY 26-27"). FY shows one bar per month. Filters > This FY. |
| PS1 | Hide amounts | `lib/prefs.ts`, `lib/tokens.css`, `Rail.svelte`, `TabBar.svelte`, `CommandPalette.svelte`, `lib/ui/Money.svelte` | H, the eye on the rail, or More > Hide amounts. Saved per device. |
| TR14 | What Spent leaves out | `lib/insights.ts` (`transfersOut`), `KpiStrip.svelte` | "excl. ₹X transfers" under Spent; click to list those rows. |
| TR9 | Duplicate flags | txdb `queries.find_dupes`, `dupe-ok`, `dupe-remove`; `TxnRow.svelte`, `RowPanel.svelte`, `KpiStrip.svelte` | A "dup?" tag on the row. Open it: Remove this copy, or Not a duplicate (remembered). Same account, amount and bank text, at most 2 days apart, and the same balance when both rows have one. Live data has none today. |
| RA1 | Spending against usual, ranked | `lib/insights.ts` (`categoryChanges`), `CategoriesCard.svelte` | Categories card > Changed tab. |
| DI1 | Export the filtered list as CSV | `lib/csv.ts`, `store.exportCsv`, `routes/transactions` | Transactions > Export CSV (phone: under the filters). File name carries the FY. |
| CF4 | Money-in marks and week totals | `lib/insights.ts` (`dailyIncome`, `weekSpend`), `SpendingCard.svelte` | Green dot above a day with money in; the day tooltip shows the week total. |
| BC2 | Part-paid and overdue bills | `lib/bills.ts` (`billView`), `BillsCard.svelte`, `PhoneBills.svelte`, `routes/bills` | Automatic: "₹X of ₹Y paid · ₹Z left", pill PART PAID, OVERDUE after the due day. |
| BC8 | Calendar feed of due dates | `server/src/calendar.rs`, `/api/calendar.ics`, `/api/calendar`, `routes/settings` | Settings > Calendar feed > On, then Copy link or Open in calendar. Amounts are off unless you turn them on. New link cuts off old subscriptions. Left off. |
| TR15 | Transfers with a bank charge | txdb `transfers.fee_allowed`, snapshot `transferFee`; `lib/insights.ts`, `TransferRow.svelte` | Automatic. A transfer card shows "+₹X fee"; only the fee counts as spending (Bank & Card Fees). Needs a shared UPI reference and ₹1,000 or more. |
| TR16 | Merge two payees | txdb `merchant-merge`, table `merchant_alias`; `RowPanel.svelte` | Edit a row's name to a name another payee already has: "Merge payees". Undo merge on the row. |
| TR10 | Remembered names | `RowPanel.svelte` | The name field suggests names you used before. |
| TR11 | Filters in the URL | `lib/urlFilter.ts`, `routes/transactions` | Automatic. Copy the Transactions URL to share or bookmark a filter. |
| RA3 | Top sources of money in | `lib/insights.ts` (`topSources`), `TopPayees.svelte` | Top payees card > Money in tab. |
| AN5 | Running balance line per account | `lib/insights.ts` (`balanceSeries`), `lib/ui/Sparkline.svelte`, `routes/accounts` | Accounts page, "90 days" column. Dashed when some balances were worked out. |
| AN7 | Your own bank order | `server/src/main.rs` (`/api/bank-order`), `config.rs` (`bank_order`), `store.moveBank`, `routes/accounts` | Accounts > Arrange, then the up and down arrows. Saved on the server for every device. The order is per bank, not per account. |
| AN8 | Last three rows under each account | `lib/home/AccountsCard.svelte` | Click an account on the Home Accounts card. |
| RC2 | Drop a bill photo on a row | `RowPanel.svelte`, `store.uploadReceipt(file, txnId)`, `store.applyPendingLinks` | Drag a photo onto an open payment, or Bill > Add photo on the phone. It links once the reader has read it. |
| PS3 | Login limit per address | `server/src/auth.rs` (`Throttles`), `/api/login` | Automatic: 5 tries per address, then a wait that doubles from 1 minute; 20 wrong tries in total also locks. Each case is in the server log. |
| PS4 | What leaves this PC | `routes/settings` (About) | Settings > About > What leaves this PC. |
| UX2 | Keyboard help | `lib/shell/KeyHelp.svelte` | Press ? on a big screen. |

## Not done the way the plan said

- CF2: the plan leaves expected recurring rows out of the pace. Recurring rows come only from Cashew today (developer mode), so the pace uses the plain usual month. BC4 (recurring from bank rows) fixes this.
- BC2: overdue reads in red (the widget's colour), not grey.
- AN7: order is per bank. Accounts inside a bank keep their order.
- TR9: no count on the card bill; the count shows on the To review tile.

## For people without Cashew

Nothing above needs Cashew. Cashew sync and its links stay behind developer mode (7 taps on the version in About). One thing still ties to the Cashew code: the taught categories are kept in txdb's Cashew state file (`~/.local/state/omarchy/transactions-cashew.json`). That works without the Cashew app, but the file should move into pennywise (ROADMAP §5).

## txdb changes (widget repo, not committed)

- `txdb/db.py`: migration v27 adds `account_locks`, `dupe_ok`, `merchant_alias`. txdb backs up the database before it migrates.
- `txdb/queries.py`: `find_dupes`, `penniwise_extras` (snapshot keys `balanceChecks`, `locks`, `dupes`, `merchantAlias`; row fields `locked`, `dupeOf`, `groupKeyOrig`, `transferFee`).
- `txdb/ingest.py`: `locked_through`; `upsert_rows` and `replace_window` leave locked rows alone.
- `txdb/transfers.py`: `fee_allowed`; pairs carry `feePaise`.
- `txdb/cli.py`: `account-lock`, `dupe-ok`, `dupe-remove`, `merchant-merge`.
- `tests/test_penniwise_extras.py`: 11 tests. The full suite passes.

## Checks run

- `bun run check`: 0 errors. `bun run test`: 42 tests pass.
- `cargo test --release`: 12 tests pass (calendar feed, login limits, dev fields).
- txdb: `python3 -m unittest discover -s tests` passes.
- Screenshots: `.impeccable/review/v4/` (phone and desktop, dark and light). They hold real data: do not share them as they are.

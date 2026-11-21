# Feature plan: what other budget apps do, and where it goes in pennywise

Written 2026-11-20. Source: `research/BUDGET-APPS-RESEARCH.md`, the research file. Nothing in this file is built yet. The user picks items later.

## Contents

1. [How to read](#1-how-to-read)
2. [Already in pennywise](#2-already-in-penniwise)
3. [Feature tables by theme](#3-feature-tables-by-theme)
4. [Dashboard catalogue](#4-dashboard-catalogue)
5. [Roadmap](#5-roadmap)
6. [Not doing, and why](#6-not-doing-and-why)
7. [Coverage check](#7-coverage-check)

---

## 1. How to read

### Verdicts

| Verdict | Meaning |
|---------|---------|
| Have | pennywise has it already. Section 2 names the file. |
| Adopt | Build it as the source app does it, in the pennywise look. |
| Adapt | Build it, but change it for pennywise: local data, card-heavy users, Indian banks. |
| Later | Worth doing, but not before the items it needs, or not before PORTFOLIO. |
| Skip | Do not build. The row gives the reason, and section 6 repeats it. |

### Effort

- **S**: 1 to 2 days.
- **M**: about a week.
- **L**: more than a week.

### Phase

- **P1**: next. Only S items with the verdict Adopt.
- **P2**: M items, and S items with the verdict Adapt. An item also moves to P2 when it needs a P2 item first. The row says so.
- **P3**: L items and every Later item.

### Names used in this file

- **Item.** One unique feature in the research file, written as the app name and a number, for example "Actual 5". Section 7 lists every item with its number.
- **Row.** One line in a feature table, for example TR9. One row can hold the same feature from several apps.
- **Paths.** A path without a prefix is under `web/src/`, for example `lib/home/KpiStrip.svelte`. A path that starts with `server/` is in the Rust server. A path that starts with `txdb/` is in the Python `txdb` package, today at `/home/pc/Work/omarchy-transactions/txdb`. ROADMAP §5 moves it to `penniwise/py/txdb`.
- **Snapshot.** The one JSON read model from `txdb snapshot`, served by `server/src/txdb.rs`.
- **Fn.n.** A section of `FEATURES.md`, as in ROADMAP.md.
- **Dashboard note.** A feature that the research file gives under "Dashboard" or "Small UX details", not under "Unique features". These rows say "dashboard" after the app name. They do not count in section 7.

---

## 2. Already in pennywise

| Feature | From apps | Where in pennywise |
|---------|-----------|--------------------|
| Reviewed mark, a To review count and a review queue | Monarch 2; Copilot dashboard | `lib/home/RecentCard.svelte` To review tab, `lib/home/KpiStrip.svelte` To review tile, `lib/shell/Rail.svelte` badge, `store.setReviewed` and the txdb `set-tracked` commands |
| One list of every bank and card, newest first, with search and filters by direction, date, account and amount | hledger 2; Fold 5; Jupiter 1 | `routes/transactions`, `lib/sections/TxnList.svelte`, `lib/sections/FiltersPane.svelte`, `lib/sections/FilterBar.svelte` |
| Command palette on Ctrl+K | Fold 5 | `lib/shell/CommandPalette.svelte` |
| A category taught for a payee from the user's own edit | HomeBank 1; Tiller 2; Actual 1 | `lib/sections/RowPanel.svelte` "all rows of this payee" toggle, `store.setCategory`, txdb `txn-category`, the order in F10.5 |
| The raw bank text kept and shown | Actual 3 | `lib/sections/RowPanel.svelte` Explain card "Statement" line, txdb raw statement tables in `txdb/ingest.py` |
| Two-level categories with a colour and a glyph | MMEX 3; ezBookkeeping 4 | `txdb/cashew_categories.json`, `lib/sections/CategoryPicker.svelte`, `lib/ui/CatAvatar.svelte` |
| Self-transfers left out of spending | Jupiter 2 | `txdb/transfers.py`, `lib/insights.ts`, `lib/sections/TransferRow.svelte` |
| Refunds linked to the purchase and netted from spend | Copilot 1 | `txdb/refunds.py`, `lib/insights.ts`, refund mark in `lib/sections/TxnRow.svelte` |
| Card statement day, due day, credit used, shared limit pools, Mark as paid | Paisa 3; Realbyte 1; INDmoney 4 | `routes/bills`, `lib/home/BillsCard.svelte`, `bill_dates` and `set_card_cycle` in `txdb/ingest.py`, txdb `bill-paid` |
| Day heat strip with a dot on card due days | Actual 6; Lunch Money 8; Realbyte 2 | `lib/home/SpendingCard.svelte`, `heatDays` in `lib/insights.ts` |
| Month to date against the same day last month | Copilot dashboard | `lib/home/KpiStrip.svelte` Spent sub-line, `spentToDay` in `lib/insights.ts` |
| Running spend line with last month as a dashed line | Copilot dashboard | `lib/home/SpendingCard.svelte` |
| Each category against its usual month | Sure 1 | `lib/home/CategoriesCard.svelte`, `categoryUsual` in `lib/insights.ts` |
| Top payees of the month | Tiller 3 | `lib/home/TopPayees.svelte`, `topPayees` in `lib/insights.ts` |
| Balance of each account, and cash in banks in total | Rocket Money dashboard; Spendee dashboard; Fold dashboard | `lib/home/AccountsCard.svelte`, `lib/home/KpiStrip.svelte` "Cash in banks" |
| Bank, then its accounts and cards, with balances | hledger 3; ezBookkeeping 4 | `routes/accounts`, `lib/home/AccountsCard.svelte` |
| A dot for fresh, stale, failed or never fetched | Fava 2 | `lib/home/AccountsCard.svelte`, `freshness` in `lib/insights.ts` |
| Running balances checked against the bank, with mismatches shown | Actual 5; GnuCash 3 | `reconcile` in `txdb/queries.py`, the mismatch link in `routes/accounts` |
| A re-fetch does not add copies of rows | GnuCash 4 | `_upsert` in `txdb/ingest.py`, `ON CONFLICT(id)` |
| Receipt photo read for amount, date and category, and linked to a row | Spendee 3; Realbyte 3; ezBookkeeping 3; ezBookkeeping 4 | `routes/receipts`, `lib/receipts/ReceiptView.svelte`, `lib/receipts/LinkPicker.svelte`, `/api/receipts/upload` and `/api/receipts/scan` in `server/src/main.rs` |
| Local backups after each fetch | Cashew 6 | `backup` in `txdb/cli.py`, 14 kept |
| Offline read, installed PWA, dark and light themes | YNAB 6; Emma 5; ezBookkeeping 1 | `service-worker.ts`, `web/static/manifest.webmanifest`, `lib/prefs.ts` |
| A local server, with nothing sent out | hledger 1 | `server/src/config.rs` listens on the LAN, default `0.0.0.0:8787` |
| A fixed order on the phone, one job per section | YNAB dashboard; Copilot dashboard | `routes/+page.svelte` phone feed: Header, Top, PhoneBills, Recent |
| Indian digit grouping, amount input in k, l and cr | research common needs | `M.formatGrouped` in `lib/model/widget.js`, amount fields in `lib/sections/FiltersPane.svelte` |
| UPI reference read from the narration | research India notes | `upi_ref` in `txdb/transfers.py`, Reference line in the Explain card |

Some of these rows are only part of what the source app does. The feature tables in section 3 hold the rest as Adopt or Adapt rows, for example AN1 for the freshness dot and RA1 for spending against usual.

---

## 3. Feature tables by theme

### 3.1 Transactions and review

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| TR1 | Reviewed mark, review count and To review queue | Monarch 2; Copilot dashboard | Have | `lib/home/RecentCard.svelte`, `lib/home/KpiStrip.svelte`, `lib/shell/Rail.svelte` | Present. See section 2. | | |
| TR2 | Review run: one key starts a pass through the rows to review | Copilot dashboard | Adopt | `routes/transactions`, `lib/sections/RowPanel.svelte`, `lib/shell/CommandPalette.svelte` | `r` on Home opens Transactions with the review filter and the first row open. After a category save, the next row to review opens. No server change. | S | P1 |
| TR3 | Fixes list: proposed fixes that you accept or dismiss | Copilot 1 | Adapt | new `txdb fixes` command in `txdb/queries.py`, snapshot field `fixes[]`, a Fixes tab in `lib/home/RecentCard.svelte` | txdb lists rule-based fixes: no category, a credit that looks like a refund with no link, a possible duplicate, a transfer with no pair. Each fix has Accept and Dismiss. A dismiss is stored, so the fix does not come back. No assistant. | M | P2 |
| TR4 | Ask about an item, for example "why did my bill go up" | Copilot 4 | Adapt | Explain card in `lib/sections/RowPanel.svelte`, `lib/insights.ts` | The Explain card shows the last six rows of the same payee, each with its change from the one before. The answer comes from the data, not from a cloud model. | S | P2 |
| TR5 | Split one row into category lines | EveryDollar 3; Lunch Money 5; GnuCash 1; MMEX 4 | Adopt | new `txn_split` table and `txn-split` command in txdb, `lib/sections/RowPanel.svelte`, `categorySpend` in `lib/insights.ts` | Store lines of paise and category for one row. The lines must add up to the row. Category totals read the lines when they exist, and receipt bill lines can fill them. | M | P2 |
| TR6 | Group rows: show several rows as one | Lunch Money 5 | Adopt | new `txn_group` table and `txn-group` command in txdb, `lib/sections/TxnList.svelte`, `lib/sections/TxnRow.svelte` | A group has a name and member ids. The list shows one row with the net amount, and the row opens to show the members. Refund links stay as they are. | M | P2 |
| TR7 | Tags: several on each row, with colours, and a tag filter | Toshl 1; Lunch Money 6; MMEX 4; Fold 5 | Adopt | new `txn_tag` table and `txn-tag` command in txdb, `lib/sections/FiltersPane.svelte`, `lib/sections/TxnRow.svelte`, `lib/sections/RowPanel.svelte` | Tags are free text with a colour from the category palette. Rows show small tag chips. The filters pane gets a Tags group under More filters. | M | P2 |
| TR8 | Row kinds for money lent and money borrowed | Cashew 2 | Adapt | new `kind` column in the txdb transactions table, `lib/sections/RowPanel.svelte`, a new "Owed" section in `routes/accounts` | Mark a row as lent or borrowed, with a person's name. The Owed section sums open items. A later credit from the same person can close one. Cashew's upcoming, subscription and repeating kinds go to BC4. | M | P2 |
| TR9 | Duplicate flags after a fetch | GnuCash 4; HomeBank 4; CRED 2 | Adopt | `txdb/ingest.py` after `upsert_rows`, snapshot field `dupes[]`, `lib/sections/TxnRow.svelte`, `lib/home/BillsCard.svelte` | Rows already upsert by id. Add a check for the same account, amount and payee within two days under different ids. Show a "dup?" mark on the row and a count on the card bill. The user confirms or clears each one. | S | P1 |
| TR10 | Remembered names as you type | Cashew 3 | Adopt | name field in `lib/sections/RowPanel.svelte` | The name field suggests names from the snapshot's `merchantNames`. A pick also offers the category taught for that name. | S | P1 |
| TR11 | Filters in the URL | Fava 4 | Adopt | `routes/transactions`, `setFilterPart` in `lib/store.svelte.ts` | Write the filter state into the query string, and read it on load. Links from Home cards and the browser back button then keep the filter. | S | P1 |
| TR12 | Form to add a row by hand, with autocomplete | hledger 5; Fava 4; Goodbudget 3; EveryDollar 4 | Adapt | new `txn-add` command in txdb with source `manual`, `lib/shell/CommandPalette.svelte`, `lib/sections/RowPanel.svelte` | Bank rows stay the core. A small form adds a cash row with date, amount, name and category, and the name field uses TR10. Manual rows carry a mark and never take part in the balance check. | M | P2 |
| TR13 | Links that open the add form with fields filled | Cashew 5 | Later | `routes/transactions` | A link such as `/transactions?add=1&amount=120` opens the TR12 form. Waits for TR12. | S | P3 |
| TR14 | Show what was left out of spending | Jupiter 2 | Adopt | Spent tile in `lib/home/KpiStrip.svelte`, `lib/insights.ts` | Transfers are left out already. Add the sub-line "excl. transfers ₹X" under Spent, with a link to the transfer rows. | S | P1 |
| TR15 | Transfers that carry a bank charge | Sure 6 | Adopt | `txdb/transfers.py`, `lib/sections/TransferRow.svelte` | Let a pair match when the amount out is the amount in plus a small fee. Store the fee as spend in a bank-charges category, and show it on the transfer card. | S | P1 |
| TR16 | Merge two payees into one | Sure 6 | Adopt | new `merchant-merge` command in txdb, `lib/sections/RowPanel.svelte` | Map one group key to another, so names, taught categories and Top payees treat them as one payee. Offer the merge when a rename matches a name that exists. | S | P1 |
| TR17 | One list of all accounts, newest first, with search and filters | hledger 2; Fold 5; Jupiter 1 | Have | `routes/transactions`, `lib/sections/TxnList.svelte`, `lib/sections/FiltersPane.svelte` | Present. See section 2. | | |
| TR18 | Cheque numbers from two cheque books | HomeBank 6 | Skip | | pennywise reads bank rows and does not write cheques. | | |

### 3.2 Rules and categories

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| RU1 | A category taught for a payee from your own edit | HomeBank 1; Tiller 2; Actual 1 | Have | txdb `txn-category`, `lib/sections/RowPanel.svelte` | Present. See section 2. | | |
| RU2 | Rules editor with conditions, actions, order and stages | Actual 2; Actual 3; Firefly 1; Lunch Money 1; Sure 2; Copilot 3 | Adopt | new Rules section in `routes/settings`, the txdb user rules file from ROADMAP §5, new `rule-save`, `rule-move` and `rule-test` commands | Conditions: is, contains, regex and one of, on the raw bank text, the amount in or out, and the account. Actions: set category, rename, add tag, add note. Rules run in order in `pre`, `default` and `post` stages, with "stop processing" and an all or any switch. A rule can have a date window, which covers Copilot's standing instructions. No expression engine. | M | P2 |
| RU3 | Offer a rule after an edit | Actual 1 | Adopt | `lib/sections/RowPanel.svelte` | After a rename or a category change, offer "do this for all rows like `SWIGGY*`" with a count of the rows it hits. The rule goes into the `default` stage. Waits for RU2. | S | P2 |
| RU4 | Local category guesser with no AI service | Sure 2 | Adopt | new `txdb/guess.py` and `txdb guess` command, `lib/sections/RowPanel.svelte`, a "Guess categories" action in selection mode | A naive Bayes model on payee tokens and amount bands, trained on reviewed rows. It shows a suggestion chip and never sets the category by itself. It runs as one step in the RU2 order. Ollama stays Optional for rows the model cannot guess. | M | P2 |
| RU5 | Two-level categories | MMEX 3; ezBookkeeping 4 | Have | `txdb/cashew_categories.json`, `lib/sections/CategoryPicker.svelte` | Present with category and subcategory. Deeper nesting is not needed. | | |
| RU6 | Category colour and glyph set by the user | Copilot 6 | Adapt | new Categories section in `routes/settings`, txdb `categories.json` from ROADMAP §5 | Edit the colour and the Nerd Font glyph of each category. The colour shows only in the category circle and its bar, as the Calm Ledger rule says. Waits for the categories file to move into penniwise. | S | P2 |

### 3.3 Bills, cards and subscriptions

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| BC1 | Card statement day, due day, credit used, limit pools, Mark as paid | Paisa 3; Realbyte 1; INDmoney 4 | Have | `routes/bills`, `lib/home/BillsCard.svelte`, `txdb/ingest.py` | Present. See section 2. | | |
| BC2 | Part-paid and overdue state on a bill | Realbyte 1 | Adopt | `lib/home/BillsCard.svelte`, `routes/bills`, `lib/bills.ts` | The card overview has `paidSinceBill`, and `lib/model/widget.js` uses it for the awaiting state. Show "₹X of ₹Y paid", and an overdue state in grey after the due date. | S | P1 |
| BC3 | Flags for hidden charges on a card statement | CRED 2 | Adopt | new card-charge check in `txdb/queries.py`, a flags column in `lib/home/BillsCard.svelte`, `routes/bills` | Match statement rows for late fee, finance charge, GST on fees and forex mark-up. Show a flag with the amount on the bill row, and list the rows on the Bills page. | M | P2 |
| BC4 | Recurring payments for every user, found from bank rows | Copilot 6; Monarch 3; Rocket Money 1; Emma 1; Wallos 1; Simplifi 4; Cashew 2; Firefly 2 | Adapt | new `txdb/recurring.py`, snapshot `recurring[]` for normal users, a Recurring section in `routes/bills`, a new Home `upcoming` slot | Today the Recurring drawer reads Cashew and is developer only. Find series from bank rows: the same payee, a near amount and a regular gap. Show the next date, paid this month and still to pay, apart from daily spending. A series made by hand writes a match rule, as Firefly does. Cancelling a service for the user is skipped, see BC10. | M | P2 |
| BC5 | Expected range, approximate amounts, skip intervals and "missed" | Firefly 2; Actual 4; Paisa 4; Sure 3 | Adopt | `txdb/recurring.py`, `routes/bills` | Store a min and a max for each series and show `~₹1,450`. Support every N months. Mark a series missed when no row comes in its window after a fresh fetch. Waits for BC4. | S | P2 |
| BC6 | Yearly cost of each subscription | Wallos 4 | Adapt | Recurring section in `routes/bills` | Work out "₹X a year" from each series when the page draws. No weekly job is needed. Waits for BC4. | S | P2 |
| BC7 | Bills calendar for the month | Monarch 3; Paisa 4; Sure 3; Fold 3 | Adapt | `routes/bills`, heat strip in `lib/home/SpendingCard.svelte` | The heat strip marks card due days already. Add marks for expected recurring rows and for salary. Add a month grid on the Bills page with the bills of each day. | M | P2 |
| BC8 | Calendar feed of due dates | Sure 3 | Adopt | new `/api/calendar.ics` route in `server/src/main.rs` | Serve card due dates as iCalendar, and recurring dates after BC4. A secret token in the URL guards the feed. The feed holds no amounts unless the user turns them on. | S | P1 |
| BC9 | How you use each card | CRED 3 | Adapt | card detail in `routes/bills`, `lib/insights.ts` | For each card, show spend by category this cycle, top payees and its share of all card spend. It uses `categorySpend` for one account. | S | P2 |
| BC10 | Cancel subscriptions and negotiate bills for the user | Rocket Money 1; Rocket Money 2 | Skip | | Needs a company and a service. | | |

### 3.4 Budgets and goals

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| BG1 | Watchlists: a limit on a category, payee or tag | Simplifi 3 | Adopt | new `watch` table and `watch-set` command in txdb, a new Home card in the `side` slot, `lib/home/CategoriesCard.svelte` | A monthly limit on any category, payee or tag, with a bar and the amount left. It is lighter than a budget, and other categories need no setup. | M | P2 |
| BG2 | Free to spend: one number that shows its parts | PocketGuard 1; PocketGuard 2; Simplifi 1; Spendee 2 | Adapt | title row of `lib/home/SpendingCard.svelte`, `lib/insights.ts` | Cash in banks, plus income expected before the next salary, minus card bills due and recurring rows still expected. Show the parts, and an amount per day with the days left. Hide the number when an account is stale, so a wrong headline never shows. Goals do not take part until BG8 exists. | M | P2 |
| BG3 | Flex number: fixed, non-monthly and flex spending | Monarch 1 | Later | `lib/home/SpendingCard.svelte` | Fixed items come from BC4. The phone shows only the flex part. Revisit after BC4 and BG2. | M | P3 |
| BG4 | Category budgets, monthly or yearly, with targets and templates | YNAB 2; HomeBank 2; MMEX 5; Emma 4 | Later | new `routes/plan` | The research says to give value from history before asking for budgets. Build budgets only if watchlists are not enough. | M | P3 |
| BG5 | Rollovers | Copilot 5 | Later | `routes/plan` | An unspent limit carries into the next month. Waits for BG4. | S | P3 |
| BG6 | Rebalance proposals | Copilot 2 | Later | `routes/plan` | Propose new limits from the usual month, and apply them with one press. Waits for BG4. | S | P3 |
| BG7 | Budget periods: payday month, rolling, any length, a trip budget | Cashew 1; Emma 2; Emma 3 | Later | period helpers in `lib/insights.ts`, `routes/plan` | A period type for watchlists and budgets. A trip budget counts only rows with a given tag. Waits for TR7 and BG1. | M | P3 |
| BG8 | Goals and savings targets | Simplifi 4; Firefly 3; INDmoney 3; Paisa 7; PocketGuard 2 | Later | `routes/plan` | A goal has a target, a date and the monthly amount it needs. Progress needs investment balances, which come with PORTFOLIO. | M | P3 |
| BG9 | Zero-based envelopes and funding next month | YNAB 5; EveryDollar 1; Goodbudget 1; Sure 7 | Skip | | Cash-based envelope method, wrong for credit-card users, and it needs heavy setup. | | |
| BG10 | Age of Money | YNAB 1 | Skip | | Cash-based. It stalls when most spending goes on cards. | | |
| BG11 | Pots and automatic saving | Jupiter 3; Rocket Money 3 | Skip | | Moves money. pennywise only reads banks. | | |

### 3.5 Cash flow and forecast

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| CF1 | Forecast to the next salary, with a shortfall flag | Simplifi 2; HomeBank 5; MMEX 5; Monarch 3; Sure 3; EveryDollar 2; Emma 2; Wallet 2 | Adapt | new `forecast` in `lib/insights.ts`, future days in `lib/home/SpendingCard.svelte`, the new Home `upcoming` slot | A balance line from today to the next salary date, from card dues, recurring series and EMIs. Look 30 days ahead, not 12 months. Flag the first day that cash goes below zero. It must use every planned item pennywise knows, which is the Wallet problem in the research. Waits for BC4. | M | P2 |
| CF2 | Pace line with an ideal pace | Copilot dashboard | Adopt | `lib/home/SpendingCard.svelte`, `lib/insights.ts` | The chart has a dashed last-month line. Add a dotted line for the usual month spread over the days, with recurring rows still expected left out. | S | P1 |
| CF3 | Month to date against the same day last month | Copilot dashboard | Have | `lib/home/KpiStrip.svelte`, `spentToDay` in `lib/insights.ts` | Present. See section 2. | | |
| CF4 | Calendar of daily spend and income | Lunch Money 8; Realbyte 2; Actual 6 | Adopt | heat strip in `lib/home/SpendingCard.svelte`, `heatDays` in `lib/insights.ts` | The heat strip shows spend per day and card due days. Add a mark for days with income, and a week total in the hover tooltip. | S | P1 |
| CF5 | Money in, out and invested, with a cumulative cash line | Sure 6; Fold 2 | Adapt | `lib/home/KpiStrip.svelte`, `lib/home/AccountsCard.svelte` | Money in, Spent and Net exist. Add an Invested figure for SIP, mutual-fund and NPS categories, and keep it out of Spent. The strip keeps at most eight figures, so Invested takes the Refunded tile, and Refunded moves to a sub-line. Add a 30-day cash line from running balances to the Accounts card. | S | P2 |
| CF6 | Since your last visit | GnuCash 2 | Adapt | `lib/shell/Activity.svelte`, the txdb fetch runs table | After a fetch, show one line: new rows, bills posted, expected rows missed. Data comes from the runs table and from BC5. | S | P2 |

### 3.6 Reports and analysis

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| RA1 | Spending against usual: a ranked list of rises and falls | Sure 1 | Adopt | `lib/home/CategoriesCard.svelte`, `categoryUsual` in `lib/insights.ts` | The card shows this month against the 3-month median already. Add a Changed tab, sorted by the size of the change, with ▲ or ▼, and a click that opens the rows. No treemap. | S | P1 |
| RA2 | Reports page | YNAB 4; Actual 6 | Adopt | new `routes/reports`, `lib/insights.ts` | Spending by category share, income against expense by month, and net worth from AN4. Flag a category with more money in than out, which shows reimbursements. Each report exports as CSV or TSV through DI1. | M | P2 |
| RA3 | Top sources of money in, beside top payees | Tiller 3 | Adopt | `lib/home/TopPayees.svelte`, `lib/insights.ts` | Add an In tab with the top sources of money in. Transfers stay out. | S | P1 |
| RA4 | Insights feed: notes about changes that matter | Sure 5 | Adapt | a new insights step in `txdb/queries.py`, a new Home card in the `side` slot | Rule-based notes, for example a new payee above ₹5,000, a bill 20% above the last one, or a category far above usual. Each note links to its rows and can be dismissed. | M | P2 |
| RA5 | Query tool and notepad calculator | Lunch Money 3; Fava 1; MMEX 6; Paisa 5; hledger 6 | Later | new `routes/query`, a read-only SQL route in `server/src/main.rs` | A query box over a read-only view of the database, with a table or a line chart as the result, and CSV export. Paisa's notepad form, for example an EMI formula, comes after. | L | P3 |
| RA6 | Tag bubbles | Toshl 3 | Later | `routes/reports` | Tags ranked by share of the month, as a list, which suits the dense look better than bubbles. Waits for TR7. | S | P3 |
| RA7 | Vehicle cost report | HomeBank 3 | Later | `routes/reports` | A fuel spend trend from the fuel category is possible. Fuel consumption needs litres, and bank rows do not carry them. | S | P3 |

### 3.7 Accounts and net worth

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| AN1 | Freshness dots with a failed balance check | Fava 2 | Adopt | `lib/home/AccountsCard.svelte`, `freshness` in `lib/insights.ts`, `reconcile` in `txdb/queries.py` | The dot shows fresh, stale, failed or never today. Add a red state when the balance check fails, and make the stale age a setting. | S | P1 |
| AN2 | Reconcile and lock | Actual 5; GnuCash 1; GnuCash 3 | Adopt | `reconcile` in `txdb/queries.py`, a new `locked_through` date per account and `account-lock` command, `lib/sections/TxnRow.svelte` | When a running balance matches the bank, store that date as locked. A fetch does not replace rows inside a locked window, and those rows show a lock glyph. Unlock needs a confirm. | S | P1 |
| AN3 | Balance of each account and in total | Rocket Money dashboard; Spendee dashboard; Fold dashboard | Have | `lib/home/AccountsCard.svelte`, `lib/home/KpiStrip.svelte`, `routes/accounts` | Present. See section 2. | | |
| AN4 | Net worth over time, and which accounts moved it | YNAB 4; Sure 6; Simplifi dashboard | Adapt | `routes/accounts`, `lib/insights.ts` | Bank cash minus card dues for each day, from running balances. The tooltip lists the change of each account. Investments wait for IN3. | M | P2 |
| AN5 | Running balance chart for each account | hledger 4 | Adopt | `routes/accounts` | Rows carry a `balance` already. Draw a small line of it for each account, and mark derived figures "worked out". | S | P1 |
| AN6 | Account tree with balances | hledger 3; ezBookkeeping 4 | Have | `routes/accounts`, `lib/home/AccountsCard.svelte` | Present. See section 2. | | |
| AN7 | Drag accounts into your own order | Sure 9 | Adopt | `routes/accounts`, an `account_order` list in `server/src/config.rs` | Store the order on the server, so every device uses it. The Accounts card and the filters pane follow it. | S | P1 |
| AN8 | Last three rows under each account | Fold dashboard | Adopt | `lib/home/AccountsCard.svelte` | An account row opens to show its last three transactions. | S | P1 |
| AN9 | Manual assets: deposits, property, a car | Realbyte 3; Paisa 1 | Later | a new manual account type in txdb, `routes/accounts` | An account with a value that the user types, with its date. It counts in net worth with a "manual" mark. | M | P3 |
| AN10 | Loans and debt payoff | YNAB 3; Sure 4; PocketGuard 3; Goodbudget 2 | Later | a new loan account type in txdb, `routes/accounts` | Find EMI rows. Show principal, interest, the payoff date and what an extra payment saves. Avalanche or snowball order when there are several loans. | L | P3 |
| AN11 | Many currencies | Toshl 2; Lunch Money 2 | Skip | | pennywise reads INR accounts only. Card forex rows arrive in INR. | | |
| AN12 | Account Aggregator data | Fold 1; INDmoney 1 | Skip | | Needs a company. pennywise reads banks through local fetchers. | | |

### 3.8 Receipts and attachments

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| RC1 | Receipt photo that fills amount, date and category, linked to a row | Spendee 3; Realbyte 3; ezBookkeeping 3; ezBookkeeping 4 | Have | `routes/receipts`, `lib/receipts/ReceiptView.svelte`, `lib/receipts/LinkPicker.svelte`, `server/src/main.rs` | Present. See section 2. Reading uses the local receipt reader. | | |
| RC2 | Drop a file on a row to attach it | Fava 3 | Adopt | `lib/sections/RowPanel.svelte`, `routes/receipts` | A drop zone on the row panel uploads through `/api/receipts/upload`, then links the receipt to the row with `receipt-link`. | S | P1 |

### 3.9 Privacy and security

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| PS1 | Hide amounts | YNAB dashboard; Ghostfolio 3 | Adopt | `lib/prefs.ts`, a class on the root element, `lib/shell/Rail.svelte`, `lib/shell/CommandPalette.svelte` | The `h` key and a palette command set a class that blurs every amount. The setting stays on each device. Charts keep their shape and lose their figures. | S | P1 |
| PS2 | Passkey or fingerprint login | ezBookkeeping 5; Cashew 6; Sure 7 | Adapt | `server/src/auth.rs`, `lib/shell/LoginDialog.svelte` | Add WebAuthn as a second way in, beside the password. The phone's fingerprint then opens the PWA. | M | P2 |
| PS3 | Limit on failed logins | ezBookkeeping 5 | Adopt | `server/src/auth.rs`, the `/login` route in `server/src/main.rs` | Count failed logins for each address, and add a delay that grows. Write each case to the server log. | S | P1 |
| PS4 | List of calls that leave the machine | hledger 1; research "Things to avoid" | Adopt | About section in `routes/settings` | List each outbound call: the fetchers to the bank sites, and Ollama when it is set. The server sends no telemetry today. | S | P1 |
| PS5 | Encrypted data file | MMEX 2; Actual self-hosting notes | Later | `backup` in `txdb/cli.py` | An encrypted backup copy is the useful part. The live file stays plain SQLite on the user's own disk. | M | P3 |
| PS6 | Read-only access for sharing | hledger 8 | Later | `server/src/auth.rs` | A second password whose session cannot call `/api/txdb`. Revisit with CO1, because the rule now is one user per install. | S | P3 |
| PS7 | Share a statement with a password and a link that expires | Fold 4 | Later | DI1 export | A LAN server cannot give a link to people outside it. A password-protected export file is the local form. | S | P3 |
| PS8 | Assistant that answers questions | Sure 8; Wallos 5; ezBookkeeping 3; Copilot 4 | Later | the Optional group, an Ollama bridge in the server | Only a local model through Ollama, and only in the Optional group. TR4 gives the answer from data first. | L | P3 |
| PS9 | API and MCP for AI tools | Wallet 3; Lunch Money 4; Ghostfolio 4; ezBookkeeping 3 | Later | `/api/snapshot` in `server/src/main.rs` | The snapshot is a read API already. A read-only token and an MCP wrapper come later, on the LAN only. | M | P3 |
| PS10 | Single sign-on through OIDC | ezBookkeeping 5; Wallos 5 | Skip | | One user per install. OIDC needs an identity provider. | | |

### 3.10 Data, import and export

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| DI1 | Export the filtered list as CSV | YNAB 4; Fava 1; Fava 4 | Adopt | toolbar in `routes/transactions`, `lib/store.svelte.ts` | Write the rows that the current filter shows, in the browser, with rupee amounts and the FY in the file name. This is F16.7. XLSX and ODS are not needed. | S | P1 |
| DI2 | Plain-text journal export for Ledger or Beancount | Tiller 1; research idea 18 | Adopt | a new `txdb export-ledger` command, a button in `routes/settings` | One command writes a journal with accounts, payees, categories and balance checks. The user owns the data in an open format, which is the point of Tiller's own spreadsheet, without Google Sheets. | M | P2 |
| DI3 | CSV and Excel import with column mapping | ezBookkeeping 2; Lunch Money 7; GnuCash 5 | Adapt | a new `txdb import-csv` command, an Import section in `routes/settings` | For a bank with no fetcher. Map the columns once, and save the map for each source. Rows get the source `import` and go through the TR9 check. OFX can use the same path later. HBCI is for German banks and is skipped. | M | P2 |
| DI4 | PDF statement templates | Paisa 2 | Later | a txdb importer | Turn PDF statements into rows with a template for each bank. | L | P3 |
| DI5 | Backup copy to a folder the user picks | Cashew 6 | Adapt | `backup` in `txdb/cli.py`, `routes/settings` | txdb keeps 14 backups after each fetch. Add a second folder, for example on an external drive. No cloud. | S | P2 |
| DI6 | Offline read | YNAB 6 | Have | `service-worker.ts` | Present. See section 2. | | |
| DI7 | Reading bank SMS | Walnut 1; Walnut 2; ET Money 1; Money View 1 | Skip | | Needs a phone app with SMS access. pennywise reads the bank sites from the PC. | | |
| DI8 | Reading card statement e-mails | CRED 4 | Skip | | Mail access widens what pennywise can read. The fetchers read the card sites already. | | |
| DI9 | Run from a USB stick | MMEX 1 | Skip | | The fetchers need Python, uv and Chromium on the machine. | | |
| DI10 | Choice of database back end | GnuCash 7 | Skip | | SQLite only. txdb owns the schema. | | |
| DI11 | Source editor | Fava 4 | Skip | | The data is SQLite, not a text file. DI2 gives a text copy. | | |

### 3.11 Notifications

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| NO1 | Reminders before bills, renewals and cancel dates | CRED 1; PocketGuard 4; Wallet 2; Simplifi 4; Wallos 2 | Adopt | a new `server/src/notify.rs`, the bill-due job in F17, a Notifications section in `routes/settings` | Web Push as F2.5 plans. A bill-due notice fires once per card per day. Renewal and cancel-by reminders come from the BC4 series. | M | P2 |
| NO2 | Channels: ntfy, Gotify, Telegram, Discord, Pushover, e-mail, webhooks | Wallos 2; Firefly 4 | Adapt | `server/src/notify.rs` | One sender interface with Web Push, ntfy, Gotify, Telegram and a webhook. Each channel is opt-in, and messages carry no amounts unless the user turns them on. | M | P2 |
| NO3 | Daily summary message | Tiller 4 | Adapt | `server/src/notify.rs`, the midnight tick in F17 | A morning message with new rows, rows to review and bills due this week. It uses the NO2 channels, not e-mail by default. | S | P2 |
| NO4 | Credit score alerts | Rocket Money 3 | Skip | | Needs a link to a credit bureau, and a company. | | |

### 3.12 Collaboration

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| CO1 | Shared household or family view | Monarch 4; YNAB 6; Goodbudget 1; Spendee 1; INDmoney 2; Kuvera 3 | Later | `server/src/main.rs`, a new `routes/family` | The rule is one user per install, ROADMAP §1. A later family view can read the snapshot of a second install, read-only, and show a combined total. | L | P3 |
| CO2 | Invoices, receivables and payables | GnuCash 6 | Skip | | Business accounting. | | |

### 3.13 UX details

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| UX1 | Command palette on Ctrl+K | Fold 5 | Have | `lib/shell/CommandPalette.svelte` | Present. See section 2. | | |
| UX2 | Keyboard help on `?` | hledger 7 | Adopt | a new `lib/shell/KeyHelp.svelte`, `routes/+layout.svelte` | `?` opens the keys of the current page, from the F15.1 key map. | S | P1 |
| UX3 | Hide or collapse Home cards | Wallet 1; Cashew 4; ezBookkeeping 1; Sure 9; Monarch dashboard; YNAB dashboard | Adapt | `routes/+page.svelte`, `lib/prefs.ts` | Each card can collapse or be hidden. The order stays fixed, as the research advises. No drag-and-drop grid. | S | P2 |
| UX4 | Web and phone, PWA, dark mode | Emma 5; ezBookkeeping 1 | Have | `routes/+page.svelte`, `web/static/manifest.webmanifest`, `lib/prefs.ts` | Present. See section 2. | | |
| UX5 | Tips and coaching content | Toshl 4 | Skip | | Content, not data. It adds noise to a calm screen. | | |
| UX6 | Location with maps, many time zones | ezBookkeeping 4 | Skip | | Map tiles send the location out. All four banks use IST. | | |
| UX7 | Logo search on the web | Wallos 3 | Skip | | Sends merchant names to an outside service. Category circles stay local. | | |
| UX8 | AI chart generation | ezBookkeeping 3 | Skip | | Fixed reports cover the need, and a cloud model breaks "nothing leaves the machine". | | |
| UX9 | Markdown text card on a dashboard | Actual 6 | Skip | | Home has a fixed order. Notes belong on rows. | | |

### 3.14 India-specific

| # | Feature | From apps | Verdict | Where in pennywise | How | Effort | Phase |
|---|---------|-----------|---------|--------------------|-----|--------|-------|
| IN1 | Financial-year view, April to March | Realbyte problem note | Adopt | month switcher in `lib/home/KpiStrip.svelte`, `lib/sections/FiltersPane.svelte`, `lib/insights.ts` | A Month or FY switch. FY mode sums April to March under the label "FY 26-27". The filters pane gets "This FY", and DI1 puts the FY in file names. | S | P1 |
| IN2 | Indian digit grouping, amount input in k, l and cr | research common needs | Have | `lib/model/widget.js`, `lib/sections/FiltersPane.svelte` | Present. See section 2. | | |
| IN3 | UPI reference from the narration | research India notes | Have | `txdb/transfers.py`, `lib/sections/RowPanel.svelte` | Present. See section 2. | | |
| IN4 | Portfolio: funds, NPS, stocks, CAS import, returns, risk, fund look-through, capital gains, tax harvesting, retirement | Kuvera 1; Kuvera 2; Paisa 1; Paisa 6; Paisa 7; Ghostfolio 1; Ghostfolio 2; Simplifi 4; INDmoney 1 | Later | PORTFOLIO, ROADMAP §1 | Out of scope now. Start from CAS import, which needs no login. Price look-ups are an outbound call, so PS4 must list them. | L | P3 |
| IN5 | Fund suggestions and personal loans | ET Money 2; ET Money 3 | Skip | | Sells products. pennywise shows no offers. | | |

---

## 4. Dashboard catalogue

### 4.1 One line per app

Where the research file does not describe a home screen, the line says so.

| App | Home or dashboard, from the research file |
|-----|--------------------------------------------|
| YNAB | Fixed order: greeting, gift icon with the hide-amounts switch, pinned categories, current goal, month summary, assigned in future months, "For You" content. Sections collapse and do not reorder. |
| Monarch Money | Widget set: getting-started guide, credit score, budget, net worth, income vs expenses, recent transactions, recurring, investments. "Customize" removes or reorders cards. |
| Copilot Money | Fixed order: spending graph with a pace line and "Free to Spend", To Review, Budgets, Upcoming, Net This Month, referral card. |
| Rocket Money | Account balances, recent transactions, upcoming bills and a "Left for spending" figure. iOS widgets show the next week. |
| Simplifi | Balances and net worth with the accounts that moved it, a Spending Plan donut with a daily allowance, spending by category, projected cash flow with a "Today" marker, investments. |
| Mint | Shut down. The research file has no layout. |
| PocketGuard | The Leftover number at the top. Sources do not describe the rest. |
| Goodbudget | No text description. Screenshots show the envelope list and a spending report. |
| EveryDollar | Month margin, Baby Step progress, debt payoff, tips, a video and live chat. |
| Emma | The research file does not describe the layout. It says a web dashboard exists. |
| Spendee | Total balance split by wallet type, spending by category with share, recent payments with the account, a budget view with per-day allowance and days left. |
| Wallet by BudgetBakers | The user chooses which charts appear. |
| Money Manager (Realbyte) | The research file does not describe a home. It names a calendar view of daily, weekly and monthly spend. |
| Toshl Finance | The research file does not describe a home. It names tag bubbles. |
| Lunch Money | The features page has no text description of the overview. |
| Tiller | Foundation Template: one sheet with top 10 income, top 10 spending, budget and net worth. |
| Walnut, now axio | The research file does not describe a home. |
| Fold | iOS: Total Balance widget with a trend line and a pill per account, and a Bank Accounts widget with the last three rows. Web: three columns, calendar with reminders, cumulative cash and bank cards, recent transactions. |
| INDmoney | The research file does not describe a home. It names a family net-worth view. |
| ET Money | The research file does not describe a home. |
| Jupiter | The research file does not describe a home. It names Insights. |
| CRED | The research file does not describe a home. |
| Money View | The research file does not describe a home. |
| Kuvera | The research file does not describe a home. |
| Actual Budget | Reports dashboard of cards: net worth, cash flow, spending analysis, markdown text, summary, calendar. |
| Firefly III | Front page with a subscriptions box of expected average against paid, charts and income and expense reports. |
| Maybe Finance | Archived. The research file has no layout. |
| Sure | Two columns in the README screenshot: cashflow, net worth, spending and outflows, beside the AI assistant panel. Widgets can be hidden. |
| GnuCash | The research file does not describe a home. It names the cheque-book register. |
| HomeBank | The research file does not describe a home. |
| KMyMoney | The research file found no home-page description. |
| Money Manager Ex | The research file does not describe a home. |
| Budget Zen | Archived. The research file does not describe a home. |
| ezBookkeeping | A customisable overview layout. |
| Cashew | A customisable home screen and widgets. |
| Akaunting | Not a personal budget app. The research file has no layout. |
| Fava | Ledger-first: journal, account pages with coloured up-to-date dots, query results as a chart or treemap. |
| hledger-web | Ledger-first: general journal, a sidebar account tree with balances, an account register with a running-total chart. |
| Paisa | The research file does not describe a home. It names a bills calendar and a recurring page. |
| Wallos | The research file does not describe a home. |
| Ghostfolio | The research file does not describe a home. It names Zen Mode. |

### 4.2 Dashboard pieces

Home on wide screens uses the grid areas in `routes/+page.svelte`: `spend`, `bills`, `recent`, `side` and `payees`, under `lib/home/KpiStrip.svelte`. The phone uses the feed: `Header`, `Top`, `PhoneBills`, `Recent`. A new area is named here as a new grid slot.

| Piece | Seen in | Status | Where | Row |
|-------|---------|--------|-------|-----|
| Month summary figures | YNAB, Copilot, Spendee | Present | `lib/home/KpiStrip.svelte` | |
| Month to date against the same day last month | Copilot | Present | `lib/home/KpiStrip.svelte` | CF3 |
| Spending graph with last month | Copilot | Present | `lib/home/SpendingCard.svelte` in the `spend` slot | |
| Ideal pace line | Copilot | To add | `spend` slot | CF2 |
| Single headline number with its parts | PocketGuard, Rocket Money, EveryDollar, Monarch, Simplifi, Spendee | To add | title row of the `spend` slot | BG2 |
| Projected cash line with a Today marker | Simplifi | To add | future days of the `spend` slot | CF1 |
| Day calendar with bills marked | Fold, Actual, Lunch Money, Realbyte | Present, to extend | heat strip in the `spend` slot | CF4, BC7 |
| To Review queue | Copilot, Monarch | Present | `lib/home/RecentCard.svelte` in the `recent` slot | TR1 |
| Recent transactions | Monarch, Rocket Money, Spendee, Fold | Present | `recent` slot | |
| Card bills | Rocket Money, INDmoney, CRED | Present | `lib/home/BillsCard.svelte` in the `bills` slot | BC1 |
| Upcoming recurring and subscriptions | Copilot, Rocket Money, Monarch, Firefly | To add | new `upcoming` slot in the `side` column, under Accounts | BC4 |
| Account balances | Rocket Money, Simplifi, Spendee, Fold | Present | `lib/home/AccountsCard.svelte` in the `side` slot | AN3 |
| Freshness dots | Fava | Present, to extend | `side` slot | AN1 |
| Last three rows on each account | Fold | To add | `side` slot | AN8 |
| Cumulative cash line | Fold | To add | `side` slot | CF5 |
| Spending by category with share | Simplifi, Spendee | Present | `lib/home/CategoriesCard.svelte` in the `side` slot | |
| What changed against usual | Sure | Present, to extend | `side` slot | RA1 |
| Budget or watchlist bars | Copilot, Monarch | To add | new `watch` slot in the `side` column | BG1 |
| Top 10 spending and income | Tiller | Present for spending, to add for income | `lib/home/TopPayees.svelte` in the `payees` slot | RA3 |
| Insights notes | Sure | To add | new `notes` slot in the `side` column | RA4 |
| Hide-amounts switch | YNAB | To add | `lib/home/KpiStrip.svelte` and `lib/shell/Rail.svelte` | PS1 |
| Hide and collapse cards | YNAB, Monarch, Sure, Wallet, Cashew, ezBookkeeping | To add, no reorder | `routes/+page.svelte` | UX3 |
| Net worth chart | Monarch, Simplifi, Actual, Sure | To add on `routes/accounts`, not on Home | `routes/accounts` | AN4 |
| Income vs expense chart | Monarch, Sure | To add on `routes/reports`, not on Home | `routes/reports` | RA2 |
| Current goal, pinned categories | YNAB | Later | `side` slot | BG8 |
| Investments | Monarch, Simplifi | Later | | IN4 |
| Spending Plan donut | Simplifi | Skip | | Text parts in BG2 say the same thing. |
| Assigned in future months | YNAB | Skip | | Envelope method, see BG9. |
| Credit score | Monarch | Skip | | See NO4. |
| Getting-started guide | Monarch | Skip on Home | | A first-run empty state in Settings covers it. |
| Tips, podcasts, video, live chat, referral card | YNAB, EveryDollar, Copilot | Skip | | Content and marketing, not data. |
| Markdown text card | Actual | Skip | | See UX9. |
| AI assistant panel | Sure | Skip on Home | | See PS8. |
| Phone home-screen widgets | Rocket Money, Fold | Skip | | A PWA cannot place home-screen widgets. |

---

## 5. Roadmap

### 5.1 P1: next. S items with the verdict Adopt

Order follows the ranked table in the research file where an item is in it.

1. AN1 Freshness dots with a failed balance check.
2. TR2 Review run.
3. CF2 Pace line with an ideal pace.
4. AN2 Reconcile and lock.
5. IN1 Financial-year view.
6. PS1 Hide amounts.
7. TR14 Show what was left out of spending.
8. TR9 Duplicate flags after a fetch.
9. RA1 Spending against usual, ranked.
10. DI1 Export the filtered list as CSV.
11. CF4 Income marks and week totals on the heat strip.
12. BC2 Part-paid and overdue state on a bill.
13. BC8 Calendar feed of due dates.
14. TR15 Transfers that carry a bank charge.
15. TR16 Merge two payees.
16. TR10 Remembered names as you type.
17. TR11 Filters in the URL.
18. RA3 Top sources of money in.
19. AN5 Running balance chart for each account.
20. AN7 Account order.
21. AN8 Last three rows under each account.
22. RC2 Drop a file on a row.
23. PS3 Limit on failed logins.
24. PS4 List of outbound calls.
25. UX2 Keyboard help on `?`.

Files to touch:
- `lib/insights.ts`: pace, FY ranges, change ranking, income days, income sources, running balance series.
- `lib/home/KpiStrip.svelte`, `lib/home/SpendingCard.svelte`, `lib/home/CategoriesCard.svelte`, `lib/home/TopPayees.svelte`, `lib/home/AccountsCard.svelte`, `lib/home/BillsCard.svelte`.
- `lib/sections/RowPanel.svelte`, `lib/sections/TxnRow.svelte`, `lib/sections/TransferRow.svelte`, `lib/sections/FiltersPane.svelte`.
- `routes/transactions`, `routes/accounts`, `routes/bills`, `routes/settings`, `routes/+layout.svelte`.
- `lib/prefs.ts`, `lib/store.svelte.ts`, `lib/shell/CommandPalette.svelte`, `lib/shell/Rail.svelte`, a new `lib/shell/KeyHelp.svelte`.
- `server/src/main.rs` for `/api/calendar.ics`, `server/src/auth.rs` for the login limit, `server/src/config.rs` for the account order.
- txdb: `txdb/ingest.py` for duplicate flags, `txdb/queries.py` for the lock and the mismatch state, `txdb/transfers.py` for bank charges, `txdb/cli.py` for `merchant-merge` and `account-lock`. Add each new write command to `WRITE_COMMANDS` in `server/src/txdb.rs`.

Tests:
- `lib/insights.test.ts`: ideal pace with and without recurring rows; FY range on 31 March and 1 April in IST; change ranking with a category missing in a month; income sources leave out transfers.
- `lib/bills.test.ts`: part-paid text, overdue after the due date, no overdue on the due date.
- A CSV export test: Indian amounts, a comma in a name, the FY file name.
- `server/src/auth.rs` tests: the delay grows after failed logins and resets after a success.
- `server/src/main.rs` tests: the calendar feed refuses a wrong token, and has no amounts by default.
- txdb pytest in `/home/pc/Work/omarchy-transactions/tests`: duplicate flags for two rows with different ids; a fetch keeps rows in a locked window; a transfer with a fee pairs and writes the fee row; a payee merge moves the taught category.

### 5.2 P2: M items, S items with the verdict Adapt, and items that wait for them

- Rules and guessing: RU2, then RU3, then RU4. RU6 after the categories file moves.
- Recurring: BC4, then BC5, BC6, BC7, CF1, BG2, CF6.
- Rows: TR3, TR4, TR5, TR6, TR7, TR8, TR12.
- Cards: BC3, BC9.
- Budgets: BG1.
- Reports and accounts: RA2, RA4, AN4, CF5.
- Notifications: NO1, NO2, NO3.
- Security and data: PS2, DI2, DI3, DI5.
- UX: UX3.

Files to touch:
- New txdb modules: `txdb/recurring.py`, `txdb/guess.py`, the rules engine that replaces the regex step in F10.5, new tables for splits, groups, tags, kinds, watches and dismissed fixes, with migrations in `txdb/migrate.py`.
- New txdb commands: `rule-save`, `rule-move`, `rule-test`, `guess`, `txn-split`, `txn-group`, `txn-tag`, `txn-add`, `watch-set`, `fixes`, `export-ledger`, `import-csv`. Each write command goes into `WRITE_COMMANDS` in `server/src/txdb.rs`.
- Server: a new `server/src/notify.rs`, the bill-due and midnight jobs, WebAuthn in `server/src/auth.rs`.
- Web: new `routes/reports`, new Rules, Categories, Import and Notifications sections in `routes/settings`, a Recurring section and month grid in `routes/bills`, new Home slots `upcoming`, `watch` and `notes` in `routes/+page.svelte`.

Tests:
- txdb pytest: rule order with stages and "stop processing"; a regex rule on the raw bank text; the Bayes guesser on a fixed training set gives the same answer each run; recurring detection for monthly, every 3 months and approximate amounts; "missed" only after a fresh fetch; split lines must add up to the row; CSV import with a saved column map, and a second import of the same file adds nothing.
- `lib/insights.test.ts`: forecast with card dues and recurring rows; the shortfall day; Free to spend hidden when an account is stale; watchlist sums by category, payee and tag.
- Server tests: notification channels do not send amounts unless the setting is on; a bill-due notice fires once per card per day.
- A parity check: category totals with split lines match the totals without them when no row is split.

### 5.3 P3: L items and Later items

- L: RA5, AN10, PS8, DI4, CO1, IN4.
- Later: TR13, BG3, BG4, BG5, BG6, BG7, BG8, RA6, RA7, AN9, PS5, PS6, PS7, PS9.

Files to touch: new `routes/plan`, `routes/query` and `routes/family`, a read-only SQL route and an MCP wrapper in `server/src/main.rs`, loan and manual account types in txdb, the PORTFOLIO developer module from ROADMAP §3.3.

Tests: budget rollovers across a month end; loan schedules against a known EMI table; the read-only session cannot reach `/api/txdb`; the query route refuses writes; CAS import against a sample file with no personal data.

---

## 6. Not doing, and why

- Age of Money, YNAB 1: cash-based, wrong for credit-card users.
- Zero-based envelopes and funding next month, YNAB 5, EveryDollar 1, Goodbudget 1, Sure 7: cash-based and setup-heavy, wrong for credit-card users.
- Pots and automatic saving, Jupiter 3, Rocket Money 3: moves money, and pennywise only reads banks.
- Cancelling subscriptions and negotiating bills, Rocket Money 1, Rocket Money 2: needs a company and a service.
- Credit score alerts, Rocket Money 3: needs a credit bureau link and a company.
- Pricing models, Rocket Money 4: pennywise is self-hosted and has no price.
- Ads, YNAB 6: pennywise shows no ads, so there is nothing to build.
- Many currencies, Toshl 2, Lunch Money 2: INR accounts only.
- Account Aggregator, Fold 1, INDmoney 1: needs a company.
- SMS reading, Walnut 1, Walnut 2, ET Money 1, Money View 1: needs a phone app with SMS access.
- Card statement e-mail access, CRED 4: widens what pennywise can read, and the fetchers already read the card sites.
- Fund suggestions and personal loans, ET Money 2, ET Money 3: sells products.
- Cheque numbers, HomeBank 6: pennywise does not write cheques.
- Run from a USB stick, MMEX 1: the fetchers need tools on the machine.
- Database back-end choice, GnuCash 7: SQLite only.
- Source editor, Fava 4: the data is not a text file.
- Invoices, GnuCash 6: business accounting. Akaunting is out of scope for the same reason.
- OIDC, ezBookkeeping 5, Wallos 5: one user per install.
- Location with maps and many time zones, ezBookkeeping 4: map tiles send data out, and all banks use IST.
- Logo search, Wallos 3: sends merchant names out.
- AI chart generation, ezBookkeeping 3: a cloud model breaks the privacy rule.
- Tips and coaching, Toshl 4: content, not data.
- Markdown text card, Actual 6: Home has a fixed order.
- Home-screen widgets on the phone, Rocket Money and Fold dashboards: a PWA cannot place them.
- Spending Plan donut, Simplifi dashboard: BG2 shows the same parts as text.
- Treemaps, Sure 1 and Fava 1: a ranked list suits the dense look better.
- Cloud AI assistant, Sure 8 and Copilot 4: only a local model, see PS8.
- Unlimited category nesting, MMEX 3: two levels are enough.
- XLSX and ODS export, Fava 1: CSV covers it.
- HBCI import, GnuCash 5: German banks only.
- Google Sheets feed, Tiller 1: sends data out; DI2 gives an open file instead.

---

## 7. Coverage check

### 7.1 How the items are counted

- In 18 app sections, "Unique features" is a bullet list. Each bullet is one item. These sections hold 90 bullets.
- In 18 app sections, "Unique features" is a paragraph. Each feature named in it is one item. These sections hold 77 items.
- 5 app sections have no unique features: Mint, Maybe Finance, KMyMoney, Budget Zen and Akaunting.
- Dashboard notes, the "Common baseline", the ranked ideas and the "Things to avoid" list are used in the rows, but they are not counted here.

### 7.2 Items per app

| App | Form | Items | Each item and the row that holds it |
|-----|------|------:|-------------------------------------|
| YNAB | bullets | 6 | 1 Age of Money: BG10. 2 Targets and templates: BG4. 3 Loan planner: AN10. 4 Reflect reports and CSV export: RA2, AN4, DI1. 5 Assigned in future months: BG9. 6 Offline, YNAB Together, no ads: DI6, CO1, section 6. |
| Monarch Money | bullets | 4 | 1 Flex budgeting: BG3. 2 Reviewed rows: TR1. 3 Recurring, bill calendar, cash flow: BC4, BC7, CF1. 4 Partner view: CO1. |
| Copilot Money | bullets | 6 | 1 Fixes list: TR3. 2 Rebalancing: BG6. 3 Instructions: RU2. 4 Ask about any item: TR4, PS8. 5 Rollovers: BG5. 6 Recurring paid and to pay, category colours: BC4, RU6. |
| Rocket Money | bullets | 4 | 1 Subscription finder and cancelling: BC4, BC10. 2 Bill negotiation: BC10. 3 Autopilot and credit score: BG11, NO4. 4 Pay-what-you-think: section 6. |
| Simplifi | bullets | 4 | 1 Spending plan and daily amount: BG2. 2 Projected cash flow: CF1. 3 Watchlists: BG1. 4 Bill reminders, savings goals, investment returns: BC4, NO1, BG8, IN4. |
| Mint | none | 0 | No unique features. Its lesson supports DI2. |
| PocketGuard | bullets | 4 | 1 Leftover: BG2. 2 Goals off the number, red category: BG2, BG8. 3 Debt payoff: AN10. 4 Renewal alerts: NO1. |
| Goodbudget | paragraph | 3 | 1 Shared envelopes: BG9, CO1. 2 Debt payoff: AN10. 3 Manual entry: TR12. |
| EveryDollar | paragraph | 4 | 1 Every rupee gets a line: BG9. 2 Paycheck planning: CF1. 3 Split transactions: TR5. 4 Manual entry on the free plan: TR12. |
| Emma | paragraph | 5 | 1 Subscriptions apart from daily spending: BC4. 2 Payday budgets: BG7, CF1. 3 Rolling budgets: BG7. 4 Merchant budgets: BG4. 5 Web dashboard: UX4. |
| Spendee | paragraph | 3 | 1 Shared wallets: CO1. 2 Daily allowance and days left: BG2. 3 Receipt photo fills fields: RC1. |
| Wallet by BudgetBakers | paragraph | 3 | 1 Choose dashboard charts: UX3. 2 Planned payments with reminders: NO1, CF1. 3 REST API and MCP: PS9. |
| Money Manager (Realbyte) | bullets | 3 | 1 Card settlement model: BC1, BC2. 2 Calendar view: CF4. 3 Double entry and photo attachments: AN9, RC1. |
| Toshl Finance | paragraph | 4 | 1 Several tags: TR7. 2 Many currencies: AN11. 3 Tag bubbles: RA6. 4 Monster tips: UX5. |
| Lunch Money | paragraph | 8 | 1 Rules engine: RU2. 2 Multi-currency: AN11. 3 Query tool: RA5. 4 Developer API: PS9. 5 Split and group: TR5, TR6. 6 Colour tags: TR7. 7 CSV import: DI3. 8 Calendar: CF4. |
| Tiller | bullets | 4 | 1 Feed into your own spreadsheet: DI2. 2 AutoCat: RU1. 3 Foundation Template: RA3. 4 Daily e-mail: NO3. |
| Walnut, now axio | paragraph | 2 | 1 Reads bank SMS: DI7. 2 Finds spends, bills and travel bookings: DI7. |
| Fold | bullets | 5 | 1 Account Aggregator: AN12. 2 Incoming, outgoing, invested, cumulative cash: CF5. 3 Reminders on a calendar: BC7. 4 Share a statement by link: PS7. 5 Cmd+K and filters: UX1, TR17, TR7. |
| INDmoney | paragraph | 4 | 1 Net worth from demat and funds: AN12, IN4. 2 Family view: CO1. 3 Goals against net worth: BG8. 4 Card bill tracking: BC1. |
| ET Money | paragraph | 3 | 1 Category record from SMS: DI7. 2 Fund suggestions: IN5. 3 Personal loans: IN5. |
| Jupiter | paragraph | 3 | 1 Insights across linked accounts: TR17. 2 Self-transfers left out: TR14. 3 Pots: BG11. |
| CRED | bullets | 4 | 1 Due-date reminders: NO1. 2 Hidden charges and duplicates: BC3, TR9. 3 Smart statements: BC9. 4 Statement e-mails: DI8. |
| Money View | paragraph | 1 | 1 Reads SMS for reports, balances and bills: DI7. |
| Kuvera | paragraph | 3 | 1 Tax harvesting: IN4. 2 CAS import: IN4. 3 Family accounts: CO1. |
| Actual Budget | bullets | 6 | 1 Rules from your edits: RU1, RU3. 2 Rule ranking and stages: RU2. 3 Conditions and imported payee: RU2. 4 Schedules with `~`: BC5. 5 Reconcile and lock: AN2. 6 Reports cards, markdown, calendar: RA2, CF4, UX9. |
| Firefly III | bullets | 4 | 1 Rule groups: RU2. 2 Subscriptions with min and max, skip, rule: BC4, BC5. 3 Piggy banks: BG8. 4 Webhooks: NO2. |
| Maybe Finance | none | 0 | Archived. No unique features. |
| Sure | bullets | 9 | 1 Spending vs normal: RA1. 2 Bayes guesser and ordered rules: RU4, RU2. 3 Bills area, income plan, calendar feeds: BC5, BC7, BC8, CF1. 4 Loan accounts: AN10. 5 Insights feed: RA4. 6 Money in and out, net worth tooltip, transfer charges, merchant merge: CF5, AN4, TR15, TR16. 7 Plan area and passkey: BG9, PS2. 8 AI assistant: PS8. 9 Hidden widgets and account order: UX3, AN7. |
| GnuCash | paragraph | 7 | 1 Register with splits and states: TR5, AN2. 2 Since last run: CF6. 3 Reconciliation: AN2. 4 Duplicate matching on import: TR9. 5 OFX and HBCI: DI3. 6 Invoices: CO2. 7 Database back ends: DI10. |
| HomeBank | paragraph | 6 | 1 Auto-assignment rules: RU1. 2 Budget per category: BG4. 3 Vehicle cost report: RA7. 4 Duplicate finder: TR9. 5 Forecast from schedules: CF1. 6 Cheque numbers: TR18. |
| KMyMoney | none | 0 | No feature description in the research. |
| Money Manager Ex | paragraph | 6 | 1 Portable: DI9. 2 AES encryption: PS5. 3 Nested categories: RU5. 4 Tags on splits: TR5, TR7. 5 Budget and forecast: BG4, CF1. 6 Custom SQL reports: RA5. |
| Budget Zen | none | 0 | Archived. No unique-features list. |
| ezBookkeeping | bullets | 5 | 1 Custom overview, PWA, dark mode: UX3, UX4. 2 Wide import with column mapping: DI3. 3 AI recognition, AI charts, MCP: RC1, UX8, PS8, PS9. 4 Two-level accounts and categories, attachments, maps, time zones: AN6, RU5, RC1, UX6. 5 App lock, login limits, OIDC: PS2, PS3, PS10. |
| Cashew | bullets | 6 | 1 Custom and added budgets: BG7. 2 Row types with behaviour: TR8, BC4. 3 Remembered titles: TR10. 4 Custom home and widgets: UX3. 5 App links: TR13. 6 Biometric lock and Drive backup: PS2, DI5. |
| Akaunting | none | 0 | Not a personal budget app. See section 6. |
| Fava | bullets | 4 | 1 Query, treemap, export: RA5, DI1. 2 Up-to-date dots: AN1. 3 Drag a file onto a row: RC2. 4 Editor, add form, URL filters, export filtered: DI11, TR12, TR11, DI1. |
| hledger-web | paragraph | 8 | 1 Local server: PS4. 2 Journal newest first: TR17. 3 Account tree: AN6. 4 Running total chart: AN5. 5 Add form: TR12. 6 Query box: RA5. 7 Keyboard help: UX2. 8 Read-only mode: PS6. |
| Paisa | bullets | 7 | 1 Fund prices and manual prices: IN4, AN9. 2 Import templates with PDF: DI4. 3 Credit card setup: BC1. 4 Recurring, missed, bills calendar: BC5, BC7. 5 Sheets: RA5. 6 Fund look-through: IN4. 7 Goals, allocation, tax, retirement: BG8, IN4. |
| Wallos | bullets | 5 | 1 Subscriptions list: BC4. 2 Notification channels and cancel reminders: NO1, NO2. 3 Logo search: UX7. 4 Yearly cost job: BC6. 5 AI recommendations and OIDC: PS8, PS10. |
| Ghostfolio | paragraph | 4 | 1 Returns by period: IN4. 2 Portfolio risk analysis: IN4. 3 Zen Mode: PS1. 4 MCP endpoint: PS9. |
| **Total** | | **167** | 90 bullets in 18 sections, plus 77 paragraph items in 18 sections. 41 app sections. |

### 7.3 Rows per verdict

| Verdict | Rows |
|---------|-----:|
| Have | 14 |
| Adopt | 37 |
| Adapt | 21 |
| Later | 20 |
| Skip | 21 |
| **Total** | **113** |

By phase: P1 has 25 rows, all S and Adopt. P2 has 33 rows: 10 Adopt M, 2 Adopt S that wait for a P2 item, 12 Adapt M and 9 Adapt S. P3 has 20 rows, all Later: 6 L, 7 M and 7 S.

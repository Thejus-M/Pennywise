# Insight ideas: what pennywise can tell you from the data it has

Written 2026-12-09, from a copy of the live database. Nothing here is built.

This file is about **insight from your own data**. `FEATURE-PLAN.md` (2026-11-20) is about features that other budget apps have. Where an idea is already in that plan, the row gives the plan's id. Its P1 items are built (`FEATURES-DONE.md`).

pennywise already has: month and FY totals, the spending pace line, categories with "changed from usual", top payees and money-in sources, balance lines, card bills, envelopes with "safe to spend today", Cashew recurring payments, item price history, trips and splits. This list adds to those.

**Ready** column: **Now** = enough data today. **Partly** = works, but thin. **Wait** = needs months of recorded history first. **Size**: S = 1 to 2 days, M = about a week, L = more.

## The data you have

| Data | Amount | Note |
|---|---|---|
| Bank and card transactions | 2,184, from Sep 2024 | 8 accounts; start dates differ by account |
| UPI rows | about 1,850; 895 carry a UPI handle | The handle can tell a person from a shop |
| Receipts | 169 from Jun 2026; 117 linked to a payment | 161 have a time; 34 show money saved |
| Receipt lines | 496 lines, 319 distinct goods | Only 9 goods bought on 3 or more days; 14 at 2 or more shops |
| GST and fee lines | 79 tax rows, 29 fee rows | |
| People, splits, trips | 26 people, 32 shares, 3 trips with budgets | |
| Investments (INDmoney) | 21 holdings: 7 funds, 9 US shares, 3 Indian shares, EPF, cash | **One snapshot only** (24 Oct) |
| Balance history | from 7 Oct 2026 | Savings rows also carry running balances |
| Cashew (developer mode) | 3,350 entries from Jul 2024, 131 categories | Longest categorised history |
| Fetch runs | 281; about 1 in 4 ended in an error | |

## Do these first: they decide how good everything else is

| # | Item | Why | Size |
|---|---|---|---|
| F1 | **Record history every day**: card figures and each statement amount, holdings, net worth | Today each fetch overwrites the card figures. What is not recorded now can never be shown later. | S |
| F2 | **Clean up payees**: join the spellings of one shop; mark a UPI handle as person or shop | 403 payees appear only once and only 11 have 10 or more payments. Recurring detection, "top shops" and habits all depend on this. (plan RU3) | M |
| F3 | **Category coverage meter**: share of money with no category, largest first, with one-tap fix | A category chart is only as good as its coverage. (plan TR3) | S |
| F4 | **Use the Cashew history for long trends** (developer mode only; pennywise must work without Cashew) | Gives year-on-year views that bank rows alone cannot give yet. Needs matching so nothing counts twice. | M |

## 1. What changed, and why?

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 1.1 | **Monthly report** | One page: spent, saved, top 5 changes with the payments behind them, new shops, biggest payment | transactions | Now | M |
| 1.2 | **Why is this month higher?** | A waterfall from last month to this month: more visits, higher amounts, or new payees (plan TR4) | transactions | Now | M |
| 1.3 | **Insight feed** | Short notes: new payee above ₹5,000, payee price went up, category far above usual, double charge (plan RA4) | transactions | Now | M |
| 1.4 | **Fixed against flexible** | How much of the month is rent, bills and SIPs, and how much you can change (plan BG3) | transactions | Partly (needs F2) | M |
| 1.5 | **Year in review** | Totals, top shops, months compared, trips, the unusual purchases | transactions, trips | Now | M |

## 2. What are my habits?

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 2.1 | **Small payments add up** | 408 of 1,555 payments are ₹100 or less. Their total per month and where they go | transactions | Now | S |
| 2.2 | **Weekday, weekend and payday pattern** | Spend by weekday and by days after salary | transactions | Now | S |
| 2.3 | **Time of day** | Late-night orders and when you shop | receipt time | Partly | S |
| 2.4 | **Food delivery cost** | Order total, delivery and platform fees, discounts, and what the same food costs outside | receipts, fees | Partly (17 Swiggy bills) | S |
| 2.5 | **Shop loyalty** | Visits per month and average basket for each regular shop | transactions, receipts | Partly (needs F2) | S |
| 2.6 | **Fuel tracker** | Fills per month, amount per fill, days between fills. Litres where a bill is attached (plan RA7) | transactions, receipts | Now | S |

## 3. What will happen next?

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 3.1 | **Recurring payments from bank rows** | Subscriptions and bills, yearly cost, price rises, missed payments (plan BC4 to BC6) | transactions | Partly (needs F2) | M |
| 3.2 | **Cash forecast to next salary** | Balance line with card dues and recurring payments, and a shortfall warning (plan CF1) | balances, cards, 3.1 | Partly | L |
| 3.3 | **Free to spend** | Bank cash minus card dues and expected bills, with each part visible (plan BG2) | same | Partly | S after 3.1 |
| 3.4 | **Month-end estimate** | Where this month will end, from your usual pace and the bills still to come | transactions | Now | S |
| 3.5 | **Limit on a category or shop** | A bar with the amount left, with no full budget needed (plan BG1) | transactions | Now | S |

## 4. What do my cards cost and give me?

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 4.1 | **Charges and interest found** | Late fee, finance charge, GST on fees, forex mark-up, surcharge and waivers, per year (plan BC3) | transactions | Now (about 28 rows name a charge, fee, GST or interest) | S |
| 4.2 | **Which card for what** | Spend by category and shop for each card (plan BC9) | transactions | Now | S |
| 4.3 | **Cashback and rewards earned** | What each card gave back against what it cost | transactions | Partly | M |
| 4.4 | **Limit use over time** | Use of the shared limit, with a warning before it is high | card figures | Wait (needs F1) | S |
| 4.5 | **Bill history** | Each statement amount and when you paid it | statements | Wait (needs F1) | S |
| 4.6 | **EMI and loan view** | What is left, and when it ends (plan AN10) | transactions | Partly | M |

## 5. What do I actually buy? (receipts)

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 5.1 | **Spend by item group** | Vegetables, dairy, snacks and so on, not only "groceries" | receipt lines, item categories | Now | M |
| 5.2 | **My own price rise** | How the price of your usual basket changed | goods prices | Wait (only 9 repeat goods) | M |
| 5.3 | **Cheaper shop** | For goods bought at 2 or more shops, where it costs less | goods prices | Partly (14 goods) | S |
| 5.4 | **Buy again list** | What you probably need now, from how often you buy it | goods prices | Wait | M |
| 5.5 | **GST and fees paid** | Tax, delivery and platform fees per month and FY, and fees that were waived | receipt taxes, fees | Now (receipts only) | S |
| 5.6 | **Money saved** | Discounts printed on your bills, added up | receipts | Now | S |
| 5.7 | **Bills that are missing** | Large payments with no receipt, so you can add one | links | Now | S |
| 5.8 | **Warranty and return dates** | A reminder for electronics and orders before the date passes | receipts | Partly | M |

## 6. People, splits and trips

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 6.1 | **Balance with each person** | Money sent, received and still owed, with the history | UPI rows, splits | Now (better with F2) | M |
| 6.2 | **How fast people pay back** | Age of each open share, with a reminder text to copy | splits | Partly | S |
| 6.3 | **Compare trips** | Cost per day, per category and per person, against the budget | trips | Partly (3 trips) | S |

## 7. Wealth

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 7.1 | **Net worth** | Cash, investments and EPF, minus card dues (plan AN4) | balances, holdings | Now for today; trend needs F1 | M |
| 7.2 | **Savings rate** | Share of income that you keep or invest, per month (plan CF5) | transactions | Now | S |
| 7.3 | **Portfolio page** | Allocation, gains, XIRR and concentration. The widget has this; pennywise does not. Already planned (ROADMAP "Later", FEATURES §19) | holdings | Now | L |
| 7.4 | **Emergency fund** | Months you can live on your cash, from your usual spend | balances, transactions | Now | S |
| 7.5 | **Tax-year helper** | FY totals for interest earned, insurance, donations and investments | transactions | Partly | M |

## 8. Can I trust the numbers?

| # | Idea | What it shows | Data | Ready | Size |
|---|---|---|---|---|---|
| 8.1 | **Data health page** | Last good fetch per bank, failures and their messages, balance mismatches, splits in `lost_links`, cards with a bill not read | fetch runs, checks | Now | M |
| 8.2 | **Where did this number come from?** | Tap a total to see the rows and rules behind it | all | Now | M |

## 9. Ask your data

| # | Idea | What it shows | Ready | Size |
|---|---|---|---|---|
| 9.1 | **Search with a sentence** | "petrol this FY", "paid to a person above ₹1,000". Plain rules first, no AI service | Now | M |
| 9.2 | **Local assistant** | Questions answered by a local model through Ollama (plan PS8) | Partly | L |

## Suggested order

1. **F1** record history. It is small, and every day of delay is lost data.
2. **F2** payee clean-up, then **F3** category coverage.
3. **8.1** data health. The open balance mismatches (BUGS 61, 62) make any insight less certain.
4. **1.1** monthly report and **1.3** insight feed. These give the most new insight.
5. **4.1** charges found, **2.1** small payments, **7.2** savings rate. Quick, and useful at once.
6. **3.1** recurring payments, then **3.2** forecast and **3.3** free to spend.

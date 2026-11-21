# Budget and personal-finance apps: unique features and dashboards

Research for penniwise. Written 2026-11-20.

## How to read this

- Each app has: positioning, unique features, dashboard layout, small UX details, and licence or hosting where it matters.
- "Unique" means things most other apps do not do. Basics such as categories, budgets and charts are listed once, in [Common baseline](#common-baseline).
- Every claim comes from the source URLs listed under each app. Vendor pages are marketing. Reviews are often affiliate content. Treat both with care.
- Many vendors do not publish their dashboard layout in words. When a source does not describe the layout, this file says so. It does not guess.
- No personal data is in this file.

## Contents

1. [Commercial apps](#1-commercial-apps)
2. [Indian apps](#2-indian-apps)
3. [Open-source apps](#3-open-source-apps)
4. [Common baseline](#common-baseline)
5. [Unique ideas worth stealing for penniwise](#unique-ideas-worth-stealing-for-penniwise)
6. [Dashboard patterns](#dashboard-patterns)
7. [Things to avoid](#things-to-avoid)

---

## 1. Commercial apps

### YNAB (You Need A Budget)

**Positioning.** Zero-based envelope budgeting. You decide what money is for before you spend it.

**Unique features**
- **Age of Money.** The average number of days between earning money and spending it. It uses your most recent cash outflows. YNAB says 30 to 50 days means you live on last month's money. It stalls when you pay mostly by credit card, because it is cash-based.
- **Targets** on each category, and **Category Templates**.
- **Loan planner.** It shows how much interest and time each extra payment saves.
- **Reflect tab.** Spending Breakdown (categories by share, and it flags categories with more inflow than outflow, which helps with reimbursements), Income v Expense, Net Worth, Age of Money. Reports export as CSV or TSV.
- **Assigned in Future Months.** It shows how close you are to funding next month in full.
- Offline use, and YNAB Together (one subscription for up to six people). No ads.

**Dashboard (Home tab), in order**
1. Greeting and plan name.
2. Gift icon. It also holds a switch to **hide the amounts** in your plan when you share the screen.
3. Pinned categories ("Top Priorities"), with quick add, move money and edit target.
4. Current Goal: one category target with progress.
5. Month summary: Total Targets, Assigned, Underfunded, Spent.
6. Assigned in Future Months, with a pie and a check mark when complete.
7. "For You" content (podcasts, blog posts).

Each section collapses. Sections do not reorder.

**Small UX details.** Hide-amounts switch for screen sharing. Collapsible home sections. The mobile Income vs Spending view is a fixed six-month snapshot.

**Sources:** https://www.ynab.com/features · https://support.ynab.com/en_us/spotlight-BkdHBZUokg.md · https://support.ynab.com/en_us/reflect-in-ynab-B1GJsrWkj · https://support.ynab.com/en_us/age-of-money-H1ZS84W1s.md · https://www.ynab.com/blog/what-is-the-ideal-age-of-money

### Monarch Money

**Positioning.** The most common "Mint replacement". Aggregation, budgets, goals and a partner view.

**Unique features**
- **Flex budgeting** (the default). Fixed costs (rent, insurance, subscriptions) and non-monthly costs (annual fees) go to the side. You watch one "flex number" for variable spending. Category budgeting is the other mode.
- Searchable transaction list where you **mark rows as reviewed**.
- Recurring detection, a bill calendar and a cash-flow view (per reviews).
- Partner collaboration at no extra cost.

**Dashboard.** A set of widgets: getting-started guide, credit score, budget, net worth, income vs expenses, recent transactions, recurring, investments. Press "Customize" (top right on web, bottom on mobile). Then remove cards or drag them to a new order.

**Small UX details.** One "flex number" instead of twenty category bars. Reviewers say budget accuracy depends on cleaning categories early.

**Sources:** https://www.monarch.com/ · https://help.monarch.com/hc/en-us/articles/360058127551-Customize-Your-Dashboard · https://www.experian.com/blogs/ask-experian/monarch-money-review · https://www.cnbc.com/select/monarch-money-budgeting-app-review/

### Copilot Money

**Positioning.** Polished Apple-first app. Its strength is the review workflow and a "free to spend" pace.

**Unique features**
- **Transaction fixes list.** The assistant proposes fixes (wrong category, refund not matched). You accept or dismiss each fix.
- **Budget rebalancing.** It spots shifts (less fuel, more transit) and proposes new category amounts. One "Rebalance" press applies them.
- **Instructions.** Standing tasks, for example "tag all trip expenses".
- **Ask about any item.** A button on a transaction, account or category: "Why did my bill increase?"
- **Rollovers.** Unspent budget carries forward.
- Recurring list with totals paid and still to pay. Custom category colours and emoji.

**Dashboard, in order**
1. **Dashboard graph.** Spending this month against budget, with a "Free to Spend" figure. A dotted line shows the ideal pace. A solid line shows actual pace. Recurring items still expected this month are left out of the chart.
2. **To Review.** New imported transactions that you did not mark as reviewed. Edit or mark reviewed in place.
3. **Budgets.** Trending categories and what is left in each.
4. **Upcoming.** Expected recurring charges. Horizontal scroll.
5. **Net This Month.** Month-to-date income vs spending, compared with last month to the same day.
6. Referral card.

**Small UX details.** Month-to-date compared with the same day last month, not with the full last month. Pace line instead of a plain progress bar.

**Sources:** https://www.copilot.money/ · https://help.copilot.money/en/articles/6045480-dashboard-tab-overview · https://9to5mac.com/2026/01/01/copilot-money-brings-clarity-to-your-finances-now-on-the-web/

### Rocket Money

**Positioning.** Subscription finder and canceller, with budgets added.

**Unique features**
- Finds recurring subscriptions for free. Premium **cancels them for you** (Cancellation Assistant).
- **Bill negotiation concierge** for phone, cable and insurance bills. You pay 35 to 60 percent of first-year savings, only on success.
- Automated savings ("Autopilot"). Credit report and score alerts.
- Pay-what-you-think pricing for Premium.

**Dashboard.** Reviews say: account balances (total and each), recent transactions, upcoming bills, and a running **"Left for spending"** figure. Recurring charges come off that figure. iOS widgets show bills, payments and paydays for the next week.

**Sources:** https://www.rocketmoney.com/ · https://www.cnbc.com/select/rocket-money-review/ · https://help.rocketmoney.com/en/articles/9217610-rocket-money-widgets · https://www.thepennyhoarder.com/budgeting/rocket-money-review/

### Simplifi (Quicken)

**Positioning.** Spending plan plus forecast.

**Unique features**
- **Spending Plan.** Income minus bills and subscriptions gives what is left, and also a **daily amount**.
- **Projected Cash Flow.** Account balances projected up to 12 months ahead. It flags a shortfall early.
- **Watchlists.** A limit on any category, payee or tag, tracked through the month. Lighter than a full budget.
- Reminders from detected bills. Savings goals with the needed monthly amount. Investment returns (time-weighted and money-weighted).

**Dashboard (from screenshot captions).** Account balances and net worth, with a chart of which accounts moved net worth. Spending Plan donut (Available, Bills, Planned, Goals, Other) with the daily allowance. Spending by category. Projected Cash Flow line chart with a "Today" marker. Investments.

**Sources:** https://www.quicken.com/products/simplifi/ · https://community.simplifimoney.com/discussion/16265/feedback-and-suggestions-for-simplifi-from-a-new-user-multiple-features

### Mint (shut down in 2024)

**Positioning.** The free, ad-funded aggregator that most of these apps now replace.

**What people miss.** Coverage of the shutdown says the big loss is **budgets and upcoming bills**. Credit Karma, which took Mint users, kept spending and net-worth tracking only. One user said "Budgets? All the different views on spending? All gone." Reddit had no consensus on a free replacement.

**Lesson for penniwise.** People lost years of data and habits when a free cloud service closed. A local app with open data files does not have that risk.

**Sources:** https://www.nerdwallet.com/finance/news/mint-app-closing-what-it-means-how-to-pick-a-new-budget-service · https://www.cnbc.com/2023/11/07/budgeting-app-mint-is-shutting-down-users-are-disappointed.html · https://marketplace.org/2024/02/23/miss-mint-heres-how-business-reporters-budget

### PocketGuard

**Positioning.** "One number" budgeting for people who overspend.

**Unique features**
- **Leftover** (earlier name: "In My Pocket"). Expected income minus bills, savings goals and budgets. It sits at the top of the dashboard. Example from a review: about $65 a day with 20 days left.
- Goals come off the number at once. A category turns red when you overspend.
- Debt payoff plan (avalanche or snowball) with a target date.
- Subscription alerts before renewal.

**Dashboard.** The Leftover number is at the top (NerdWallet). Sources do not describe the rest.

**Known problem.** One reviewer's Leftover number started negative because of the app's own miscalculation. A single headline number must be right, or users stop trusting it.

**Sources:** https://www.experian.com/blogs/ask-experian/pocketguard-budgeting-app-review/ · https://www.nerdwallet.com/finance/learn/pocketguard-app-review · https://www.thepennyhoarder.com/budgeting/pocketguard-review/ · https://www.ajc.com/news/pocketguard-review-5-things-to-know-about-the-budgeting-tool/CP275HF3W5DSZPVVSKKVONML2I

### Goodbudget

**Positioning.** Digital paper envelopes. Shared by a household.

**Unique features.** Envelope budgeting that a household shares and syncs. Debt payoff tools. Manual entry is the core use.

**Dashboard.** The site has no text description. Screenshots show the list of envelopes on mobile and a spending report on web.

**Sources:** https://goodbudget.com/

### EveryDollar (Ramsey)

**Positioning.** Zero-based budget tied to the Ramsey "Baby Steps" method.

**Unique features.** Every rupee (dollar) gets a line before the month starts. Paycheck planning by payday and bill due dates (premium). Split transactions. Free plan is manual entry.

**Dashboard.** The home image shows the month's **margin** (money not yet planned), Baby Step progress, debt payoff, tips, a video and live chat.

**Sources:** https://www.ramseysolutions.com/ramseyplus/everydollar · https://everydollar.help.ramseysolutions.com/hc/en-us/articles/28552350100621-Duplicate-Transactions

### Emma (UK)

**Positioning.** UK aggregator with subscriptions and payday budgets.

**Unique features.** Puts subscriptions and bills apart from daily spending. **Budgets synced to payday** instead of the calendar month. Rolling budgets, merchant budgets. Web dashboard as well as mobile.

**Problems.** Which? reports that subscription tracking and payday budgets moved behind the paid plan. Trustpilot users say some subscriptions are not detected and notifications lag.

**Sources:** https://apps.apple.com/gb/app/id1270062373 · https://www.finder.com/uk/budgeting/emma-review · https://www.trustpilot.com/review/emma-app.com?page=10

### Spendee

**Positioning.** Wallets you can share for a household or a trip.

**Unique features.** Shared wallets, where every member sees the same numbers. Budgets show a **daily allowance** and days left. Receipt photo fills amount, date and category.

**Dashboard (from screenshots).** Total balance with split by wallet type (savings, bank, card, cash). Spending by category with percent share. Recent payments with the source account. Budget view: available, per-day allowance, days left.

**Sources:** https://www.spendee.com/

### Wallet by BudgetBakers

**Positioning.** Broad European aggregator. Many banks, many languages.

**Unique features.** You choose which charts appear on the dashboard. Planned payments with due dates and reminders. A REST API and an **MCP integration for AI assistants**.

**Problems.** A user says the forecast does not use planned payments. The developer agreed. An iOS widget kept showing a planned payment that was already paid. Most bad reviews are about bank sync breaking.

**Sources:** https://budgetbakers.com/ · https://www.finder.com/uk/budgeting/wallet-budgetbakers-review · https://budgetbakers.com/5-ways-wallet-now-makes-financial-data-useful/

### Money Manager (Realbyte)

**Positioning.** Popular manual-entry ledger app in Asia, including India.

**Unique features**
- **Credit-card settlement model.** A card account has a billing account, a settlement (statement) date and a payment date. The app builds the billing cycle. Overdue amounts show in grey. Pay with one "Pay" button, or set automatic payment on the due date. Early part-payments work.
- **Calendar view** of daily, weekly and monthly spending.
- Double-entry booking for savings, insurance, loans and property. Photo attachments.

**Problem.** A 2025 user asks for an **April-to-March financial-year view**. The app does not have it. This matters for Indian users.

**Sources:** https://www.realbyteapps.com/ · https://help.realbyteapps.com/hc/en-us/articles/360043392253-How-to-settle-credit-card-payments · https://apps.apple.com/us/app/id560481810

### Toshl Finance

**Positioning.** Playful, tag-first, many currencies.

**Unique features.** Several tags on each entry (tags matter more than categories). About 200 currencies, with each account in its own currency. **Tag bubbles**: each tag is a bubble sized by its share of monthly spending. "Monster" tips (two a day on the free plan).

**Sources:** https://apps.apple.com/us/app/toshl-finance-best-budget/id921590251 · https://fusioncharts.com/blog/personal-finance-apps-with-amazing-dashboards-part-2-toshl-finance/

### Lunch Money

**Positioning.** Web-first app for power users, many currencies, with a developer API.

**Unique features.** Rules engine. Multi-currency with totals in your home currency. **Query tool** (Analytics) to ask questions of your spending. Developer API. Split and **group** transactions (several rows shown as one). Colour-coded tags. CSV import. A **calendar** of daily income, spending and cash flow.

**Dashboard.** The features page has no text description of the overview.

**Sources:** https://lunchmoney.app/features

### Tiller

**Positioning.** Your bank feeds go into your own Google Sheets or Excel file, every day.

**Unique features**
- Daily bank feed into a spreadsheet you own. You can change any formula.
- **AutoCat.** It only applies rules you write. It does not guess.
- **Foundation Template.** One dashboard sheet: top 10 income sources, top 10 spending sources, budget, net worth.
- **"Hello, Money" daily email.** Every morning: latest transactions and balances across all accounts.

**Sources:** https://tiller.com/features/ · https://robberger.com/tiller-money-review/ · https://www.moneycrashers.com/tiller-review/

---

## 2. Indian apps

### Walnut, now axio

**Positioning.** India's first well-known SMS-based expense tracker.

**Unique features.** Reads bank SMS on the phone. Finds spends, bills and travel bookings. Expense tracking is still free.

**Problem.** A 2026 review says the app now pushes its loan and BNPL products harder than the tracker.

**Sources:** https://getfinny.app/blog/sms-expense-tracking-app · https://androbranch.blogspot.com/2022/04/blog-post_04.html

### Fold

**Positioning.** Indian money app built on the RBI **Account Aggregator** framework. No SMS or e-mail scraping.

**Unique features**
- Bank data through Account Aggregator, with OTP consent.
- Colour-coded labels: **incoming, outgoing, invested**. A **cumulative cash** chart.
- Recurring reminders on a calendar.
- **Share a bank statement** with a password and a link that expires.
- **Cmd+K** search on web. Search by merchant. Filters by direction, tag and time ("today", "this week", "this month").

**Dashboard**
- iOS home: Total Balance widget (total in rupees, small trend line, one pill per account). Bank Accounts widget (name, logo, number, balance, last three transactions). Each widget has its own settings.
- Web, three columns: left is a calendar with recurring reminders. Centre is the cumulative-cash widget (30-day trend) above bank cards, each with copy and download-statement buttons. Right is recent transactions with merchant, amount, time and category.

**Sources:** https://fold.money/

### INDmoney

**Positioning.** Indian net-worth and investing app ("Mint for Indians", per a reviewer).

**Unique features.** Net worth from demat, bank, mutual-fund folios and more, through depositories and Account Aggregators. **Family view**: combined family net worth, plus a view of one member. Each member keeps a separate login. Goals against the net-worth path. Credit-card bill tracking.

**Sources:** https://www.indmoney.com/networth/family-accounts · https://www.indmoney.com/networth · https://www.indmoney.com/features/track-credit-card-bills

### ET Money

**Positioning.** Mutual funds, insurance and loans, with an SMS expense tracker.

**Unique features.** Category record of spending built from transaction SMS. Mutual-fund suggestions from a risk profile. Personal loans.

**Sources:** https://india.entrepreneur.com/finance/4-best-money-and-investment-management-apps/341918 · https://en.wikipedia.org/wiki/ET_Money

### Jupiter

**Positioning.** Neo-bank app with spending insights and "Pots".

**Unique features.** Insights combine Jupiter and linked outside accounts. Jupiter says insights **exclude self-transfers** between your own accounts. Pots for saving.

**Problems (forum users).** Pot transfers inflate "money out" in Insights. One user says the manual checking makes Insights pointless. Categorising a pot payment is clumsy.

**Sources:** https://community.jupiter.money/t/revamped-spends-tracking-on-jupiter/43196 · https://community.jupiter.money/t/cannot-get-all-expense-in-one-panel-including-pots-spend/56831 · https://community.jupiter.money/t/all-things-pots-on-jupiter/56832

### CRED (bill features)

**Positioning.** Credit-card bill payment with rewards.

**Unique features**
- Automatic due-date reminders before each bill.
- **Detects hidden charges** on cards and **alerts on duplicate transactions** (store listing).
- "Smart statements" that explain how you use each card.
- Optional read access to e-mail, to read bill amounts and due dates from statement e-mails (one third-party source).

**Sources:** https://apps.apple.com/in/app/cred-credit-cards-payments/id1428580080 · https://yourstory.com/2018/12/app-friday-kunal-shah-cred · https://www.stashfin.com/blogs/paying-credit-card-bill-via-cred-pros-cons

### Money View (Moneyview)

**Positioning.** Loans app that started as an SMS money manager.

**Unique features.** Reads financial SMS after permission. Updates reports, bank balances, account summaries and bills.

**Sources:** https://moneyview.in/loan-insights/best-money-management-apps-in-india

### Kuvera (relevant for the later portfolio tab)

**Positioning.** Direct mutual funds with tracking.

**Unique features.** **Tax harvesting** helps you book up to ₹1.25 L of long-term capital gain each year inside the exemption. Import outside holdings from a **CAS** (CDSL or NSDL consolidated account statement). Family accounts under one login.

**Sources:** https://apps.apple.com/app/id1329701793 · https://kuvera.freshdesk.com/support/solutions/folders/82000604770

---

## 3. Open-source apps

### Actual Budget

**Positioning.** Local-first envelope budgeting. Free and open source. **Licence: MIT.**

**Self-hosting.** Docker image, PikaPods (about $2 a month), Fly.io, or desktop apps for Windows, macOS and Linux. Works offline. Syncs in the background. Optional **end-to-end encryption**, so the server cannot read your data. Bank sync through GoCardless (EU/UK) and SimpleFIN (US/Canada).

**Unique features**
- **Rules made from your behaviour.** When you rename a payee or set a category, Actual writes a rule for you. You can edit it later.
- **Automatic rule ranking**, from least to most specific. Three **stages**: `pre`, `default`, `post`.
- Rule conditions: `is`, `contains`, `matches` (regex), `one of`. Fields include **imported payee** (the raw bank text, kept forever) and **amount (inflow)** / **amount (outflow)**.
- **Schedules.** Expected transactions, one-off or repeating. A `~` before the amount marks an approximate amount (utility bills).
- **Reconciliation.** Enter the bank balance. The tool shows the difference. Clear rows until the difference is zero. Then the cleared rows get a **lock icon**, so you do not change them by accident.
- **Reports dashboard of cards**: net worth, cash flow, spending analysis, a **markdown text widget** (for headings and notes), summary card, **calendar card** (daily income and expense).

**Sources:** https://github.com/actualbudget/actual · https://actualbudget.org/ · https://github.com/actualbudget/docs/blob/master/docs/budgeting/rules/index.md · https://github.com/actualbudget/docs/blob/master/docs/schedules.md · https://github.com/actualbudget/docs/blob/master/docs/accounts/reconciliation.md · https://github.com/actualbudget/docs/blob/master/docs/reports/index.md

### Firefly III

**Positioning.** Self-hosted double-entry finance manager. It does not contact outside servers unless you ask. **Licence: AGPL-3.0.**

**Self-hosting.** Own server, Docker or Kubernetes. A separate Data Importer. REST API for most of the app. Two-factor login. Any currency.

**Unique features**
- **Rule groups** with ordered rules. **Strict** (all triggers) or not (any trigger). Triggers can be inverted. "Stop processing" stops later rules or later triggers. An expression engine for complex actions.
- **Subscriptions with a min and max expected amount.** The average goes into charts. A **"skip"** field handles "every third month". When you create a subscription, Firefly opens a pre-filled rule to link future rows to it.
- **Piggy banks** for saving goals. A rule action can move a transfer into a piggy bank.
- Webhooks.

**Dashboard.** The front page has a subscriptions box: expected average amount against amount already paid. Charts and income/expense reports.

**Sources:** https://github.com/firefly-iii/firefly-iii · https://github.com/firefly-iii/docs/blob/main/docs/docs/how-to/firefly-iii/features/rules.md · https://github.com/firefly-iii/docs/blob/main/docs/docs/how-to/firefly-iii/finances/subscriptions.md

### Maybe Finance

**Positioning.** Ruby on Rails finance and wealth app. **Archived on 2025-07-27.** Final release v0.6.0. **Licence: AGPL-3.0.** "Maybe" is a trademark, so forks must use another name.

**Sources:** https://github.com/maybe-finance/maybe

### Sure (community fork of Maybe Finance)

**Positioning.** "The personal finance app for everyone (by everyone)." Active fork of Maybe. Monthly releases for more than a year. About 16,700 GitHub stars (2026-11-20). **Licence: AGPL-3.0.**

**Self-hosting.** Docker guide in `docs/hosting/docker.md`. One-click on Render, PikaPods and Hostim. Clients: browser, macOS app (Tauri, experimental), mobile app, API, and LLM agents (MCP).

**Unique features (from release notes)**
- **Spending vs normal** (v0.7.6). Compares spending with your own history. A category treemap plus a ranked list of what went up and what went down. Open a category to see the rows behind the change.
- **Token-free Bayes classifier** (v0.7.6). A local category guesser trained on your history. You can test it, inspect it and tune it. Merchant matching and the classifier take part in the **ordered rules list**. Drag rules to order them, with "stop processing".
- **Bills area** (v0.7.5). Overview and calendar views, custom repeat intervals, an **Income plan** that groups bills by pay period, and **calendar feeds**.
- **Loan accounts** (v0.7.5–0.7.6). Amortisation schedule, variable rates, principal/interest split, projected payoff date.
- **Insights feed** (v0.7.3). Proactive notes about meaningful changes.
- **Money In / Out** widget. Net-worth chart tooltip with breakdown. **Transfers can include bank charges.** Merchant merging.
- `/plan` area (v0.7.4). Budgets and goals together, envelope-style like YNAB. Passkey login.
- AI assistant that answers questions. Simple AI (OpenAI-compatible) or external AI through MCP.
- Dashboard widgets can be **hidden**. Accounts can be dragged into your order (v0.7.6).

**Dashboard.** The README screenshot shows two columns: cashflow, net worth, spending and outflows, beside the AI assistant panel.

**Sources:** https://github.com/we-promise/sure · https://sure.am · https://github.com/we-promise/sure/releases (v0.7.3 to v0.7.6) · https://github.com/we-promise/sure/discussions/2878

### GnuCash

**Positioning.** Classic desktop double-entry accounting for people and small firms.

**Unique features.** Cheque-book register with splits, cleared and reconciled states. Scheduled transactions with a **"since last run" assistant at start-up**. Reconciliation against statements. **Import matching that finds duplicates** during file import. OFX import, HBCI for German banks. Invoices, A/R and A/P. Optional SQLite, MySQL or PostgreSQL back end.

**Licence.** GPL (the repo shows NOASSERTION). Desktop only.

**Sources:** https://www.gnucash.org/features.phtml · https://github.com/Gnucash/gnucash

### HomeBank

**Positioning.** Simple desktop finance app, GPL.

**Unique features.** Auto-assignment rules for payee and category. Budget per category, monthly or yearly. **Vehicle cost report** with fuel consumption. **Duplicate finder.** Cash-flow forecast from scheduled transactions. Cheque numbers from two cheque books.

**Sources:** https://www.gethomebank.org/en/features.php

### KMyMoney

**Positioning.** KDE desktop double-entry finance manager for non-accountants. Goals: ease of use, familiarity, accuracy.

**Note.** The KDE site gives no detailed feature or home-page description that this research could read.

**Sources:** https://kmymoney.org/ · https://github.com/KDE/kmymoney

### Money Manager Ex (MMEX)

**Positioning.** Fast desktop and mobile finance app on SQLite. **Licence: GPL-2.0.**

**Unique features.** **Portable**: runs from a USB stick without install. Open SQLite file with optional **AES encryption**. Nested categories without limit. Several tags on each split. Budget and **cash-flow forecast**. Custom SQL reports from a shared report repository.

**Sources:** https://github.com/moneymanagerex/moneymanagerex

### Budget Zen

**Positioning.** Very simple end-to-end-encrypted budgets and expenses. PWA. **Licence: AGPL-3.0.**

**Status.** **No longer maintained.** The repo is archived. You can still self-host with Docker Compose. JSON export is the same across all versions.

**Sources:** https://github.com/BrunoBernardino/budgetzen-web

### ezBookkeeping

**Positioning.** Light self-hosted bookkeeping for home servers, NAS and Raspberry Pi. **Licence: MIT.** Go binary or Docker. SQLite, MySQL or PostgreSQL.

**Unique features**
- **Customisable overview layout.** PWA. Dark mode.
- **Very wide import list**: CSV, Excel, OFX, QFX, QIF, IIF, Camt.052/053, MT940, GnuCash, Firefly III, Beancount. **Custom column mapping, rules and scripts** for CSV and Excel.
- Text and receipt-image recognition (AI). AI chart generation. MCP and an agent skill.
- Two-level accounts and categories. Image attachments. Location with maps. Multi-timezone.
- **App lock with PIN or WebAuthn.** Login rate limits. OIDC.

**Sources:** https://github.com/mayswind/ezbookkeeping · https://ezbookkeeping.mayswind.net/features/

### Cashew

**Positioning.** Polished Flutter budget app (Android, iOS, web). **Licence: GPL-3.0.** The author does not take outside contributions. penniwise already syncs to Cashew.

**Unique features**
- **Custom budget periods** (daily, weekly, any length). **"Added" budgets**: only rows you add count toward that budget (useful for a trip).
- **Transaction types with behaviour**: upcoming, subscription, repeating, debt (borrowed), credit (lent).
- **Remembered titles**: a title you used before maps to its category and pops up as you type.
- **Customisable home screen** and widgets.
- **App links** that create a transaction with pre-filled fields, used for automation.
- Biometric lock. Google Drive backup.

**Sources:** https://github.com/jameskokoska/Cashew · https://cashewapp.web.app/faq.html#automation

### Akaunting

**Positioning.** Online accounting for small businesses and freelancers (Laravel, Vue). It has an app store of modules. It is not a personal budget app, so it is **not relevant** for penniwise beyond invoices.

**Sources:** https://github.com/akaunting/akaunting

### Beancount and Fava

**Positioning.** Plain-text double-entry accounting. Fava is its web interface. **Fava licence: MIT.**

**Unique features (Fava)**
- **Query** with Beancount Query Language. Two-column results show as a line chart or a **treemap**. Export to CSV, XLSX or ODS.
- **Up-to-date indicators.** A coloured dot on each account shows whether the last entry is a passing or failing **balance check**. A **grey dot** flags an account that was not updated recently.
- **Drag a file onto an account or a journal row** to store it as a document.
- Source editor with autocomplete. Add-transaction form. Filters set by URL (`/jump`, `/toggle`). Export the filtered entries.

**Sources:** https://github.com/beancount/fava/blob/main/src/fava/help/features.md · https://github.com/beancount/fava

### Ledger and hledger-web

**Positioning.** Plain-text accounting with CLI, TUI and web interfaces. **hledger licence: GPL-3.0.**

**Unique features (hledger-web).** Starts a local server on `127.0.0.1:5000`. General Journal, newest first. Sidebar (`s`) with the account tree and balances. Account register with **running total and a chart of that total**. Add form (`a`) with account autocomplete. Query box using hledger's query language. Keyboard help on `?`. Read-only mode for sharing.

**Sources:** https://hledger.org/web.html · https://github.com/simonmichael/hledger

### Paisa (Indian)

**Positioning.** Personal finance manager on top of the Ledger text format, made for Indian users. **Licence: AGPL-3.0.**

**Manifesto.** Data ownership (open text format, easy to move), privacy (no tracking; only price look-ups leave the machine), longevity (self-contained app).

**Unique features**
- **Prices for Indian mutual funds, NPS funds and stocks.** Manual prices for a house or a car.
- **Import templates** that turn CSV, Excel and **PDF statements** into Ledger entries.
- **Credit cards** configured with credit limit, `statement_end_day`, `due_day`, network, last four digits and expiry. Paisa shows the amount due, due date and **credit limit used**.
- **Recurring** from a `; Recurring: Rent` tag on a posting. The page shows upcoming and **recently missed** items. Bills calendar for the month.
- **Sheets**: a notepad calculator with full access to your ledger. Example: home-loan EMI.
- **Analysis** opens mutual funds into the securities they hold, by industry and rating.
- Goals (when you reach a target at your savings rate), allocation targets, capital gains and tax pages, retirement planning.

**Sources:** https://paisa.fyi/ · https://github.com/ananthakumaran/paisa (docs/reference/credit-cards.md, recurring.md, sheets.md, analysis.md, budget.md, docs/manifesto.md)

### Wallos

**Positioning.** Self-hosted subscription tracker. **Licence: GPL-3.0.** PHP and SQLite, bare metal or Docker.

**Unique features**
- Subscriptions with categories, currencies and sort options.
- **Notifications by e-mail, Discord, Pushover, Telegram, Gotify and webhooks** before a payment is due. Separate **cancellation reminders**.
- **Logo search** on the web for each subscription.
- Weekly "store total yearly cost" job for statistics.
- AI recommendations through ChatGPT, Gemini, OpenRouter, **local Ollama** or any OpenAI-compatible API. OIDC login.

**Sources:** https://github.com/ellite/Wallos

### Ghostfolio

**Positioning.** Open-source wealth and portfolio tracker. **Licence: AGPL-3.0.** Docker. PWA.

**Unique features.** Return on Average Investment, including dividends, for Today, WTD, MTD, YTD, 1Y, 5Y and Max. **Static analysis of portfolio risks.** **Zen Mode** (hides the numbers and noise). An MCP endpoint with access tokens.

**Sources:** https://github.com/ghostfolio/ghostfolio

---

## Common baseline

Almost every app has these. penniwise already has most of them.

- One list of transactions from all accounts, with search and filters.
- Categories, often with sub-categories, and tags.
- Monthly budgets per category with progress bars.
- Recurring and subscription detection, with upcoming bills.
- Spending by category (donut or bar) and income vs expense over months.
- Net worth over time.
- Split transactions.
- Simple rules for payee or category.
- CSV import and export.
- Dark mode. Mobile app or PWA.
- Goals or savings targets.

---

## Unique ideas worth stealing for penniwise

Ranked by fit and value against effort. Effort: **S** = a day or two, **M** = about a week, **L** = more.

| # | Idea | From | Why it fits penniwise | Effort |
|---|------|------|-----------------------|--------|
| 1 | **Account freshness dots.** A dot on each bank and card: green when the last fetch reconciled, red when the balance check failed, grey when not fetched for N days. | Fava up-to-date indicators | penniwise fetches each bank by hand (QR or OTP). The user needs to see which bank is stale or broken at a glance. It also shows principle 2 ("numbers you can trust"). | S |
| 2 | **REVIEW count and queue on the dashboard.** "7 to review" with inline name, category and mark-reviewed. | Copilot To Review, Monarch reviewed flag | penniwise already has a reviewed flag. Putting the count first matches the daily job: "what still needs a look". | S |
| 3 | **Rules made from your edits, with ranking and stages.** When the user renames or categorises a row, offer "do this for all `SWIGGY*`". Keep the raw bank text as "imported payee". Order rules from general to specific, with `pre` and `post` stages and "stop processing". | Actual rules, Firefly rule groups, Sure ordered rules | Indian bank narrations (`UPI/…/…`, `POS …`) are noisy. Rules from edits cut the naming work in long desktop sessions. | M |
| 4 | **Local category guesser (Bayes, no AI service).** Suggest a category from the user's own history. Show it as a suggestion, not a fact. | Sure token-free Bayes classifier | Private by construction: runs on the machine, no tokens, no cloud. It helps with rows that no rule matches. | M |
| 5 | **Free-to-spend pace line.** Month spend against a dotted "ideal pace" line. Leave out bills still expected this month. Compare month-to-date with the same day last month. | Copilot dashboard graph and Net This Month | Gives one honest glance answer on the phone. It fits a small monospace sparkline. Comparing to the same day avoids false alarms. | S |
| 6 | **Card bill depth: statement day, due day, limit used, fee and duplicate alerts.** Flag late fees, finance charges, GST on fees, forex mark-up and same-amount duplicates on the statement. | Paisa credit cards, CRED hidden charges, Realbyte settlement | Credit-card bills are a core penniwise screen. Indian card statements carry these charges. The data is already local. | M |
| 7 | **Subscriptions with an expected range and approximate amounts.** Store min and max, show `~₹1,450`, support "every 3 months" with skip, and show "missed" when an expected charge does not come. | Firefly subscriptions, Actual `~` schedules, Paisa recently-missed | penniwise has a Recurring drawer. Ranges stop false alarms for electricity and phone bills. "Missed" catches a failed auto-debit. | S |
| 8 | **Spending vs normal.** For each category, this month against the user's own median. Ranked list of biggest rises and falls. Click to see the rows. | Sure "Spending vs normal" | Needs no budget setup. Works from history only. A ranked text list suits the dense look better than a treemap. | M |
| 9 | **Reconcile and lock.** When a fetched running balance matches the bank, lock those rows. Show a lock glyph. Unlock needs a confirm. | Actual reconciliation, GnuCash reconciled state | penniwise already reconciles running balances. Locking protects checked history from accidental edits. | S |
| 10 | **Indian financial-year views (April to March).** FY switch on summaries and exports. | Realbyte user complaint | Indian tax and statements use the FY. Most apps miss it. | S |
| 11 | **Cash-flow forecast to next salary.** Balance line from today to the next salary date, using bills due and recurring items. Flag a shortfall. | Simplifi Projected Cash Flow, HomeBank, MMEX | Card due dates and EMIs cluster in India. A 30-day look-ahead is enough. Keep it short and simple. | M |
| 12 | **Hide amounts / privacy mode.** One key blurs every amount for screen sharing or use in public. | YNAB hide amounts, Ghostfolio Zen Mode | penniwise is used on the phone in public. It is cheap to add. | S |
| 13 | **Calendar strip.** One month as a row of day cells: spend intensity per day, with bill due dates and salary marked. | Actual calendar card, Lunch Money, Fold, Realbyte | Shows bill timing and spend spikes in one line. A text heat-strip suits monospace. | S |
| 14 | **Self-transfers and card payments never count as spending.** Show a small "excluded: ₹X in transfers" note under totals. Let transfers carry a bank charge. | Jupiter complaint, Sure transfers with charges | penniwise detects transfers. Showing what was excluded builds trust. | S |
| 15 | **Local push notifications.** Bill due, fetch failed, new rows to review. Send through ntfy, Gotify, Telegram or a webhook that the user hosts. | Wallos notifications, Tiller daily e-mail | Works from the user's own machine. Keep it opt-in, and send no amounts unless the user turns that on. | M |
| 16 | **Command palette (Ctrl+K).** Jump to account, category, bill, or action ("Fetch HDFC"). | Fold Cmd+K, hledger-web keys | Fits the keyboard-first desktop sessions. | S |
| 17 | **Group rows.** Show several rows as one (a split bill, an order with a partial refund). | Lunch Money transaction groups | penniwise links refunds. Groups give a general version of this. | M |
| 18 | **Plain-text export (Ledger or Beancount).** One command writes a journal file. | Paisa manifesto, Fava, hledger | Data ownership and longevity. The Mint shutdown shows why. Also lets power users use Fava or Paisa on the same data. | M |
| 19 | **Flex number.** Split spending into fixed, non-monthly and flex. Show only the flex number on the phone. | Monarch flex budgeting | A good fit if budgets come later. Fixed items are already known from Recurring. | M |
| 20 | **Notepad calculator over your data.** For example `swiggy this fy`, or an EMI formula. | Paisa Sheets | Powerful for tech users. Large to build well. Keep it for later. | L |

**Ideas noted but not recommended**
- **Age of Money (YNAB).** It is cash-based. It stalls when most spending goes on credit cards, which is common for penniwise users.
- **Logo search on the web (Wallos).** It sends merchant names to an outside service. That breaks "nothing leaves the machine". Use local initials in ring avatars instead.
- **Bill negotiation and cancellation concierge (Rocket Money).** Needs a company and a service. Out of scope.
- **Cloud AI assistant (Sure, Copilot).** Only consider a local model (Ollama, as Wallos allows), and only behind developer mode.

---

## Dashboard patterns

### Patterns seen

1. **Single headline number first.** PocketGuard Leftover, Rocket Money "Left for spending", EveryDollar margin, Monarch flex number, Simplifi daily amount. Strong on the phone. It fails badly when the number is wrong.
2. **Ordered fixed feed.** Copilot (graph, To Review, Budgets, Upcoming, Net This Month) and YNAB Home (pinned, goal, month summary, next month). One column. Each section has one job. Sections collapse but do not move.
3. **User-built widget grid.** Monarch, Wallet, Cashew, ezBookkeeping, Sure (hide widgets). Flexible. It needs setup, and it tends toward the card-grid look.
4. **Report-card board.** Actual reports (net worth, cash flow, spending, calendar, markdown text). This is an analysis page, not a daily home.
5. **Three-column desktop.** Fold web (calendar | cumulative cash and banks | recent transactions). Good use of wide screens.
6. **Ledger-first.** hledger-web and Fava: account tree with balances on the side, journal in the centre, a running-total chart on the account page. Dense, keyboard-driven, text-first.
7. **Spreadsheet dashboard.** Tiller Foundation: top 10 income, top 10 spend, budget, net worth as tables.

### Recommended dashboard for penniwise

Use pattern 2 (an ordered fixed feed) on the phone. Use pattern 5 (three columns) on wide screens. Use the text density of pattern 6. Use no cards and no shadows. Use terse capital labels, tonal chips and monospace columns, as in the widget.

Phone order: one column, top to bottom. Desktop: three columns.

```
NOV 2026                                    FY 26-27  [h] hide ₹
──────────────────────────────────────────────────────────────────
ACCOUNTS                      as of        status
HDFC  sav  ●  ₹ 1,23,456     2h ago       reconciled
AXIS  cc   ●  ₹   -18,200    1d ago       reconciled
SBI   sav  ●  ₹    45,010    9d ago       stale  → fetch
ICICI cc   ●  ₹    -6,540    3h ago       balance mismatch ₹120
                                           [F] fetch all
──────────────────────────────────────────────────────────────────
MONTH            spent ₹ 42,310 / pace ₹ 38,000   ▁▂▃▅▆▇  +11%
                 vs same day Oct ₹ 39,870 · excl. transfers ₹ 60,000
──────────────────────────────────────────────────────────────────
REVIEW  7        [r] start
  18 Nov  UPI/SWIGGY/…        -₹   412   food?   ✓
  18 Nov  POS AMAZON          -₹ 2,199   ?       ✓
──────────────────────────────────────────────────────────────────
BILLS                        due     amount     flags
AXIS  cc   stmt 08 Nov       28 Nov  ₹ 18,200   late fee ₹0
ICICI cc   stmt 15 Nov       03 Dec  ₹  6,540   dup? 1
──────────────────────────────────────────────────────────────────
UPCOMING  next 14 days
  21 Nov  ~₹ 1,450  electricity      22 Nov  ₹ 649  phone
  01 Dec   salary                    05 Dec  ₹ 12,000  SIP
──────────────────────────────────────────────────────────────────
CHANGED vs normal                   this mo   usual
  food & dining        ▲ ₹ 3,100    8,400     5,300
  fuel                 ▼ ₹   900    1,600     2,500
──────────────────────────────────────────────────────────────────
DAYS  1 · · ▪ ▪ · ■ · · ▪ · · ■ ▪ · · ▪ ■ ·   (spend per day, bills ◆)
──────────────────────────────────────────────────────────────────
RECENT  (unified list continues)
```

The amounts above are made up and only show the layout.

**Rules for this dashboard**
- Every number shows where it came from. Bank-read numbers are plain. Worked-out numbers say "worked out" or carry a small mark.
- Sections have a fixed order. A user can collapse a section, as in YNAB. Do not build a drag-and-drop grid for version 1.
- Each section is one line of label, then dense rows. Use right-aligned amounts with Indian digit grouping.
- Wide screens: left column ACCOUNTS and BILLS, centre MONTH, REVIEW and RECENT, right column UPCOMING, CHANGED and DAYS. This follows Fold's layout.
- The first screen on the phone answers the product's three questions: what moved (MONTH, RECENT), what is owed (BILLS, UPCOMING), and what needs a look (REVIEW, stale accounts).

---

## Things to avoid

- **A headline number that is wrong.** PocketGuard's Leftover started negative for one reviewer. Show the parts of any single number, and do not show it when the inputs are stale.
- **Self-transfers and card payments counted as spending.** Jupiter users complained that pot transfers inflate "money out". Simplifi users report double counting from unclear transfer rules.
- **Duplicates from pending rows and overlapping imports.** Rocket Money, EveryDollar and others have help pages for this. Detect duplicates on fetch (GnuCash and HomeBank do this) and say so.
- **Silent sync failure.** A blog describes half a month of missing rows with no warning. Always show the last fetch time and the result for each bank.
- **Moving features behind a paywall later.** Emma moved subscriptions and payday budgets to the paid plan. Not a risk for penniwise, but do not hide core features behind developer mode.
- **Turning a tracker into a sales channel.** axio now pushes loans. ET Money and Money View sell loans and funds. penniwise must show no offers.
- **Cloud lock-in and shutdown.** Mint and Budget Zen (cloud) closed. Maybe Finance was archived. Keep data in open files and offer a plain-text export.
- **A forecast that ignores planned items.** Wallet users found the forecast does not use planned payments. A forecast must use the bills and recurring items the app already knows.
- **Widgets that show stale state.** A Wallet widget kept showing a paid bill. Refresh after every save.
- **No financial-year view.** A Realbyte user asked for April to March. Indian users need it.
- **Clumsy category edits for special rows.** Jupiter users must go back to categorise a pot payment. Allow inline edits everywhere a row appears.
- **Setup-heavy budgets.** Monarch reviewers say accuracy depends on early category clean-up. Give value from history (spending vs normal) before asking for budgets.
- **Sending private data out for small features.** Logo look-ups, cloud AI and price feeds leak data. Paisa's manifesto lists the one data flow that leaves the machine. penniwise should list its own outbound calls in the same way.

---
version: 1
slug: "web-src-routes-page-svelte"
primary_target: "web/src/routes/+page.svelte"
related_targets: ["web/src/routes/transactions/+page.svelte","web/src/routes/bills/+page.svelte","web/src/routes/accounts/+page.svelte"]
---

Scope: penniwise v2 — app shell + Home dashboard, Transactions, Bills, Accounts, Settings (web/src/routes/**). Phone keeps the single-column feed. Mode: Operate.
Audience and job: tech-comfortable Indian users self-hosting penniwise; first job: every bank and card transaction in one place, then bills, review, categories.
Pins from the user (2026-11-20): "same UI" meant inspiration only; new UI that uses big screens well and looks great on small screens; inspired by Cashew; chosen in a question round: Cashew-style app (left navigation rail, Home dashboard, Transactions list + detail panel) and Cashew-like modern style (sans text, mono amounts, rounded tonal surfaces, coloured category circles, dark and light). Code-led (no image generation).

## Direction contract
THESIS: a calm Material-You-like money app where the big screen earns its width: a dashboard of tonal cards and a three-pane ledger; it refuses the widget's single 600px column on desktop and refuses glossy fintech hero gradients.
OWN-WORLD: ground #0f1012, surfaces #17181b / #1f2125, text #ececee, amber seed #f0a33a with a tonal container #3a2a12; debit #ef7a72, credit #5cc26e, pending #e2b24f; light theme with the same roles. Figtree for text, JetBrains Mono (Nerd) for amounts and category glyphs; cards radius 14px (v3), controls 8–12px, chips full pill; category circles are the category colour at 24% with the glyph in colour; no card shadows (elevation only on dialog, tooltip, toast); the user's principle 11 (solid drawing) is a one-step tonal lift on clickable items only (KPI tiles, rows, buttons).
STORY: open Home, read the month (spent, pace vs last month, net), see bills due and accounts freshness, jump into Transactions by a day, a category or the review queue; fix a row in the side panel.
FIRST VIEWPORT (v3, dense, 2026-11-20): rail at left with Ctrl K hint and fetch-all at its foot; a KPI strip of month switcher + 8 figures (spent, in, net, refunded, to pay, credit used, cash, to review) across the top; then a 12-column grid: Spending chart + day heat strip (7) beside the Bills table (5); Recent/To review table (7) beside Accounts and Categories tables (5); Top payees under Recent. 34px table rows, 14px card radius, 12px gaps; Home fits one 1440x900 screen to the Recent table.
FORM: user-pinned canon, no roll. Roll waiver in the user's words (2026-11-20 question round): big screen "Cashew-style app (Recommended)" and style "Cashew-like modern (Recommended)"; v3 pin: "a dashboard if possible make it in a manner i see a lot of data in a small area". Seed key: none (concept-seed 5dc1c291 ran and was not used).
Signature interaction: the spending chart's hover cursor with a dot riding the running-total curve and a day/so-far/last-month tooltip, linked to the heat strip; clicking a day, category, payee or review row lands on Transactions with that filter. Motion follows the 20 UX/animation principles (press squash, wind-up before fetch spin, view transitions between pages, spring toasts on an arc, count-up KPIs, review badge pulse, tick pop, login shake, staging on the ledger, Ctrl K palette), all off under reduced motion.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

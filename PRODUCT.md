# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Svelte 5 + SvelteKit (`adapter-static`, SPA) in `web/`, served by a Rust `axum` binary in `server/`. Data comes from the Python `txdb` package over SQLite. See `FEATURES.md` §1.4 and `ROADMAP.md`.

## Users

Tech-comfortable people in India who can install Python and uv, and who hold accounts or cards with HDFC, Axis, SBI or ICICI. Each person runs pennywise on their own PC and opens it there and on their phone (home LAN, installed PWA). The owner is one of these users and also has personal features behind developer mode.

## Product Purpose

First job: see every transaction from every bank and card in one unified place. Then, in the same visit: check what the credit-card bills ask for and when, name and categorise new rows, mark them reviewed, and see where the month's money went by category.

Success: a person opens pennywise, fetches their banks, and within a minute knows what moved, what is owed, and what still needs a look, without opening any bank site.

## Positioning

Self-hosted and private: bank logins and data never leave the user's machine. It reads the banks directly through local fetchers (QR or OTP login on the user's own device), and checks its own numbers (running balances reconciled, transfers between own accounts detected, refunds linked), so totals are trustworthy.

## Operating Context

- Daily or every few days: open, press Fetch all, scan a QR or type an OTP, then scan RECENT.
- On the phone: quick look at the month summary, bills and new rows; snap a bill photo.
- On the desktop: longer sessions naming, categorising and reviewing rows with the keyboard.
- The incumbent tool is the `home.transactions` Omarchy bar widget; pennywise replaces it and keeps its look.

## Capabilities and Constraints

- Feature reference: `FEATURES.md` (do not edit). Scope and phases: `ROADMAP.md`.
- One user per install. No cloud, no multi-user.
- Money is integer paise in the database; Indian digit grouping everywhere.
- Personal features (Cashew sync and later ones) sit behind developer mode, unlocked by 7 taps on the version in About.
- Bank support is limited to the existing fetchers: HDFC, Axis, SBI, ICICI.

## Brand Commitments

- Name: **pennywise** (lower case).
- UI v2 (user, 2026-11-20): the widget was inspiration only. A new Cashew-inspired app: left navigation rail and dashboard on big screens, the single-column feed on phones; sans text with monospace amounts, rounded tonal surfaces, coloured category circles, dark and light. Minimal, functional, responsive.

## Evidence on Hand

- Real data on the owner's PC: about 543 transactions and 49 receipts (`txdb snapshot`). Never ship it in screenshots or demos.
- No testimonials, users or benchmarks exist; do not invent any.

## Product Principles

1. One unified list first: every bank and card, newest first, one look.
2. Numbers you can trust: show where a figure comes from, and say "worked out" when it is not read from the bank.
3. Private by construction: nothing leaves the machine.
4. Fast enough to feel instant on a phone.
5. Calm by default: colour only for money direction and state.

## Accessibility & Inclusion

Full keyboard operation on desktop (as in the widget), visible focus, touch targets of at least 44 px on phones, WCAG AA contrast, reduced motion respected.

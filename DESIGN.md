---
name: pennywise
description: "A calm, Cashew-inspired money app, dense on big screens: a KPI strip, flat tonal cards and compact tables; a single feed on the phone."
colors:
  graphite-ground: "#0c0d0f"
  graphite-surface: "#16171a"
  graphite-raised: "#212328"
  graphite-sunken: "#08090a"
  chalk-text: "#ececee"
  amber-seed: "#f0a33a"
  on-amber: "#1d1305"
  amber-container: "#3a2a12"
  amber-container-hover: "#46331a"
  amber-text: "#f6c27d"
  debit-coral: "#ef7a72"
  credit-leaf: "#5cc26e"
  pending-gold: "#e2b24f"
  debit-container: "#3b1f1d"
  credit-container: "#1b3321"
  dim-1: "#b3b5bc"
  dim-2: "#a3a5ad"
  dim-3: "#9b9da5"
  dim-4: "#92949c"
  track: "#2b2d32"
  mark-note: "#6aa9ff"
  mark-refund: "#b48cff"
  scrim: "rgb(0 0 0 / 0.55)"
  fill-normal: "rgb(236 236 238 / 0.04)"
  fill-hover: "rgb(236 236 238 / 0.07)"
  fill-selected: "rgb(236 236 238 / 0.12)"
  fill-pressed: "rgb(236 236 238 / 0.16)"
  border-normal: "rgb(236 236 238 / 0.16)"
  separator: "rgb(236 236 238 / 0.08)"
  chip: "rgb(236 236 238 / 0.06)"
  chip-hover: "rgb(236 236 238 / 0.1)"
  row-selected: "rgb(240 163 58 / 0.12)"
  focus-ring: "rgb(240 163 58 / 0.9)"
typography:
  headline:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 700
    lineHeight: 1.2
  kpi-lead:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "22px"
    fontWeight: 700
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  figure:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 700
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  title:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 700
    lineHeight: 1.4
  body:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.4
  card-title:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 700
  table-cell:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    fontFeature: "tnum"
  meta:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
  label:
    fontFamily: "Figtree, ui-sans-serif, system-ui, sans-serif"
    fontSize: "11px"
    fontWeight: 600
  amount:
    fontFamily: "PW Mono, JetBrainsMono Nerd Font, ui-monospace, monospace"
    fontSize: "13px"
    fontWeight: 700
    letterSpacing: "-0.01em"
    fontFeature: "tnum"
rounded:
  tag: "8px"
  control: "10px"
  field: "12px"
  card: "14px"
  row: "16px"
  palette: "18px"
  dialog: "28px"
  full: "999px"
spacing:
  s-1: "4px"
  s-2: "8px"
  s-3: "12px"
  s-4: "16px"
  s-5: "20px"
  s-6: "24px"
  s-8: "32px"
  gutter: "28px"
  page-max: "1480px"
components:
  card:
    backgroundColor: "{colors.graphite-surface}"
    rounded: "{rounded.card}"
    padding: "12px 16px 16px"
  card-title:
    textColor: "{colors.dim-1}"
    typography: "{typography.card-title}"
    height: "28px"
  kpi-tile:
    backgroundColor: "{colors.graphite-surface}"
    textColor: "{colors.chalk-text}"
    padding: "10px 14px"
  kpi-tile-hover:
    backgroundColor: "{colors.graphite-raised}"
  table-header:
    textColor: "{colors.dim-3}"
    typography: "{typography.label}"
    padding: "0 8px"
    height: "26px"
  table-row:
    textColor: "{colors.chalk-text}"
    typography: "{typography.table-cell}"
    padding: "0 8px"
    height: "34px"
  table-row-hover:
    backgroundColor: "{colors.fill-hover}"
  button-tonal:
    backgroundColor: "{colors.chip}"
    textColor: "{colors.chalk-text}"
    rounded: "{rounded.card}"
    padding: "0 16px"
    height: "40px"
  button-tonal-hover:
    backgroundColor: "{colors.chip-hover}"
  button-primary:
    backgroundColor: "{colors.amber-container}"
    textColor: "{colors.amber-text}"
    rounded: "{rounded.card}"
    padding: "0 16px"
    height: "40px"
  button-primary-hover:
    backgroundColor: "{colors.amber-container-hover}"
  segmented:
    backgroundColor: "{colors.chip}"
    rounded: "{rounded.control}"
    padding: "2px"
  segmented-item:
    textColor: "{colors.dim-1}"
    rounded: "{rounded.tag}"
    padding: "0 10px"
    height: "28px"
  segmented-item-on:
    backgroundColor: "{colors.graphite-surface}"
    textColor: "{colors.chalk-text}"
  chip:
    backgroundColor: "{colors.chip}"
    textColor: "{colors.chalk-text}"
    rounded: "{rounded.full}"
  chip-active:
    backgroundColor: "{colors.amber-container}"
    textColor: "{colors.amber-text}"
    rounded: "{rounded.full}"
  search-field:
    backgroundColor: "{colors.graphite-surface}"
    textColor: "{colors.chalk-text}"
    rounded: "{rounded.full}"
    padding: "0 16px 0 42px"
    height: "46px"
  rail:
    backgroundColor: "{colors.graphite-sunken}"
    width: "88px"
  rail-item-active:
    backgroundColor: "{colors.amber-container}"
    textColor: "{colors.amber-text}"
    rounded: "{rounded.row}"
    width: "56px"
    height: "32px"
  command-palette:
    backgroundColor: "{colors.graphite-raised}"
    textColor: "{colors.chalk-text}"
    rounded: "{rounded.palette}"
    padding: "8px"
    width: "560px"
  command-item-on:
    backgroundColor: "{colors.amber-container}"
    textColor: "{colors.amber-text}"
    rounded: "{rounded.control}"
    padding: "9px 12px"
  txn-row:
    textColor: "{colors.chalk-text}"
    rounded: "{rounded.row}"
    padding: "8px 12px"
    height: "60px"
  txn-row-selected:
    backgroundColor: "{colors.row-selected}"
  status-tag:
    textColor: "{colors.pending-gold}"
    rounded: "{rounded.tag}"
    padding: "2px 7px"
  tooltip:
    backgroundColor: "{colors.graphite-raised}"
    rounded: "{rounded.control}"
    padding: "6px 10px"
  dialog:
    backgroundColor: "{colors.graphite-raised}"
    rounded: "{rounded.dialog}"
    padding: "24px"
---

# Design System: pennywise

## v3 direction: bolder (2026-11-27)

This section overrides older values below where they differ.

- **Idea:** a confident ledger. One loud thing per page (the headline figure), everything else calm and quiet. Hierarchy comes from size and weight, not colour.
- **Type scale (px):** label 11 (uppercase, 0.06 to 0.08em tracking, `--t-label`), xs 12, sm 13, md 15 (card titles, 750 weight, `--fg`), lg 18, xl 24, 2xl 32 (page titles, 800, -0.03em), display `clamp(34px, 3.4vw, 52px)` (`--t-display`, one per page, 800, -0.035em, text face with tabular digits). Amounts in rows and tables stay monospace (`.num`).
- **Colour roles:** neutrals carry the page. Amber `--accent` marks the active place (rail and tab pill are solid amber with `--on-accent` icons), the primary action (`.btn.primary`, the rail Fetch button) and the hero wash. Red and green only for money direction and state. No other hues except category circles and marks.
- **Surfaces:** ground `--bg` darker than before; cards `--surface` with a 1px inset hairline `--line`; `--raised` for hover, sheets and popovers; the rail and tab bar sit on `--surface`. `.card.hero` adds `--hero-wash` (soft amber gradient). One hero card per page at most.
- **Radii:** `--radius-sm` 10, `--radius` 14, `--radius-card` 20, `--radius-lg` 28 (sheets), `--radius-pill` for buttons, tabs, tags and chips.
- **Spacing:** 4px scale `--s-1` to `--s-12`. Page gutter `--page-pad`, gap between sections `--section-gap`. Cards pad 16/20/20; hero cards 20/24/24.
- **Controls:** `--ctl-h` 40px (44px on touch). Buttons are pills: `.btn`, `.btn.primary`, `.btn.ghost`. Status pills: `.pw-tag` with `.debit`, `.credit`, `.accent`.
- **Tables:** 38px rows, uppercase 11px column labels, 8px meter bars.
- **Motion:** unchanged tokens (`--t-fast` 120ms to `--t-xslow` 360ms, `--ease-out`, `--ease-spring`). Motion confirms; it never decorates. Reduced motion removes movement.
- **Density:** desktop stays dense in tables and lists; the gain in size goes to page heads, card titles and the headline figure only.
- **Page primitives:** `.pw-page` (centred, max `--page-max`), `.pw-head` (title row with actions), `.eyebrow` (context above a title or figure), `.pw-title`, `.display`.

## Overview

**Creative North Star: "The Quiet Ledger, Dense"**

pennywise v3 keeps the calm, Material-You-like world of v2 and packs it tight. Graphite surfaces sit in tonal steps on a near-black ground. One amber seed marks what is current, selected or actionable. Coral and green speak only about money direction, and gold only about things still pending. Everything else is grey.

The big screen now shows a lot of data in a small area. Home opens with a strip of eight figures and a month switcher, then a 12-column grid of flat cards that hold compact tables: bills, recent rows, accounts, categories and top payees, with the spending chart and its day heat strip at the top left. Home fits one 1440 by 900 screen down to the Recent table. Transactions stays a three-pane ledger, and the phone keeps its single feed.

Figtree carries every word and every large figure. JetBrains Mono (the Nerd Font build, loaded as "PW Mono") carries table and row amounts and the category glyphs, so figure columns line up. Cards are flat, 14px round and 12px apart. Motion is short and purposeful, built on the user's 20 UX and animation principles, and all of it turns off under reduced motion. The world refuses a single narrow column on the desktop and refuses glossy fintech hero gradients. Dark is the reference theme; light uses the same roles.

**Key Characteristics:**
- Density first on big screens: a KPI strip of at most eight figures, 34px table rows, 12px gaps.
- Tonal layering (sunken, ground, surface, raised) instead of shadows on cards.
- One amber seed, used as a tonal container for active and primary states.
- Colour on money only: debit coral, credit green, pending gold.
- Figtree for words and big figures, mono for table amounts and category glyphs.
- Short motion (120, 180, 240ms) that settles with an ease-out-quint curve, off under reduced motion.
- A Ctrl+K command palette for the less frequent actions.

## Colors

A graphite tonal ramp with a single warm amber seed and three money signals; the light theme maps the same roles onto warm off-white.

### Primary
- **Amber Seed** (`amber-seed`): the focus ring, the text caret, the selection tint, the spending line and its hover dot, the hot chart bar, the heat strip cells (four steps at 25%, 45%, 70% and 100%), the review badge, the credit-used meter and the one-shot flash and pulse. A thin signal, never a large fill.
- **Amber Container** (`amber-container`, hover `amber-container-hover`) with **Amber Text** (`amber-text`): the tonal pair for every active or primary state: the current rail item, active chips, primary buttons, the fetch button, the selected command in the palette, card-title links and the count beside a card title.
- **On Amber** (`on-amber`): text set on a solid amber fill (the rail badge, a checked box).

### Secondary
- **Debit Coral** (`debit-coral`) and **Debit Container** (`debit-container`): money out, spend above last month's pace, a bill due within three days, a failed fetch, the bill-due dot under a heat cell, the error activity bar.
- **Credit Leaf** (`credit-leaf`) and **Credit Container** (`credit-container`): money in, spend below last month's pace, a fresh account, a reviewed tick.
- **Pending Gold** (`pending-gold`): pending and uncertain states, and credit use from 30% to 50%.

### Tertiary
- **Note Blue** (`mark-note`) and **Refund Violet** (`mark-refund`): the small stroke marks in a ledger row that show a note or a linked refund. Marks only, never fills.

### Neutral
- **Graphite Ground** (`graphite-ground`): the page.
- **Graphite Sunken** (`graphite-sunken`): the navigation rail and inset areas such as the fetch log.
- **Graphite Surface** (`graphite-surface`): cards, KPI tiles, the ledger list, the detail panel, the search field and the selected segment.
- **Graphite Raised** (`graphite-raised`): the one-step hover lift on clickable tiles, inputs inside cards, bank logos, tooltips, the command palette and dialogs.
- **Chalk Text** (`chalk-text`): primary text.
- **Dim 1 to Dim 4** (`dim-1` to `dim-4`): four secondary greys, all at least 4.5:1 on the surface. Dim 1 for card titles and values, Dim 2 for metadata and sub-lines, Dim 3 for table headers, KPI labels and hints, Dim 4 for placeholders and the last-month chart line.
- **Track** (`track`): empty heat cells and the empty part of bars and meters.
- **Fills** (`fill-normal`, `fill-hover`, `fill-selected`, `fill-pressed`), **Chip** (`chip`, `chip-hover`), **Separator** (`separator`) and **Border** (`border-normal`): translucent chalk overlays, so states read the same on every surface. The separator draws the table rules and the 1px joins between KPI tiles.
- **Row Selected** (`row-selected`): an amber tint for the selected or current ledger row.

### Named Rules
**The Calm Ledger Rule.** Colour is for money direction and state only. If a hue is not amber (current or action), coral, green or gold (money and state), or a category colour inside its circle or its share bar, it is grey.

**The Tonal Container Rule.** Active and primary states use the amber container with amber text. Solid amber fills are limited to small marks: the badge, a checked box, the chart line, bars, meters and heat cells.

**The Same Roles Rule.** Light and dark themes change values, never roles. A new colour is a new token in both themes, or it does not ship.

## Typography

**Display and Body Font:** Figtree (with ui-sans-serif, system-ui, sans-serif)
**Mono Font:** PW Mono, the JetBrains Mono Nerd Font build (with JetBrainsMono Nerd Font, ui-monospace, monospace)

**Character:** a rounded, friendly geometric sans for all language, with a precise mono that turns every amount column into a ledger.

### Hierarchy
- **Headline** (700, 24px): page titles.
- **KPI Lead** (700, 22px, tabular, -0.02em): the Spent figure, first in the KPI strip. One per screen.
- **Figure** (700, 18px, tabular, -0.02em): the other KPI figures. The Bills page shows its totals at 20px and 28px, and the detail panel its amount at 26px, all in the same Figtree tabular setting.
- **Title** (700, 15px): the month name in the switcher and section titles in Settings. Ledger row names use 15px at 600.
- **Body** (400, 14px, 1.4): settings rows, panel copy, the command list.
- **Card Title** (700, 13px, Dim 1): the title row of every Home card, 28px tall.
- **Table Cell** (400, 13px, tabular digits): every table cell. Names in a cell take 600.
- **Meta** (400 to 500, 12px, Dim 2): sub-lines in cells, the date and account columns, limit lines.
- **Label** (600, 11px, Dim 3): table headers, KPI labels and chart legends. KPI sub-lines use the same size in Dim 2.
- **Amount** (PW Mono 700, 13px in tables and 15px in ledger rows, tabular, -0.01em): every amount below figure size.
- **Phone feed sizes** are written in dp (1dp = 1.3px at the default scale, 1.15px small, 1.5px large): caption 10dp, body 12dp, subtitle 12.5dp, title 14dp.

### Named Rules
**The Two Voices Rule.** Words are set in Figtree, always. Mono is limited to amounts below 18px, category glyphs, keyboard key caps (the palette's Esc, the rail's Ctrl K hint) and code or log text. A heading, label or button in mono is a defect.

**The Big Figure Rule.** A figure at 18px or larger uses Figtree with tabular digits and -0.02em tracking. Mono gives the comma a full cell, so large amounts read with gaps.

**The Plain Copy Rule.** Labels, headings, table headers and buttons are in sentence case ("To review", "Credit used", "More filters"). One figure has one name everywhere ("This cycle" for the open statement amount). Use a period or a comma where a dash or a parenthesis would go.

## Layout

One centred page width (1480px max) with a 28px side gutter on every app page. Spacing comes from a 4px scale (4, 8, 12, 16, 20, 24, 32px).

- **Phone and narrow windows (below 900px):** a single feed column, at most 560px wide and centred, with 12px side padding and safe-area insets. No rail.
- **App layout (900px and wider):** an 88px navigation rail on the sunken tone at the left, sticky at full height; content fills the rest up to the page width.
- **Home (dense):** 16px above, then the KPI strip, then a 12-column grid, 12px between everything. Above 1180px: Spending (7 columns) beside Bills (5); Recent (7) beside a side column of Accounts over Categories (5); Top payees (7) under Recent while the side column runs on. At 1180px and below: Spending across all 12, Bills (6) beside the side column (6), then Recent and Top payees across all 12. Cards in a row align to the top; Spending and Bills stretch to the taller one.
- **KPI strip:** the month switcher plus eight tiles in one row; at 1360px and below the strip wraps to five columns.
- **Transactions:** three panes above 1240px (260px filters, the fluid list, a 320 to 400px detail panel) with 20px gaps; at 1240px and below the filters pane hides. The panes fill the viewport height and scroll on their own.
- **Bills and Accounts:** auto-fill card grids (340px and 320px minimum) with 18px gaps. **Settings:** two card columns (1.3fr and 1fr) with 16px gaps.
- **Rhythm inside a card:** 12px above, 16px at the sides and below, 8px under the 28px title row.

### Named Rules
**The One Width Rule.** Every app page uses the same page width and gutter. A page does not invent its own max-width.

**The Glance Rule.** The KPI strip holds no more than eight figures (Miller's law). A ninth figure goes into a card, not into the strip.

## Elevation & Depth

The system is flat at rest. Depth comes from tonal steps: sunken rail, ground, surface cards and tiles, raised inputs, palette and dialogs. A clickable tile or item shows depth only on hover, as one tonal step up to the raised tone with a 1px rise. Shadows appear only on layers that float above the page.

### Shadow Vocabulary
- **Float** (`box-shadow: 0 12px 40px rgb(0 0 0 / 0.45), 0 2px 8px rgb(0 0 0 / 0.3)`; light theme `0 12px 40px rgb(0 0 0 / 0.14), 0 2px 8px rgb(0 0 0 / 0.08)`): the chart tooltip, the command palette and the login dialog.
- **Toast** (`box-shadow: 0 6px 24px rgb(0 0 0 / 0.35)`): toasts at the foot of the screen.
- **Sheet** (`box-shadow: 0 -12px 40px rgb(0 0 0 / 0.45)`): the phone filter bottom sheet, which rises from the bottom edge.
- **Cut-out ring** (`box-shadow: 0 0 0 2px <surface below>`): a 2px ring in the colour of the surface behind a small dot or badge, so it reads as cut out from its icon. The chart's hover dot uses a 3px ring of amber at 25%.

### Named Rules
**The Flat Card Rule.** Cards, KPI tiles, tables, rows, panes and the rail never cast a shadow, and a card never lifts as a whole. If an element does not float over other content, it gets depth from its tone.

**The Solid Drawing Rule.** Principle 11 is a one-step tonal lift on clickable items only: `.lift-on-hover` moves the item 1px up and changes its fill to the raised tone in 120ms. Clickable table rows tint with fill-hover instead. A card is never the clickable item.

## Shapes

Soft and nested; radius grows with the element. 7 to 8px for tags, the month and row-action buttons, tabs and segment items; 10px for tooltips, the segmented track, "More filters" and palette items; 12px for phone controls and toasts; 14px for cards, the KPI strip, buttons, inputs and bank logos; 16px for ledger rows, rail pills and the activity bar; 18px for the command palette; 28px for dialogs. Chips, the search field and category circles are full pills or circles. Bars and meters are thin rounded tracks (4 to 8px tall, radius half the height), and heat cells are 14px tall with a 3px radius. Borders are rare: table rules and section separators in the separator tone, a transparent 1px input border that turns amber on focus, and a 1.5px border on the review tick.

## Components

### Cards / Containers
- **Corner Style:** 14px.
- **Background:** graphite surface on the graphite ground.
- **Shadow Strategy:** none, and no hover lift (see The Flat Card Rule).
- **Border:** none.
- **Internal Padding:** 12px above, 16px at the sides and below.
- **Title row:** 28px tall, 13px at 700 in Dim 1, with a quiet sub-line or legend and an amber-text link (13px, 600) at the right. A count sits beside a title as a small amber-container pill.

### KPI Strip (signature)
- One rounded band (14px) of surface tiles joined by 1px separator gaps, clipped as one shape.
- The month switcher at the left: two 28px icon buttons with an 8px radius around the month name (15px, 700) under a "This month" label.
- Eight tiles, each a label (11px, 600, Dim 3), a figure (18px; the lead Spent at 22px) and an optional sub-line (11px, Dim 2) or a 4px meter. Pace sub-lines turn coral above last month and green below.
- Tiles that link take the Solid Drawing lift on hover. Figures count up to a new value in 240ms.

### Data Table
The core of the dense desktop.
- Full card width, collapsed borders, 13px with tabular digits.
- **Header:** 26px tall, 11px at 600 in Dim 3, left-aligned, a separator rule below.
- **Rows:** 34px tall, 8px side padding (none at the outer edges), a separator rule between rows and none after the last.
- **Figures:** right-aligned in their own column, in mono, one precision per column (rupees without paise, whole percents, day counts).
- **Names:** one growing column truncates with an ellipsis; other cells never wrap. Small category circles (20 to 22px) and bank marks (10 to 12px) sit inline before a name.
- **In-cell bars:** a 6px track with a coloured fill, at least 40px wide.
- **States:** clickable rows tint with fill-hover in 120ms and open Transactions with that filter.

### Spending Chart and Heat Strip (signature)
- A 132px chart: an amber running line (2.25px) over a 12% amber area, last month as a dashed Dim 4 line, daily bars in a 22% chalk tint.
- On hover, a thin cursor line, a 10px amber dot that rides the running-total curve, and a raised tooltip (10px radius, Float shadow) with the day, the total so far and last month. The tooltip flips to the side away from the curve point.
- Under the chart, a heat strip of one 14px cell per day in four amber steps, with future days at 35% and a 4px coral dot under a day with a bill due. A cell grows to 1.4 times its height on hover. A click on a day or a cell opens Transactions on that day.

### Buttons
- **Shape:** gently rounded (14px), 40px minimum height, 16px side padding, 14px at 700.
- **Primary:** amber container with amber text; hover steps to the amber container hover tone.
- **Ghost:** the chip tint with chalk text.
- **Icon buttons:** 26 to 28px squares with an 8px radius, Dim 1 icon, fill-hover on hover; a hit box widens the target to 40px.
- **Fetch (rail foot):** a 52px amber-container square with a 16px radius.
- **Press:** pressable buttons squash to scale(0.96, 0.94) and spring back.
- **Disabled:** opacity 0.3 to 0.45.

### Chips and Segmented Controls
- **Chips (phone feed):** full pill, borderless, the chip tint, caption size, 26dp tall (36px on touch). Active chips take the amber container with amber text at 700.
- **Segmented control (filters pane):** a chip-tinted track with 2px padding and a 10px radius; 28px items at 12px, 600, in Dim 1. The selected item takes the surface tone and chalk text.
- **Tabs in a card title:** 13px at 700 in Dim 2 with an 8px radius; the current tab takes fill-selected and chalk text.

### Filters Pane
- The common filters stay visible: date (a month stepper and All, This month, 30 days), direction and review. The rest (transfers, status, accounts, amount) sit under a 32px "More filters" toggle (Hick's law). A 6px amber dot on the toggle shows that a hidden filter is on, and an active hidden filter keeps the group open.
- Amount fields accept 1.5k, 2l and 1cr.

### Inputs / Fields
- **Style:** graphite raised fill, 14px radius, 42px tall, transparent 1px border, Dim 4 placeholder, amber caret.
- **Search:** a 46px full-pill field on the surface tone, with an 18px stroke magnifier inset 14px from the left.
- **Focus:** the border turns amber. Keyboard focus on any control shows a 2px amber ring, offset 2px.

### Navigation
- **Rail (900px and wider):** 88px wide, sunken tone, the app mark at the top, five items (Home, Transactions, Bills, Accounts, Settings), a Ctrl K hint and the fetch button at the foot. Each item is a 56 by 32px pill with a 22px stroke icon over a 12px label at 600.
- **States:** Dim 2 at rest, fill-hover on the pill on hover, amber container and amber text on the pill when current, with the label in chalk.
- **Signals:** an amber count badge with on-amber text for rows to review, which pulses once when the count grows, and a coral dot for an unpaid card bill.
- **Phone:** no rail; the feed header carries navigation.

### Command Palette
- Ctrl+K (or Cmd+K) opens a 560px raised dialog with an 18px radius and the Float shadow, 12% from the top, over the scrim.
- A 46px borderless input at 16px with an Esc key cap, a separator, then up to nine commands: go to a page, fetch a bank, review rows, open a category for this month, switch theme, or search transactions for the typed text.
- Each command is 14px with a Dim 3 hint at the right. The selected command takes the amber container and amber text. Arrow keys move, Enter runs, Esc closes.

### Ledger Row
- A 40px category circle, the name (15px, 600) with small stroke marks, a Dim 2 meta line (13px), and the amount in mono at the right.
- 16px radius, 60px minimum height. Hover tints with fill-hover, press with fill-pressed, and the selected row takes the row-selected amber tint. With a row open, the other rows step back to 72% opacity.
- Reviewed and closed rows drop to 55% opacity. A 7px amber dot marks a new row.

### Category Circle
- A circle filled with the category colour at 24% over the surface, with the glyph at 80% of the colour, sized at 45% of the circle. Sizes: 40px in ledger rows, 20 to 22px in tables.
- Rows without a category use the neutral chip fill with a coral or green direction mark. Transfers use amber.

### Status Tags and Bars
- **Tags:** 11px at 700, 7 to 8px radius, 2px by 7px padding, lower-case state text in its tone on its own 15 to 18% tint.
- **Bars:** a track-coloured rounded bar with a coloured fill; the category stack is an 8px segmented bar with 2px gaps above the Categories table. Credit use is green below 30%, gold to 50%, coral from 50%.

### Toasts and Dialogs
- **Toasts:** ground-toned, 12px radius, a 1px border (coral for an error, green for success), the Toast shadow. They enter in 240ms on a short arc from below left.
- **Login dialog:** raised, 28px radius, 24px padding, the Float shadow, a blurred scrim. OTP boxes are 46 by 56px mono figures; a wrong code shakes the form.

### Motion
Motion follows the user's 20 UX and animation principles (the 12 animation principles plus the UX laws) and lives in `lib/motion.ts`, the motion tokens and the motion library in `tokens.css`. It is rich but quick: routine changes take 150 to 300ms, and only four authored moments run longer (400 to 700ms). No motion ever blocks a tap.
- **Durations:** xfast 90ms (press down), fast 120ms (hover, colour, exits), mid 180ms (scrims, fades), slow 240ms (entrances, pops, count-up), xslow 360ms (sheets, glides, list rises), hero 560ms (the four authored moments). Exits run at about two thirds of their entrance.
- **Curves:** ease-out (`cubic-bezier(0.16, 1, 0.3, 1)`) to enter, ease-exit (`cubic-bezier(0.4, 0, 1, 1)`) to leave, ease-in-out to move, settle for keyframe overshoot, and the spring (`--ease-spring`, a `linear()` curve with about 4% overshoot) for anything that glides or springs. `springOut` is the same spring in JS.
- **Library:** `rise`, `sheet`, `popIn`, `fadeQuick` (Svelte transitions); `glide` (one pill moves between the active tab, rail item or segment); `drawPath` (a stroke draws itself); `tweenArray` / `lerpArrays` (charts morph between months); `revealTheme` (the theme spreads as a circle from the button); `.stagger-in` with `--i` (a list rises one by one, capped at 8 steps of 28ms); `.enter` (content replaces a skeleton); `.arrive` (a row from a fetch slides in and glows); `.bump` (a value changed in place); `.fold` (accordion by grid rows, never by height); `firstTime(key)` so entrances play once per visit.
- **Authored moments:** the bill slip prints out; the charts draw in and morph between months; the theme switch spreads from the pressed control; new rows arrive after a fetch.
- **Feedback:** press squash (`use:press`) on every control; pop, flash, pulse, shake (`replay`); count-up figures (`use:countUp`).

### Named Rules
**The Overshoot Rule.** Overshoot lives in keyframes or in the one spring curve (about 4%), never a bounce or elastic curve.

**The Once Rule.** Entrances (list rises, chart draws, the bill print) play the first time a thing is seen in a visit, not on every re-render or filter change. Changes after that morph or glide.

**The Still Screen Rule.** Under reduced motion nothing moves: durations go to 0, view transitions skip, count-up shows the end value, draws appear complete. Opacity changes that carry meaning stay as short fades (the accordion, the glide pill, Svelte transitions).

## Do's and Don'ts

### Do:
- **Do** put dense data in tables with 26px headers and 34px rows, and right-align every figure in its own column at one precision.
- **Do** keep cards flat at a 14px radius with 12px gaps on Home.
- **Do** give only clickable tiles and items the one-step tonal lift (1px up, raised tone, 120ms).
- **Do** set every figure of 18px or more in Figtree with tabular digits, and every smaller amount in mono.
- **Do** write labels and headings in sentence case, and give each figure one name everywhere.
- **Do** use the motion tokens (90 to 360ms, 560ms only for the four authored moments), the spring for glides, and play entrances once.
- **Do** turn every effect off under reduced motion.
- **Do** keep the common filters visible and put the rest under "More filters".
- **Do** send less frequent actions through the Ctrl+K palette.
- **Do** draw UI icons as inline SVG strokes (1.8 to 2px, round caps and joins) in `currentColor`, and keep Nerd Font glyphs inside category circles.
- **Do** keep touch targets at 44px or more on phones, and widen small desktop icon buttons to a 40px hit box.

### Don't:
- **Don't** lift, scale or shadow a card on hover.
- **Don't** put a shadow on a card, tile, table, row, pane or the rail.
- **Don't** put more than eight figures in the KPI strip.
- **Don't** mix precisions in one column.
- **Don't** use a bounce or back timing curve, or a one-shot effect longer than 300ms.
- **Don't** use dashes or parentheses as sentence punctuation in UI copy.
- **Don't** set words in mono; mono is for amounts, category glyphs, key caps and code or log text.
- **Don't** add hues beyond amber, the money signals and category colours.
- **Don't** set the desktop as a single narrow column, or use glossy hero gradients.
- **Don't** give a page its own max-width or gutter.

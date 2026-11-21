<script lang="ts">
	// Running spend through the month against last month, the daily bars,
	// and a heat strip of the days (bill due days marked). Hover a day for
	// its figures; click to see its transactions.
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { cumulative, dailySpend, daysInMonth, heatDays, idealPace, isFy, periodSummary, monthName, periodMonths, shiftYm, usualMonthSpend, weekSpend } from '#lib/insights.ts';

	const W = 600;
	const H = 120;
	// FY mode: one bar per month of the financial year; a click opens that month.
	const fy = $derived(isFy(store.homeMonth));
	const fyMonths = $derived(
		fy ? periodMonths(store.homeMonth).map((m) => ({ m, v: periodSummary(store.transactions, m).spent, future: m > store.today.slice(0, 7) })) : []
	);
	const fyMax = $derived(Math.max(1, ...fyMonths.map((x) => x.v)));
	const ym = $derived(fy ? store.today.slice(0, 7) : store.homeMonth);
	const isNow = $derived(ym === store.today.slice(0, 7));
	const lastDay = $derived(isNow ? Number(store.today.slice(8, 10)) : daysInMonth(ym));
	const days = $derived(dailySpend(store.transactions, ym));
	const run = $derived(cumulative(days).slice(0, lastDay));
	const prev = $derived(cumulative(dailySpend(store.transactions, shiftYm(ym, -1))));
	const n = $derived(days.length);
	const usual = $derived(usualMonthSpend(store.transactions, ym));
	const ideal = $derived(usual > 0 ? idealPace(usual, n) : []);
	const max = $derived(Math.max(1, ...run, ...prev.slice(0, n), ...ideal));
	const barMax = $derived(Math.max(1, ...days));
	const dues = $derived(store.cardList.map((c: any) => c.dueDate).filter(Boolean));
	const heat = $derived(heatDays(store.transactions, ym, dues));
	const x = (i: number) => (i / Math.max(1, n - 1)) * W;
	const y = (v: number) => H - (v / max) * (H - 6);
	const line = (arr: number[]) => arr.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(v).toFixed(1)}`).join('');
	const area = $derived(run.length ? `${line(run)}L${x(run.length - 1)},${H}L0,${H}Z` : '');

	let hover = $state<number | null>(null);
	let svgEl = $state<SVGSVGElement>();
	function move(e: PointerEvent) {
		if (!svgEl) return;
		const b = svgEl.getBoundingClientRect();
		hover = Math.max(0, Math.min(n - 1, Math.round(((e.clientX - b.left) / b.width) * (n - 1))));
	}
	const rupees = (v: number) => '₹' + M.formatGrouped(Math.round(v));
	const dateOf = (i: number) => `${ym}-${String(i + 1).padStart(2, '0')}`;
	function open(i: number) {
		store.showDay(dateOf(i));
		goto('/transactions');
	}
	// Touch (QA R1-8): the day cells are narrow, so the first tap shows the
	// day and a second tap on the same day opens it. Mouse: one click.
	let armed = $state<number | null>(null);
	function tapDay(e: MouseEvent, i: number) {
		if (isNow && i + 1 > lastDay) {
			hover = i;
			armed = null; // QA R2-6: the next tap on a past day shows it first
			return;
		}
		const touch = (e as PointerEvent).pointerType === 'touch' || (!('pointerType' in e) && matchMedia('(pointer: coarse)').matches);
		if (touch && armed !== i) {
			armed = i;
			hover = i;
			return;
		}
		armed = null;
		open(i);
	}
	const avg = $derived(run.length ? run[run.length - 1] / run.length : 0);
</script>

<section class="card" aria-labelledby="sp-title">
	<h2 class="card-title" id="sp-title">
		<span>Spending</span>
		{#if fy}<span class="legend">spend per month · click a month to open it</span>{:else}<span class="legend" title={usual > 0 ? `Usual month: ${rupees(usual)} (median of the 3 months before)` : ''}>
			<span class="sub">avg <span class="num">{rupees(avg)}</span>/day</span>
			<span class="key"><i class="inc"></i>money in</span> <span class="key"><i class="now"></i>this month</span> <span class="key"><i class="last"></i>last month</span>{#if ideal.length} <span class="key"><i class="ideal"></i>usual pace</span>{/if}
		</span>{/if}
	</h2>
	{#if fy}
		<div class="months" role="group" aria-label="Spend per month">
			{#each fyMonths as x (x.m)}
				<button class="mbar" class:future={x.future} disabled={x.future} title="{monthName(x.m)}: {rupees(x.v)}" onclick={() => (store.homeMonth = x.m)}>
					<span class="amt num">{x.v > 0 ? '₹' + M.formatGrouped(Math.round(x.v / 1000)) + 'k' : ''}</span>
					<span class="col"><span style="height: {(x.v / fyMax) * 100}%"></span></span>
					<span class="mn">{monthName(x.m, false).slice(0, 3)}</span>
				</button>
			{/each}
		</div>
	{:else}
	<div class="chart">
		<!-- Mouse extra: every day is also reachable through the heat strip buttons below. -->
		<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
		<svg
			bind:this={svgEl}
			viewBox="0 0 {W} {H}"
			preserveAspectRatio="none"
			role="img"
			aria-label="Running spend this month against last month"
			onpointermove={move}
			onpointerleave={() => (hover = null)}
			onclick={() => hover !== null && hover < lastDay && open(hover)}
		>
			{#each days as d, i (i)}
				{#if d > 0}
					<rect x={x(i) - 3} y={H - (d / barMax) * 44} width="6" height={(d / barMax) * 44} rx="1.5" class="bar" class:hot={hover === i} />
				{/if}
			{/each}
			<path d={line(prev.slice(0, n))} class="prev" />
			{#if ideal.length}<path d={line(ideal)} class="ideal" />{/if}
			<path d={area} class="area" />
			<path d={line(run)} class="run" />
			{#if hover !== null}
				<line x1={x(hover)} x2={x(hover)} y1="0" y2={H} class="cursor" />
			{/if}
		</svg>
		{#if hover !== null && hover < run.length}
			<!-- Arcs: the dot rides the curve as the pointer moves. -->
			<span class="dot" style="left: {(hover / Math.max(1, n - 1)) * 100}%; top: {(y(run[hover]) / H) * 100}%"></span>
		{/if}
		{#if hover !== null}
			{@const px = (hover / Math.max(1, n - 1)) * 100}
			{@const py = hover < run.length ? y(run[hover]) / H : 1}
			<div class="tip" class:low={py < 0.5} class:flip={px > 55} style="left: {px}%">
				<b>{M.formatDate(dateOf(hover))}</b>
				<span>day <span class="num">{rupees(days[hover] ?? 0)}</span></span>
				<span>week <span class="num">{rupees(weekSpend(days, ym, hover))}</span></span>
				{#if heat[hover]?.income > 0}<span class="credit">in <span class="num">+{rupees(heat[hover].income)}</span></span>{/if}
				{#if hover < run.length}<span>so far <span class="num">{rupees(run[hover])}</span></span>{/if}
				<span class="dim">last month <span class="num">{rupees(prev[hover] ?? prev[prev.length - 1] ?? 0)}</span></span>
				{#if ideal.length}<span class="dim">usual pace <span class="num">{rupees(ideal[hover] ?? 0)}</span></span>{/if}
			</div>
		{/if}
	</div>
	<div class="heat" role="group" aria-label="Spend per day">
		{#each heat as d (d.day)}
			<button
				class="cell l{d.level}"
				class:due={d.due}
				class:income={d.income > 0}
				class:future={isNow && d.day > lastDay}
				title="{M.formatDate(d.date)}: {rupees(d.spend)}{d.income > 0 ? ' · in +' + rupees(d.income) : ''}{d.due ? ' · bill due' : ''}"
				aria-label="{M.formatDate(d.date)}, spent {rupees(d.spend)}{d.income > 0 ? ', money in ' + rupees(d.income) : ''}{d.due ? ', a card bill is due' : ''}"
				data-armed={armed === d.day - 1 ? '' : undefined}
				onpointerenter={(e) => e.pointerType !== 'touch' && (hover = d.day - 1)}
				onpointerleave={(e) => e.pointerType !== 'touch' && (hover = null)}
				onclick={(e) => tapDay(e, d.day - 1)}
			></button>
		{/each}
	</div>
	{/if}
</section>

<style>
	.legend {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		align-items: center;
		gap: 6px;
		font-size: 11px;
		font-weight: 600;
		color: var(--dim-2);
	}
	/* A swatch never ends a line without its label (QA R2-18). */
	.legend .key {
		white-space: nowrap;
	}
	.legend .sub {
		margin-right: 8px;
	}
	.legend i {
		display: inline-block;
		width: 12px;
		height: 3px;
		border-radius: 2px;
		margin-left: 6px;
	}
	.legend .now {
		background: var(--accent);
	}
	.legend .last {
		background: var(--dim-4);
	}
	.legend .inc {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--credit);
	}
	.legend .ideal {
		height: 0;
		border-top: 2px dotted var(--dim-3);
		border-radius: 0;
	}
	.chart {
		position: relative;
	}
	.months {
		display: grid;
		grid-template-columns: repeat(12, minmax(0, 1fr));
		gap: 4px;
		height: 170px;
	}
	.mbar {
		display: grid;
		grid-template-rows: auto 1fr auto;
		gap: 4px;
		min-width: 0;
		padding: 0;
		background: none;
		border: 0;
		color: var(--dim-2);
		font-size: 11px;
	}
	.mbar .amt {
		font-size: 10px;
		white-space: nowrap;
		overflow: hidden;
	}
	.mbar .col {
		display: flex;
		align-items: flex-end;
		border-radius: 4px;
		background: var(--track);
		overflow: hidden;
	}
	.mbar .col span {
		display: block;
		width: 100%;
		background: var(--accent);
		border-radius: 4px 4px 0 0;
	}
	.mbar:hover:not(:disabled) .col span {
		background: var(--accent-text);
	}
	.mbar.future {
		opacity: 0.35;
	}
	.ideal {
		fill: none;
		stroke: var(--dim-3);
		stroke-width: 1.5;
		stroke-dasharray: 1 4;
		stroke-linecap: round;
		vector-effect: non-scaling-stroke;
	}
	svg {
		display: block;
		width: 100%;
		height: 132px;
		cursor: crosshair;
		overflow: visible;
	}
	.run {
		fill: none;
		stroke: var(--accent);
		stroke-width: 2.25;
		vector-effect: non-scaling-stroke;
		stroke-linejoin: round;
	}
	.area {
		fill: rgb(var(--accent-rgb) / 0.12);
	}
	.prev {
		fill: none;
		stroke: var(--dim-4);
		stroke-width: 1.5;
		stroke-dasharray: 4 4;
		vector-effect: non-scaling-stroke;
	}
	.bar {
		fill: rgb(var(--fg-rgb) / 0.22);
		transition: fill var(--t-fast) var(--ease-out);
	}
	.bar.hot {
		fill: var(--accent);
	}
	.cursor {
		stroke: rgb(var(--fg-rgb) / 0.3);
		stroke-width: 1;
		vector-effect: non-scaling-stroke;
	}
	.dot {
		position: absolute;
		z-index: 3;
		width: 10px;
		height: 10px;
		margin: -5px 0 0 -5px;
		border-radius: 50%;
		background: var(--accent);
		box-shadow: 0 0 0 3px rgb(var(--accent-rgb) / 0.25);
		pointer-events: none;
		transition:
			left var(--t-fast) var(--ease-out),
			top var(--t-fast) var(--ease-out);
	}
	/* The tooltip sits beside the cursor, on the side away from the curve
	   point, so the dot on the curve stays visible. */
	.tip {
		position: absolute;
		top: 0;
		transform: translateX(14px);
		display: grid;
		gap: 1px;
		padding: 6px 10px;
		border-radius: 10px;
		background: var(--raised);
		box-shadow: var(--elev);
		font-size: 12px;
		white-space: nowrap;
		pointer-events: none;
		z-index: 2;
	}
	.tip.flip {
		transform: translateX(calc(-100% - 14px));
	}
	.tip.low {
		top: auto;
		bottom: 0;
	}
	.tip .dim {
		color: var(--dim-2);
	}
	.heat {
		display: grid;
		grid-auto-flow: column;
		grid-auto-columns: 1fr;
		gap: 3px;
		margin-top: 12px;
	}
	.cell {
		height: 14px;
		border-radius: 3px;
		/* background-color only (never the shorthand): the shorthand would
		   reset background-clip, and on touch the cell draws inside a
		   44 px hit area (QA R2-3). */
		background-color: var(--track);
		position: relative;
		transition: transform var(--t-fast) var(--ease-settle);
	}
	@media (hover: hover) {
		.cell:hover {
			transform: scaleY(1.4);
		}
	}
	/* Touch: a 44 px tall hit area; the cell still draws 14 px. */
	@media (pointer: coarse) {
		.heat {
			margin-top: 0;
		}
		.cell {
			height: 44px;
			padding: 15px 0;
			background-clip: content-box;
		}
	}
	.cell.l1 {
		background-color: rgb(var(--accent-rgb) / 0.25);
	}
	.cell.l2 {
		background-color: rgb(var(--accent-rgb) / 0.45);
	}
	.cell.l3 {
		background-color: rgb(var(--accent-rgb) / 0.7);
	}
	.cell.l4 {
		background-color: var(--accent);
	}
	.cell.future {
		opacity: 0.35;
	}
	/* Money in: a small green tick above the day. */
	.cell.income::before {
		content: '';
		position: absolute;
		left: 50%;
		top: -6px;
		width: 4px;
		height: 4px;
		margin-left: -2px;
		border-radius: 50%;
		background: var(--credit);
	}
	.cell.due::after {
		content: '';
		position: absolute;
		left: 50%;
		bottom: -6px;
		width: 4px;
		height: 4px;
		margin-left: -2px;
		border-radius: 50%;
		background: var(--debit);
	}
	@media (pointer: coarse) {
		/* After the rules above, so the dots sit next to the drawn cell. */
		.cell.income::before {
			top: 9px;
		}
		.cell.due::after {
			bottom: 9px;
		}
		.cell[data-armed] {
			background-color: var(--fg);
		}
	}
</style>

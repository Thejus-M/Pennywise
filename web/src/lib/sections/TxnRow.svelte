<script lang="ts">
	import { quintOut } from '#lib/motion.ts';
	import { slide } from 'svelte/transition';
	// One transaction: category circle, name, account line, amount and
	// balance. A dot marks rows not reviewed yet. Click opens it: in place on
	// the phone, in the side panel on the Transactions page. FEATURES §10.
	import { store, M } from '#lib/store.svelte.ts';
	import BankMark from '#lib/ui/BankMark.svelte';
	import NetworkMark from '#lib/ui/NetworkMark.svelte';
	import CatAvatar from '#lib/ui/CatAvatar.svelte';
	import RowPanel from './RowPanel.svelte';

	let { t }: { t: any } = $props();

	const name = $derived(M.transactionDisplayName(t, store.merchantNames));
	const account = $derived(M.accountChipText(t, store.cardOverviews, store.accountNames));
	const network = $derived(M.cardNetwork(t, store.cardOverviews));
	const isLeg = $derived(!!(t.transferId || t.transferSelf));
	const note = $derived(store.txnNotes[t.id] || '');
	const hasBill = $derived(!!store.linkedIds[t.id]);
	const open = $derived(store.openId === t.id);
	const selected = $derived(!!store.selected[t.id]);
	const pending = $derived(t.status && t.status !== 'settled');
	const sub = $derived(t.category ? `${t.category}${t.subcategory ? ' · ' + t.subcategory : ''}` : '');

	// The pencil opens the edit panel. It must not also toggle the row.
	function editRow(e: Event) {
		e.stopPropagation();
		store.edit(t.id);
	}

	function toggleOpen() {
		if (store.selectionMode) return toggleSelect();
		if (open && !store.wide) store.closeRow();
		else {
			store.closeRow();
			store.openId = t.id;
		}
	}
	function toggleSelect() {
		const s = { ...store.selected };
		if (s[t.id]) delete s[t.id];
		else s[t.id] = true;
		store.selected = s;
	}
	function keys(e: KeyboardEvent) {
		if (e.target !== e.currentTarget) return;
		const k = e.key;
		if (k === 'ArrowRight') store.openId = t.id;
		else if (k === 'ArrowLeft') store.closeRow();
		else if (k === 'F2') store.edit(t.id);
		else if (k === 'i' || k === 'I') store.explain(t.id);
		else if (k === 'r' || k === 'R') store.setReviewed([t.id], !t.tracked);
		else if ((k === 'x' || k === 'X' || k === ' ') && store.selectionMode) toggleSelect();
		else if (k === 'Enter') toggleOpen();
		else if (k === 'Escape' && open) store.closeRow();
		else if (k === 'ArrowDown' || k === 'ArrowUp') {
			const rows = [...document.querySelectorAll<HTMLElement>('[data-row]')];
			const next = rows[rows.indexOf(e.currentTarget as HTMLElement) + (k === 'ArrowDown' ? 1 : -1)];
			next?.focus();
			if (store.wide && next?.dataset.id) store.openId = next.dataset.id;
		} else return;
		e.preventDefault();
	}
</script>

<div class="wrap">
	<div
		class="row"
		class:arrive={store.fresh.has(t.id)}
		class:selected
		class:current={open && store.wide}
		class:closed={t.accountClosed}
		class:compact={store.wide}
		data-row
		data-id={t.id}
		role="button"
		tabindex="0"
		aria-expanded={open}
		onclick={toggleOpen}
		onkeydown={keys}
	>
		{#if store.selectionMode}
			<span class="check" class:on={selected} aria-hidden="true"></span>
		{/if}
		<CatAvatar category={isLeg ? '' : t.category} sub={t.subcategory} amount={t.amount} transfer={isLeg} size={store.wide ? 32 : 40} />
		<span class="body">
			<span class="r">
				<span class="name">
					{#if !t.tracked}<span class="new" title="Not reviewed yet"></span>{/if}
					<span class="text">{name}</span>
					{#if note}<span class="mark" style="--m: var(--mark-note)" title="Note: {note}">
							<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4h14v11l-5 5H5z M14 20v-5h5" /></svg>
						</span>{/if}
					{#if hasBill}<span class="mark" style="--m: var(--mark-bill)" title="Has a bill">
							<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3h10v18l-2.5-1.6L12 21l-2.5-1.6L7 21z M9.5 8h5 M9.5 11.5h5" /></svg>
						</span>{/if}
					{#if open}<span class="mark pencil" style="--m: var(--dim-1, var(--fg))" role="button" tabindex="0" title="Edit name, category and note" aria-label="Edit this payment"
							onclick={editRow}
							onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); editRow(e); } }}>
							<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 20h4L18.5 9.5a2.1 2.1 0 0 0-3-3L5 17v3zM13.5 7.5l3 3" /></svg>
						</span>{/if}
					{#if t.refundOf !== undefined || t.refundState}<span class="mark" style="--m: var(--mark-refund)" title={t.refundState === 'pending' ? 'Refund pending' : 'Refund'}>
							<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 7 4 12l5 5 M4 12h11a5 5 0 0 1 0 10h-2" /></svg>
						</span>{/if}
				</span>
				<span class="amt" class:debit={!isLeg && t.amount < 0} class:credit={!isLeg && t.amount > 0} class:xfer={isLeg}>{M.formatAmount(t)}</span>
			</span>
			<span class="r meta">
				<span class="where">
					{#if network}<NetworkMark {network} size={10} />{/if}
					<BankMark bank={t.bank} size={10} />
					<span class="acct">{account}</span>
					{#if sub}<span class="sep">·</span><span class="cat">{sub}</span>{/if}
					{#if pending}<span class="tag">pending</span>{/if}
					{#if t.accountClosed}<span class="tag">closed card</span>{/if}
					{#if t.dupeOf}<span class="tag dup" title="Looks like a copy of another row. Open it to check.">dup?</span>{/if}
					{#if t.locked}<span class="lockmark" title="Locked: the running balance was checked, and a fetch leaves this row alone" aria-label="Locked">
							<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 11h12v9H6z M8.5 11V8a3.5 3.5 0 0 1 7 0v3" /></svg>
						</span>{/if}
				</span>
				{#if t.balance != null}<span class="bal">₹{M.formatGrouped(t.balance)}</span>{/if}
			</span>
		</span>
	</div>

	{#if open && !store.wide}
		<div transition:slide={{ duration: 280, easing: quintOut }}>
			{#key t.id + (store.editId ?? '')}
				<RowPanel {t} />
			{/key}
		</div>
	{/if}
</div>

<style>
	.row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 60px;
		padding: 8px 12px;
		border-radius: 16px;
		cursor: pointer;
		outline-offset: -2px;
		transition: background-color 120ms var(--ease);
	}
	@media (hover: hover) {
		.row:hover {
			background: var(--fill-hover);
		}
	}
	.row:active {
		background: var(--fill-pressed);
	}
	.row.selected,
	.row.current {
		background: var(--row-selected);
	}
	.row.closed {
		opacity: 0.55;
	}
	.lockmark {
		display: inline-flex;
		color: var(--dim-3);
	}
	.lockmark svg {
		width: 11px;
		height: 11px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.check {
		width: 20px;
		height: 20px;
		flex: none;
		border-radius: 6px;
		border: 2px solid var(--dim-3);
		display: grid;
		place-items: center;
	}
	.check.on {
		background: var(--accent);
		border-color: var(--accent);
	}
	.check.on::after {
		content: '';
		width: 5px;
		height: 10px;
		border: solid var(--on-accent);
		border-width: 0 2px 2px 0;
		transform: translateY(-1px) rotate(45deg);
	}
	.body {
		flex: 1;
		min-width: 0;
		display: grid;
		gap: 3px;
	}
	.r {
		display: flex;
		align-items: center;
		gap: 10px;
		min-width: 0;
	}
	.r > :first-child {
		flex: 1;
		min-width: 0;
	}
	.name {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 15px;
		font-weight: 600;
	}
	.text {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.new {
		flex: none;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--accent);
	}
	.mark {
		flex: none;
		display: grid;
		place-items: center;
	}
	.pencil {
		margin-left: 6px;
		cursor: pointer;
		border-radius: 6px;
	}
	.pencil:hover,
	.pencil:focus-visible {
		opacity: 0.7;
	}
	.mark svg {
		width: 15px;
		height: 15px;
		fill: none;
		stroke: var(--m);
		stroke-width: 1.8;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.amt {
		flex: none;
		font-size: 15px;
		font-weight: 700;
		white-space: nowrap;
	}
	.amt.xfer {
		color: var(--dim-1);
	}
	.meta {
		font-size: 13px;
		color: var(--dim-2);
	}
	.where {
		display: flex;
		align-items: center;
		gap: 5px;
		white-space: nowrap;
		overflow: hidden;
	}
	.acct {
		flex: none;
	}
	.cat {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.sep {
		opacity: 0.6;
	}
	.tag {
		font-size: 11px;
		font-weight: 700;
		padding: 1px 7px;
		border-radius: 8px;
		background: color-mix(in srgb, var(--pending) 18%, transparent);
		color: var(--pending);
	}
	.bal {
		flex: none;
		font-size: 12px;
		color: var(--dim-3);
	}
	/* Desktop: 44px rows, so a screen holds about twice as many. */
	.row.compact {
		min-height: 44px;
		padding: 4px 10px;
		gap: 10px;
		border-radius: 10px;
	}
	.row.compact .body {
		gap: 0;
	}
	.row.compact .name,
	.row.compact .amt {
		font-size: 14px;
	}
	.row.compact .meta {
		font-size: 12px;
	}
	.row.compact .amt {
		min-width: 96px;
		text-align: right;
	}
	.row.compact .bal {
		min-width: 96px;
		text-align: right;
	}
</style>

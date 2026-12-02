<script lang="ts">
	// Money moved between your own accounts: one row for both legs, not
	// counted as spending or income. FEATURES §11.
	import { store, M } from '#lib/store.svelte.ts';
	import BankMark from '#lib/ui/BankMark.svelte';

	let { x }: { x: any } = $props();
	const meta = $derived(M.transferMeta(M.transferKind(x)) ?? { tag: '', pips: 0, tone: 'accent', certainty: '' });
	const open = $derived(store.openId === x.id);
	const amount = $derived(Math.abs(x.out?.amount ?? x.in?.amount ?? 0));
	const fee = $derived(x.out?.transferFee ?? 0);
	const pill = (t: any) => (t.ghost ? t.bank || 'other bank' : M.accountChipText(t, store.cardOverviews, store.accountNames));
	// a side on the card face: the logo and ••last4, short enough never to be cut (the full name is in the panel)
	const side = (t: any) => (t.ghost ? t.bank || 'other bank' : t.last4 ? '••' + t.last4 : pill(t));
	const legs = $derived([x.out, x.in].filter((l: any) => l && !l.ghost));
	const tagText = (t: string) => t.charAt(0) + t.slice(1).toLowerCase();

	// With Cashew on: the worst Cashew state of the two legs (the same marks as a payment row). A transfer saved
	// one side only (the other leg not in Cashew) shows here, and its Sync sends both legs.
	const legState = (l: any) => (l.inCashew === true ? 0 : l.cashewEdited ? 2 : !l.tracked ? 2 : l.cashewMissing ? 3 : 1);
	const worst = $derived(store.cashewTracks && legs.length ? legs.reduce((a: any, l: any) => (legState(l) > legState(a) ? l : a), legs[0]) : null);
	const notIn = $derived(legs.filter((l: any) => l.inCashew !== true));
	const cmark = $derived.by(() => {
		const w = worst;
		if (!w) return null;
		if (!notIn.length) return { tone: 'ok', d: 'M7 18a4.5 4.5 0 0 1-.6-9 6 6 0 0 1 11.4 1.6A3.8 3.8 0 0 1 17.5 18zM9 13.2l2 2 4-4', tip: 'Both sides in Cashew' };
		const one = notIn.length === 1 && legs.length === 2 ? ` (the ${notIn[0].amount < 0 ? 'out' : 'in'} side)` : '';
		if (w.cashewMissing) return { tone: 'bad', d: 'M12 4 2.5 20h19zM12 10v4.5M12 17.2v.3', tip: 'Cashew does not have it' + one };
		return { tone: 'wait', d: SYNC, tip: 'Not in Cashew yet' + one };
	});
	const SYNC = 'M4 12a8 8 0 0 1 13.7-5.6L20 8.7M20 4v4.7h-4.7M20 12a8 8 0 0 1-13.7 5.6L4 15.3M4 20v-4.7h4.7';
	const ids = $derived(legs.map((l: any) => l.id).join(','));
	const why = $derived(legs.map((l: any) => store.cashewWhy[l.id]).filter(Boolean));
</script>

<div class="wrap">
	<div
		class="row"
		class:compact={store.wide}
		class:current={open}
		data-row
		role="button"
		tabindex="0"
		aria-expanded={open}
		onclick={() => (store.openId = open ? null : x.id)}
		onkeydown={(e) => {
			if (e.key === 'Enter' || e.key === 'ArrowRight') store.openId = x.id;
			else if (e.key === 'ArrowLeft' || e.key === 'Escape') store.openId = null;
			else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
				const rows = [...document.querySelectorAll<HTMLElement>('[data-row]')];
				rows[rows.indexOf(e.currentTarget as HTMLElement) + (e.key === 'ArrowDown' ? 1 : -1)]?.focus();
			} else return;
			e.preventDefault();
		}}
	>
		<span class="avatar" aria-hidden="true">
			<svg viewBox="0 0 24 24"><path d="M7 7h12l-3-3M17 17H5l3 3" /></svg>
		</span>
		<!-- two lines, like a transaction row: the accounts and the amount; under each account the balance it
		     was left with, and how the two sides were matched where a row shows its balance -->
		<span class="body grid2">
			{#each [x.out, x.in] as l, k (k)}
				{#if k === 1}<span class="arrow" style="grid-column: 2; grid-row: 1">→</span>{/if}
				<span class="leg" class:ghost={l?.ghost} style="grid-column: {k * 2 + 1}; grid-row: 1">{#if l}<BankMark bank={l.bank} size={10} /><span class="lt" title={pill(l)}>{side(l)}</span>{/if}</span>
				<span class="lbal" class:bal={l?.balance != null} style="grid-column: {k * 2 + 1}; grid-row: 2">{l?.balance != null ? '₹' + M.formatGrouped(l.balance) : l?.accountType === 'credit' ? 'card' : ''}</span>
			{/each}
			<span class="amt" style="grid-column: 4; grid-row: 1">{#if cmark}{#if cmark.tone === 'ok'}<span class="cmark ok" title={cmark.tip}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={cmark.d} /></svg></span>{:else}<button
					type="button" class="cmark {cmark.tone}" class:busy={store.cashewSyncing === ids || store.cashewSyncing === ''}
					title="{cmark.tip}. Click to send it now" aria-label="Send this transfer to Cashew"
					onclick={(e) => { e.stopPropagation(); store.cashewSync(ids); }}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={cmark.d} /></svg></button>{/if}{/if}₹{M.formatGrouped(amount)}</span>
			<span class="how" style="grid-column: 4; grid-row: 2" title={meta.tag ? tagText(meta.tag) + ' · ' + M.transferPipsTip(meta) : ''}>
				{#if fee > 0}<span class="fee">+<span class="num">₹{M.formatGrouped(fee)}</span> fee ·</span>{/if}
				{#if x.isNew}<span class="tag new">new</span>{/if}
				<span class:amber={meta.tone === 'amber'}>{M.transferShortTag(M.transferKind(x))}</span>
				{#if meta.pips > 0}<span class="pips" aria-label={M.transferPipsTip(meta)}>{#each [0, 1, 2] as i (i)}<i class:on={i < meta.pips}></i>{/each}</span>{/if}
			</span>
		</span>
	</div>
	{#if open}
		<div class="details">
			{#each legs as l (l.id)}
				<p>
					<b>{l.amount < 0 ? 'Out' : 'In'}</b>
					{M.formatFullDate(l.date)} · {pill(l)} · <span class="num">{M.formatAmount(l)}</span>
					{#if l.balance != null}<span class="dim">{' · '}balance after <span class="num bal">₹{M.formatGrouped(l.balance)}</span></span>{/if}
				</p>
				<p class="raw">{l.merchant}</p>
			{/each}
			{#if cmark && cmark.tone !== 'ok'}
				<p class="cw">
					<span>{cmark.tip}.</span>
					<button class="link" disabled={store.cashewSyncing !== null} onclick={() => store.cashewSync(ids)}>{store.cashewSyncing === ids ? 'Sending…' : 'Send to Cashew'}</button>
				</p>
				{#each why as w, i (i)}<p class="cw bad">{w}</p>{/each}
			{/if}
			<p class="dim">Not counted as spending or income{meta.certainty ? ` · match: ${meta.certainty}` : ''}.</p>
			{#if fee > 0}<p class="dim">The bank charged <span class="num">₹{M.formatGrouped(fee)}</span> on this transfer. That part counts as spending, under Bank &amp; Card Fees.</p>{/if}
			{#if !x.oneSided}
				<button class="link" onclick={() => store.splitTransfer(legs.map((l: any) => l.id))}>Not a transfer</button>
			{/if}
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
	.row.current {
		background: var(--row-selected);
	}
	.avatar {
		flex: none;
		width: 40px;
		height: 40px;
		border-radius: 50%;
		background: var(--chip);
		color: var(--dim-1);
		display: grid;
		place-items: center;
	}
	.avatar svg {
		width: 20px;
		height: 20px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.9;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.body {
		flex: 1;
		min-width: 0;
		display: grid;
		gap: 3px;
	}
	/* accounts | arrow | accounts | amount, over: balance | | balance | how they matched */
	.grid2 {
		grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr) auto;
		column-gap: 8px;
		row-gap: 3px;
		align-items: center;
	}
	.how {
		display: inline-flex;
		align-items: center;
		justify-content: flex-end;
		gap: 5px;
		font-size: 12px;
		color: var(--accent-text);
		white-space: nowrap;
	}
	.how .amber {
		color: var(--pending);
	}
	.fee {
		color: var(--dim-2);
	}
	.cw { display: flex; gap: 10px; align-items: baseline; color: var(--pending); }
	.cw.bad { color: var(--debit); }
	.amt .cmark { margin-right: 6px; vertical-align: -1px; }
	.cmark { display: inline-grid; place-items: center; width: 14px; height: 14px; }
	.cmark svg { width: 13px; height: 13px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
	.cmark.ok { color: var(--credit); }
	.cmark.wait { color: var(--pending); }
	.cmark.bad { color: var(--debit); }
	button.cmark { position: relative; padding: 0; border: 0; background: none; cursor: pointer; border-radius: 6px; }
	button.cmark::after { content: ''; position: absolute; inset: -10px; }
	button.cmark:hover { background: var(--fill-hover); }
	@media (prefers-reduced-motion: no-preference) { .cmark.busy svg { animation: tr-spin 900ms linear infinite; } }
	@keyframes tr-spin { to { transform: rotate(360deg); } }
	.amt {
		flex: none;
		font-family: var(--mono);
		font-size: 15px;
		font-weight: 700;
		color: var(--dim-1);
	}
	.pips {
		display: inline-flex;
		gap: 3px;
	}
	.pips i {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: color-mix(in srgb, var(--accent) 25%, transparent);
	}
	.pips i.on {
		background: var(--accent);
	}
	.leg {
		font-size: 14px;
		font-weight: 600;
		color: var(--fg);
		display: flex;
		white-space: nowrap;
		align-items: center;
		gap: 5px;
		overflow: hidden;
		text-overflow: ellipsis;
		min-width: 0;
	}
	/* each side's balance after the transfer, as a row's "bal" */
	.lbal {
		min-width: 0;
		font-family: var(--mono);
		color: var(--dim-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		color: var(--dim-3);
		font-variant-numeric: tabular-nums;
	}
	.leg.ghost {
		font-style: italic;
		color: var(--pending);
	}
	.lt {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.arrow {
		opacity: 0.7;
		font-size: 14px;
		line-height: 1.3;
	}
	.tag {
		flex: none;
		font-size: 11px;
		font-weight: 700;
		padding: 1px 8px;
		border-radius: 8px;
		background: var(--chip);
		color: var(--dim-1);
	}
	.tag.new {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.details {
		padding: 4px 12px 12px 64px;
		font-size: 13px;
		animation: open 200ms var(--ease);
	}
	.details p {
		margin: 3px 0;
		overflow-wrap: anywhere;
	}
	.raw,
	.dim {
		color: var(--dim-2);
	}
	.link {
		margin-top: 6px;
		color: var(--accent-text);
		font-weight: 700;
		min-height: 36px;
	}
	@media (max-width: 639px) {
		.details {
			padding-left: 12px;
		}
	}
	@keyframes open {
		from {
			opacity: 0;
			transform: translateY(-4px);
		}
	}
	/* Desktop: the same 44px as a transaction row (TxnRow .row.compact) */
	.row.compact {
		min-height: 44px;
		padding: 4px 10px;
		gap: 10px;
		border-radius: 10px;
	}
	.row.compact .avatar {
		width: 32px;
		height: 32px;
	}
	.row.compact .avatar svg {
		width: 17px;
		height: 17px;
	}
	.row.compact .grid2 {
		row-gap: 0;
		line-height: 1.3;
	}
	.row.compact .lbal,
	.row.compact .how {
		font-size: 12px;
	}
	.row.compact .amt,
	.row.compact .leg {
		font-size: 14px;
	}
	.row.compact .amt,
	.row.compact .how {
		min-width: 96px;
		text-align: right;
	}
</style>

<script lang="ts">
	// "Received?" for an online order (txdb received; the same commands as the widget).
	// Waiting: when it should arrive, and the answers. Received: a quiet undo.
	// A purchase the guess missed: one quiet "Track the delivery".
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { store, M } from '#lib/store.svelte.ts';

	// `bill`: shown on a bill that is not filed yet (t is then built from the bill).
	let { t, bill = null }: { t: any; bill?: any } = $props();
	const purchase = $derived(t.amount < 0 && !t.transferId && !t.transferSelf);
	const waiting = $derived(t.receivedState === 'waiting' && !!t.receiveBy);
	const due = $derived(M.receivedDue(t, store.today));
	const billOf = $derived(bill ?? store.receiptByTxn?.[t.id] ?? null);
	const fromBill = $derived(!!billOf?.deliveryDate && t.receiveBy === billOf.deliveryDate);
	let picking = $state(false);
	let day = $state('');
	function setDay() {
		const d = M.isoDay(day);
		if (!d) return;
		store.setReceiveBy(t.id, d);
		picking = false;
	}
</script>

{#if purchase}
	{#if waiting}
		<div class="sect">
			<div class="sect-head">
				<span class="lbl">{due ? 'Received it?' : 'Waiting for delivery'}</span>
				<span class="dim3 sm">{due ? 'expected' : 'arrives by'} {M.formatDate(t.receiveBy)}{fromBill ? ' · from the bill' : t.receivedBy === 'auto' ? ' · a week after buying' : ''}</span>
			</div>
			<p class="acts-line">
				<button class="btn primary" onclick={() => store.markReceived(t.id)}>Received</button>
				{#if due}<button class="btn" onclick={() => store.snoozeReceived(t.id, 2)}>Not yet</button>{/if}
				<button class="link quiet" onclick={() => { picking = !picking; day = t.receiveBy; }}>Change date</button>
				<button class="link quiet" title="Not an online order: never ask about it" onclick={() => store.setOnline(t.id, 'off')}>Not an order</button>
			</p>
			{#if picking}
				<p class="acts-line">
					<input type="date" bind:value={day} aria-label="Expected delivery date" />
					<button class="link" onclick={setDay}>Save</button>
					{#if t.receivedBy === 'manual'}<button class="link quiet" onclick={() => { store.setReceiveBy(t.id, ''); picking = false; }}>Use the bill or a week</button>{/if}
					<button class="link quiet" onclick={() => (picking = false)}>Cancel</button>
				</p>
			{/if}
		</div>
	{:else if t.receivedState === 'received'}
		<div class="ask">
			<span class="dim3 sm">✓ Received</span>
			<button class="link quiet" onclick={() => store.unmarkReceived(t.id)}>Not yet, keep waiting</button>
		</div>
	{:else if !t.refundState && t.refundOf === undefined}
		<div class="ask">
			<button class="link quiet" title="Ask &quot;Received?&quot; a week after buying, or on the bill's delivery date" onclick={() => store.setOnline(t.id, 'on')}>Track the delivery</button>
		</div>
	{/if}
{/if}

<style>
	.sect { display: grid; grid-template-columns: minmax(0, 1fr); min-width: 0; gap: 8px; margin: 12px 0 0; padding-top: 12px; border-top: 1px solid var(--sep); }
	.sect-head { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
	.lbl { font-size: 12px; font-weight: 600; color: var(--dim-2); }
	.dim3 { color: var(--dim-3); }
	.sm { font-size: var(--fs-caption); }
	.acts-line { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; margin: 2px 0 0; }
	.link { border: 0; background: none; padding: 0; color: var(--accent); font: inherit; font-weight: 600; font-size: var(--fs-caption); cursor: pointer; }
	.link.quiet { color: var(--dim-2); font-weight: 600; }
	.btn { border: 1px solid var(--sep); background: none; color: var(--fg); border-radius: 8px; padding: 4px 12px; font: inherit; font-size: var(--fs-caption); font-weight: 600; cursor: pointer; }
	.btn.primary { border-color: transparent; background: var(--accent-container); color: var(--accent-text); }
	.ask { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; margin: 8px 0 0; }
	input[type='date'] { font: inherit; font-size: var(--fs-caption); color: var(--fg); background: var(--surface-2, transparent); border: 1px solid var(--sep); border-radius: 8px; padding: 4px 8px; }
</style>

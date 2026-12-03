<script lang="ts">
	// Online orders waiting to arrive (txdb received). Due ones first, one tap to say it came.
	// Hidden when nothing waits.
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';

	let { limit = 5 }: { limit?: number } = $props();
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(n) * 100) / 100);
	const list = $derived(store.awaitingDelivery.slice(0, limit));
	const byId = (id: string) => store.transactions.find((x: any) => x.id === id) ?? null;
	const nameOf = (w: any) => {
		const t = byId(w.id);
		return t ? M.transactionDisplayName(t, store.merchantNames) : w.merchant;
	};
	function openRow(id: string) {
		// a bill not filed against a payment yet opens on the Receipts page
		if (id.startsWith('rcpt-') && !byId(id)) return goto(`/receipts?id=${id}`);
		store.clearFilters();
		store.openId = id;
		goto('/transactions');
	}
</script>

{#if store.awaitingDelivery.length}
	<section class="card" aria-labelledby="deliv-title">
		<h2 class="card-title" id="deliv-title">
			<span>Deliveries <span class="sub">· {store.deliveriesDue ? `${store.deliveriesDue} to check` : `${store.awaitingDelivery.length} on the way`}</span></span>
		</h2>
		<ul class="lst">
			{#each list as w (w.id)}
				<li>
					<button class="go" onclick={() => openRow(w.id)} title="Open the payment">
						<span class="nm">{nameOf(w)}</span>
						<span class="sub">{w.due ? 'expected' : 'arrives'} {M.formatDate(w.receiveBy)} · <span class="num">{r(w.amount)}</span></span>
					</button>
					{#if w.due}
						<button class="btn primary" onclick={() => store.markReceived(w.id)}>Received</button>
					{:else}
						<span class="pill">on the way</span>
					{/if}
				</li>
			{/each}
		</ul>
		{#if store.awaitingDelivery.length > limit}<p class="sub more">and {store.awaitingDelivery.length - limit} more</p>{/if}
	</section>
{/if}

<style>
	.lst { list-style: none; margin: 0; padding: 0; }
	.lst li { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 12px; min-height: 44px; border-top: 1px solid var(--sep); }
	.lst li:first-child { border-top: 0; }
	.go { display: grid; min-width: 0; text-align: left; border: 0; background: none; padding: 4px 0; color: var(--fg); font: inherit; cursor: pointer; }
	.nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; font-size: 13px; }
	.sub { color: var(--dim-2); font-weight: 500; font-size: 12px; }
	.more { margin: 8px 0 0; }
	.btn { border: 1px solid transparent; border-radius: 8px; padding: 4px 12px; font: inherit; font-size: 12px; font-weight: 600; cursor: pointer; background: var(--accent-container); color: var(--accent-text); }
	.pill { display: inline-flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 500; color: var(--dim-2); white-space: nowrap; }
	.pill::before { content: ''; width: 6px; height: 6px; border-radius: 50%; background: var(--accent); }
</style>

<script lang="ts">
	import FetchGlyph from '#lib/ui/FetchGlyph.svelte';
	// Phone: the month in one glance, then one chip per bank (the logo
	// fetches that bank). The fetch progress, QR and OTP live in the shell.
	import { store, M } from '#lib/store.svelte.ts';
	import BankMark from '#lib/ui/BankMark.svelte';

	const ms = $derived(store.monthSummary);
	const rupees = (n: number) => '₹' + M.formatGrouped(Math.round(n));

	const balanceOf = (txdb: string) =>
		store.balances.filter((b: any) => b.bank === txdb && b.accountType !== 'credit');
	function chipText(b: any): string {
		const bal = balanceOf(b.txdb);
		if (bal.length > 0) return bal.map((x: any) => rupees(x.balance)).join(' · ');
		const cards = store.cardList.filter((c: any) => c.bank === b.txdb);
		if (cards.length > 0) {
			const p = M.billParts(cards[0]);
			if (p.inCredit) return `${rupees(Math.abs(p.payNow))} credit`;
			return p.payNow > 0 ? `${rupees(p.payNow)} due` : 'no dues';
		}
		return 'no balance yet';
	}
	function tip(b: any): string {
		if (!b.installed) return `${b.label} is not installed yet. Open Banks in Settings.`;
		return b.login === 'qr' ? `Fetch ${b.label} (scan the QR)` : `Fetch ${b.label} (asks for the OTP)`;
	}
	const shown = $derived(store.banks.filter((b: any) => b.configured));
</script>

<section class="top">
	<div class="card hero">
		<div class="figures">
			<span class="eyebrow">{new Date(store.today + 'T00:00:00').toLocaleString('en-IN', { month: 'long' })}</span>
			<span class="display spent">{rupees(ms.spent)}</span>
			<span class="sub">Spent. <span class="credit num">+{rupees(ms.income)}</span> came in.</span>
		</div>
		<button
			class="fetch-all"
			class:spin={!!store.running}
			class:ok={store.fetchOutcome?.ok === true}
			title={store.running ? 'Fetching' : 'Fetch all banks'}
			aria-label="Fetch all banks"
			disabled={!!store.running}
			onclick={() => store.fetchAll()}
		>
			<FetchGlyph />
		</button>
	</div>

	{#if shown.length > 0}
		<div class="banks">
			{#each shown as b (b.id)}
				<button
					class="bank"
					class:loading={store.running === b.id}
					title={tip(b)}
					disabled={!!store.running || !b.installed}
					onclick={() => store.startFetch(b.id)}
				>
					<BankMark bank={b.txdb} size={13} />
					<span>{#if chipText(b).startsWith('₹')}<span class="num">{chipText(b).split(' ')[0]}</span> {chipText(b).split(' ').slice(1).join(' ')}{:else}{chipText(b)}{/if}</span>
				</button>
			{/each}
		</div>
	{:else if !store.loading}
		<p class="none">No bank is set up. <a href="/settings">Open Banks in Settings</a>.</p>
	{/if}
</section>

<style>
	.top {
		display: grid;
		gap: 12px;
	}
	.hero {
		display: flex;
		align-items: center;
		gap: var(--s-3);
	}
	.figures {
		flex: 1;
		display: grid;
		gap: 2px;
		min-width: 0;
	}
	.spent {
		margin: var(--s-2) 0 var(--s-1);
	}
	.sub {
		font-size: var(--t-sm);
		color: var(--dim-2);
	}
	.fetch-all {
		width: 52px;
		height: 52px;
		flex: none;
		align-self: flex-start;
		border-radius: var(--radius-pill);
		background: var(--accent);
		color: var(--on-accent);
		display: grid;
		place-items: center;
	}
	.fetch-all :global(svg) {
		width: 22px;
		height: 22px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.spin :global(svg) {
		animation: spin 900ms linear infinite;
	}
	@media (prefers-reduced-motion: reduce) {
		.spin :global(svg) {
			animation: none;
		}
	}
	@keyframes spin {
		to {
			transform: rotate(1turn);
		}
	}
	.banks {
		display: flex;
		gap: 8px;
		overflow-x: auto;
		scrollbar-width: none;
		padding-bottom: 2px;
	}
	.bank {
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 44px;
		padding: 0 14px 0 10px;
		border-radius: var(--radius-pill);
		background: var(--surface);
		box-shadow: inset 0 0 0 1px var(--line);
		font-size: var(--t-sm);
		color: var(--dim-1);
	}
	.bank:disabled:not(.loading) {
		opacity: 0.55;
	}
	.bank.loading {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.none {
		margin: 0;
		color: var(--dim-2);
	}
	.none a {
		color: var(--accent-text);
	}
	.fetch-all.ok {
		background: color-mix(in srgb, var(--credit) 22%, var(--surface));
		color: var(--credit);
		transition: background-color var(--t-slow) var(--ease-out), color var(--t-slow) var(--ease-out);
	}
</style>

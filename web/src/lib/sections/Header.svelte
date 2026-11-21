<script lang="ts">
	// Phone header: brand (or back), then Transactions, Bills (with the
	// unpaid dot), Accounts and Settings as icon buttons.
	import { page } from '$app/state';
	import { store } from '#lib/store.svelte.ts';

	let { back = false }: { back?: boolean } = $props();

	const links = [
		{ href: '/transactions', label: 'Transactions', icon: 'M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01' },
		{ href: '/receipts', label: 'Receipts', icon: 'M7 3h10v18l-2.5-1.6L12 21l-2.5-1.6L7 21z M9.5 8h5 M9.5 11.5h5 M9.5 15h3' },
		{ href: '/bills', label: 'Bills', icon: 'M3 7a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM3 10h18M7 15h4' },
		{ href: '/accounts', label: 'Accounts', icon: 'M3 10 12 4l9 6M5 10v8M19 10v8M9 10v8M15 10v8M3 20h18' },
		{ href: '/settings', label: 'Settings', icon: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM4 12h2M18 12h2M12 4v2M12 18v2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4' }
	];
</script>

<header>
	{#if back}
		<a class="icon back" href="/" aria-label="Back to home">
			<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg>
		</a>
	{/if}
	<a class="brand" href="/">
		<img src="/icon.svg" alt="" width="26" height="26" />
		<span>penniwise</span>
	</a>
	<span class="spacer"></span>
	{#if store.offline}<span class="off" title="Showing saved data">offline</span>{/if}
	{#each links as l (l.href)}
		<a class="icon" class:on={page.url.pathname.startsWith(l.href)} href={l.href} aria-label={l.label} title={l.label}>
			<svg viewBox="0 0 24 24" aria-hidden="true"><path d={l.icon} /></svg>
			{#if l.href === '/bills' && store.anyBillDue}<span class="dot" aria-label="A card bill is unpaid"></span>{/if}
			{#if l.href === '/transactions' && store.toReview > 0}<span class="badge">{store.toReview > 99 ? '99+' : store.toReview}</span>{/if}
		</a>
	{/each}
</header>

<style>
	header {
		display: flex;
		align-items: center;
		gap: 2px;
		min-height: 48px;
	}
	@media (max-width: 420px) {
		.brand span {
			display: none;
		}
	}
	.brand {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		font-size: 18px;
		font-weight: 700;
		text-decoration: none;
		margin-right: 8px;
	}
	.spacer {
		flex: 1;
	}
	.off {
		font-size: 13px;
		font-weight: 600;
		color: var(--pending);
		margin-right: 6px;
	}
	.icon {
		position: relative;
		width: 44px;
		height: 44px;
		border-radius: 14px;
		display: grid;
		place-items: center;
		color: var(--dim-1);
	}
	.icon:hover {
		background: var(--fill-hover);
	}
	.icon.on {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	svg {
		width: 22px;
		height: 22px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.8;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.dot {
		position: absolute;
		top: 9px;
		right: 9px;
		width: 9px;
		height: 9px;
		border-radius: 50%;
		background: var(--debit);
		box-shadow: 0 0 0 2px var(--bg);
	}
	.badge {
		position: absolute;
		top: 4px;
		right: 0;
		min-width: 18px;
		height: 18px;
		padding: 0 5px;
		border-radius: 9px;
		background: var(--accent);
		color: var(--on-accent);
		font-size: 11px;
		font-weight: 700;
		display: grid;
		place-items: center;
	}
</style>

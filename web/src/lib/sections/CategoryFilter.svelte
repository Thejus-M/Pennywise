<script lang="ts">
	import { quintOut } from '#lib/motion.ts';
	import { slide } from 'svelte/transition';
	// Category and subcategory filter, shared by the wide filters pane and the
	// phone filter sheet. Tap a category to filter by it (its subcategories
	// open under it); tap a subcategory to narrow further; tap again to undo.
	// Counts follow the other filter parts (month, direction, search…), so a
	// count is the number of rows the pick will show. The current pick stays
	// listed (with 0) when nothing matches it.
	import { store } from '#lib/store.svelte.ts';
	import CatAvatar from '#lib/ui/CatAvatar.svelte';
	import { categoryCounts } from '#lib/categories.ts';

	let { compact = false }: { compact?: boolean } = $props();

	const cats = $derived(categoryCounts(store.beforeCategory, store.category, store.subcategory));
	let showAll = $state(false);
	const shown = $derived(compact && !showAll ? cats.filter((c, i) => i < 6 || c.name === store.category) : cats);
</script>

<div class="cf" class:compact role="group" aria-label="Category">
	<button class="cat" class:on={!store.category} aria-pressed={!store.category} onclick={() => store.pickCategory('')}>
		<span class="ph" aria-hidden="true"></span><span class="cname">All categories</span>
	</button>
	{#each shown as c (c.name)}
		{@const on = store.category === c.name}
		<button class="cat" class:on aria-pressed={on} onclick={() => store.pickCategory(on ? '' : c.name)}>
			<CatAvatar category={c.name === 'Uncategorized' ? '' : c.name} amount={-1} size={26} />
			<span class="cname">{c.name}</span>
			<span class="n">{c.n}</span>
		</button>
		{#if on && c.subs.length > 1 || (on && c.subs.length === 1 && c.subs[0][0] !== '(none)')}
			<div class="subs" transition:slide={{ duration: 260, easing: quintOut }} role="group" aria-label="{c.name} subcategories">
				{#each c.subs as [s, n] (s)}
					{@const son = store.subcategory === s}
					<button class="sub stagger-in" style="--i: {Math.min(c.subs.findIndex((x) => x[0] === s), 8)}" class:on={son} aria-pressed={son} onclick={() => store.pickCategory(c.name, son ? '' : s)}>
						{#if s !== '(none)'}<CatAvatar category={c.name} sub={s} amount={-1} size={22} badge={false} />{/if}
						<span class="cname">{s === '(none)' ? 'No subcategory' : s}</span>
						<span class="n">{n}</span>
					</button>
				{/each}
			</div>
		{/if}
	{/each}
	{#if compact && cats.length > shown.length}
		<button class="more" onclick={() => (showAll = true)}>All {cats.length} categories</button>
	{/if}
</div>

<style>
	.cf {
		display: grid;
		gap: 2px;
	}
	.cat,
	.sub {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		min-height: 36px;
		padding: 4px 8px;
		border-radius: 10px;
		background: none;
		border: 0;
		color: var(--fg);
		font-size: 13px;
		text-align: left;
	}
	.cat:hover,
	.sub:hover {
		background: var(--fill-hover);
	}
	.cat.on,
	.sub.on {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.subs {
		display: grid;
		gap: 2px;
		margin: 2px 0 6px 20px;
		padding-left: 10px;
		border-left: 2px solid var(--sep);
	}
	.sub {
		font-size: 12px;
		min-height: 32px;
	}
	.ph {
		width: 26px;
		height: 26px;
		flex: none;
	}
	.cname {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.n {
		font-size: 11px;
		color: var(--dim-3);
		font-variant-numeric: tabular-nums;
	}
	.more {
		justify-self: start;
		min-height: 36px;
		padding: 0 8px;
		background: none;
		border: 0;
		color: var(--accent-text);
		font-weight: 700;
		font-size: 13px;
	}
	@media (pointer: coarse) {
		.cat,
		.sub,
		.more {
			min-height: 44px;
		}
	}
</style>

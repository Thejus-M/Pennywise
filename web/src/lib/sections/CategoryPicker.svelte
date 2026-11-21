<script lang="ts">
	import Icon from '#lib/ui/Icon.svelte';
	// The widget's ring-tile category picker: main step, then sub step.
	// Expense or income categories follow the amount's sign.
	import { store } from '#lib/store.svelte.ts';

	let {
		amount,
		current = '',
		onpick
	}: { amount: number; current?: string; onpick: (cat: string, sub: string) => void } = $props();

	const kind = $derived(amount < 0 ? 'expense' : 'income');
	const list = $derived(
		store.categories.filter((c: any) => c.type === kind || (c.type !== 'income' && c.type !== 'expense' && c.type !== 'balance'))
	);
	let main = $state<any>(null);
</script>

<div class="picker">
	{#if !main}
		<div class="grid four">
			{#each list as c (c.name)}
				<button class="tile" class:current={c.name === current} onclick={() => (c.subcategories?.length ? (main = c) : onpick(c.name, ''))}>
					<span class="ring" style="--c: {c.color || 'var(--accent)'}">{c.icon}</span>
					<span class="name cap">{c.name}</span>
				</button>
			{/each}
		</div>
	{:else}
		<div class="sub-head">
			<button class="link cap" onclick={() => (main = null)}><Icon name="left" size={14} /> Back</button>
			<button class="link cap" onclick={() => onpick(main.name, '')}>Just {main.name}</button>
		</div>
		<div class="grid three">
			{#each main.subcategories as s (s)}
				<button class="tile" onclick={() => onpick(main.name, s)}>
					<span class="ring" style="--c: {main.color || 'var(--accent)'}">{main.subIcons?.[s] || main.icon}</span>
					<span class="name cap">{s}</span>
				</button>
			{/each}
		</div>
	{/if}
</div>

<style>
	.picker {
		display: grid;
		gap: calc(6 * var(--dp));
	}
	.grid {
		display: grid;
		gap: calc(4 * var(--dp));
	}
	.four {
		grid-template-columns: repeat(4, minmax(0, 1fr));
	}
	.three {
		grid-template-columns: repeat(3, minmax(0, 1fr));
	}
	.tile {
		display: grid;
		justify-items: center;
		gap: calc(3 * var(--dp));
		padding: calc(6 * var(--dp)) calc(2 * var(--dp));
		border-radius: var(--radius);
		transition: background-color 100ms var(--ease);
	}
	.tile:hover {
		background: var(--fill-hover);
	}
	.tile.current {
		background: var(--fill-selected);
	}
	.ring {
		width: calc(30 * var(--dp));
		height: calc(30 * var(--dp));
		border-radius: 50%;
		border: 1.5px solid color-mix(in srgb, var(--c) 85%, transparent);
		color: color-mix(in srgb, var(--c) 70%, var(--fg));
		display: grid;
		place-items: center;
		font-size: var(--fs-subtitle);
	}
	.name {
		text-align: center;
		line-height: 1.15;
		overflow-wrap: anywhere;
	}
	.sub-head {
		display: flex;
		justify-content: space-between;
	}
	.link {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		color: var(--accent);
		font-weight: 700;
		padding: calc(3 * var(--dp)) calc(4 * var(--dp));
	}
</style>

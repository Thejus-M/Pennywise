<script lang="ts">
	// Who owes what on a split payment or bill: me first (my spend), then each person with what they
	// owe and Paid back / Undo. Used by the split section of a payment (SplitSect) and by the bill slip
	// (BillSlip), where it is printed under the total. `sid` is what the split is saved against.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { store, M } from '#lib/store.svelte.ts';
	import { personInitials, splitColor } from './maths.ts';

	let {
		sid,
		split,
		day,
		order,
		focus = null,
		me = true,
		onpick
	}: { sid: string; split: any; day: string; order: string[]; focus?: string | null; me?: boolean; onpick?: (name: string) => void } = $props();

	const rs = (n: number) => '₹' + M.formatGrouped(Math.round((Number(n) || 0) * 100) / 100);
	// A credit of about that amount within 60 days after the payment (a friend paying back), else cash.
	// A bill not linked yet has no payment: paid back in cash only.
	function creditFor(share: number) {
		if (split?.onBill || !day) return null;
		const end = new Date(day);
		end.setDate(end.getDate() + 60);
		const until = end.toISOString().slice(0, 10);
		return store.transactions.find((x: any) => x.amount > 0 && x.date >= day && x.date <= until && Math.abs(x.amount - share) < 1) ?? null;
	}
</script>

<ul class="shares" aria-label="Who owes what">
	{#if me}
		<li class:on={focus === 'You'} class:off={focus && focus !== 'You'}>
			<button class="pc" style="background:{splitColor('You', order)}" aria-label="Show my lines" onclick={() => onpick?.('You')}>Y</button>
			<span class="sh-nm">You <span class="sh-st">my spend</span></span>
			<span class="num">{rs(split.myShare)}</span>
			<span></span>
		</li>
	{/if}
	{#each split.people as p (p.person)}
		{@const c = p.settled ? null : creditFor(p.share)}
		<li class:on={focus === p.person} class:off={focus && focus !== p.person}>
			<button class="pc" style="background:{splitColor(p.person, order)}" aria-label="Show {p.person}'s lines" onclick={() => onpick?.(p.person)}>{personInitials(p.person)}</button>
			<span class="sh-nm">{p.person} <span class="sh-st" class:ok={p.settled}>{p.settled ? 'paid back ✓' : 'owes'}</span></span>
			<span class="num" class:ok={p.settled}>{rs(p.share)}</span>
			{#if p.settled}
				<button class="link sh-act" onclick={() => store.unsettleSplit(sid, p.person)}>Undo</button>
			{:else}
				<button class="link sh-act" title={c ? 'The credit on ' + M.formatShortDate(c.date) : 'Paid in cash'} onclick={() => store.settleSplit(sid, p.person, c?.id ?? '')}>{c ? `Paid back ${M.formatShortDate(c.date)}?` : 'Mark paid'}</button>
			{/if}
		</li>
	{/each}
</ul>

<style>
	.shares { list-style: none; margin: 0; padding: 0; }
	.shares li { display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto; align-items: center; gap: 8px; min-height: 34px; border-top: 1px solid var(--sep); font-size: 13px; transition: opacity .15s; }
	.shares li:first-child { border-top: 0; }
	.shares li.off { opacity: .4; }
	.sh-nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.sh-st { margin-left: 4px; color: var(--dim-2); font-size: 11px; }
	.sh-st.ok, .num.ok { color: var(--credit); }
	.num { font-family: var(--mono); font-variant-numeric: tabular-nums; font-weight: 600; }
	.link { border: 0; background: none; padding: 0; color: var(--accent); font: inherit; font-weight: 600; font-size: 12px; cursor: pointer; white-space: nowrap; }
	.pc { box-sizing: border-box; display: inline-grid; place-items: center; width: 22px; height: 22px; padding: 0; border: 2px solid var(--bg, #111); border-radius: 50%; color: #111; font-size: 9px; font-weight: 600; line-height: 1; cursor: pointer; transition: transform .12s; }
	.pc:hover, li.on .pc { filter: brightness(1.12); }
	@media (pointer: coarse) { .link { min-height: 44px; padding: 0 4px; } .shares li { min-height: 44px; } }
</style>

<script lang="ts">
	import Icon from '#lib/ui/Icon.svelte';
	// Cashew against the banks (txdb cashew-reconcile): nothing when every account matches; else each account
	// that is off, by how much, and the rows behind it (a second copy, a row only in Cashew, a row only at the bank).
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { store, M } from '#lib/store.svelte.ts';
	import { api } from '#lib/api.ts';
	let r = $state<any>(null);
	let open = $state(false);
	let asked = '';
	$effect(() => {
		const key = store.cashewTracks ? String(store.cachedAt) : '';
		if (!key || key === asked) return;
		asked = key;
		api.get<any>('/cashew/reconcile').then((x) => (r = x)).catch(() => null);
	});
	// txdb gives each account a state: ok, sending (the rows the next sync sends make up the gap), waiting (a card's
	// bank total counts a payment before its list shows it; the row comes in 1–3 days), off. Only "off" is a problem:
	// a gap that a sync or the next fetch closes is not shown as one (2026-12-10).
	const st = (a: any) => a.state ?? (Math.abs(a.diff) >= 0.01 ? 'off' : 'ok');
	const off = $derived((r?.accounts ?? []).filter((a: any) => st(a) === 'off'));
	const waiting = $derived((r?.accounts ?? []).filter((a: any) => st(a) === 'waiting'));
	const name = (a: any) => a.label || a.account;
	// diff = bank − Cashew: which side is higher, in words. For a card both are negative (money owed).
	const side = (a: any) => {
		const card = a.bank < 0 || a.cashew < 0;
		const gap = '₹' + M.formatGrouped(Math.round(Math.abs(a.diff) * 100) / 100);
		const cashewMore = card ? a.diff > 0 : a.diff < 0;
		return card ? `Cashew owes ${gap} ${cashewMore ? 'more' : 'less'} than the bank` : `Cashew has ${gap} ${cashewMore ? 'more' : 'less'} than the bank`;
	};
	const rs = (n: number) => (n < 0 ? '−' : '') + '₹' + M.formatGrouped(Math.round(Math.abs(n) * 100) / 100);
</script>

{#if !off.length && waiting.length}
	<p class="wait">{waiting.map((a: any) => `${name(a)}: ${rs(Math.abs(a.diff))} counted by the bank, not listed yet`).join(' · ')}. It comes with a fetch in 1–3 days; no correction needed.</p>
{/if}
{#if off.length}
	<section class="card cc" aria-label="Cashew does not match the banks">
		<button class="head" onclick={() => (open = !open)} aria-expanded={open}>
			<span class="warn"><Icon name="alert" size={16} /></span>
			<span class="t"><b>Cashew is off on {off.length} {off.length === 1 ? 'account' : 'accounts'}</b>
				<span class="s">{off.map((a: any) => `${name(a)} ${rs(a.cashew - a.bank)}`).join(' · ')}</span></span>
			<span class="go">{open ? 'Hide' : 'Why'}</span>
		</button>
		{#if open}
			{#each off as a (a.account)}
				<div class="acc">
					<p><b>{name(a)}</b> · bank {rs(a.bank)} · Cashew {rs(a.cashew)}. {side(a)}.</p>
					<ul>
						{#each a.doubles as x (x.pk)}<li><span class="tag d">second copy</span>{x.day} · {x.name} <span class="num">{rs(x.amount)}</span></li>{/each}
						{#each a.onlyCashew as x (x.pk)}<li><span class="tag c">only in Cashew</span>{x.day} · {x.name} <span class="num">{rs(x.amount)}</span></li>{/each}
						{#each a.corrections ?? [] as x (x.pk)}<li><span class="tag c">balance correction</span>{x.day} · {x.name || 'Updated Total Balance'} <span class="num">{rs(x.amount)}</span></li>{/each}
						{#each a.onlyBank as x (x.id)}<li><span class="tag b">only at the bank</span>{x.day} · {x.title} <span class="num">{rs(x.amount)}</span></li>{/each}
						{#if Math.abs(a.unexplained ?? a.diff) >= 0.01}<li class="dim"><span class="num">₹{M.formatGrouped(Math.round(Math.abs(a.unexplained ?? a.diff) * 100) / 100)}</span> is not in any row of the last 45 days. The bank counts something its fetched rows do not show, for example a credit, a reversal or a fee.</li>{/if}
					</ul>
				</div>
			{/each}
		{/if}
	</section>
{/if}

<style>
	.cc { padding: 0; overflow: hidden; }
	.head { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 12px; width: 100%; padding: 16px 16px; border: 0; background: none; color: var(--fg); font: inherit; text-align: left; cursor: pointer; }
	.warn { color: var(--pending); font-size: 18px; }
	.t { display: grid; gap: 2px; min-width: 0; }
	.s { color: var(--dim-2); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.go { color: var(--accent-text, var(--accent)); font-size: 13px; }
	.acc { padding: 0 16px 12px; border-top: 1px solid var(--sep); }
	.acc p { margin: 12px 0 8px; font-size: 13px; }
	ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; font-size: 12px; }
	.tag { display: inline-block; margin-right: 8px; padding: 0 8px; border-radius: 999px; font-size: 11px; }
	.tag.d { background: color-mix(in srgb, var(--debit) 20%, transparent); }
	.tag.c { background: color-mix(in srgb, var(--pending) 20%, transparent); }
	.tag.b { background: color-mix(in srgb, var(--accent) 20%, transparent); }
	.num { font-family: var(--mono); }
	.dim { color: var(--dim-2); }
	.wait { margin: 0; padding: 8px 16px; color: var(--dim-2); font-size: 12px; }
</style>

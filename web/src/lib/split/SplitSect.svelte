<script lang="ts">
	// Who had what on a split payment or bill (txdb splits): the people and what each owes, and
	// each bill line with the people who had it. Used by the payment's panel (RowPanel) and by the
	// bill view on the Receipts page (ReceiptView). `sid` is what the split is saved against: the
	// payment's id, or the bill's id while the bill is not linked yet.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { store, M } from '#lib/store.svelte.ts';
	import { lineShares, personInitials, splitColor } from './maths.ts';
	import { shareModel } from './share.ts';
	import ShareSheet from './ShareSheet.svelte';

	// people: list each person with paid back / owes even when the bill lines show (the bill view).
	let { sid, split, receipt = null, title, day, people = false }: { sid: string; split: any; receipt?: any; title: string; day: string; people?: boolean } = $props();

	const splitOrder = $derived<string[]>(['You', ...((split?.detail?.people as string[]) ?? (split?.people ?? []).map((p: any) => p.person))]);
	let sharing = $state(false);
	let focusP = $state<string | null>(null);
	let focusLine = $state<number | null>(null);
	let hoverSeg = $state<{ line: number; name: string; amount: number; pct: number } | null>(null);
	function pickP(n: string, line: number | null = null) {
		if (focusP === n && (focusLine === line || line === null)) { focusP = null; focusLine = null; return; }
		focusP = n;
		focusLine = line;
	}
	const shareOf = (n: string) => (n === 'You' ? split?.myShare : (split?.people ?? []).find((p: any) => p.person === n)?.share) ?? 0;
	// A credit of about that amount within 60 days after the payment (a friend paying back), else cash.
	// A bill not linked yet has no payment: paid back in cash only.
	function creditFor(share: number) {
		if (split?.onBill || !day) return null;
		const end = new Date(day);
		end.setDate(end.getDate() + 60);
		const until = end.toISOString().slice(0, 10);
		return store.transactions.find((x: any) => x.amount > 0 && x.date >= day && x.date <= until && Math.abs(x.amount - share) < 1) ?? null;
	}
	const settledOf = (n: string) => (split?.people ?? []).find((p: any) => p.person === n)?.settled ?? false;
	const rs = (n: number) => '₹' + M.formatGrouped(Math.round((Number(n) || 0) * 100) / 100);
	const sm = $derived(split ? shareModel(title, day ? M.formatFullDate(day) : '', split, receipt) : null);
</script>

	<div class="sect split-sect">
		{#if split}
			<div class="sect-head">
				<span class="lbl">{receipt ? 'Who had what' : 'Split · ' + (split.people.length + 1)}</span>
				<span class="acts"><button class="link" onclick={() => (sharing = true)}>Share</button><a class="link" href="/split/{sid}">Edit split</a></span>
			</div>
			<p class="split-line">mine <b class="num">{rs(split.myShare)}</b> of {rs(split.paid)}{#if split.owed > 0.005} · <span class="owed">{rs(split.owed)} owed</span>{:else} · all paid back ✓{/if}</p>
			{#if !receipt || people}
				<ul class="shares" aria-label="Who shares">
					{#each split.people as p (p.person)}
						{@const c = p.settled ? null : creditFor(p.share)}
						<li>
							<span class="pc" style="background:{splitColor(p.person, splitOrder)}">{personInitials(p.person)}</span>
							<span class="sh-nm">{p.person}</span>
							<span class="num">{rs(p.share)}</span>
							{#if p.settled}
								<span class="sh-st ok">paid back ✓</span><button class="link sh-act" onclick={() => store.unsettleSplit(sid, p.person)}>Undo</button>
							{:else}
								<span class="sh-st">owes</span><button class="link sh-act" title={c ? 'The credit on ' + M.formatShortDate(c.date) : 'Paid in cash'} onclick={() => store.settleSplit(sid, p.person, c?.id ?? '')}>{c ? `Paid back ${M.formatShortDate(c.date)}?` : 'Mark paid'}</button>
							{/if}
						</li>
					{/each}
				</ul>
			{/if}
			{#if receipt && split.detail}
				<ul class="who-had" class:focusing={!!focusP}>
					{#each (receipt.items ?? []).filter((i: any) => Number(i.amount) > 0) as it (it.line)}
						{@const sh = lineShares(split.detail, it.line, it.amount)}
						{@const mineHere = focusP ? sh.find((x: any) => x.name === focusP) : null}
						{@const show = hoverSeg && hoverSeg.line === it.line ? hoverSeg.name : focusP && mineHere ? focusP : null}
						{@const sx = show ? sh.find((x: any) => x.name === show) : null}
						<li class:has={!!mineHere} class:off={focusP && !mineHere}>
							<span class="wh-nm">{it.description}</span>
							<span class="circles">
								{#each sh.slice(0, 3) as x (x.name)}<button class="pc" class:on={focusP === x.name} style="background:{splitColor(x.name, splitOrder)}" title="{x.name}: {rs(x.amount)} ({x.pct}%)" aria-label="{x.name}: {rs(x.amount)}" onclick={() => pickP(x.name, it.line)}>{x.name === 'You' ? 'Y' : personInitials(x.name)}</button>{/each}
								{#if sh.length > 3}<button class="pc more" title={sh.slice(3).map((x: any) => `${x.name}: ${rs(x.amount)}`).join('\n')} >+{sh.length - 3}</button>{/if}
							</span>
							<span class="num">{#if mineHere}<span class="fa">{rs(mineHere.amount)}</span> <span class="dim3">of</span> {/if}{rs(it.amount)}</span>
							<span class="under" class:big={!!sx} role="group" aria-label="Shares of {it.description}">
								{#each sh as x (x.name)}<button class="seg" class:on={sx?.name === x.name} class:faded={!!sx && sx.name !== x.name}
									style="flex:{x.amount};background:{splitColor(x.name, splitOrder)}" aria-label="{x.name}: {rs(x.amount)}, {x.pct}%"
									onmouseenter={() => (hoverSeg = { line: it.line, ...x })} onmouseleave={() => (hoverSeg = null)}
									onclick={() => pickP(x.name, it.line)}>{#if sx?.name === x.name && x.pct >= 30}<span class="in">{rs(x.amount)} · {x.pct}%</span>{/if}</button>{/each}
								{#if sx && sx.pct < 30}<span class="out">{rs(sx.amount)} · {sx.pct}%</span>{/if}
							</span>
							{#if sx && (sx.name !== focusP || focusLine === it.line)}
								<span class="who-line"><i style="background:{splitColor(sx.name, splitOrder)}"></i><b>{sx.name === 'You' ? 'You' : sx.name.split(' ')[0]}</b>{rs(shareOf(sx.name))} in all{#if sx.name !== 'You'} · {settledOf(sx.name) ? 'paid back' : 'owes'}{/if}{#if focusP}<button class="tip-x" aria-label="Clear" onclick={() => { focusP = null; focusLine = null; }}>×</button>{/if}</span>
							{/if}
						</li>
					{/each}
					{#if sm && Math.abs(sm.extras) >= 0.01}
						{@const xs = sm.sharing.map((n) => ({ name: n, amount: sm.extraEach, pct: Math.round(1000 / sm.sharing.length) / 10 }))}
						{@const fx = focusP ? xs.find((x) => x.name === focusP) : null}
						{@const hx = hoverSeg && hoverSeg.line === -1 ? xs.find((x) => x.name === hoverSeg?.name) : null}
						{@const sx = hx ?? fx}
						<li class="tax" class:off={focusP && !fx}>
							<span class="wh-nm">{sm.extras < 0 ? 'Discount' : 'Tax and charges'}<span class="dim3"> · {sm.sharing.length === 1 ? 'yours' : 'split by ' + sm.sharing.length}</span></span>
							<span></span>
							<span class="num">{#if fx}<span class="fa">{rs(fx.amount)}</span> <span class="dim3">of</span> {/if}{rs(sm.extras)}</span>
							<span class="under" class:big={!!sx} role="group" aria-label="Shares of tax and charges">
								{#each xs as x (x.name)}<button class="seg" class:on={sx?.name === x.name} class:faded={!!sx && sx.name !== x.name}
									style="flex:1;background:{splitColor(x.name, splitOrder)}" aria-label="{x.name}: {rs(x.amount)}"
									onmouseenter={() => (hoverSeg = { line: -1, ...x })} onmouseleave={() => (hoverSeg = null)}
									onclick={() => pickP(x.name, -1)}>{#if sx?.name === x.name && x.pct >= 30}<span class="in">{rs(x.amount)} · {x.pct}%</span>{/if}</button>{/each}
								{#if sx && sx.pct < 30}<span class="out">{rs(sx.amount)} · {sx.pct}%</span>{/if}
							</span>
							{#if sm.extrasParts.length}<span class="parts">{sm.extrasParts.map((p) => `${p.label} ${rs(p.amount)}`).join(' · ')}</span>{/if}
						</li>
					{/if}
				</ul>
			{/if}
		{/if}
	</div>

{#if sharing && sm}<ShareSheet m={sm} person={focusP ?? ''} onclose={() => (sharing = false)} />{/if}

<style>
	.sect {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		min-width: 0;
		gap: 6px;
		margin: 10px 0 0;
		padding-top: 10px;
		border-top: 1px solid var(--sep);
	}
	.sect-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}
	.sect-head .lbl {
		font-size: 12px;
		font-weight: 700;
		color: var(--dim-2);
	}
	.acts {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 12px;
	}
	.sect p {
		margin: 0;
	}
	.link {
		color: var(--accent);
		font-weight: 700;
		font-size: var(--fs-caption);
	}
	@media (pointer: coarse) {
		.link { display: inline-flex; align-items: center; min-height: 44px; padding: 0 4px; }
		.acts { gap: 8px 16px; }
	}
	.split-line { margin: 2px 0 6px; }
	.owed { color: var(--debit); }
	.who-had { list-style: none; margin: 4px 0 0; padding: 0; }
	.who-had li { transition: opacity .15s; }
	.who-had li.off { opacity: .35; }
	.fa { color: var(--fg); font-weight: 700; }
	.who-had li { position: relative; }
	.seg { border: 0; padding: 0; min-width: 2px; height: 100%; cursor: pointer; transition: opacity .15s, transform .15s; transform-origin: center; }
	.under { transition: height 180ms var(--ease-out), padding 180ms; }
	.under.big { height: 18px; padding: 4px 0; align-items: center; }
	.under.big .seg { height: 6px; border-radius: 3px; }
	.under.big .seg.on { height: 18px; border-radius: 9px; }
	.seg { display: flex; align-items: center; justify-content: center; overflow: hidden; touch-action: manipulation; }
	.seg .in { padding: 0 6px; color: #111; font-family: var(--mono); font-size: 10px; font-weight: 800; white-space: nowrap; }
	.under .out { flex: none; margin-left: 6px; font-family: var(--mono); font-size: 10px; font-weight: 700; color: var(--fg); white-space: nowrap; }
	.tax .wh-nm { color: var(--dim-1); }
	.parts { grid-column: 1 / -1; color: var(--dim-3); font-size: 11px; }
	.shares { list-style: none; margin: 6px 0 0; padding: 0; }
	.shares li { display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto auto; align-items: center; gap: 8px; min-height: 34px; border-top: 1px solid var(--sep); font-size: 13px; }
	.shares .pc { margin: 0; cursor: default; }
	.sh-nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.sh-st { color: var(--dim-2); font-size: 11px; }
	.sh-st.ok { color: var(--credit); }
	.sh-act { font-size: 12px; }
	.who-line { grid-column: 1 / -1; display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--dim-2); }
	.who-line b { color: var(--fg); font-weight: 600; }
	.who-line i { width: 8px; height: 8px; border-radius: 50%; }
	.seg.faded { opacity: .3; }
	.tip-x { margin-left: 4px; border: 0; background: none; color: var(--dim-2); cursor: pointer; font: inherit; }
	.who-had li { display: grid; grid-template-columns: 1fr auto auto; gap: 2px 8px; align-items: center; padding: 4px 0; font-size: 12px; }
	.wh-nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.circles { display: inline-flex; align-items: center; flex-wrap: nowrap; padding-left: 4px; }
	.pc { box-sizing: border-box; line-height: 1; vertical-align: middle; flex: none; padding: 0; cursor: pointer; transition: transform .12s; display: inline-grid; place-items: center; width: 18px; height: 18px; margin-left: -4px; border-radius: 50%; border: 2px solid var(--bg, #111); color: #111; font-size: 8px; font-weight: 700; }
	.pc.more { width: auto; min-width: 18px; height: 18px; padding: 0 5px; font-size: 9px; border-radius: 9px; background: var(--fill-normal); color: var(--dim-1, var(--fg)); }
	.pc:hover, .pc.on { transform: translateY(-2px) scale(1.15); z-index: 1; }
	.under { grid-column: 1 / -1; display: flex; gap: 1px; height: 3px; padding: 3px 0; box-sizing: content-box; }
</style>

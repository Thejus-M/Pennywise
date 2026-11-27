<script lang="ts">
	// Share a split: everyone or one person, as text or an image (made in the browser).
	import { untrack } from 'svelte';
	import Sheet from './Sheet.svelte';
	import { personInitials, splitColor } from './maths';
	import { money, personPart, shareImage, shareText, type ShareModel } from './share';

	let { m, onclose, person = '' }: { m: ShareModel; onclose: () => void; person?: string } = $props();
	let who = $state(untrack(() => (person === 'You' ? '' : person)));
	let as = $state<'image' | 'text'>('image');
	let url = $state('');
	let blob: Blob | null = null;
	let note = $state('');
	const text = $derived(shareText(m, who || undefined));
	const file = $derived(`split-${m.merchant.replace(/[^a-z0-9]+/gi, '-').toLowerCase()}${who ? '-' + who.split(' ')[0].toLowerCase() : ''}.png`);

	$effect(() => {
		const w = who;
		let gone = false;
		shareImage(m, w || undefined).then((b) => {
			if (gone) return;
			blob = b;
			if (url) URL.revokeObjectURL(url);
			url = URL.createObjectURL(b);
		});
		return () => { gone = true; };
	});
	$effect(() => () => { if (url) URL.revokeObjectURL(url); });

	const flash = (s: string) => { note = s; setTimeout(() => (note = ''), 2500); };
	const canShare = typeof navigator !== 'undefined' && !!navigator.share;
	async function send() {
		try {
			if (as === 'image' && blob) {
				const f = new File([blob], file, { type: 'image/png' });
				if (navigator.canShare?.({ files: [f] })) return await navigator.share({ files: [f], text });
			}
			await navigator.share({ text });
		} catch (e) {
			if ((e as Error).name !== 'AbortError') flash('Could not open sharing. Copy it instead.');
		}
	}
	async function copy() {
		try {
			if (as === 'image' && blob) await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
			else await navigator.clipboard.writeText(text);
			flash(as === 'image' ? 'Image copied' : 'Text copied');
		} catch {
			flash('This browser cannot copy that here. Download it instead.');
		}
	}
	function download() {
		const a = document.createElement('a');
		if (as === 'image') { a.href = url; a.download = file; }
		else { a.href = 'data:text/plain;charset=utf-8,' + encodeURIComponent(text); a.download = file.replace('.png', '.txt'); }
		a.click();
	}
	const ini = (n: string) => (n === 'You' ? 'Me' : personInitials(n));
</script>

<Sheet title="Share split" sub={who ? `${who}'s part · ${money(personPart(m, who).total)}` : `Everyone · ${money(m.paid)}`} {onclose}>
	<div class="who" role="group" aria-label="Whose part">
		<button class="w" class:on={!who} aria-pressed={!who} onclick={() => (who = '')}><span class="av all">All</span><span>Everyone</span></button>
		{#each m.people.filter((p) => !p.you) as p (p.name)}
			<button class="w" class:on={who === p.name} aria-pressed={who === p.name} onclick={() => (who = p.name)} title={p.name}>
				<span class="av" style="--c:{splitColor(p.name, m.order)}">{ini(p.name)}</span><span>{p.name.split(' ')[0]}</span>
			</button>
		{/each}
	</div>
	<div class="seg" role="group" aria-label="Share as">
		<button class:on={as === 'image'} aria-pressed={as === 'image'} onclick={() => (as = 'image')}>Image</button>
		<button class:on={as === 'text'} aria-pressed={as === 'text'} onclick={() => (as = 'text')}>Text</button>
	</div>
	{#if as === 'image'}
		<div class="prev">{#if url}<img src={url} alt="The split, ready to share" />{:else}<span class="hint">Drawing the image</span>{/if}</div>
	{:else}
		<pre class="txt">{text}</pre>
	{/if}
	{#if note}<p class="note" role="status">{note}</p>{/if}
	{#snippet foot()}
		<button class="btn" onclick={copy}>Copy</button>
		<button class="btn ghost" onclick={download}>Download</button>
		<span class="grow"></span>
		{#if canShare}<button class="btn primary" onclick={send}>Share</button>{/if}
	{/snippet}
</Sheet>

<style>
	.who { display: flex; gap: var(--s-1); overflow-x: auto; margin: 0 calc(-1 * var(--s-1)) var(--s-3); padding: 2px var(--s-1) 4px; scrollbar-width: none; }
	.w { flex: none; display: grid; justify-items: center; gap: 4px; width: 64px; padding: var(--s-2) 0; border: 0; border-radius: var(--radius); background: none; color: var(--dim-1); font-size: 11px; font-weight: 600; cursor: pointer; touch-action: manipulation; }
	.w:hover { background: var(--fill-hover); }
	.w span:last-child { max-width: 58px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.w.on { background: var(--fill-selected); color: var(--fg); font-weight: 700; }
	.av { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; background: var(--c); color: #111; font-size: 12px; font-weight: 800; }
	.av.all { background: var(--fill-pressed); color: var(--fg); }
	.w.on .av { box-shadow: 0 0 0 2px var(--raised), 0 0 0 4px var(--c, var(--accent)); }
	.seg { display: flex; padding: 3px; margin-bottom: var(--s-3); border-radius: var(--radius-pill); background: var(--fill-normal); }
	.seg button { flex: 1; min-height: 34px; border: 0; border-radius: var(--radius-pill); background: none; color: var(--dim-1); font-size: var(--t-sm); font-weight: 700; cursor: pointer; }
	.seg button.on { background: var(--surface); color: var(--fg); box-shadow: inset 0 0 0 1px var(--line); }
	.prev { display: grid; place-items: center; min-height: 160px; border-radius: var(--radius); background: var(--sunken); box-shadow: inset 0 0 0 1px var(--line); overflow: hidden; }
	.prev img { display: block; width: 100%; height: auto; }
	.txt { margin: 0; padding: var(--s-3) var(--s-4); border-radius: var(--radius); background: var(--sunken); box-shadow: inset 0 0 0 1px var(--line); font-family: var(--mono); font-size: var(--t-xs); line-height: 1.55; white-space: pre-wrap; }
	.hint { color: var(--dim-2); font-size: var(--t-xs); }
	.note { margin: var(--s-2) 0 0; color: var(--fg); font-size: var(--t-xs); font-weight: 600; }
	.grow { flex: 1; }
	button:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
	@media (pointer: coarse) { .seg button { min-height: 40px; } }
</style>

<script lang="ts">
	import { billThumb, productLine } from '#lib/receipts/photo.ts';
	// The bill splitter for one payment, laid out like Cashew's Bill Splitter: a row of the people in the
	// split, the bill's lines with only the people who had each, and a summary. Choosing who had a line,
	// who is in the split, and importing from Cashew happen in pop-ups (lib/split/Sheet).
	// Same maths and saved detail as the widget's splitter (lib/split).
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import { goto, pushState } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { press } from '#lib/motion.ts';
	import ItemPhoto from '#lib/receipts/ItemPhoto.svelte';
	import OriginalBill from '#lib/receipts/OriginalBill.svelte';
	import { api as photoApi } from '#lib/api.ts';
	import Header from '#lib/sections/Header.svelte';
	import Sheet from '#lib/split/Sheet.svelte';
	import ShareSheet from '#lib/split/ShareSheet.svelte';
	import Stepper from '#lib/split/Stepper.svelte';
	import { shareModel } from '#lib/split/share.ts';
	import * as S from '#lib/split/state.ts';
	import { matchPersonName, parseCashewSplit, personInitials, splitColor } from '#lib/split/maths.ts';

	const id = $derived(page.params.id ?? '');
	// The id is a payment, or a bill (Receipts page): a linked bill means its payment; a bill not linked
	// yet is split against its total, and txdb moves the split to the payment when the bill is linked.
	const bill = $derived<any>(id.startsWith('rcpt-') ? (store.receipts.find((x: any) => x.id === id) ?? null) : null);
	const billTxn = $derived<string>(bill && bill.state === 'linked' && bill.transactionId ? bill.transactionId : '');
	$effect(() => {
		if (billTxn && store.transactions.some((x: any) => x.id === billTxn)) goto(`/split/${billTxn}${page.url.search}`, { replaceState: true });
	});
	const t = $derived<any>(store.transactions.find((x: any) => x.id === id) ?? (bill && !billTxn ? M.billSplitStandIn(bill) : null));
	const receipt = $derived<any>(t ? (t.onBill ? bill : (store.receiptByTxn[t.id] ?? null)) : null);
	let photo = $state(false);
	const paid = $derived(t ? Math.abs(Number(t.amount)) : 0);
	const lines = $derived(S.billLines(receipt, paid));
	const r = (n: number) => '₹' + M.formatGrouped(Math.round((Number(n) || 0) * 100) / 100);

	let draft = $state<S.Draft>({ people: [], items: [], overrides: {} });
	let loadedFor = '';
	$effect(() => {
		const key = (t?.id ?? '') + '|' + lines.map((l) => l.line).join(',');
		if (t && key !== loadedFor) {
			loadedFor = key;
			draft = S.load(t.split, lines);
		}
	});
	const res = $derived<any>(t && draft.items.length ? S.work(draft, lines, paid) : null);
	const order = $derived(['You', ...draft.people]);
	const color = (n: string) => splitColor(n, order);
	const ini = (n: string) => (n === 'You' ? 'You' : personInitials(n));
	const saved = $derived<Record<string, any>>(Object.fromEntries((t?.split?.people ?? []).map((p: any) => [p.person, p])));
	const totalOf = (n: string) => (n === 'You' ? (res?.mine ?? 0) : (res?.shares?.[n] ?? 0));
	/** One person's rupees on one line (before tax and charges). */
	function lineShare(tk: S.Tick, l: S.Line, n: string) {
		if (!tk.people.includes(n)) return 0;
		if (tk.mode === 'amount') return Number(tk.values[n]) || 0;
		const w = (p: string) => (tk.mode === 'even' ? 1 : Math.max(0, Number(tk.values[p]) || 0));
		const tot = tk.people.reduce((a, p) => a + w(p), 0);
		return tot > 0 ? (l.amount * w(n)) / tot : 0;
	}
	function setLine(i: number, people: string[]) {
		draft = { ...draft, items: draft.items.map((x, k) => (k === i ? { ...x, people: [...people], mode: 'even' as S.Mode, values: {} } : x)) };
	}

	// A person picked in the top row lights up their lines.
	let focusP = $state<string | null>(null);

	// ---- pop-ups
	let sheet = $state<'' | 'people' | 'line' | 'import' | 'person' | 'share'>(page.url.searchParams.get('import') === '1' ? 'import' : '');
	let lineIx = $state(0);
	let personSel = $state('');
	// Each pop-up is one history step: the phone's Back (button or gesture) closes it, not the page.
	let pushed = false;
	function open(name: typeof sheet) {
		menu = false;
		if (!pushed) { pushState('', { sheet: name }); pushed = true; }
		sheet = name;
	}
	const openLine = (i: number) => { lineIx = i; open('line'); };
	const openPerson = (n: string) => { personSel = n; open('person'); };
	function close() {
		if (pushed) history.back();
		else sheet = '';
	}
	$effect(() => {
		const inHistory = !!(page.state as any).sheet; // read first, so the effect follows page.state
		if (pushed && !inHistory) { pushed = false; sheet = ''; }
	});

	// ---- people
	let query = $state('');
	let hi = $state(0);
	const known = $derived([...store.people].sort((a: any, b: any) => (b.count || 0) - (a.count || 0) || String(b.lastDate).localeCompare(String(a.lastDate))));
	const hits = $derived.by(() => {
		const q = query.trim().toLowerCase();
		return (q ? known.filter((p: any) => p.name.toLowerCase().includes(q)) : known).slice(0, 30);
	});
	const isNew = $derived(query.trim() !== '' && !store.people.some((p: any) => p.name.toLowerCase() === query.trim().toLowerCase()));
	function togglePerson(name: string) {
		if (draft.people.includes(name)) draft = S.removePerson(draft, name);
		else {
			const n = store.addPerson(name);
			if (n) draft = S.addPerson(draft, n);
		}
	}
	function addNew() {
		const n = store.addPerson(query);
		if (n) draft = S.addPerson(draft, n);
		query = '';
	}
	function onKey(e: KeyboardEvent) {
		const max = hits.length - (isNew ? 0 : 1);
		if (e.key === 'ArrowDown') { e.preventDefault(); hi = Math.min(max, hi + 1); }
		else if (e.key === 'ArrowUp') { e.preventDefault(); hi = Math.max(0, hi - 1); }
		else if (e.key === 'Enter') {
			e.preventDefault();
			if (isNew && hi === 0) addNew();
			else {
				const h = hits[isNew ? hi - 1 : hi];
				if (h) togglePerson(h.name);
				query = '';
			}
		}
	}
	let groupName = $state('');
	let armGroup = $state('');
	function useGroup(g: any) {
		let d = draft;
		for (const m of g.members) d = S.addPerson(d, m);
		draft = d;
	}
	function delGroup(name: string) {
		if (armGroup !== name) { armGroup = name; setTimeout(() => armGroup === name && (armGroup = ''), 3000); return; }
		store.deleteGroup(name);
		armGroup = '';
	}

	// ---- totals
	function creditFor(share: number) {
		if (!t || t.onBill) return null;      // a bill not linked yet: paid back in cash only
		const end = new Date(t.date);
		end.setDate(end.getDate() + 60);
		const until = end.toISOString().slice(0, 10);
		return store.transactions.find((x: any) => x.amount > 0 && x.date >= t.date && x.date <= until && Math.abs(x.amount - share) < 1) ?? null;
	}

	// ---- import
	let pasted = $state('');
	const parsed = $derived<any>(pasted.trim() ? parseCashewSplit(pasted) : null);
	let me = $state('');
	let names = $state<Record<string, string>>({});
	$effect(() => {
		if (!parsed) return;
		const list = store.people.map((p: any) => p.name);
		const m: Record<string, string> = {};
		for (const p of parsed.people) m[p.name] = matchPersonName(p.name, list) || '';
		names = m;
	});
	let importNote = $state('');
	// The split as it was before the first import on this page: Reset puts it back. Each new paste, or a
	// change of "Which one is you?", is applied again from this copy, so importing twice never adds up.
	let preImport = $state<S.Draft | null>(null);
	let fuzzy = $state<Record<number, string>>({});
	function applyNow() {
		if (!parsed) return;
		if (!preImport) preImport = $state.snapshot(draft) as S.Draft;
		const out = S.applyImport(parsed, me, names, lines);
		for (const p of out.draft.people) store.addPerson(p);
		draft = out.draft;
		fuzzy = out.fuzzy;
		const nf = Object.keys(out.fuzzy).length;
		importNote = `Imported ${parsed.people.length} people. ${out.matched} of ${lines.length} lines matched` + (nf ? ` (${nf} by a near name or the price)` : '') + (out.unmatched.length ? `; not on the bill: ${out.unmatched.join(', ')}` : '') + '.';
	}
	function resetImport() {
		if (preImport) draft = preImport;
		preImport = null;
		importNote = '';
		fuzzy = {};
		pasted = '';
		me = '';
	}
	// applied as soon as the text is a Cashew summary: no Import button
	$effect(() => {
		void me;
		void names;
		if (parsed) untrack(() => applyNow());
	});
	// "Which one is you?": a name like Me / You / Myself
	$effect(() => {
		if (!parsed) return;
		untrack(() => {
			if (me && parsed.people.some((p: any) => p.name === me)) return;
			const guess = parsed.people.find((p: any) => /^(me|you|myself|self)$/i.test(p.name.trim()));
			if (guess) me = guess.name;
		});
	});
	/** The clipboard, when it holds a Cashew summary (https only; the browser may ask first). */
	async function fromClipboard() {
		try {
			if (!window.isSecureContext || !navigator.clipboard?.readText) return;
			const t = await navigator.clipboard.readText();
			if (t && parseCashewSplit(t)) pasted = t;
		} catch {
			/* no permission: the text box is there */
		}
	}
	function openImport() {
		open('import');
		if (!pasted.trim()) fromClipboard();
	}
	// a Cashew summary pasted anywhere on the page (not into a field) opens the import with it
	$effect(() => {
		const onPaste = (e: ClipboardEvent) => {
			const el = e.target as HTMLElement;
			if (el?.closest?.('input, textarea, select, [contenteditable]')) return;
			const t = e.clipboardData?.getData('text') ?? '';
			if (!parseCashewSplit(t)) return;
			e.preventDefault();
			pasted = t;
			if (sheet !== 'import') open('import');
		};
		window.addEventListener('paste', onPaste);
		return () => window.removeEventListener('paste', onPaste);
	});

	// ---- save
	// Extract the product photos of this bill's lines again (txdb item-photos)
	let photoBusy = $state(false);
	let photoNote = $state('');
	async function findPhotos() {
		if (!receipt || photoBusy) return;
		photoBusy = true;
		photoNote = '';
		try {
			const res = await photoApi.post<{ found: number; skipped?: string }>(`/receipts/${encodeURIComponent(receipt.id)}/item-photos`);
			photoNote = res.skipped ? res.skipped : `${res.found} photo${res.found === 1 ? '' : 's'} found`;
			await store.refresh(true);
		} catch (e) {
			photoNote = e instanceof Error ? e.message : 'Could not extract the photos';
		} finally {
			photoBusy = false;
		}
	}
	const payload = $derived(t && draft.items.length ? S.savePayload(draft, lines, paid) : null);
	function save() {
		if (!t || !payload) return;
		if ('unsplit' in payload) store.unsplitTxn(t.id);
		else store.splitTxn(t.id, payload.people, payload.detail);
		history.back();
	}
	let armRemove = $state(false);
	function remove() {
		if (!armRemove) { armRemove = true; setTimeout(() => (armRemove = false), 3000); return; }
		store.unsplitTxn(t.id);
		history.back();
	}
	let menu = $state(false);
	// the ⋯ menu closes on a tap anywhere else, and on Esc
	$effect(() => {
		if (!menu) return;
		const off = (e: Event) => { if (!(e.target as HTMLElement).closest('.menu-wrap')) menu = false; };
		const esc = (e: KeyboardEvent) => { if (e.key === 'Escape') menu = false; };
		setTimeout(() => window.addEventListener('pointerdown', off));
		window.addEventListener('keydown', esc);
		return () => { window.removeEventListener('pointerdown', off); window.removeEventListener('keydown', esc); };
	});
	const MODES: [S.Mode, string][] = [['even', 'Even'], ['percent', '%'], ['amount', '₹'], ['shares', 'Shares']];
	const curLine = $derived(lines[lineIx]);
	// Sharing uses what is on screen now, also before Save; it falls back to the saved split while the
	// edits do not add up.
	const liveSplit = $derived.by<any>(() => {
		if (!res?.ok || !payload || 'unsplit' in payload) return null;
		const people = payload.people.map((p) => ({ person: p.person, share: p.amount, settled: !!saved[p.person]?.settled }));
		const owed = people.reduce((a, p) => a + (p.settled ? 0 : p.share), 0);
		return { paid, myShare: res.mine, owed, people, detail: draft };
	});
	const shareSplit = $derived<any>(liveSplit ?? t?.split ?? null);
	const unsaved = $derived.by(() => {
		if (!liveSplit) return false;
		if (!t?.split) return true;
		return JSON.stringify(S.savePayload(S.load(t.split, lines), lines, paid)) !== JSON.stringify(payload);
	});
	const sm = $derived(shareSplit ? shareModel(M.transactionDisplayName(t, store.merchantNames), M.formatFullDate(t.date), shareSplit, receipt) : null);
	let shareWho = $state('');
	const curTick = $derived(draft.items[lineIx]);
	// who has what at a glance: lines per person, and the strip over the lines
	const perPerson = $derived(S.personLines(draft, lines));
	const yoursOnly = $derived(draft.items.filter((tk) => !tk.people.length || (tk.people.length === 1 && tk.people[0] === 'You')).length);
	const taxOf = (n: string) => ((res?.sharing ?? []).includes(n) ? Number(res?.extraEach) || 0 : 0);
	const first = (n: string) => (n === 'You' ? 'You' : (n.split(' ').find((w) => w.length > 1) ?? n.split(' ')[0]));
	const modeText = (m: S.Mode) => (m === 'even' ? 'even' : m === 'percent' ? 'by %' : m === 'amount' ? 'by ₹' : 'by shares');
	// wide screens: the lines as a list, or as a table of people × lines
	let view = $state<'list' | 'table'>((() => { try { return (localStorage.getItem('pw.split.view') as 'list' | 'table') || 'list'; } catch { return 'list'; } })());
	function setView(v: 'list' | 'table') {
		view = v;
		try { localStorage.setItem('pw.split.view', v); } catch { /* private window */ }
	}
</script>

<svelte:head><title>Split · pennywise</title></svelte:head>

{#snippet avatars(list: string[], max: number)}
	<span class="stack">
		{#each list.slice(0, list.length > max ? max - 1 : max) as n (n)}<span class="av sm" style="--c:{color(n)}" title={n}>{ini(n)}</span>{/each}
		{#if list.length > max}<span class="av sm more">+{list.length - max + 1}</span>{/if}
	</span>
{/snippet}

<main class="page" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	{#if !t}
		<p class="empty">{!store.snap ? 'Loading…' : bill && !(Number(bill.total) > 0) ? 'This bill has no total yet. Open the bill and give it a total, then split it.' : 'This payment is not in the list.'}</p>
	{:else}
		<header class="top">
			{#if store.wide}<button class="icon-btn" onclick={() => history.back()} aria-label="Back"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg></button>{/if}
			<div class="ttl">
				<h1>{M.transactionDisplayName(t, store.merchantNames)}</h1>
				<p class="meta">{t.split ? 'Edit split' : 'Split with friends'}{t.date ? ' · ' + M.formatFullDate(t.date) : ''}{t.onBill ? ' · bill not linked yet' : ''}</p>
			</div>
			{#if receipt && (receipt.storedPath || receipt.imageSaved)}
				<button class="thumb" class:on={photo} onclick={() => (photo = !photo)} aria-pressed={photo} aria-label={photo ? 'Hide the bill photo' : 'Show the bill photo'} title="Check the lines against the photo">
					<img class:product={!!productLine(receipt)} src={billThumb(receipt)} alt="" loading="lazy" />
				</button>
			{/if}
			<span class="fig">{r(paid)}</span>
			<div class="menu-wrap">
				<button class="icon-btn" aria-label="More" aria-expanded={menu} onclick={() => (menu = !menu)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6h.01M12 12h.01M12 18h.01" /></svg></button>
				{#if menu}
					<div class="menu" role="menu">
						{#if sm}<button role="menuitem" onclick={() => { shareWho = ''; open('share'); }}>Share the split</button>{/if}
						<button role="menuitem" onclick={openImport}>Import from Cashew</button>
						<button role="menuitem" onclick={() => { menu = false; draft = S.setAll(draft, 'everyone'); }}>Share every line with everyone</button>
						<button role="menuitem" onclick={() => { menu = false; draft = S.setAll(draft, 'mine'); }}>Make every line mine</button>
						{#if Object.keys(draft.overrides).length}<button role="menuitem" onclick={() => { menu = false; draft = S.resetOverrides(draft); }}>Reset typed totals</button>{/if}
						{#if t.split}<button role="menuitem" class="danger" onclick={remove}>{armRemove ? 'Click again to remove' : 'Remove split'}</button>{/if}
					</div>
				{/if}
			</div>
		</header>

		<!-- the people in the split, one row; + opens the people pop-up -->
		<div class="people" role="group" aria-label="People in the split">
			{#each order as n (n)}
				<button class="person" class:on={focusP === n} class:dim={focusP && focusP !== n} style="--c:{color(n)}" aria-pressed={focusP === n} onclick={() => (focusP = focusP === n ? null : n)} title="{n}: {r(totalOf(n))}">
					<span class="av lg">{ini(n)}</span>
					<span class="pn">{n === 'You' ? 'You' : n.split(' ')[0]}</span>
					<span class="pt">{r(totalOf(n))}</span>
				</button>
			{/each}
			<button class="person add" onclick={() => open('people')} aria-label="Add or remove people">
				<span class="av lg plus"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg></span>
				<span class="pn">People</span>
			</button>
		</div>
		<div class="quick" role="group" aria-label="Split actions">
			{#if store.cashewTracks}<button class="chip-btn" onclick={openImport}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg>Import from Cashew</button>{/if}
			{#if receipt && (receipt.items ?? []).length}<button class="chip-btn" disabled={photoBusy} title="Crop each product's photo from the bill's screenshot" onclick={findPhotos}><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2" /><circle cx="9" cy="10" r="1.5" /><path d="M21 16l-5-5-8 8" /></svg>{photoBusy ? 'Extracting…' : 'Product photos'}</button>{/if}
			<button class="chip-btn" disabled={!sm || !draft.people.length} title={sm && draft.people.length ? 'Send the split as text or an image' : 'Add people first'} onclick={() => { shareWho = ''; open('share'); }}><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="18" cy="5" r="2.5" /><circle cx="6" cy="12" r="2.5" /><circle cx="18" cy="19" r="2.5" /><path d="M8.2 10.8l7.6-4.4M8.2 13.2l7.6 4.4" /></svg>Share</button>
			{#if photoNote}<span class="pnote" role="status">{photoNote}</span>{/if}
		</div>
		{#if importNote}<p class="note">{importNote} {#if preImport}<button class="link" onclick={resetImport}>Reset</button>{/if}</p>{/if}

		<div class="strip" role="status">
			<span><b>{lines.length}</b> {lines.length === 1 ? 'line' : 'lines'}</span>
			<span><b>{order.length}</b> {order.length === 1 ? 'person' : 'people'}</span>
			{#if yoursOnly}<span><b>{yoursOnly}</b> only yours</span>{/if}
			{#if Object.keys(fuzzy).length}<span class="fz">~ {Object.keys(fuzzy).length} matched by a near name</span>{/if}
			{#if store.wide && draft.people.length}
				<span class="grow"></span>
				<span class="seg sm" role="group" aria-label="View">
					<button class:on={view === 'list'} aria-pressed={view === 'list'} onclick={() => setView('list')}>List</button>
					<button class:on={view === 'table'} aria-pressed={view === 'table'} onclick={() => setView('table')}>Table</button>
				</span>
			{/if}
		</div>

		<div class="grid" class:ph={photo}>
			{#if photo && receipt}
				<!-- the bill photo beside the lines (wide), or over the page (phone): check who had what against it -->
				<aside class="photo" aria-label="The bill photo">
					<button class="icon-btn ph-x" onclick={() => (photo = false)} aria-label="Hide the bill photo"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg></button>
					{#each [receipt.id, ...(receipt.pages ?? []).map((x: any) => x.id)] as pid (pid)}<img src="/api/receipts/{pid}/image" alt="The bill" loading="lazy" />{/each}
				</aside>
			{/if}
			{#if store.wide && view === 'table' && draft.people.length}
			<section class="card tbl-card" aria-label="Who had each line">
				<div class="tbl-wrap">
					<table class="tbl">
						<thead><tr><th class="tl">Line</th>{#each order as n (n)}<th><span class="av sm" style="--c:{color(n)}" title={n}>{ini(n)}</span><span class="tn">{first(n)}</span></th>{/each}<th class="tr">₹</th></tr></thead>
						<tbody>
							{#each lines as l, i (l.line)}{@const tk = draft.items[i]}
								{#if tk}
									<tr class:bad={res?.lineErrors?.[l.line]}>
										<td class="tl"><button class="tline" onclick={() => openLine(i)}>{l.description}{#if fuzzy[l.line]}<span class="fz"> ~</span>{/if}</button><span class="hint">{tk.people.length}/{order.length} · {modeText(tk.mode)}</span></td>
										{#each order as n (n)}{@const on = tk.people.includes(n)}
											<td class="cell" class:on><button aria-pressed={on} aria-label="{n} on {l.description}" onclick={() => (draft = S.toggle(draft, l.line, n))}>{on ? r(lineShare(tk, l, n)) : '·'}</button></td>
										{/each}
										<td class="tr">{r(l.amount)}</td>
									</tr>
								{/if}
							{/each}
							{#if res && Math.abs(res.extras) >= 0.01}
								<tr class="quiet-r"><td class="tl">Tax and charges</td>{#each order as n (n)}<td class="cell">{taxOf(n) ? r(taxOf(n)) : ''}</td>{/each}<td class="tr">{r(res.extras)}</td></tr>
							{/if}
						</tbody>
						<tfoot><tr><td class="tl">Total</td>{#each order as n (n)}<td class="cell b">{r(totalOf(n))}</td>{/each}<td class="tr b">{r(paid)}</td></tr></tfoot>
					</table>
				</div>
			</section>
			{:else}
			<section class="card" aria-label="Bill lines">
				<ul class="lines">
					{#each lines as l, i (l.line)}
						{@const tk = draft.items[i]}
						{#if tk}
							{@const mine = focusP ? lineShare(tk, l, focusP) : 0}
							<li class:off={focusP && !tk.people.includes(focusP)} class:bad={res?.lineErrors?.[l.line]}>
								<button class="line" onclick={() => openLine(i)}>
									<span class="ln">{#if l.photo && receipt}<ItemPhoto receiptId={receipt.id} line={l.line} alt={l.description} />{/if}{l.description}{#if l.qty && l.qty !== 1}<span class="q"> × {l.qty}</span>{/if}</span>
									<span class="la">{#if focusP && mine > 0}<b>{r(mine)}</b><span class="of">&nbsp;of&nbsp;</span>{/if}{r(l.amount)}</span>
									<span class="lw">
										{#if tk.people.length === 0 || (tk.people.length === 1 && tk.people[0] === 'You')}<span class="yours">Yours</span>
										{:else}
											<span class="cnt" title="{tk.people.length} of {order.length} people">{tk.people.length}/{order.length}</span>
											{#if tk.people.length > 1}<span class="mode">{modeText(tk.mode)}</span>{/if}
											{#each tk.people as p (p)}{@const v = lineShare(tk, l, p)}
												<span class="pchip" class:lit={focusP === p} style="--c:{color(p)}"><i></i>{first(p)}<span class="pa">{r(v)}</span></span>
											{/each}
										{/if}
										{#if fuzzy[l.line]}<span class="fz" title="Cashew called it: {fuzzy[l.line]}">~ {fuzzy[l.line]}</span>{/if}
									</span>
									{#if tk.people.length > 1}
										<span class="bar" aria-hidden="true">{#each tk.people as p (p)}{@const v = lineShare(tk, l, p)}{#if v > 0}<span class:lit={focusP === p} class:fade={focusP && focusP !== p} style="flex:{v};background:{color(p)}"></span>{/if}{/each}</span>
									{/if}
								</button>
							</li>
						{/if}
					{/each}
					{#if res && Math.abs(res.extras) >= 0.01}
						<li class="quiet"><span>Tax and charges <span class="hint">· split by {res.sharing.length}</span></span><span class="la">{r(res.extras)}</span></li>
					{/if}
					<li class="quiet total"><span>Paid</span><span>{r(paid)}</span></li>
				</ul>
			</section>
			{#if receipt}<OriginalBill {receipt} />{/if}
			{/if}

			<aside class="card summary" aria-label="Summary">
				<h2>Summary</h2>
				{#if res}
					<ul class="sum-list">
						{#each order as n (n)}
							{@const sv = saved[n]}
							<li class:on={focusP === n}>
								<button class="srow" onclick={() => (n === 'You' ? (focusP = focusP === n ? null : n) : openPerson(n))}>
									<span class="av" style="--c:{color(n)}">{ini(n)}</span>
									<span class="sn">{n === 'You' ? 'You' : n}
										<span class="hint">{n === 'You' ? 'my spend' : sv?.settled ? 'paid back ✓' : sv ? 'owes' : 'new'} · {perPerson[n]?.count ?? 0} {perPerson[n]?.count === 1 ? 'line' : 'lines'}{taxOf(n) ? ' + tax ' + r(taxOf(n)) : ''}{#if draft.overrides[n] !== undefined}{@const fromLines = (perPerson[n]?.amount ?? 0) + taxOf(n)}{Math.abs(fromLines - totalOf(n)) >= 0.01 ? ' · fixed, lines say ' + r(fromLines) : ' · fixed'}{/if}</span>
									</span>
									<span class="sa" class:ok={sv?.settled}>{r(totalOf(n))}</span>
								</button>
							</li>
						{/each}
					</ul>
					<p class="check" class:bad={!res.ok} role="status">{res.ok ? `Adds up to ${r(res.total)}` : `More than the ${r(paid)} paid`}</p>
					{#if store.wide}
						<div class="acts">
							<button class="btn" use:press onclick={() => history.back()}>Cancel</button>
							<button class="btn primary" use:press disabled={!payload} onclick={save} data-edit>Save split</button>
						</div>
					{/if}
				{/if}
			</aside>
		</div>

		{#if res && !store.wide}
			<div class="dock">
				<span class="dock-fig"><span class="hint">Mine</span>{r(res.mine)}</span>
				<button class="icon-btn" disabled={!sm || !draft.people.length} aria-label="Share the split" onclick={() => { shareWho = ''; open('share'); }}><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="18" cy="5" r="2.5" /><circle cx="6" cy="12" r="2.5" /><circle cx="18" cy="19" r="2.5" /><path d="M8.2 10.8l7.6-4.4M8.2 13.2l7.6 4.4" /></svg></button>
				<button class="btn primary" disabled={!payload} onclick={save} data-edit>Save split</button>
			</div>
		{/if}

		<!-- pop-ups -->
		{#if sheet === 'line' && curLine && curTick}
			<Sheet title={curLine.description} sub="{r(curLine.amount)}{curLine.qty && curLine.qty !== 1 ? ' · ' + curLine.qty + ' × ' + r(curLine.rate ?? 0) : ''}" onclose={close}>
				<div class="seg" role="group" aria-label="How it is shared">
					{#each MODES as [m, label] (m)}<button class:on={curTick.mode === m} aria-pressed={curTick.mode === m} onclick={() => (draft = S.setMode(draft, curLine.line, curLine.amount, m))}>{label}</button>{/each}
				</div>
				<ul class="pick">
					{#each order as p (p)}
						{@const on = curTick.people.includes(p)}
						<li>
							<label class="prow" class:on>
								<input type="checkbox" checked={on} onchange={() => (draft = S.toggle(draft, curLine.line, p))} />
								<span class="av" style="--c:{on ? color(p) : 'var(--track)'}">{ini(p)}</span>
								<span class="pname">{p === 'You' ? 'You' : p}</span>
								{#if on && curTick.people.length > 1}
									<!-- even shows 1 share each: a step makes it a split by shares -->
									<Stepper label={p === 'You' ? 'Your part' : p} value={curTick.mode === 'even' ? 1 : (curTick.values[p] ?? 0)}
										unit={curTick.mode === 'percent' ? '%' : curTick.mode === 'amount' ? '' : '×'} prefix={curTick.mode === 'amount' ? '₹' : ''}
										max={curTick.mode === 'percent' ? 100 : curTick.mode === 'amount' ? curLine.amount : Infinity}
										locked={(curTick.mode === 'percent' || curTick.mode === 'amount') && (curTick.locked ?? []).includes(p)}
										onunlock={() => (draft = S.unlock(draft, curLine.line, p))}
										onchange={(v) => (draft = S.setValue(draft, curLine.line, p, v, curLine.amount))} />
								{/if}
								<span class="pv">{on && !(curTick.mode === 'amount' && curTick.people.length > 1) ? r(lineShare(curTick, curLine, p)) : ''}</span>
							</label>
						</li>
					{/each}
				</ul>
				{#if (curTick.mode === 'percent' || curTick.mode === 'amount') && curTick.people.length > 1}
					{@const left = S.rest(curTick, curLine.amount)}
					{@const u = (n: number) => (curTick.mode === 'percent' ? M.formatGrouped(Math.round(n * 100) / 100) + '%' : r(n))}
					<div class="rest" class:ok={Math.abs(left) < 0.01} role="status">
						{#if Math.abs(left) < 0.01}<span>Adds up to {curTick.mode === 'percent' ? '100%' : r(curLine.amount)} ✓</span>
						{:else}
							<span><b>{u(Math.abs(left))}</b> {left > 0 ? 'left to give' : 'too much'}</span>
							<span class="give">{left > 0 ? 'Give to' : 'Take from'}
								{#each curTick.people as p (p)}<button class="chip" onclick={() => (draft = S.giveRest(draft, curLine.line, p, curLine.amount))}>{p === 'You' ? 'You' : p.split(' ')[0]}</button>{/each}
							</span>
						{/if}
					</div>
				{/if}
				<p class="hint keys">↑ ↓ change a value · Shift ×10 · the others follow; 🔒 = set by hand</p>
				{#snippet foot()}
					<button class="btn" onclick={() => setLine(lineIx, order)}>Everyone</button>
					<button class="btn" onclick={() => setLine(lineIx, ['You'])}>Only me</button>
					<span class="grow"></span>
					{#if lineIx < lines.length - 1}<button class="btn" onclick={() => (lineIx += 1)}>Next</button>{/if}
					<button class="btn primary" onclick={close}>Done</button>
				{/snippet}
			</Sheet>
		{/if}

		{#if sheet === 'people'}
			<Sheet title="People" sub="{order.length} in this split" onclose={close}>
				<div class="search">
					<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="6" /><path d="M20 20l-4.5-4.5" /></svg>
					<input placeholder="Search or add a name" bind:value={query} onkeydown={onKey} oninput={() => (hi = 0)} aria-label="Search people" />
				</div>
				{#if store.groups.length && !query.trim()}
					<div class="groups">
						{#each store.groups as g (g.name)}
							<span class="grp"><button class="chip" onclick={() => useGroup(g)} title={g.members.join(', ')}>{g.name} <span class="hint">{g.members.length}</span></button><button class="icon-btn xs" class:armed={armGroup === g.name} aria-label="Delete group {g.name}" title={armGroup === g.name ? 'Click again to delete' : 'Delete group'} onclick={() => delGroup(g.name)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg></button></span>
						{/each}
					</div>
				{/if}
				<ul class="pick">
					{#if isNew}<li><button class="prow new" class:hi={hi === 0} onclick={addNew}><span class="av plus"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg></span>Add "{query.trim()}"</button></li>{/if}
					{#if !query.trim()}
						{#each draft.people.filter((n) => !known.some((k: any) => k.name === n)) as n (n)}
							<li><label class="prow on"><input type="checkbox" checked onchange={() => togglePerson(n)} /><span class="av" style="--c:{color(n)}">{ini(n)}</span><span class="pname">{n}</span></label></li>
						{/each}
					{/if}
					{#each hits as p, i (p.name)}
						{@const on = draft.people.includes(p.name)}
						<li><label class="prow" class:on class:hi={hi === (isNew ? i + 1 : i)}><input type="checkbox" checked={on} onchange={() => togglePerson(p.name)} /><span class="av" style="--c:{on ? color(p.name) : 'var(--track)'}">{ini(p.name)}</span><span class="pname">{p.name}</span>{#if p.count}<span class="hint">{p.count}×</span>{/if}</label></li>
					{/each}
				</ul>
				{#snippet foot()}
					{#if draft.people.length > 1}
						<input class="gname" placeholder="Save these {draft.people.length} as…" bind:value={groupName} aria-label="Group name" />
						<button class="btn" disabled={!groupName.trim()} onclick={() => { store.saveGroup(groupName, draft.people); groupName = ''; }}>Save group</button>
					{:else}<span class="grow"></span>{/if}
					<button class="btn primary" onclick={close}>Done</button>
				{/snippet}
			</Sheet>
		{/if}

		{#if sheet === 'person' && personSel}
			{@const sv = saved[personSel]}
			<Sheet title={personSel} sub={sv ? (sv.settled ? 'Paid back' : 'Owes ' + r(sv.share)) : 'Not saved yet'} onclose={close}>
				<label class="field-l">Total
					<span class="tot">
						<Stepper label="Total" prefix="₹" max={paid} value={totalOf(personSel)} locked={draft.overrides[personSel] !== undefined}
							onchange={(v) => (draft = S.setOverride(draft, personSel, v))} />
						{#if draft.overrides[personSel] !== undefined}<button class="btn" onclick={() => (draft = S.setOverride(draft, personSel, null))}>Use the lines</button>{/if}
					</span>
				</label>
				<p class="hint">Type a total to fix it. The rest is spread over the others.</p>
				<h3>Lines</h3>
				<ul class="mini">
					{#each lines as l, i (l.line)}{@const v = draft.items[i] ? lineShare(draft.items[i], l, personSel) : 0}{#if v > 0}<li><span>{l.description}</span><span class="la">{r(v)}</span></li>{/if}{/each}
				</ul>
				{#snippet foot()}
					<button class="btn danger" onclick={() => { draft = S.removePerson(draft, personSel); close(); }}>Remove</button>
					{#if sm && totalOf(personSel) > 0}<button class="btn" onclick={() => { shareWho = personSel; sheet = 'share'; }}>Share</button>{/if}
					<span class="grow"></span>
					{#if sv}
						{#if sv.settled}<button class="btn" onclick={() => store.unsettleSplit(t.id, personSel)}>Undo paid back</button>
						{:else}{@const c = creditFor(sv.share)}<button class="btn primary" onclick={() => { store.settleSplit(t.id, personSel, c?.id ?? ''); close(); }}>Paid back{c ? ' · ' + M.formatShortDate(c.date) : ' in cash'}</button>{/if}
					{:else}<button class="btn primary" onclick={close}>Done</button>{/if}
				{/snippet}
			</Sheet>
		{/if}

		{#if sheet === 'share' && sm}<ShareSheet m={sm} person={shareWho} {unsaved} onclose={close} />{/if}

		{#if sheet === 'import'}
			<Sheet title="Import from Cashew" sub="Paste the Summary from Cashew's Bill Splitter" onclose={close}>
				<textarea rows="7" bind:value={pasted} placeholder="Summary&#10;Total  •  ₹…" aria-label="Cashew summary"></textarea>
				{#if pasted.trim() && !parsed}<p class="warn">This is not a Cashew summary. Copy it from Bill Splitter › Summary.</p>{/if}
				{#if parsed}
					<label class="field-l">Which one is you?
						<select bind:value={me}><option value="">None of them</option>{#each parsed.people as p (p.name)}<option value={p.name}>{p.name}</option>{/each}</select>
					</label>
					<ul class="map">
						{#each parsed.people.filter((p: any) => p.name !== me) as p (p.name)}
							<li><span class="mn">{p.name}<span class="hint">{r(p.total)}</span></span>
								<select bind:value={names[p.name]} aria-label="Who {p.name} is"><option value="">Keep "{p.name}"</option>{#each store.people as k (k.name)}<option value={k.name}>{k.name}</option>{/each}</select>
							</li>
						{/each}
					</ul>
				{/if}
				{#if parsed && importNote}<p class="hint">{importNote}</p>{/if}
				{#snippet foot()}
					{#if preImport}<button class="btn" onclick={resetImport}>Reset</button>{/if}
					<span class="grow"></span>
					{#if !parsed}<button class="btn" onclick={fromClipboard}>Paste</button>{/if}
					<button class="btn primary" onclick={close}>{parsed ? 'Done' : 'Close'}</button>
				{/snippet}
			</Sheet>
		{/if}
	{/if}
</main>

<style>
	.page.wide { padding-right: 28px; box-sizing: border-box; }
	.page:not(.wide) { padding: 0 12px 110px; box-sizing: border-box; max-width: 560px; margin: 0 auto; }
	.empty { color: var(--dim-2); padding: 24px 0; }
	button, label, input { touch-action: manipulation; -webkit-tap-highlight-color: transparent; }
	svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }

	.quick { display: flex; flex-wrap: wrap; gap: 8px; margin: 4px 0 8px; }
	.chip-btn { display: inline-flex; align-items: center; gap: 6px; height: 32px; padding: 0 12px; border: 0; border-radius: 999px; background: var(--chip); color: var(--fg); font: inherit; font-size: 13px; cursor: pointer; transition: background 120ms; }
	.chip-btn svg { width: 15px; height: 15px; }
	.chip-btn:disabled { opacity: 0.45; cursor: default; }
	.icon-btn:disabled { opacity: 0.45; cursor: default; }
	.top { display: flex; align-items: center; gap: 12px; padding-top: 16px; }
	.ttl { flex: 1; min-width: 0; }
	h1 { margin: 0; font-size: 20px; font-weight: 700; line-height: 1.25; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.meta { margin: 2px 0 0; color: var(--dim-2); font-size: 12px; }
	.fig { font-size: 22px; font-weight: 700; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; }
	.icon-btn { display: grid; place-items: center; width: 36px; height: 36px; padding: 0; border: 0; border-radius: 12px; background: var(--chip); color: var(--fg); cursor: pointer; transition: background 120ms; }
	.icon-btn:hover { background: var(--chip-hover); }
	.icon-btn.xs { width: 22px; height: 22px; background: none; color: var(--dim-3); }
	.icon-btn.xs svg { width: 13px; height: 13px; }
	.icon-btn.armed { color: var(--debit); background: var(--debit-container); }
	.menu-wrap { position: relative; }
	.menu { position: absolute; right: 0; top: 42px; z-index: 30; display: grid; min-width: 230px; padding: 6px; border-radius: 14px; background: var(--raised); box-shadow: 0 12px 40px rgb(0 0 0 / .45), 0 2px 8px rgb(0 0 0 / .3); }
	.menu button { height: 36px; padding: 0 12px; border: 0; border-radius: 10px; background: none; color: var(--fg); font: inherit; font-size: 13px; text-align: left; cursor: pointer; }
	.menu button:hover { background: var(--fill-hover); }
	.danger { color: var(--debit) !important; }

	/* the people row */
	.people { display: flex; gap: 4px; overflow-x: auto; margin: 16px -4px 0; padding: 2px 4px 6px; scrollbar-width: none; }
	.people::-webkit-scrollbar { display: none; }
	.person { flex: none; display: grid; justify-items: center; gap: 3px; width: 68px; padding: 6px 2px; border: 0; border-radius: 14px; background: none; color: var(--fg); font: inherit; cursor: pointer; transition: background 120ms, opacity 180ms; }
	.person:hover { background: var(--fill-hover); }
	.person.on { background: var(--row-selected); }
	.person.dim { opacity: .45; }
	.pn { max-width: 64px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; font-weight: 600; }
	.pt { font-family: var(--mono); font-size: 11px; font-weight: 700; color: var(--dim-2); font-variant-numeric: tabular-nums; }
	.person.add .pn { color: var(--dim-2); font-weight: 400; }
	.note { margin: 4px 0 0; color: var(--dim-2); font-size: 12px; }

	.av { display: inline-grid; place-items: center; flex: none; width: 24px; height: 24px; border-radius: 50%; background: var(--c); color: #111; font-size: 9px; font-weight: 800; letter-spacing: -.02em; }
	.av.lg { width: 44px; height: 44px; font-size: 14px; transition: transform 120ms; }
	.person:hover .av.lg { transform: scale(1.05); }
	.person.on .av.lg { box-shadow: 0 0 0 2px var(--bg), 0 0 0 4px var(--c); }
	.av.plus { background: var(--chip); color: var(--dim-1); }
	.stack { display: inline-flex; }
	.av.sm { width: 20px; height: 20px; font-size: 8px; box-shadow: 0 0 0 2px var(--surface); }
	.av.sm + .av.sm { margin-left: -6px; }
	.av.more { background: var(--raised); color: var(--dim-1); width: auto; min-width: 20px; padding: 0 5px; border-radius: 10px; }

	.grid { display: grid; gap: 12px; margin-top: 8px; }
	.wide .grid { grid-template-columns: minmax(0, 1fr) 320px; align-items: start; }
	.card { padding: 6px 8px 8px; }
	.thumb { flex: none; width: 36px; height: 44px; padding: 0; border: 0; border-radius: 8px; overflow: hidden; background: var(--sunken); cursor: pointer; outline: 2px solid transparent; outline-offset: 1px; transition: outline-color 120ms; }
	.thumb:hover, .thumb.on { outline-color: var(--accent); }
	.thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }
	.photo { position: relative; display: grid; gap: 8px; align-content: start; padding: 8px; border-radius: 16px; background: var(--sunken); }
	.photo img { display: block; width: 100%; border-radius: 10px; }
	.ph-x { position: absolute; top: 12px; right: 12px; background: rgb(0 0 0 / .55); color: #fff; }
	.wide .grid.ph { grid-template-columns: minmax(220px, 300px) minmax(0, 1fr) 320px; }
	.wide .photo { position: sticky; top: 16px; max-height: calc(100vh - 32px); overflow-y: auto; }
	.page:not(.wide) .photo { position: fixed; z-index: 40; inset: 12px 12px calc(76px + env(safe-area-inset-bottom)); overflow-y: auto; box-shadow: 0 12px 40px rgb(0 0 0 / .5); }
	.page:not(.wide) .ph-x { position: sticky; top: 4px; justify-self: end; margin-bottom: -44px; z-index: 1; }
	.summary { padding: 12px 12px 14px; }
	.wide .summary { position: sticky; top: 16px; }
	h2 { margin: 0 4px 6px; font-size: 13px; font-weight: 700; color: var(--dim-1); }
	h3 { margin: 16px 0 6px; font-size: 12px; font-weight: 600; color: var(--dim-3); }
	.hint { color: var(--dim-2); font-size: 12px; font-weight: 400; }

	/* bill lines */
	.pnote { align-self: center; color: var(--dim-2); font-size: 12px; }
	.lines { list-style: none; margin: 0; padding: 0; }
	.lines li { transition: opacity 180ms; }
	.lines li + li { border-top: 1px solid var(--sep); }
	.lines li.off { opacity: .35; }
	.line { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 4px 12px; width: 100%; padding: 10px 8px; border: 0; border-radius: 12px; background: none; color: var(--fg); font: inherit; text-align: left; cursor: pointer; transition: background 120ms; }
	.line:hover { background: var(--fill-hover); }
	.bad .line { box-shadow: inset 2px 0 0 var(--debit); }
	.ln { font-size: 14px; font-weight: 600; line-height: 1.3; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.q { color: var(--dim-2); font-weight: 400; font-size: 12px; }
	.la { font-family: var(--mono); font-size: 13px; font-weight: 700; font-variant-numeric: tabular-nums; white-space: nowrap; text-align: right; }
	.la b { color: var(--accent-text); }
	.of { color: var(--dim-3); font-family: var(--font, inherit); font-weight: 400; font-size: 11px; }
	.lw { grid-column: 1 / -1; display: flex; align-items: center; gap: 8px; min-height: 20px; }
	.yours, .mode { color: var(--dim-2); font-size: 12px; }
	.lw { flex-wrap: wrap; row-gap: 6px; }
	.cnt { padding: 1px 7px; border-radius: 999px; background: var(--chip); color: var(--fg); font-size: 11px; font-weight: 700; font-variant-numeric: tabular-nums; }
	.pchip { display: inline-flex; align-items: center; gap: 5px; padding: 2px 8px 2px 6px; border-radius: 999px; background: color-mix(in srgb, var(--c) 16%, transparent); font-size: 12px; line-height: 18px; transition: box-shadow 150ms; }
	.pchip i { width: 7px; height: 7px; border-radius: 50%; background: var(--c); }
	.pchip .pa { color: var(--dim-1); font-family: var(--mono); font-size: 11px; font-variant-numeric: tabular-nums; }
	.pchip.lit { box-shadow: 0 0 0 1.5px var(--c); }
	.fz { color: var(--pending); font-size: 11px; }
	.strip { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 14px; margin: 0 0 10px; color: var(--dim-2); font-size: 12px; }
	.strip b { color: var(--fg); font-variant-numeric: tabular-nums; }
	.strip .grow { flex: 1; }
	.strip .seg { margin: 0; }
	.seg.sm button { height: 28px; padding: 0 12px; font-size: 12px; }
	.tbl-card { padding: 0; overflow: hidden; }
	.tbl-wrap { overflow-x: auto; }
	.tbl { width: 100%; border-collapse: collapse; font-size: 13px; }
	.tbl th, .tbl td { padding: 8px 10px; border-bottom: 1px solid var(--sep); text-align: center; white-space: nowrap; }
	.tbl th { position: sticky; top: 0; background: var(--surface); font-weight: 600; font-size: 11px; color: var(--dim-1); }
	.tbl th .av { margin: 0 auto 2px; display: grid; }
	.tbl .tn { display: block; }
	.tbl .tl { text-align: left; max-width: 280px; white-space: normal; }
	.tbl .tl .hint { display: block; font-size: 11px; }
	.tbl .tr { text-align: right; font-family: var(--mono); font-variant-numeric: tabular-nums; }
	.tline { padding: 0; border: 0; background: none; color: var(--fg); font: inherit; font-weight: 600; text-align: left; cursor: pointer; }
	.cell button { min-width: 64px; height: 30px; border: 0; border-radius: 8px; background: transparent; color: var(--dim-3); font-family: var(--mono); font-size: 12px; cursor: pointer; }
	.cell.on button { background: var(--chip); color: var(--fg); }
	.cell button:hover { background: var(--fill-hover); }
	.cell { font-family: var(--mono); font-size: 12px; font-variant-numeric: tabular-nums; }
	.tbl .b { font-weight: 700; color: var(--fg); }
	.tbl tr.bad td:first-child { box-shadow: inset 2px 0 0 var(--debit); }
	.quiet-r td { color: var(--dim-1); }
	.bar { grid-column: 1 / -1; display: flex; gap: 2px; height: 3px; margin-top: 2px; }
	.bar span { min-width: 3px; border-radius: 2px; transition: opacity 180ms, transform 180ms; }
	.bar span.lit { transform: scaleY(1.8); }
	.bar span.fade { opacity: .25; }
	.quiet { display: flex; justify-content: space-between; padding: 10px 8px; font-size: 13px; color: var(--dim-1); }
	.quiet.total { color: var(--fg); font-weight: 700; font-size: 15px; }
	.quiet.total span:last-child { font-size: 17px; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; }

	/* summary */
	.sum-list { list-style: none; margin: 0; padding: 0; }
	.srow { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 10px; width: 100%; padding: 6px; border: 0; border-radius: 12px; background: none; color: var(--fg); font: inherit; text-align: left; cursor: pointer; }
	.srow:hover { background: var(--fill-hover); }
	.sum-list li.on .srow { background: var(--row-selected); }
	.sn { display: grid; min-width: 0; font-size: 13px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.sn .hint { font-size: 11px; }
	.sa { font-family: var(--mono); font-size: 13px; font-weight: 700; font-variant-numeric: tabular-nums; }
	.sa.ok { color: var(--credit); }
	.check { display: flex; align-items: center; gap: 6px; margin: 10px 6px 0; font-size: 12px; color: var(--credit); }
	.check::before { content: ''; width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
	.check.bad { color: var(--debit); }
	.acts { display: flex; gap: 8px; margin-top: 12px; }
	.acts .btn { flex: 1; }

	.btn { height: 40px; padding: 0 16px; border: 0; border-radius: 14px; background: var(--chip); color: var(--fg); font: inherit; font-size: 13px; font-weight: 700; cursor: pointer; white-space: nowrap; transition: background 120ms, transform 120ms; }
	.btn:hover:not(:disabled) { background: var(--chip-hover); }
	.btn:active:not(:disabled) { transform: scale(.98); }
	.btn:disabled { opacity: .4; cursor: not-allowed; }
	.btn.primary { background: var(--accent-container); color: var(--accent-text); }
	.btn.primary:hover:not(:disabled) { background: var(--chip-active-hover, var(--accent-container)); }
	.grow { flex: 1; }

	.dock { position: fixed; z-index: 20; left: 12px; right: 12px; bottom: calc(68px + env(safe-area-inset-bottom)); max-width: 536px; margin: 0 auto; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 8px 8px 16px; border-radius: 18px; background: var(--raised); box-shadow: 0 12px 40px rgb(0 0 0 / .45), 0 2px 8px rgb(0 0 0 / .3); }
	.dock-fig { flex: 1; display: grid; font-size: 18px; font-weight: 700; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; }
	.dock-fig .hint { font-size: 11px; letter-spacing: 0; }

	/* pop-up contents */
	.seg { display: flex; padding: 2px; margin-bottom: 8px; border-radius: 10px; background: var(--chip); }
	.seg button { flex: 1; height: 32px; border: 0; border-radius: 8px; background: none; color: var(--dim-1); font: inherit; font-size: 13px; font-weight: 600; cursor: pointer; }
	.seg button.on { background: var(--surface); color: var(--fg); box-shadow: 0 1px 2px rgb(0 0 0 / .25); }
	.pick { list-style: none; margin: 0; padding: 0; }
	.prow { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 48px; padding: 0 8px; border: 0; border-radius: 12px; background: none; color: var(--fg); font: inherit; font-size: 14px; text-align: left; cursor: pointer; }
	.prow:hover, .prow.hi { background: var(--fill-hover); }
	.prow input[type='checkbox'] { width: 18px; height: 18px; margin: 0; accent-color: var(--accent); flex: none; }
	.prow:not(.on) .pname { color: var(--dim-1); }
	.pname { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.prow.new { color: var(--accent-text); }
	.pv { font-family: var(--mono); font-size: 13px; font-weight: 700; color: var(--dim-1); min-width: 64px; text-align: right; }
	.search { display: flex; align-items: center; gap: 8px; height: 42px; padding: 0 12px; margin-bottom: 8px; border-radius: 999px; background: var(--surface); color: var(--dim-3); }
	.search:focus-within { box-shadow: 0 0 0 2px var(--focus); }
	.search input, .gname { flex: 1; min-width: 0; border: 0; background: none; color: var(--fg); font: inherit; font-size: 14px; }
	.search input:focus, .gname:focus { outline: none; }
	.gname { height: 40px; padding: 0 12px; border-radius: 14px; background: var(--surface); }
	.gname:focus { box-shadow: 0 0 0 2px var(--focus); }
	.groups { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
	.grp { display: inline-flex; align-items: center; }
	.chip { height: 30px; padding: 0 12px; border: 0; border-radius: 999px; background: var(--chip); color: var(--fg); font: inherit; font-size: 12px; font-weight: 600; cursor: pointer; }
	.chip:hover { background: var(--accent-container); color: var(--accent-text); }
	.field-l { display: grid; gap: 6px; color: var(--dim-1); font-size: 12px; margin-top: 4px; }
	.tot { display: flex; gap: 8px; }
	.tot input, select, textarea { flex: 1; min-width: 0; height: 40px; padding: 0 12px; border: 0; border-radius: 12px; background: var(--surface); color: var(--fg); font: inherit; font-size: 14px; }
	.tot input { font-family: var(--mono); font-weight: 700; }
	textarea { width: 100%; height: auto; padding: 10px 12px; box-sizing: border-box; resize: vertical; font-family: var(--mono); font-size: 12px; line-height: 1.5; }
	.tot input:focus, select:focus, textarea:focus { outline: none; box-shadow: 0 0 0 2px var(--focus); }
	.mini { list-style: none; margin: 0; padding: 0; }
	.mini li { display: flex; justify-content: space-between; gap: 12px; padding: 6px 0; border-top: 1px solid var(--sep); font-size: 13px; }
	.map { list-style: none; margin: 10px 0 0; padding: 0; display: grid; gap: 6px; }
	.map li { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr); gap: 8px; align-items: center; font-size: 13px; }
	.mn { display: grid; }
	.warn { color: var(--debit); font-size: 12px; margin: 8px 0 0; }
	.rest { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 6px 12px; margin: 10px 0 0; padding: 8px 10px; border-radius: 12px; background: color-mix(in srgb, var(--debit) 12%, transparent); color: var(--fg); font-size: 12px; }
	.rest.ok { background: color-mix(in srgb, var(--credit) 12%, transparent); color: var(--credit); }
	.rest b { font-family: var(--mono); }
	.give { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 6px; color: var(--dim-2); }
	.keys { margin: 8px 0 0; font-size: 11px; }
	/* a narrow screen: the stepper gets its own row under the name, so the name keeps its room */
	@media (max-width: 520px) {
		.pick .prow:has(:global(.stp)) { flex-wrap: wrap; row-gap: 4px; padding-block: 6px; }
		.pick .prow :global(.stp) { order: 5; margin-left: 66px; }
	}
	@media (pointer: coarse) { .keys { display: none; } }
	button:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
	@media (max-width: 899px) { .btn { height: 44px; } .icon-btn { width: 44px; height: 44px; } .icon-btn.xs { width: 32px; height: 32px; } .srow { min-height: 48px; } .line { padding: 12px 8px; } .menu button { height: 44px; } }
	@media (hover: none) { .line:hover, .srow:hover, .person:hover { background: none; } .line:active, .srow:active, .person:active { background: var(--fill-pressed); } }
	@media (prefers-reduced-motion: reduce) { * { transition: none !important; } }
</style>

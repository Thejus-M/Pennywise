<script lang="ts">
	// The bill splitter for one payment, laid out like Cashew's Bill Splitter: a row of the people in the
	// split, the bill's lines with only the people who had each, and a summary. Choosing who had a line,
	// who is in the split, and importing from Cashew happen in pop-ups (lib/split/Sheet).
	// Same maths and saved detail as the widget's splitter (lib/split).
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { page } from '$app/state';
	import { pushState } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { press } from '#lib/motion.ts';
	import Header from '#lib/sections/Header.svelte';
	import Sheet from '#lib/split/Sheet.svelte';
	import ShareSheet from '#lib/split/ShareSheet.svelte';
	import { shareModel } from '#lib/split/share.ts';
	import * as S from '#lib/split/state.ts';
	import { matchPersonName, parseCashewSplit, personInitials, splitColor } from '#lib/split/maths.ts';

	const id = $derived(page.params.id ?? '');
	const t = $derived<any>(store.transactions.find((x: any) => x.id === id) ?? null);
	const receipt = $derived<any>(t ? (store.receiptByTxn[t.id] ?? null) : null);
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
	function typed(name: string, v: string) {
		const n = parseFloat(v.replace(/[₹,\s]/g, ''));
		draft = S.setOverride(draft, name, Number.isFinite(n) ? n : null);
	}
	function creditFor(share: number) {
		if (!t) return null;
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
	function doImport() {
		if (!parsed) return;
		const out = S.applyImport(parsed, me, names, lines);
		for (const p of out.draft.people) store.addPerson(p);
		draft = out.draft;
		importNote = `Imported. ${out.matched} of ${lines.length} lines matched` + (out.unmatched.length ? `; not on the bill: ${out.unmatched.join(', ')}` : '') + '.';
		close();
	}

	// ---- save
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
	// Sharing uses the saved split (what friends will be asked for), not unsaved edits.
	const sm = $derived(t?.split ? shareModel(M.transactionDisplayName(t, store.merchantNames), M.formatFullDate(t.date), t.split, receipt) : null);
	let shareWho = $state('');
	const curTick = $derived(draft.items[lineIx]);
</script>

<svelte:head><title>Split · pennywise</title></svelte:head>

{#snippet avatars(list: string[], max: number)}
	<span class="stack">
		{#each list.slice(0, list.length > max ? max - 1 : max) as n (n)}<span class="av sm" style="--c:{color(n)}" title={n}>{ini(n)}</span>{/each}
		{#if list.length > max}<span class="av sm more">+{list.length - max + 1}</span>{/if}
	</span>
{/snippet}

<main class="pw-page split" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	{#if !t}
		<div class="card state" role="status">
			{#if store.snap}
				<p class="state-t">This payment is not in the list</p>
				<p class="hint">It may have been removed, or the list has not loaded it yet.</p>
				<button class="btn" onclick={() => history.back()}>Go back</button>
			{:else}
				<p class="hint">Loading the payment</p>
			{/if}
		</div>
	{:else}
		<header class="pw-head top">
			<div class="ttl">
				<span class="eyebrow">{t.split ? 'Edit split' : 'Split with friends'} · {M.formatFullDate(t.date)}</span>
				<h1 class="pw-title">{M.transactionDisplayName(t, store.merchantNames)}</h1>
			</div>
			<div class="head-acts">
				{#if store.wide}<button class="btn ghost" use:press onclick={() => history.back()}>Cancel</button>{/if}
				<div class="menu-wrap">
					<button class="icon-btn" aria-label="More actions" aria-haspopup="menu" aria-expanded={menu} onclick={() => (menu = !menu)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6h.01M12 12h.01M12 18h.01" /></svg></button>
					{#if menu}
						<div class="menu" role="menu">
							{#if sm}<button role="menuitem" onclick={() => { shareWho = ''; open('share'); }}>Share the split</button>{/if}
							<button role="menuitem" onclick={() => open('import')}>Import from Cashew</button>
							<button role="menuitem" onclick={() => { menu = false; draft = S.setAll(draft, 'everyone'); }}>Share every line with everyone</button>
							<button role="menuitem" onclick={() => { menu = false; draft = S.setAll(draft, 'mine'); }}>Make every line mine</button>
							{#if Object.keys(draft.overrides).length}<button role="menuitem" onclick={() => { menu = false; draft = S.resetOverrides(draft); }}>Reset typed totals</button>{/if}
							{#if t.split}<button role="menuitem" class="danger" onclick={remove}>{armRemove ? 'Click again to remove' : 'Remove split'}</button>{/if}
						</div>
					{/if}
				</div>
			</div>
		</header>

		<!-- the one loud thing: your share, then the people in the split -->
		<section class="card hero" aria-label="Your share">
			<div class="hero-fig">
				<div>
					<span class="eyebrow">Your share</span>
					<span class="display">{r(res ? res.mine : paid)}</span>
				</div>
				<div class="hero-side">
					<span class="paid">of <span class="num">{r(paid)}</span> paid</span>
					{#if res}<span class="pw-tag" class:credit={res.ok} class:debit={!res.ok} role="status">{res.ok ? `Adds up to ${r(res.total)}` : `More than the ${r(paid)} paid`}</span>{/if}
				</div>
			</div>
			<div class="people" role="group" aria-label="People in the split. Pick one to light up their lines.">
				{#each order as n (n)}
					<button class="person" class:on={focusP === n} class:dim={focusP && focusP !== n} style="--c:{color(n)}" aria-pressed={focusP === n} onclick={() => (focusP = focusP === n ? null : n)} title="{n}, {r(totalOf(n))}">
						<span class="av lg">{ini(n)}</span>
						<span class="pn">{n === 'You' ? 'You' : n.split(' ')[0]}</span>
						<span class="pt num">{r(totalOf(n))}</span>
					</button>
				{/each}
				<button class="person add" onclick={() => open('people')} aria-label="Add or remove people">
					<span class="av lg plus"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg></span>
					<span class="pn">People</span>
				</button>
			</div>
		</section>
		{#if importNote}<p class="note" role="status">{importNote}</p>{/if}

		<div class="grid">
			<section class="card" aria-labelledby="lines-h">
				<h2 class="card-title" id="lines-h"><span>Bill lines<span class="count">{lines.length}</span></span>{#if focusP}<button class="btn ghost sm" onclick={() => (focusP = null)}>Show all</button>{/if}</h2>
				<ul class="lines">
					{#each lines as l, i (l.line)}
						{@const tk = draft.items[i]}
						{#if tk}
							{@const mine = focusP ? lineShare(tk, l, focusP) : 0}
							<li class:off={focusP && !tk.people.includes(focusP)} class:bad={res?.lineErrors?.[l.line]}>
								<button class="line" onclick={() => openLine(i)}>
									<span class="ln">{l.description}{#if l.qty && l.qty !== 1}<span class="q"> × {l.qty}</span>{/if}</span>
									<span class="la num">{#if focusP && mine > 0}<b>{r(mine)}</b><span class="of">&nbsp;of&nbsp;</span>{/if}{r(l.amount)}</span>
									<span class="lw">
										{#if tk.people.length === 0 || (tk.people.length === 1 && tk.people[0] === 'You')}<span class="yours">Yours</span>
										{:else}{@render avatars(tk.people, 5)}{#if tk.people.length > 1}<span class="mode">{tk.mode === 'even' ? 'Even' : tk.mode === 'percent' ? 'By %' : tk.mode === 'amount' ? 'By ₹' : 'By shares'}</span>{/if}{/if}
										{#if res?.lineErrors?.[l.line]}<span class="pw-tag debit">Not all given</span>{/if}
									</span>
									{#if tk.people.length > 1}
										<span class="bar" aria-hidden="true">{#each tk.people as p (p)}{@const v = lineShare(tk, l, p)}{#if v > 0}<span class:lit={focusP === p} class:fade={focusP && focusP !== p} style="flex:{v};background:{color(p)}"></span>{/if}{/each}</span>
									{/if}
								</button>
							</li>
						{/if}
					{/each}
					{#if res && Math.abs(res.extras) >= 0.01}
						<li class="quiet"><span>Tax and charges <span class="hint">· split by {res.sharing.length}</span></span><span class="la num">{r(res.extras)}</span></li>
					{/if}
					<li class="quiet total"><span>Paid</span><span class="num">{r(paid)}</span></li>
				</ul>
			</section>

			<aside class="card summary" aria-labelledby="sum-h">
				<h2 class="card-title" id="sum-h">Who owes what</h2>
				{#if res}
					<ul class="sum-list">
						{#each order as n (n)}
							{@const sv = saved[n]}
							<li class:on={focusP === n}>
								<button class="srow" onclick={() => (n === 'You' ? (focusP = focusP === n ? null : n) : openPerson(n))}>
									<span class="av" style="--c:{color(n)}">{ini(n)}</span>
									<span class="sn">{n === 'You' ? 'You' : n}
										<span class="hint">{n === 'You' ? 'My spend' : sv?.settled ? 'Settled' : sv ? 'Owes you' : 'Not saved yet'}{draft.overrides[n] !== undefined ? ' · fixed total' : ''}</span>
									</span>
									{#if sv?.settled}<span class="pw-tag credit">Paid back</span>{/if}
									<span class="sa num" class:ok={sv?.settled}>{r(totalOf(n))}</span>
								</button>
							</li>
						{/each}
					</ul>
					{#if store.wide}
						<div class="acts">
							<button class="btn primary" use:press disabled={!payload} onclick={save}>Save split</button>
						</div>
					{/if}
				{:else}
					<p class="hint">This payment has no lines to split.</p>
				{/if}
			</aside>
		</div>

		{#if res && !store.wide}
			<div class="dock">
				<button class="btn ghost" onclick={() => history.back()}>Cancel</button>
				<button class="btn primary" disabled={!payload} onclick={save}>Save split</button>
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
								{#if on && curTick.mode !== 'even' && curTick.people.length > 1}
									<span class="vin"><input type="number" inputmode="decimal" min="0" step="any" value={curTick.values[p] ?? 0} onclick={(e) => e.preventDefault()} oninput={(e) => (draft = S.setValue(draft, curLine.line, p, Number(e.currentTarget.value)))} aria-label={p} /><span>{curTick.mode === 'percent' ? '%' : curTick.mode === 'shares' ? '×' : '₹'}</span></span>
								{/if}
								<span class="pv">{on && !(curTick.mode === 'amount' && curTick.people.length > 1) ? r(lineShare(curTick, curLine, p)) : ''}</span>
							</label>
						</li>
					{/each}
				</ul>
				{#if res?.lineErrors?.[curLine.line]}<p class="warn">{r(res.lineErrors[curLine.line])} of this line is not given to anyone.</p>{/if}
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
						<input class="gname" placeholder="Name these {draft.people.length} as a group" bind:value={groupName} aria-label="Group name" />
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
						<input inputmode="decimal" value={totalOf(personSel)} onchange={(e) => typed(personSel, e.currentTarget.value)} aria-label="Total" />
						{#if draft.overrides[personSel] !== undefined}<button class="btn" onclick={() => (draft = S.setOverride(draft, personSel, null))}>Use the lines</button>{/if}
					</span>
				</label>
				<p class="hint">Type a total to fix it. The rest is spread over the others.</p>
				<h3>Lines</h3>
				<ul class="mini">
					{#each lines as l, i (l.line)}{@const v = draft.items[i] ? lineShare(draft.items[i], l, personSel) : 0}{#if v > 0}<li><span>{l.description}</span><span class="la">{r(v)}</span></li>{/if}{/each}
				</ul>
				{#snippet foot()}
					<button class="btn ghost danger" onclick={() => { draft = S.removePerson(draft, personSel); close(); }}>Remove</button>
					{#if sm && sv}<button class="btn" onclick={() => { shareWho = personSel; sheet = 'share'; }}>Share</button>{/if}
					<span class="grow"></span>
					{#if sv}
						{#if sv.settled}<button class="btn" onclick={() => store.unsettleSplit(t.id, personSel)}>Undo paid back</button>
						{:else}{@const c = creditFor(sv.share)}<button class="btn primary" onclick={() => { store.settleSplit(t.id, personSel, c?.id ?? ''); close(); }}>Paid back{c ? ' · ' + M.formatShortDate(c.date) : ' in cash'}</button>{/if}
					{:else}<button class="btn primary" onclick={close}>Done</button>{/if}
				{/snippet}
			</Sheet>
		{/if}

		{#if sheet === 'share' && sm}<ShareSheet m={sm} person={shareWho} onclose={close} />{/if}

		{#if sheet === 'import'}
			<Sheet title="Import from Cashew" sub="Paste the Summary from Bill Splitter in Cashew" onclose={close}>
				<textarea rows="7" bind:value={pasted} placeholder="Summary&#10;Total  •  ₹…" aria-label="Cashew summary"></textarea>
				{#if pasted.trim() && !parsed}<p class="warn">This is not a Cashew summary. Copy it from Bill Splitter, then Summary.</p>{/if}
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
				{#snippet foot()}
					<span class="grow"></span>
					<button class="btn ghost" onclick={close}>Cancel</button>
					<button class="btn primary" disabled={!parsed} onclick={doImport}>Import{parsed ? ' ' + parsed.people.length + ' people' : ''}</button>
				{/snippet}
			</Sheet>
		{/if}
	{/if}
</main>

<style>
	.split:not(.wide) { max-width: 560px; padding: 0 var(--s-3) 120px; gap: var(--s-3); }
	.split.wide { padding-top: var(--s-6); }
	.state { display: grid; justify-items: start; gap: var(--s-2); }
	.state-t { margin: 0; font-size: var(--t-md); font-weight: 750; }
	.state .hint { margin: 0; }
	button, label, input { touch-action: manipulation; -webkit-tap-highlight-color: transparent; }
	svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }

	/* head */
	.top { flex-wrap: nowrap; padding-bottom: 0; }
	.ttl { display: grid; gap: var(--s-2); min-width: 0; }
	.ttl .pw-title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.split:not(.wide) .pw-title { font-size: var(--t-xl); }
	.head-acts { display: flex; align-items: center; gap: var(--s-2); flex: none; }
	.icon-btn { display: grid; place-items: center; width: var(--ctl-h); height: var(--ctl-h); padding: 0; border: 0; border-radius: var(--radius-pill); background: var(--fill-selected); color: var(--fg); cursor: pointer; transition: background var(--t-fast) var(--ease-out); }
	.icon-btn:hover { background: var(--fill-pressed); }
	.icon-btn.xs { width: 28px; height: 28px; background: none; color: var(--dim-3); }
	.icon-btn.xs svg { width: 13px; height: 13px; }
	.icon-btn.armed { color: var(--debit); background: var(--debit-container); }
	.menu-wrap { position: relative; }
	.menu { position: absolute; right: 0; top: calc(var(--ctl-h) + 6px); z-index: 30; display: grid; min-width: 240px; padding: 6px; border-radius: var(--radius); background: var(--raised); box-shadow: 0 12px 40px rgb(0 0 0 / .45), 0 2px 8px rgb(0 0 0 / .3); }
	.menu button { min-height: 38px; padding: 0 var(--s-3); border: 0; border-radius: var(--radius-sm); background: none; color: var(--fg); font-size: var(--t-sm); text-align: left; cursor: pointer; }
	.menu button:hover { background: var(--fill-hover); }
	.danger { color: var(--debit) !important; }

	/* hero: your share, then the people */
	.hero { display: grid; gap: var(--s-5); }
	.hero-fig { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: var(--s-3) var(--s-6); }
	.hero-fig .eyebrow { margin-bottom: var(--s-2); }
	.hero-fig .display { display: block; }
	.hero-side { display: grid; justify-items: end; gap: var(--s-2); color: var(--dim-2); font-size: var(--t-sm); }
	.paid .num { color: var(--dim-1); font-weight: 700; }
	@media (max-width: 899px) { .hero-side { justify-items: start; } }

	.people { display: flex; gap: var(--s-1); overflow-x: auto; margin: 0 calc(-1 * var(--s-2)); padding: 2px var(--s-2) 4px; scrollbar-width: none; }
	.people::-webkit-scrollbar { display: none; }
	.person { flex: none; display: grid; justify-items: center; gap: 3px; width: 72px; padding: var(--s-2) 2px; border: 0; border-radius: var(--radius); background: none; color: var(--fg); cursor: pointer; transition: background var(--t-fast) var(--ease-out), opacity var(--t-mid) var(--ease-out); }
	.person:hover { background: var(--fill-hover); }
	.person.on { background: var(--fill-selected); }
	.person.dim { opacity: .45; }
	.pn { max-width: 66px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--t-xs); font-weight: 700; }
	.pt { font-size: 11px; font-weight: 700; color: var(--dim-2); }
	.person.add .pn { color: var(--dim-2); font-weight: 500; }
	.note { margin: 0; color: var(--dim-2); font-size: var(--t-xs); }

	.av { display: inline-grid; place-items: center; flex: none; width: 28px; height: 28px; border-radius: 50%; background: var(--c); color: #111; font-size: 10px; font-weight: 800; letter-spacing: -.02em; }
	.av.lg { width: 48px; height: 48px; font-size: 15px; transition: transform var(--t-fast) var(--ease-out); }
	.person:hover .av.lg { transform: scale(1.05); }
	.person.on .av.lg { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--c); }
	.av.plus { background: var(--fill-selected); color: var(--dim-1); }
	.stack { display: inline-flex; }
	.av.sm { width: 22px; height: 22px; font-size: 8px; box-shadow: 0 0 0 2px var(--surface); }
	.av.sm + .av.sm { margin-left: -6px; }
	.av.more { background: var(--raised); color: var(--dim-1); width: auto; min-width: 22px; padding: 0 5px; border-radius: var(--radius-pill); }

	/* two cards */
	.grid { display: grid; gap: var(--section-gap); }
	.wide .grid { grid-template-columns: minmax(0, 1fr) 340px; align-items: start; }
	.wide .summary { position: sticky; top: var(--s-4); }
	.card-title .btn.sm { min-height: 32px; padding: 0 var(--s-3); font-size: var(--t-xs); }
	h3 { margin: var(--s-4) 0 6px; font-size: var(--t-label); font-weight: 700; letter-spacing: .06em; text-transform: uppercase; color: var(--dim-3); }
	.hint { color: var(--dim-2); font-size: var(--t-xs); font-weight: 400; }

	/* bill lines */
	.lines { list-style: none; margin: 0 calc(-1 * var(--s-2)); padding: 0; }
	.lines li { transition: opacity var(--t-mid) var(--ease-out); }
	.lines li + li { border-top: 1px solid var(--sep); }
	.lines li.off { opacity: .35; }
	.line { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 6px var(--s-3); width: 100%; padding: 10px var(--s-2); border: 0; border-radius: var(--radius-sm); background: none; color: var(--fg); text-align: left; cursor: pointer; transition: background var(--t-fast) var(--ease-out); }
	.line:hover { background: var(--fill-hover); }
	.bad .line { box-shadow: inset 3px 0 0 var(--debit); }
	.ln { font-size: 14px; font-weight: 600; line-height: 1.3; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.q { color: var(--dim-2); font-weight: 400; font-size: var(--t-xs); }
	.la { font-size: var(--t-sm); font-weight: 700; white-space: nowrap; text-align: right; }
	.la b { color: var(--fg); }
	.of { color: var(--dim-3); font-family: var(--sans); font-weight: 400; font-size: 11px; }
	.lw { grid-column: 1 / -1; display: flex; align-items: center; gap: var(--s-2); min-height: 22px; }
	.yours, .mode { color: var(--dim-2); font-size: var(--t-xs); }
	.bar { grid-column: 1 / -1; display: flex; gap: 2px; height: 6px; border-radius: 3px; overflow: hidden; }
	.bar span { min-width: 3px; transition: opacity var(--t-mid) var(--ease-out); }
	.bar span.fade { opacity: .2; }
	.quiet { display: flex; justify-content: space-between; padding: 10px var(--s-2); font-size: var(--t-sm); color: var(--dim-1); }
	.quiet .la { font-weight: 700; }
	.quiet.total { color: var(--fg); font-weight: 750; font-size: var(--t-md); }
	.quiet.total .num { font-family: var(--sans); font-size: var(--t-lg); font-weight: 800; letter-spacing: -0.02em; }

	/* summary */
	.sum-list { list-style: none; margin: 0 calc(-1 * var(--s-2)); padding: 0; }
	.srow { display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto; align-items: center; gap: 10px; width: 100%; min-height: 48px; padding: 6px var(--s-2); border: 0; border-radius: var(--radius-sm); background: none; color: var(--fg); text-align: left; cursor: pointer; }
	.srow:hover { background: var(--fill-hover); }
	.sum-list li.on .srow { background: var(--fill-selected); }
	.sn { display: grid; min-width: 0; font-size: 14px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.sn .hint { font-size: 11px; }
	.sa { font-size: var(--t-sm); font-weight: 700; }
	.sa.ok { color: var(--credit); }
	.acts { display: flex; margin-top: var(--s-4); }
	.acts .btn { flex: 1; }
	.grow { flex: 1; }

	.dock { position: fixed; z-index: 20; left: var(--s-3); right: var(--s-3); bottom: calc(68px + env(safe-area-inset-bottom)); max-width: 536px; margin: 0 auto; display: flex; align-items: center; gap: var(--s-2); padding: var(--s-2); border-radius: var(--radius-pill); background: var(--raised); box-shadow: 0 12px 40px rgb(0 0 0 / .45), 0 2px 8px rgb(0 0 0 / .3); }
	.dock .btn.primary { flex: 1; }

	/* pop-up contents */
	.seg { display: flex; padding: 3px; margin-bottom: var(--s-2); border-radius: var(--radius-pill); background: var(--fill-normal); }
	.seg button { flex: 1; min-height: 34px; border: 0; border-radius: var(--radius-pill); background: none; color: var(--dim-1); font-size: var(--t-sm); font-weight: 700; cursor: pointer; }
	.seg button.on { background: var(--surface); color: var(--fg); box-shadow: inset 0 0 0 1px var(--line), 0 1px 2px rgb(0 0 0 / .2); }
	.pick { list-style: none; margin: 0; padding: 0; }
	.prow { display: flex; align-items: center; gap: var(--s-3); width: 100%; min-height: 48px; padding: 0 var(--s-2); border: 0; border-radius: var(--radius-sm); background: none; color: var(--fg); font-size: 14px; text-align: left; cursor: pointer; }
	.prow:hover, .prow.hi { background: var(--fill-hover); }
	.prow:focus-within { box-shadow: inset 0 0 0 2px var(--focus); }
	.prow input[type='checkbox'] { width: 18px; height: 18px; margin: 0; accent-color: var(--accent); flex: none; }
	.prow:not(.on) .pname { color: var(--dim-1); }
	.pname { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.prow.new { color: var(--accent-text); font-weight: 700; }
	.pv { font-family: var(--mono); font-variant-numeric: tabular-nums; font-size: var(--t-sm); font-weight: 700; color: var(--dim-1); min-width: 64px; text-align: right; }
	.vin { display: inline-flex; align-items: center; gap: 4px; height: 34px; padding: 0 var(--s-2); border-radius: var(--radius-sm); background: var(--surface); color: var(--dim-3); font-size: var(--t-xs); }
	.vin input { width: 56px; border: 0; background: none; color: var(--fg); font-family: var(--mono); font-size: var(--t-sm); font-weight: 700; text-align: right; }
	.vin input:focus { outline: none; }
	.vin:focus-within { box-shadow: 0 0 0 2px var(--focus); }
	.search { display: flex; align-items: center; gap: var(--s-2); height: 44px; padding: 0 var(--s-3); margin-bottom: var(--s-2); border-radius: var(--radius-pill); background: var(--surface); color: var(--dim-3); }
	.search:focus-within { box-shadow: 0 0 0 2px var(--focus); }
	.search input, .gname { flex: 1; min-width: 0; border: 0; background: none; color: var(--fg); font-size: 14px; }
	.search input:focus, .gname:focus { outline: none; }
	.gname { height: var(--ctl-h); padding: 0 var(--s-3); border-radius: var(--radius-pill); background: var(--surface); }
	.gname:focus { box-shadow: 0 0 0 2px var(--focus); }
	.groups { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: var(--s-2); }
	.grp { display: inline-flex; align-items: center; }
	.chip { min-height: 32px; padding: 0 var(--s-3); border: 0; border-radius: var(--radius-pill); background: var(--fill-selected); color: var(--fg); font-size: var(--t-xs); font-weight: 700; cursor: pointer; }
	.chip:hover { background: var(--fill-pressed); }
	.field-l { display: grid; gap: 6px; color: var(--dim-1); font-size: var(--t-xs); font-weight: 600; margin-top: 4px; }
	.tot { display: flex; gap: var(--s-2); }
	.tot input, select, textarea { flex: 1; min-width: 0; height: var(--ctl-h); padding: 0 var(--s-3); border: 0; border-radius: var(--radius-sm); background: var(--surface); color: var(--fg); font-size: 14px; }
	.tot input { font-family: var(--mono); font-variant-numeric: tabular-nums; font-weight: 700; }
	textarea { width: 100%; height: auto; padding: 10px var(--s-3); box-sizing: border-box; resize: vertical; font-family: var(--mono); font-size: var(--t-xs); line-height: 1.5; }
	.tot input:focus, select:focus, textarea:focus { outline: none; box-shadow: 0 0 0 2px var(--focus); }
	.mini { list-style: none; margin: 0; padding: 0; }
	.mini li { display: flex; justify-content: space-between; gap: var(--s-3); padding: var(--s-2) 0; border-top: 1px solid var(--sep); font-size: var(--t-sm); }
	.mini .la { font-family: var(--mono); font-variant-numeric: tabular-nums; }
	.map { list-style: none; margin: 10px 0 0; padding: 0; display: grid; gap: 6px; }
	.map li { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr); gap: var(--s-2); align-items: center; font-size: var(--t-sm); }
	.mn { display: grid; }
	.warn { color: var(--debit); font-size: var(--t-xs); margin: var(--s-2) 0 0; }
	button:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
	@media (pointer: coarse) { .icon-btn.xs { width: 36px; height: 36px; } .menu button { min-height: 44px; } .seg button { min-height: 40px; } .line { padding: 12px var(--s-2); } }
	@media (hover: none) { .line:hover, .srow:hover, .person:hover { background: none; } .line:active, .srow:active, .person:active { background: var(--fill-pressed); } }
	@media (prefers-reduced-motion: reduce) { * { transition: none !important; } .person:hover .av.lg { transform: none; } }
</style>

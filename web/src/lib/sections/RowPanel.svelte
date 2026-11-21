<script lang="ts">
	import Icon from '#lib/ui/Icon.svelte';
	// What opens for one transaction: the details, the "Explain" card, or the
	// edit panel (name, category, note). Under the row on narrow screens, in
	// the side panel on wide ones. FEATURES §10.4, §10.7, §10.9.
	import { untrack } from 'svelte';
	import { store, M } from '#lib/store.svelte.ts';
	import CategoryPicker from './CategoryPicker.svelte';
	import CatAvatar from '#lib/ui/CatAvatar.svelte';
	import BillEditor from '#lib/receipts/BillEditor.svelte';
	import BillSlip from '#lib/receipts/BillSlip.svelte';
	import { billLines, receiptCommands, rowsFromItems, type BillRow } from '#lib/receipts/bill-lines.ts';
	import { replay, glide, rise } from '#lib/motion.ts';

	let { t, side = false }: { t: any; side?: boolean } = $props();

	const name = $derived(M.transactionDisplayName(t, store.merchantNames));
	const account = $derived(M.accountChipText(t, store.cardOverviews, store.accountNames));
	const isLeg = $derived(!!(t.transferId || t.transferSelf));
	const note = $derived(store.txnNotes[t.id] || '');
	const remark = $derived(M.transactionNote(t));
	const editing = $derived(store.editId === t.id);
	const info = $derived(store.infoId === t.id);
	const explain = $derived(
		M.txnExplain(t, { accountTag: account, userNote: note }).rows.map((r: any) =>
			r.k === 'Status'
				? { k: 'Status', v: t.tracked ? 'Reviewed' : 'Not reviewed yet' }
				: // The widget points at its pencil key; here the Edit tab writes it (QA R1-16).
					r.k === 'Note' && /✎/.test(r.v)
					? { k: 'Note', v: 'none  ·  add one under Edit' }
					: r
		)
	);

	// The edit fields start from the saved values each time the panel opens.
	let nameText = $state(untrack(() => store.merchantNames[t.groupKey] || ''));
	let noteText = $state(untrack(() => store.txnNotes[t.id] || M.transactionNote(t) || ''));
	let picking = $state(false);
	let onlyThis = $state(false);

	// Bill (receipt) on this payment: open it, link one, or type the lines.
	const receipt = $derived(store.receiptByTxn[t.id] ?? null);
	let billMode = $state<'' | 'link' | 'type' | 'edit'>('');
	const blank = (): BillRow[] => [{ d: '', q: '', p: '' }];
	let billRows = $state<BillRow[]>(blank());
	const dayDiff = (a: string, b: string) => Math.abs((new Date(a).getTime() - new Date(b).getTime()) / 86_400_000);
	const nearby = $derived(
		store.receipts
			.filter((r: any) => r.state === 'unmatched')
			.map((r: any) => ({ r, d: r.date ? dayDiff(r.date, t.date) : 99, diff: Math.abs(Math.abs(Number(r.total) || 0) - Math.abs(t.amount)) }))
			.sort((a: any, b: any) => a.diff - b.diff || a.d - b.d)
			.slice(0, 6)
	);
	// Unlink asks for a second tap within 4 s (QA R2-5).
	let unlinkArmed = $state(false);
	let unlinkTimer: ReturnType<typeof setTimeout> | undefined;
	function unlink(id: string) {
		clearTimeout(unlinkTimer);
		if (!unlinkArmed) {
			unlinkArmed = true;
			unlinkTimer = setTimeout(() => (unlinkArmed = false), 4000);
			return;
		}
		unlinkArmed = false;
		store.unlinkReceipt(id);
	}
	function saveBill() {
		const lines = billLines(billRows);
		if (!lines) return;
		store.noteBill(t.id, lines);
		billRows = blank();
		billMode = '';
	}
	function editBill() {
		billRows = rowsFromItems(receipt?.items ?? []);
		if (billRows.length === 0) billRows = blank();
		billMode = 'edit';
	}
	function saveEdit2() {
		if (!receipt) return;
		const head = { merchant: receipt.merchant ?? '', date: receipt.date ?? '', total: String(receipt.total ?? '') };
		const cmds = receiptCommands(receipt.id, rowsFromItems(receipt.items ?? []), billRows, head, head);
		const items = billRows.filter((r) => r.d.trim()).map((r, i) => ({ line: r.line ?? 1000 + i, description: r.d.trim(), qty: r.q === '' ? null : Number(r.q), amount: r.p === '' ? null : Number(r.p) }));
		store.saveReceiptItems(receipt.id, cmds, items, {});
		billMode = '';
	}

	// The note, edited in place (no trip to the Edit tab).
	let noting = $state(false);
	let noteDraft = $state('');
	function startNote() {
		noteDraft = note || '';
		noting = true;
	}
	function saveNote() {
		if (noteDraft.trim() !== (note || '').trim()) store.setNote(t.id, noteDraft);
		noting = false;
	}

	function saveEdit() {
		if ((store.merchantNames[t.groupKey] || '') !== nameText.trim() && t.groupKey) store.rename(t.groupKey, nameText);
		if (noteText.trim() !== (note || remark || '').trim()) store.setNote(t.id, noteText);
		store.editId = null;
	}
	// TR10: names you used before, as you type. TR16: a name that already
	// belongs to another payee offers to merge the two.
	const knownNames = $derived([...new Set(Object.values(store.merchantNames))].sort((a, b) => a.localeCompare(b)));
	const listId = `names-${Math.random().toString(36).slice(2, 8)}`;
	const sameName = $derived.by(() => {
		const n = nameText.trim().toLowerCase();
		if (!n || !t.groupKey) return null;
		const hit = Object.entries(store.merchantNames).find(([k, v]) => k !== t.groupKey && String(v).toLowerCase() === n);
		return hit ? hit[0] : null;
	});
	const otherCategory = $derived.by(() => {
		if (!sameName) return null;
		const r = store.transactions.find((x: any) => x.groupKey === sameName && x.category);
		return r ? { category: r.category, sub: r.subcategory } : null;
	});
	function merge() {
		if (!sameName) return;
		store.mergePayee(t.groupKey, sameName);
		store.editId = null;
	}

	// TR9: a row that looks like a copy of another.
	const twin = $derived(t.dupeOf ? store.transactions.find((x: any) => x.id === t.dupeOf) : null);
	function removeCopy() {
		if (confirm('Remove this row? It looks like a copy of another row saved by a re-fetch. The other row stays.')) store.removeCopy(t.id);
	}

	// RC2: drop a photo of the bill on the row.
	let dropping = $state(false);
	function onDrop(e: DragEvent) {
		e.preventDefault();
		dropping = false;
		const file = [...(e.dataTransfer?.files ?? [])].find((f) => /^image\/(jpeg|png|webp)$/.test(f.type));
		if (!file) {
			store.toast('Drop a JPEG, PNG or WebP photo of the bill.', 'debit');
			return;
		}
		store.uploadReceipt(file, t.id);
	}
	function onPick(e: Event) {
		const file = (e.currentTarget as HTMLInputElement).files?.[0];
		if (file) store.uploadReceipt(file, t.id);
	}

	function pick(cat: string, sub: string) {
		store.setCategory(t, cat, sub, onlyThis);
		picking = false;
		// Review run: a category answer also checks the row, then the next one opens.
		if (store.reviewRun && store.openId === t.id) store.reviewNext(t.id);
	}
</script>

<div
	class="panel"
	class:side
	class:dropping
	role="region"
	aria-label="Transaction details"
	ondragover={(e) => {
		if (t.amount < 0 && !isLeg && !receipt && e.dataTransfer?.types.includes('Files')) {
			e.preventDefault();
			dropping = true;
		}
	}}
	ondragleave={() => (dropping = false)}
	ondrop={onDrop}
>
	{#if dropping}<div class="dropzone">Drop the bill photo to link it to this payment</div>{/if}
	{#if side}
		<div class="side-head">
			<CatAvatar category={isLeg ? '' : t.category} sub={t.subcategory} amount={t.amount} transfer={isLeg} size={52} />
			<button class="x" aria-label="Close" onclick={() => store.closeRow()}><Icon name="close" /></button>
		</div>
		<div class="side-title">
			<span class="title">{name}</span>
			<span class="amt" class:debit={t.amount < 0} class:credit={t.amount > 0}>{M.formatAmount(t)}</span>
			<span class="when">{M.formatFullDate(t.date)} · {account}</span>
		</div>
		<div class="tabs" use:glide={{ active: '.tab.on', bg: 'var(--fill-selected)', radius: 'var(--radius)' }}>
			<button class="tab" class:on={!editing && !info} aria-pressed={!editing && !info} onclick={() => { store.editId = null; store.infoId = null; }}>Details</button>
			<button class="tab" class:on={info} aria-pressed={info} onclick={() => store.explain(t.id)}>Explain</button>
			<button class="tab" class:on={editing} aria-pressed={editing} onclick={() => store.edit(t.id)}>Edit</button>
		</div>
	{/if}

	{#if editing}
		<div class="edit" role="group" aria-label="Edit {name}">
			<label class="field">
				<span class="label">Name</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					bind:value={nameText}
					list={listId}
					placeholder={t.counterparty || t.merchant}
					autocomplete="off"
					autofocus
					onkeydown={(e) => {
						if (e.key === 'Enter') saveEdit();
						if (e.key === 'Escape') store.editId = null;
					}}
				/>
				<datalist id={listId}>{#each knownNames as n (n)}<option value={n}></option>{/each}</datalist>
				<span class="cap dim3">Applies to every payment from this payee on {t.bank}.</span>
			</label>
			{#if sameName}
				<div class="offer cap">
					<span>“{nameText.trim()}” is already the name of another payee{otherCategory ? ` (${otherCategory.category})` : ''}. Treat them as one payee?</span>
					<button class="btn small" onclick={merge}>Merge payees</button>
				</div>
			{/if}
			{#if !isLeg}
				<div class="field">
					<span class="label">Category</span>
					<div class="cat-line">
						<button class="chipish" aria-expanded={picking} onclick={() => (picking = !picking)}>
							{t.category ? `${t.category}${t.subcategory ? ' › ' + t.subcategory : ''}` : 'Choose category'}
						</button>
						<button class="chipish" aria-pressed={!onlyThis} title="Turn this off to change only this transaction" onclick={() => (onlyThis = !onlyThis)}>
							<span class="box" class:on={!onlyThis} aria-hidden="true"></span>
							All from this payee
						</button>
					</div>
					{#if picking}<CategoryPicker amount={t.amount} current={t.category} onpick={pick} />{/if}
				</div>
			{/if}
			<label class="field">
				<span class="label">Note</span>
				<textarea
					bind:value={noteText}
					rows="3"
					maxlength="500"
					onkeydown={(e) => {
						if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) saveEdit();
					}}
				></textarea>
			</label>
			<div class="buttons">
				<button class="btn primary" onclick={saveEdit}>Save</button>
				<button class="btn" onclick={() => (store.editId = null)}>Cancel</button>
			</div>
		</div>
	{:else if info}
		<div class="info">
			<dl>
				{#each explain as r (r.k)}
					<dt class="dim2">{r.k}</dt>
					<dd>{r.v}</dd>
				{/each}
			</dl>
			{#if !side}<button class="link cap" onclick={() => (store.infoId = null)}>Close</button>{/if}
		</div>
	{:else}
		<div class="details cap">
			{#if twin}
				<div class="offer warn">
					<span>This looks like a copy of the row from {M.formatDate(twin.date)} with the same amount and bank text. A re-fetch may have saved one payment twice.</span>
					<span class="acts">
						<button class="btn small" onclick={removeCopy}>Remove this copy</button>
						<button class="btn small ghost" onclick={() => store.notDuplicate(t.id, twin.id)}>Not a duplicate</button>
					</span>
				</div>
			{/if}
			{#if t.groupKeyOrig}
				<p class="dim2">Merged with another payee. <button class="link" onclick={() => store.unmergePayee(t.groupKeyOrig)}>Undo merge</button></p>
			{/if}
			<div class="sect note-sect">
				<div class="sect-head">
					<span class="lbl">Note</span>
					{#if !noting}<button class="link" onclick={startNote}>{note ? 'Edit' : 'Add note'}</button>{/if}
				</div>
				{#if noting}
					<!-- svelte-ignore a11y_autofocus -->
					<textarea
						in:rise={{ y: -4, duration: 200 }}
						class="note-input"
						bind:value={noteDraft}
						rows="3"
						maxlength="500"
						placeholder={remark ? `Bank remark: ${remark}` : 'What was this for?'}
						aria-label="Note"
						autofocus
						onkeydown={(e) => {
							if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) saveNote();
							if (e.key === 'Escape') { e.stopPropagation(); noting = false; }
						}}
					></textarea>
					<div class="note-acts">
						{#if note}<button class="btn small ghost danger-text" onclick={() => { noteDraft = ''; saveNote(); }}>Delete</button>{/if}
						<span class="spacer"></span>
						<button class="btn small ghost" onclick={() => (noting = false)}>Cancel</button>
						<button class="btn small" onclick={saveNote}>Save</button>
					</div>
				{:else if note}
					<button class="note-card" in:rise={{ y: 4, duration: 240 }} onclick={startNote} title="Edit the note">{note}</button>
				{:else}
					<button class="note-empty" onclick={startNote}>{remark ? `Bank remark: ${remark}` : 'No note yet. Tap to add one.'}</button>
				{/if}
			</div>

			{#if t.amount < 0 && !isLeg}
				<div class="sect">
					<div class="sect-head">
						<span class="lbl">Bill</span>
						{#if receipt && billMode === 'edit'}
							<span class="acts"></span>
						{:else if receipt}
							<span class="acts">
								<a class="link" href="/receipts?id={receipt.id}">Open</a>
								<button class="link" onclick={editBill}>Edit bill</button>
								<!-- QA R2-5: away from Open, and a second tap to confirm. -->
								<button class="link unlink" class:armed={unlinkArmed} onclick={() => unlink(receipt.id)}>{unlinkArmed ? 'Tap again to unlink' : 'Unlink'}</button>
							</span>
						{:else if billMode === ''}
							<span class="acts">
								<button class="link" onclick={() => (billMode = 'link')}>Link a receipt</button>
								<button class="link" onclick={() => (billMode = 'type')}>Type the bill</button>
								<label class="link">Add photo<input type="file" accept="image/jpeg,image/png,image/webp" hidden onchange={onPick} /></label>
							</span>
						{:else}
							<button class="link" onclick={() => (billMode = '')}>Cancel</button>
						{/if}
					</div>
					{#if receipt && billMode === 'edit'}
						<BillEditor bind:rows={billRows} target={t.amount} saveLabel="Save changes" onsave={saveEdit2} oncancel={() => (billMode = '')} />
					{:else if receipt}
						<a class="slip-link" href="/receipts?id={receipt.id}" aria-label="Open the bill">
							<BillSlip {receipt} />
						</a>
					{:else if billMode === 'link'}
						{#if nearby.length === 0}
							<p class="dim3">No receipt is waiting to be linked. <a class="link" href="/receipts">Add one</a>.</p>
						{/if}
						<ul class="pick">
							{#each nearby as c (c.r.id)}
								<li>
									<button class:exact={c.diff < 0.5} onclick={() => { store.linkReceipt(c.r.id, t.id); billMode = ''; }}>
										{#if c.r.thumbPath || c.r.storedPath}<img src="/api/receipts/{c.r.id}/image?thumb=1" alt="" loading="lazy" />{/if}
										<span class="mi"><b>{c.r.merchant || 'Receipt'}</b><span class="dim3">{c.r.date ? M.formatDate(c.r.date) : 'No date'}{c.diff < 0.5 ? ' · same amount' : ''}</span></span>
										<span class="num">₹{M.formatGrouped(Math.abs(Number(c.r.total) || 0))}</span>
									</button>
								</li>
							{/each}
						</ul>
					{:else if billMode === 'type'}
						<BillEditor bind:rows={billRows} target={t.amount} onsave={saveBill} oncancel={() => { billMode = ''; billRows = blank(); }} />
					{:else}
						<p class="dim3">No bill linked.</p>
					{/if}
				</div>
			{/if}

			<div class="sect">
				<div class="sect-head"><span class="lbl">Details</span></div>
				<p><span class="dim2">Raw:</span> {t.merchant}</p>
				<p class="dim1">{M.formatFullDate(t.date)} · {account}</p>
				{#if t.category}<p><span class="dim2">Category:</span> {t.category}{t.subcategory ? ' › ' + t.subcategory : ''}</p>{/if}
				{#if t.balance != null}
					<p>
						<span class="dim2">Balance after this transaction:</span> ₹{M.formatGrouped(t.balance)}{#if t.balanceDerived}<span class="dim3">{' · '}worked out, not read from the statement</span>{/if}
					</p>
				{/if}
			</div>

			{#if side}
				<dl class="more">
					{#each explain.filter((r: any) => ['Counterparty', 'Reference'].includes(r.k) && r.v && r.v !== t.merchant) as r (r.k)}
						<dt class="dim2">{r.k}</dt>
						<dd>{r.v}</dd>
					{/each}
				</dl>
			{/if}
			<p class="actions-line">
				<button class="link check" aria-pressed={t.tracked} onclick={(e) => { replay((e.currentTarget as HTMLElement).querySelector('.box'), 'pop'); store.setReviewed([t.id], !t.tracked); }}>
					<span class="box" class:on={t.tracked} aria-hidden="true"></span>
					Reviewed
				</button>
				<kbd class="kbd" title="Keyboard shortcut: R">R</kbd>
				{#if !side}
					<span class="spacer"></span>
					<button class="link" onclick={() => store.explain(t.id)}>Explain</button>
					<button class="link" onclick={() => store.edit(t.id)}>Edit</button>
				{/if}
			</p>
		</div>
	{/if}
</div>

<style>
	.panel {
		position: relative;
		min-width: 0;
		max-width: 100%;
		padding: calc(6 * var(--dp)) var(--row-px) calc(10 * var(--dp)) calc(58 * var(--dp));
		animation: open 200ms var(--ease);
	}
	/* Anticipation (a short pull back to the right), then the slide in,
	   then follow through (a 1px overshoot that settles). */
	.panel.side {
		padding: 0;
		display: grid;
		gap: calc(10 * var(--dp));
		animation: side-in var(--t-slow) var(--ease-settle);
	}
	@keyframes side-in {
		0% {
			opacity: 0;
			transform: translateX(8px);
		}
		20% {
			opacity: 0.3;
			transform: translateX(12px);
		}
		75% {
			opacity: 1;
			transform: translateX(-1px);
		}
	}
	.side-head {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
	}
	.side-title {
		display: grid;
		gap: 2px;
	}
	.title {
		font-size: 18px;
		font-weight: 700;
		overflow-wrap: anywhere;
	}
	.amt {
		font-size: 26px;
		font-weight: 700;
		white-space: nowrap;
	}
	.when {
		font-size: 13px;
		color: var(--dim-2);
	}
	.x {
		display: inline-grid;
		place-items: center;
		color: var(--dim-2);
		font-size: var(--fs-title);
		padding: 0 calc(4 * var(--dp));
		border-radius: var(--radius);
	}
	.x:hover {
		background: var(--fill-hover);
	}
	.tabs {
		display: flex;
		gap: calc(4 * var(--dp));
		border-bottom: 1px solid var(--sep);
		padding-bottom: calc(6 * var(--dp));
	}
	.tab {
		height: calc(22 * var(--dp));
		padding: 0 calc(8 * var(--dp));
		border-radius: var(--radius);
		font-size: var(--fs-caption);
		color: var(--dim-2);
	}
	.tab:hover {
		background: var(--fill-hover);
	}
	.tab.on {
		color: var(--fg);
		font-weight: 700;
	}
	.details p {
		margin: calc(3 * var(--dp)) 0;
		overflow-wrap: anywhere;
	}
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
		justify-content: flex-end;
		gap: 12px;
	}
	.unlink {
		margin-left: 12px;
	}
	.unlink.armed {
		color: var(--debit);
	}
	/* Touch: every text link in the panel is a 44 px target (QA R2-5). */
	@media (pointer: coarse) {
		.link {
			display: inline-flex;
			align-items: center;
			min-height: 44px;
			padding: 0 4px;
		}
		.acts {
			gap: 8px 16px;
		}
		.unlink {
			margin-left: 16px;
		}
	}
	.sect p {
		margin: 0;
	}
	.slip-link {
		display: block;
		min-width: 0;
		margin-top: 6px;
		text-decoration: none;
		color: inherit;
		border-radius: 10px;
		transition: transform var(--t-fast) var(--ease-out);
	}
	.slip-link:hover {
		transform: translateY(-1px);
	}
	.pick button {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 8px;
		border-radius: 10px;
		background: var(--raised);
		text-decoration: none;
		color: inherit;
		width: 100%;
		text-align: left;
	}
	.pick {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 4px;
	}
	.pick button:hover {
		background: var(--fill-selected);
	}
	.pick button.exact {
		background: var(--credit-container);
	}
	.pick img {
		width: 44px;
		height: 44px;
		border-radius: 8px;
		object-fit: cover;
		flex: none;
	}
	.mi {
		flex: 1;
		min-width: 0;
		display: grid;
		gap: 1px;
	}
	.more {
		margin: 10px 0;
		padding-top: 10px;
		border-top: 1px solid var(--sep);
	}
	.actions-line {
		display: flex;
		gap: calc(10 * var(--dp));
		align-items: baseline;
	}
	.spacer {
		flex: 1;
	}
	dl {
		margin: 0;
		display: grid;
		grid-template-columns: auto 1fr;
		gap: calc(3 * var(--dp)) calc(12 * var(--dp));
		font-size: var(--fs-caption);
	}
	dd {
		margin: 0;
		overflow-wrap: anywhere;
	}
	.kbd {
		font-family: var(--mono);
		font-size: 11px;
		padding: 1px 6px;
		border-radius: 6px;
		border: 1px solid var(--border-normal);
		color: var(--dim-2);
	}
	@media (pointer: coarse) {
		.kbd {
			display: none;
		}
	}
	.check {
		display: inline-flex;
		align-items: center;
		gap: calc(5 * var(--dp));
	}
	.link {
		color: var(--accent);
		font-weight: 700;
		font-size: var(--fs-caption);
	}
	.edit {
		display: grid;
		gap: calc(10 * var(--dp));
	}
	.field {
		display: grid;
		gap: calc(4 * var(--dp));
	}
	.label {
		font-size: var(--fs-caption);
		font-weight: 700;
		color: var(--dim-2);
	}
	input,
	textarea {
		width: 100%;
		padding: calc(6 * var(--dp)) calc(10 * var(--dp));
		border-radius: calc(8 * var(--dp));
		background: var(--chip);
		border: 1px solid transparent;
		resize: vertical;
	}
	input:focus,
	textarea:focus {
		border-color: var(--accent);
		background: rgb(var(--fg-rgb) / 0.12);
	}
	input::placeholder {
		color: var(--dim-4);
	}
	.cat-line {
		display: flex;
		flex-wrap: wrap;
		gap: calc(5 * var(--dp));
	}
	.chipish {
		height: calc(26 * var(--dp));
		padding: 0 calc(9 * var(--dp));
		border-radius: 99px;
		background: var(--chip);
		font-size: var(--fs-caption);
	}
	.chipish:hover {
		background: var(--chip-hover);
	}
	.chipish {
		display: inline-flex;
		align-items: center;
		gap: calc(5 * var(--dp));
	}
	.box {
		width: calc(11 * var(--dp));
		height: calc(11 * var(--dp));
		border-radius: calc(3 * var(--dp));
		border: 1px solid var(--dim-2);
		display: inline-grid;
		place-items: center;
	}
	.box.on {
		background: var(--accent);
		border-color: var(--accent);
	}
	.box.on::after {
		content: '';
		width: 40%;
		height: 65%;
		border: solid var(--bg);
		border-width: 0 2px 2px 0;
		transform: translateY(-10%) rotate(45deg);
	}
	.buttons {
		display: flex;
		gap: calc(6 * var(--dp));
	}
	.btn {
		height: calc(26 * var(--dp));
		padding: 0 calc(10 * var(--dp));
		border-radius: var(--radius);
		font-size: var(--fs-caption);
		font-weight: 700;
		background: var(--fill-normal);
		border: 1px solid var(--border-normal);
	}
	.btn:hover {
		background: var(--fill-hover);
	}
	.btn.primary {
		color: var(--accent);
		background: rgb(var(--accent-rgb) / 0.06);
		border-color: rgb(var(--accent-rgb) / 0.4);
	}
	@media (max-width: 639px) {
		.panel:not(.side) {
			padding-left: var(--row-px);
		}
	}
	@keyframes open {
		from {
			opacity: 0;
			transform: translateY(-4px);
		}
	}
	.dropping {
		outline: 2px dashed var(--accent);
		outline-offset: 4px;
		border-radius: 12px;
	}
	.dropzone {
		position: absolute;
		inset: 0;
		z-index: 5;
		display: grid;
		place-items: center;
		border-radius: 12px;
		background: rgb(var(--accent-rgb) / 0.12);
		color: var(--accent-text);
		font-weight: 700;
		pointer-events: none;
	}
	.offer {
		display: grid;
		gap: 8px;
		margin: 4px 0 10px;
		padding: 10px 12px;
		border-radius: 12px;
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.offer.warn {
		background: color-mix(in srgb, var(--pending) 16%, transparent);
		color: var(--fg);
	}
	.offer .acts {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.offer .btn {
		justify-self: start;
	}
	.note-card,
	.note-empty {
		display: block;
		width: 100%;
		padding: 10px 12px;
		border-radius: 12px;
		border: 0;
		text-align: left;
		font: inherit;
		font-size: 14px;
		line-height: 1.45;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		cursor: text;
	}
	.note-card {
		background: color-mix(in srgb, var(--mark-note, var(--accent)) 12%, var(--raised));
		color: var(--fg);
		border-left: 3px solid var(--mark-note, var(--accent));
	}
	.note-empty {
		background: none;
		border: 1px dashed var(--sep);
		color: var(--dim-3);
	}
	.note-input {
		width: 100%;
		min-height: 80px;
		padding: 10px 12px;
		border-radius: 12px;
		border: 1px solid var(--accent);
		background: var(--raised);
		color: var(--fg);
		font: inherit;
		font-size: 14px;
		line-height: 1.45;
		resize: vertical;
	}
	.note-acts {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.note-acts .spacer {
		flex: 1;
	}
	.danger-text {
		color: var(--debit);
	}
	@media (pointer: coarse) {
		.note-acts .btn {
			min-height: 44px;
		}
	}
</style>

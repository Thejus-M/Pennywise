<script lang="ts">
	import { slide } from 'svelte/transition';
	import { glide, quintOut } from '#lib/motion.ts';
	import Icon from '#lib/ui/Icon.svelte';
	// Settings: look, banks (fetcher folder, login fields, install), about and
	// the hidden developer switch (7 taps on the version). ROADMAP §3–4.
	import { onMount } from 'svelte';
	import { store } from '#lib/store.svelte.ts';
	import { api } from '#lib/api.ts';
	import { getPref, setPref, setThemeAnimated } from '#lib/prefs.ts';
	import Header from '#lib/sections/Header.svelte';
	import Chip from '#lib/ui/Chip.svelte';
	import BankMark from '#lib/ui/BankMark.svelte';

	let theme = $state(getPref('theme'));
	let size = $state(getPref('size'));
	let about = $state<any>(null);
	let dirs = $state<Record<string, string>>({});
	let values = $state<Record<string, Record<string, string>>>({});
	let openBank = $state<string | null>(null);

	// BC8: the calendar feed of due dates.
	let cal = $state<{ enabled: boolean; token: string | null; amounts: boolean } | null>(null);
	let calFailed = $state(false);
	const calUrl = $derived(cal?.token ? `${location.origin}/api/calendar.ics?token=${cal.token}` : '');
	async function setCal(body: Record<string, boolean>) {
		try {
			cal = await api.post('/calendar', body);
		} catch (e) {
			store.toast((e as Error).message, 'debit');
		}
	}
	async function copyCal() {
		try {
			await navigator.clipboard.writeText(calUrl);
			store.toast('Feed link copied. Add it in your calendar app as a subscription.', 'credit');
		} catch {
			store.toast('Could not copy. Select the link and copy it.', 'debit');
		}
	}

	onMount(async () => {
		api.get<any>('/calendar').then((c) => (cal = c)).catch(() => (calFailed = true));
		await store.loadBanks();
		for (const b of store.banks) dirs[b.id] = b.dir ?? defaultDir(b.id);
		about = await api.get('/about').catch(() => null);
	});

	function defaultDir(id: string) {
		return `~/Work/${id}-statement-fetcher`;
	}

	async function saveDir(id: string) {
		try {
			await api.post(`/banks/${id}`, { dir: dirs[id] });
			store.toast('Bank saved.', 'credit');
			await store.loadBanks();
		} catch (e) {
			store.toast((e as Error).message, 'debit');
		}
	}
	async function removeBank(id: string) {
		await api.del(`/banks/${id}`).catch((e) => store.toast((e as Error).message, 'debit'));
		await store.loadBanks();
	}
	async function saveEnv(id: string) {
		const v = Object.fromEntries(Object.entries(values[id] ?? {}).filter(([, x]) => x !== undefined));
		try {
			await api.post(`/banks/${id}/env`, { values: v });
			values[id] = {};
			store.toast('Login settings saved.', 'credit');
			await store.loadBanks();
		} catch (e) {
			store.toast((e as Error).message, 'debit');
		}
	}
	async function install(id: string) {
		try {
			store.jobLines = { ...store.jobLines, [`install:${id}`]: [] };
			await api.post(`/banks/${id}/install`);
			await store.loadBanks();
		} catch (e) {
			store.toast((e as Error).message, 'debit');
		}
	}
	function setValue(id: string, key: string, v: string) {
		values[id] = { ...(values[id] ?? {}), [key]: v };
	}

	// ---- developer gesture ---------------------------------------------------
	let taps = 0;
	let tapTimer: ReturnType<typeof setTimeout>;
	async function tapVersion() {
		clearTimeout(tapTimer);
		tapTimer = setTimeout(() => (taps = 0), 5000);
		taps++;
		if (store.developer) {
			if (taps >= 4) store.toast('Developer mode is already on');
			return;
		}
		if (taps >= 4 && taps < 7) store.toast(`${7 - taps} more tap${7 - taps === 1 ? '' : 's'} to go.`);
		if (taps === 7) {
			taps = 0;
			await setDeveloper(true);
			store.toast('Developer mode on', 'credit');
		}
	}
	async function setDeveloper(on: boolean, modules?: Record<string, boolean>) {
		try {
			const r = await api.post<any>('/developer', modules ? { modules } : { enabled: on });
			store.developer = r.developer;
			store.modules = r.modules ?? {};
			store.refresh(true);
		} catch (e) {
			store.toast((e as Error).message, 'debit');
		}
	}
	async function logout() {
		await api.post('/logout').catch(() => null);
		location.href = '/';
	}
</script>

<main class="pw-page settings" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<header class="pw-head">
		<div>
			<span class="eyebrow">This PC only</span>
			<h1 class="pw-title">Settings</h1>
		</div>
	</header>

	<div class="cards">
	<section class="card stagger-in" style="--i: 0" aria-labelledby="s-look">
		<h2 id="s-look">Appearance</h2>
		<div class="rows">
			<div class="line">
				<span class="k" id="k-theme">Theme</span>
				<div class="wrap" role="group" aria-labelledby="k-theme" use:glide={{ active: '.chip.active', bg: 'var(--chip-active)', radius: '999px' }}>
					{#each [['system', 'System'], ['dark', 'Dark'], ['light', 'Light']] as [v, l] (v)}
						<Chip active={theme === v} onclick={(e: MouseEvent) => { theme = v; setThemeAnimated(v, e); }}>{l}</Chip>
					{/each}
				</div>
			</div>
			<div class="line">
				<span class="k" id="k-size">Text size</span>
				<div class="wrap" role="group" aria-labelledby="k-size" use:glide={{ active: '.chip.active', bg: 'var(--chip-active)', radius: '999px' }}>
					{#each [['s', 'Small'], ['m', 'Normal'], ['l', 'Large']] as [v, l] (v)}
						<Chip active={size === v} onclick={() => { size = v; setPref('size', v); }}>{l}</Chip>
					{/each}
				</div>
			</div>
			<div class="line">
				<span class="k" id="k-stale">Bank is stale after</span>
				<div class="wrap" role="group" aria-labelledby="k-stale" use:glide={{ active: '.chip.active', bg: 'var(--chip-active)', radius: '999px' }}>
					{#each [[24, '1 day'], [48, '2 days'], [96, '4 days'], [168, '1 week']] as [v, l] (v)}
						<Chip active={store.staleHours === v} onclick={() => store.setStaleHours(Number(v))}>{l}</Chip>
					{/each}
				</div>
			</div>
		</div>
	</section>

	<section class="card stagger-in" style="--i: 1" aria-labelledby="s-banks">
		<div class="sec-head">
			<h2 id="s-banks">Banks</h2>
			{#if store.banks.length > 0}
				<span class="count num">{store.banks.filter((b: any) => b.installed).length} of {store.banks.length} ready</span>
			{/if}
		</div>
		<p class="lede">pennywise runs the bank fetchers on this PC. Logins stay in each fetcher's <code>.env</code> file (mode 600) and are never sent back to this page.</p>
		{#if store.banks.length === 0}
			<p class="empty">No bank fetchers found. Check that the pennywise server is running, then reload this page.</p>
		{/if}
		<ul class="banks">
			{#each store.banks as b (b.id)}
				{@const job = store.jobLines[`install:${b.id}`] ?? []}
				<li class:open={openBank === b.id}>
					<button class="bank-head" aria-expanded={openBank === b.id} aria-controls={`bank-${b.id}`} onclick={() => (openBank = openBank === b.id ? null : b.id)}>
						<BankMark bank={b.txdb} size={20} />
						<span class="bank-name">{b.label}</span>
						<span
							class="pw-tag"
							class:credit={b.installed}
							class:debit={b.configured && !b.dirOk}
						>
							{!b.configured ? 'Not set up' : !b.dirOk ? 'Folder not found' : !b.installed ? 'Not installed' : b.login === 'qr' ? 'Ready, QR login' : 'Ready, OTP login'}
						</span>
						<span class="chev" aria-hidden="true"><Icon name="right" size={16} /></span>
					</button>
					{#if openBank === b.id}
						<div class="bank-body" id={`bank-${b.id}`} transition:slide={{ duration: 280, easing: quintOut }}>
							<label class="field">
								<span class="eyebrow">Fetcher folder</span>
								<span class="row-input">
									<input bind:value={dirs[b.id]} spellcheck="false" />
									<button class="btn" onclick={() => saveDir(b.id)}>{b.configured ? 'Save' : 'Add bank'}</button>
								</span>
								<span class="hint">The folder that holds <code>src/main.py</code>, for example <code>{defaultDir(b.id)}</code>.</span>
							</label>

							{#if b.configured}
								{#if b.env.length > 0}
									<div class="field">
										<span class="eyebrow">Login</span>
										{#each b.env as f (f.key)}
											<label class="env">
												<span>{f.label}{f.required ? '' : ' (optional)'}</span>
												<input
													type={f.secret ? 'password' : 'text'}
													placeholder={f.saved ? (f.secret ? '•••• saved' : '') : f.required ? 'Required' : 'Optional'}
													value={values[b.id]?.[f.key] ?? (f.secret ? '' : (f.value ?? ''))}
													oninput={(e) => setValue(b.id, f.key, (e.currentTarget as HTMLInputElement).value)}
													autocomplete="off"
													spellcheck="false"
												/>
											</label>
										{/each}
										<span class="buttons">
											<button class="btn primary" disabled={!values[b.id] || Object.keys(values[b.id]).length === 0} onclick={() => saveEnv(b.id)}>Save login</button>
										</span>
									</div>
								{:else}
									<p class="hint">{b.label} logs in with a QR scan in its app. Nothing to type here.</p>
								{/if}

								<div class="field">
									<span class="eyebrow">Install</span>
									<p class="hint">Creates <code>.venv</code> with uv, installs the requirements and the Playwright Chromium.</p>
									<span class="buttons">
										<button class="btn" disabled={b.installing} onclick={() => install(b.id)}>{b.installing ? 'Installing' : b.installed ? 'Reinstall' : 'Install'}</button>
										{#if b.installed}<button class="btn" disabled={!!store.running} onclick={() => store.startFetch(b.id)}>Test fetch</button>{/if}
										<button class="btn ghost danger" onclick={() => removeBank(b.id)}>Remove from pennywise</button>
									</span>
									{#if job.length > 0}
										<pre class="log" aria-live="polite">{job.slice(-40).join('\n')}</pre>
									{/if}
								</div>
							{/if}
						</div>
					{/if}
				</li>
			{/each}
		</ul>
	</section>

	<section class="card stagger-in" style="--i: 2" aria-labelledby="s-cal">
		<h2 id="s-cal">Calendar feed</h2>
		<p class="lede">Card due dates as a calendar your phone or desktop can subscribe to, with a reminder the day before. A secret link guards it.</p>
		{#if cal}
			<div class="rows">
				<div class="line">
					<span class="k" id="k-feed">Feed</span>
					<div class="wrap" role="group" aria-labelledby="k-feed" use:glide={{ active: '.chip.active', bg: 'var(--chip-active)', radius: '999px' }}>
						<Chip active={cal.enabled} onclick={() => setCal({ enabled: !cal!.enabled })}>{cal.enabled ? 'On' : 'Off'}</Chip>
					</div>
				</div>
				{#if cal.enabled}
					<div class="line">
						<span class="k" id="k-amt">Amounts in events</span>
						<div class="wrap" role="group" aria-labelledby="k-amt" use:glide={{ active: '.chip.active', bg: 'var(--chip-active)', radius: '999px' }}>
							<Chip active={cal.amounts} onclick={() => setCal({ amounts: !cal!.amounts })}>{cal.amounts ? 'Shown' : 'Hidden'}</Chip>
						</div>
					</div>
				{/if}
			</div>
			{#if cal.enabled}
				<input class="feed" readonly value={calUrl} onfocus={(e) => (e.currentTarget as HTMLInputElement).select()} aria-label="Calendar feed link" />
				<div class="buttons">
					<button class="btn primary" onclick={copyCal}>Copy link</button>
					<a class="btn" href={calUrl.replace(/^https?:/, 'webcal:')}>Open in calendar</a>
					<button class="btn ghost" onclick={() => confirm('Make a new link? Calendars that use the old link stop getting updates.') && setCal({ rotate: true })}>New link</button>
				</div>
				<p class="hint">The calendar app must reach this PC to refresh, over the same Wi-Fi or Tailscale.</p>
			{/if}
		{:else if calFailed}
			<p class="empty">The calendar settings did not load. Reload the page to try again.</p>
		{:else}
			<p class="empty" aria-busy="true">Loading calendar settings</p>
		{/if}
	</section>

	{#if store.developer}
		<section class="card stagger-in" style="--i: 3" aria-labelledby="s-dev">
			<div class="sec-head">
				<h2 id="s-dev">Developer</h2>
				<span class="pw-tag accent">On</span>
			</div>
			<p class="lede">Personal features for the owner's own setup. They stay hidden for everyone else.</p>
			<div class="rows">
				<div class="line">
					<span class="k">Cashew sync</span>
					<Chip active={!!store.modules.cashew} onclick={() => setDeveloper(true, { cashew: !store.modules.cashew })}>
						{store.modules.cashew ? 'On' : 'Off'}
					</Chip>
				</div>
			</div>
			<p class="hint">The Cashew sync screens arrive in a later phase. Turning it on now keeps the Cashew fields in the data.</p>
			<span class="buttons"><button class="btn ghost" onclick={() => setDeveloper(false)}>Turn off developer mode</button></span>
		</section>
	{/if}

	<section class="card stagger-in" style="--i: 4" aria-labelledby="s-about">
		<h2 id="s-about">About</h2>
		<button class="version" onclick={tapVersion}>
			<span class="v-name">pennywise</span>
			<span class="num">{about?.version ?? ''}{about?.schema ? ` · schema v${about.schema}` : ''}</span>
		</button>
		{#if about?.dataFolder}<p class="hint">Data folder <code>{about.dataFolder}</code></p>{/if}
		<h3 class="eyebrow sub-h">What leaves this PC</h3>
		<ul class="out">
			<li><b>Bank fetchers.</b> When you press Fetch, the fetcher opens your bank's own website ({store.banks.filter((b: any) => b.configured).map((b: any) => b.label).join(', ') || 'none set up'}) in a browser on this PC. Nothing else is sent to the bank.</li>
			<li><b>Receipt reader.</b> {about?.reader ? 'Reads photos with a model on this PC (127.0.0.1). The photos stay here.' : 'Not set up. When set up, it reads photos with a model on this PC.'}</li>
			{#if store.developer && store.modules.cashew}<li><b>Cashew sync (developer).</b> Opens the Cashew web app (cashewapp.web.app) in your browser, with the rows to add in the link.</li>{/if}
			<li><b>pennywise itself.</b> No telemetry, no update checks, no ads, no outside fonts. Your phone talks only to this PC.</li>
			{#if cal?.enabled}<li><b>Calendar feed.</b> Your calendar app fetches due dates from this PC{cal.amounts ? ', with amounts' : ', without amounts'}.</li>{/if}
		</ul>
		<span class="buttons"><button class="btn" onclick={logout}>Log out</button></span>
	</section>
	</div>
</main>

<style>
	.settings:not(.wide) {
		width: min(100%, 560px);
		padding: max(12px, env(safe-area-inset-top)) 12px var(--s-12);
		gap: var(--s-4);
	}
	.pw-head {
		padding-bottom: 0;
	}
	.cards {
		display: grid;
		gap: var(--section-gap);
		align-items: start;
	}
	.wide .cards {
		grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr);
	}
	/* Banks fills the left column; the rest stack on the right. */
	.wide .cards > :global(section:nth-child(2)) {
		grid-column: 1;
		grid-row: 1 / span 4;
	}
	.wide .cards > :global(section:not(:nth-child(2))) {
		grid-column: 2;
	}
	section {
		display: grid;
		gap: var(--s-3);
		align-content: start;
	}
	h2 {
		margin: 0;
		font-size: var(--t-md);
		font-weight: 750;
		color: var(--fg);
	}
	.sec-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--s-3);
	}
	.count {
		font-size: var(--t-xs);
		color: var(--dim-2);
	}
	.lede {
		margin: 0;
		max-width: 62ch;
		font-size: var(--t-sm);
		line-height: 1.5;
		color: var(--dim-2);
	}
	.hint {
		margin: 0;
		font-size: var(--t-xs);
		line-height: 1.5;
		color: var(--dim-3);
	}
	.empty {
		margin: 0;
		padding: var(--s-4);
		border-radius: var(--radius);
		background: var(--fill-normal);
		font-size: var(--t-sm);
		color: var(--dim-2);
	}
	/* Setting rows: label left, control right; stacked on narrow cards. */
	.rows {
		display: grid;
	}
	.line {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--s-2) var(--s-4);
		flex-wrap: wrap;
		min-height: 52px;
		padding: var(--s-2) 0;
	}
	.line + .line {
		border-top: 1px solid var(--sep);
	}
	.k {
		font-size: var(--t-sm);
		font-weight: 600;
		color: var(--fg);
	}
	.wrap {
		display: flex;
		gap: 6px;
		flex-wrap: wrap;
	}
	code {
		font-family: var(--mono);
		font-size: 0.92em;
		color: var(--fg);
		overflow-wrap: anywhere;
	}
	.banks {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--s-1);
	}
	.banks li {
		border-radius: var(--radius);
		transition: background-color var(--t-fast) var(--ease-out);
	}
	.banks li.open {
		background: var(--fill-normal);
	}
	.bank-head {
		width: 100%;
		display: flex;
		align-items: center;
		gap: var(--s-3);
		min-height: 56px;
		padding: 0 var(--s-3);
		border-radius: var(--radius);
		text-align: left;
	}
	.bank-head:hover {
		background: var(--fill-hover);
	}
	.bank-name {
		flex: 1;
		min-width: 0;
		font-size: var(--t-md);
		font-weight: 700;
	}
	.chev {
		display: inline-flex;
		color: var(--dim-2);
		transition: transform var(--t-mid) var(--ease-out);
	}
	.open .chev {
		transform: rotate(90deg);
	}
	.bank-body {
		display: grid;
		gap: var(--s-5);
		padding: var(--s-2) var(--s-4) var(--s-5) calc(var(--s-3) + 20px + var(--s-3));
	}
	.field {
		display: grid;
		gap: var(--s-2);
	}
	.row-input {
		display: flex;
		gap: var(--s-2);
	}
	input {
		flex: 1;
		min-width: 0;
		height: var(--ctl-h);
		padding: 0 var(--s-4);
		border-radius: var(--radius-sm);
		background: var(--raised);
		border: 1px solid var(--sep);
		font-size: var(--t-sm);
	}
	input:focus-visible {
		border-color: var(--accent);
	}
	input::placeholder {
		color: var(--dim-4);
	}
	.env {
		display: grid;
		gap: var(--s-1);
		font-size: var(--t-xs);
		color: var(--dim-1);
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: var(--s-2);
	}
	.btn.danger {
		color: var(--debit);
	}
	.log {
		margin: 0;
		max-height: 220px;
		overflow: auto;
		padding: var(--s-3);
		border-radius: var(--radius-sm);
		background: var(--sunken);
		font-family: var(--mono);
		font-size: var(--t-xs);
		white-space: pre-wrap;
		color: var(--dim-1);
	}
	/* The version line: 7 taps turn on developer mode. */
	.version {
		justify-self: start;
		display: inline-flex;
		align-items: baseline;
		gap: var(--s-2);
		min-height: 44px;
		padding-block: 10px;
		padding-inline: var(--s-2);
		margin-left: calc(-1 * var(--s-2));
		border-radius: var(--radius-sm);
		color: var(--dim-1);
		user-select: none;
		-webkit-user-select: none;
		touch-action: manipulation;
		flex-wrap: wrap;
	}
	.v-name {
		font-size: var(--t-lg);
		font-weight: 800;
		letter-spacing: -0.02em;
		color: var(--fg);
	}
	.version .num {
		font-size: var(--t-xs);
	}
	.feed {
		width: 100%;
		flex: none;
		font-family: var(--mono);
		font-size: var(--t-xs);
	}
	.sub-h {
		margin: var(--s-3) 0 0;
	}
	.out {
		margin: 0;
		padding-left: 18px;
		display: grid;
		gap: var(--s-2);
		font-size: var(--t-sm);
		line-height: 1.5;
		color: var(--dim-2);
	}
	.out b {
		color: var(--fg);
	}
	@media (max-width: 639px) {
		.bank-body {
			padding-left: var(--s-3);
			padding-right: var(--s-3);
		}
		.row-input {
			flex-wrap: wrap;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.chev,
		.banks li {
			transition: none;
		}
	}
</style>

<script lang="ts">
	import { cacheSet } from '#lib/cache.ts';
	import { slide } from 'svelte/transition';
	import { glide, quintOut } from '#lib/motion.ts';
	import Icon from '#lib/ui/Icon.svelte';
	// Settings, grouped by what you want to do: Look (theme, text size, hiding amounts), Banks (each
	// fetcher, and the fetch reminder), Calendar (card due dates in your calendar app), Privacy & about,
	// and Developer (hidden until 7 taps on the version). Each setting says in one line what it does.
	// ROADMAP §3–4.
	import { onMount } from 'svelte';
	import { store } from '#lib/store.svelte.ts';
	import { api } from '#lib/api.ts';
	import { getPref, setPref, setThemeAnimated } from '#lib/prefs.ts';
	import Header from '#lib/sections/Header.svelte';
	import Chip from '#lib/ui/Chip.svelte';
	import BankMark from '#lib/ui/BankMark.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { M } from '#lib/store.svelte.ts';
	import { ago, freshnessText } from '#lib/insights.ts';
	import { hideMode, setHideMode, type HideMode } from '#lib/prefs.ts';
	import Sheet from '#lib/split/Sheet.svelte';

	// A secret change (bank passwords, the calendar link, the app password) asks for the password again;
	// the server then allows secret changes from this browser for 5 minutes.
	let reauthRetry = $state<(() => Promise<void>) | null>(null);
	let reauthPw = $state('');
	let reauthErr = $state('');
	async function guarded(fn: () => Promise<void>) {
		try {
			await fn();
		} catch (e) {
			const m = (e as Error).message;
			if (m.startsWith('reauth')) { reauthPw = ''; reauthErr = ''; reauthRetry = fn; return; }
			store.toast(m, 'debit');
		}
	}
	async function sendReauth() {
		try {
			await api.post('/reauth', { password: reauthPw });
			const f = reauthRetry;
			reauthRetry = null;
			reauthPw = '';
			if (f) await guarded(f);
		} catch (e) {
			reauthErr = (e as Error).message;
		}
	}

	// Cashew: which Cashew account each bank account's rows go to
	let cashewAcc = $state<{ accounts: any[]; wallets: string[] } | null>(null);
	async function loadCashewAcc() {
		cashewAcc = await api.get<any>('/cashew/accounts').catch(() => null);
	}
	// developer mode and Cashew come in with /about: load the list once they are known
	let cashewAsked = false;
	$effect(() => {
		if (store.cashewTracks && !cashewAsked) { cashewAsked = true; loadCashewAcc(); }
	});
	async function setCashewAcc(id: string, name: string) {
		// Only a name Cashew has. A browser once autofilled a bank login ID into this box (2026-12-07); the
		// sync then skipped the account's rows. txdb refuses such a name too.
		const known = cashewAcc?.wallets ?? [];
		if (name && known.length && !known.includes(name)) {
			store.toast(`Cashew has no account named "${name}". Pick one from the list.`, 'debit');
			await loadCashewAcc();
			return;
		}
		try {
			await api.post('/txdb', { args: ['cashew-account-set', id, ...(name ? [name] : [])] });
			await loadCashewAcc();
			store.toast('Saved. The next Cashew sync uses it.', 'credit');
		} catch (e) {
			store.toast((e as Error).message, 'debit');
		}
	}

	// Security
	let newCode = $state('');
	async function setPasscode() {
		if (!/^\d{6}$/.test(newCode)) return store.toast('The passcode is 6 digits.', 'debit');
		await guarded(async () => {
			await api.post('/passcode', { passcode: newCode });
			const L = await import('#lib/lock.ts');
			const { deviceKey } = await import('#lib/passkey.ts');
			await L.setup(newCode, await deviceKey().catch(() => ''));   // this device locks with it at once
			store.resaveCache();
			newCode = '';
			store.toast('Passcode set. Log in with it, and it opens this device after 5 minutes away. Other devices ask for it once.', 'credit');
		});
	}
	let newPw = $state('');

	// passkeys (fingerprint, face, device PIN)
	let pk = $state<{ host: string; passkeys: { id: string; name: string; added: string }[] } | null>(null);
	let pkHere = $state(false);
	let pkName = $state('');
	async function loadPk() {
		pk = await api.get<any>('/passkeys').catch(() => null);
		pkHere = !!(await api.get<any>('/session').catch(() => ({})))?.passkeyHere;
	}
	$effect(() => { loadPk(); });
	async function addPk() {
		await guarded(async () => {
			const { passkeyAdd } = await import('#lib/passkey.ts');
			await passkeyAdd(pkName || 'This device');
			pkName = '';
			await loadPk();
			store.toast('Passkey added. Log in and unlock with it on this device.', 'credit');
		});
	}
	async function removePk(id: string) {
		if (!confirm('Remove this passkey?')) return;
		await guarded(async () => { await api.del(`/passkeys/${id}`); await loadPk(); });
	}
	let newPw2 = $state('');

	let theme = $state(getPref('theme'));
	// Hide amounts: the same setting as the eye in the sidebar (and H).
	let hide = $state<HideMode>(hideMode());
	$effect(() => {
		const mo = new MutationObserver(() => (hide = hideMode()));
		mo.observe(document.documentElement, { attributes: true, attributeFilter: ['data-hide'] });
		return () => mo.disconnect();
	});
	let size = $state(getPref('size'));
	let about = $state<any>(null);
	let dirs = $state<Record<string, string>>({});
	let values = $state<Record<string, Record<string, string>>>({});
	let openBank = $state<string | null>(null);

	// BC8: the calendar feed of due dates. The preview lists what the feed holds right now: each card
	// bill still to pay with a due date (the server's calendar.rs skips paid and ₹0 bills).
	const upcoming = $derived(
		store.cardList
			.filter((c: any) => c.dueDate && c.dueDate.length === 10 && !store.bills?.[c.last4]?.markedPaid && M.billParts(c).payNow > 0)
			.sort((a: any, b: any) => a.dueDate.localeCompare(b.dueDate))
			.slice(0, 3)
	);
	let cal = $state<{ enabled: boolean; token: string | null; tokenHint?: string; amounts: boolean } | null>(null);
	const calUrl = $derived(cal?.token ? `${location.origin}/api/calendar.ics?token=${cal.token}` : '');
	async function setCal(body: Record<string, boolean>) {
		await guarded(async () => {
			const keep = cal?.token ?? null;
			const c: any = await api.post('/calendar', body);
			// the server sends the link once, when it is made; keep it on screen for this visit
			cal = { ...c, token: c.token ?? (c.enabled ? keep : null) };
		});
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
		api.get<any>('/calendar').then((c) => (cal = c)).catch(() => null);

		await store.loadBanks();
		for (const b of store.banks) dirs[b.id] = b.dir ?? defaultDir(b.id);
		about = await api.get('/about').catch(() => null);
	});

	// The section list beside the page (wide screens): the one in view is marked.
	const SECTIONS = $derived([
		['look', 'Look'],
		['banks', 'Banks'],
		['calendar', 'Calendar'],
		...(store.cashewTracks ? [['cashew', 'Cashew accounts']] : []),
		['security', 'Security'],
		['about', 'Privacy & about'],
		...(store.developer ? [['developer', 'Developer']] : [])
	]);
	let inView = $state('look');
	$effect(() => {
		SECTIONS.length;
		const io = new IntersectionObserver((es) => {
			for (const e of es) if (e.isIntersecting) inView = e.target.id;
		}, { rootMargin: '-30% 0px -60% 0px' });
		for (const [id] of SECTIONS) { const el = document.getElementById(id); if (el) io.observe(el); }
		return () => io.disconnect();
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
		await guarded(async () => {
			await api.post(`/banks/${id}/env`, { values: v });
			values[id] = {};
			store.toast('Login settings saved.', 'credit');
			await store.loadBanks();
		});
	}
	async function changePassword() {
		if (newPw.length < 8) return store.toast('Use at least 8 characters.', 'debit');
		if (newPw !== newPw2) return store.toast('The two passwords differ.', 'debit');
		await guarded(async () => {
			await api.post('/password', { password: newPw });
			newPw = newPw2 = '';
			store.toast('Password changed. Other browsers and phones must log in again.', 'credit');
		});
	}
	async function signOutAll() {
		if (!confirm('Sign out every browser and phone? This one stays signed in.')) return;
		await guarded(async () => {
			await api.post('/sign-out-all', {});
			store.toast('Signed out everywhere else.', 'credit');
		});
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
		if (taps >= 4 && taps < 7) store.toast(`${7 - taps} more tap${7 - taps === 1 ? '' : 's'}…`);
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
	async function resetDevice() {
		try {
			const regs = (await navigator.serviceWorker?.getRegistrations?.()) ?? [];
			await Promise.all(regs.map((r) => r.unregister()));
			if ('caches' in window) for (const k of await caches.keys()) await caches.delete(k);
			await cacheSet('pw.snapshot', null);
			for (const k of ['pw.etag', 'pw.cachedAt']) localStorage.removeItem(k);
		} catch {
			/* reload anyway */
		}
		location.reload();
	}
</script>

{#snippet chips(list: (string | number)[][], cur: string | number, pick: (v: any, e: MouseEvent) => void, label: string)}
	<div class="wrap" role="group" aria-label={label} use:glide={{ active: '.chip.active', bg: 'var(--chip-active)', radius: '999px' }}>
		{#each list as [v, l] (v)}
			<Chip active={cur === v} onclick={(e: MouseEvent) => pick(v, e)}>{l}</Chip>
		{/each}
	</div>
{/snippet}

<main class="page" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<div class="layout">
		{#if store.wide}
			<nav class="toc" aria-label="Settings sections">
				<h1>Settings</h1>
				{#each SECTIONS as [id, label] (id)}
					<a href="#{id}" class:on={inView === id} aria-current={inView === id ? 'true' : undefined}>{label}</a>
				{/each}
			</nav>
		{:else}
			<h1>Settings</h1>
		{/if}

		<div class="sections">
			<!-- ---- Look -->
			<section id="look" class="card stagger-in" style="--i: 0">
				<h2>Look</h2>
				<div class="set">
					<div class="what"><span class="name">Theme</span><span class="hint">System follows your phone or PC.</span></div>
					{@render chips([['system', 'System'], ['dark', 'Dark'], ['light', 'Light']], theme, (v, e) => { theme = v; setThemeAnimated(v, e); }, 'Theme')}
				</div>
				<div class="set">
					<div class="what"><span class="name">Text size</span><span class="hint">On this device only.</span></div>
					{@render chips([['s', 'Small'], ['m', 'Normal'], ['l', 'Large']], size, (v) => { size = v; setPref('size', v); }, 'Text size')}
				</div>
				<div class="set">
					<div class="what">
						<span class="name">Hide amounts</span>
						<span class="hint">For using pennywise where others can see the screen. Hover a blurred figure to read it. The eye in the sidebar and the <kbd>H</kbd> key switch it too.</span>
					</div>
					{@render chips([['', 'Off'], ['bal', 'Bank balances'], ['all', 'All amounts']], hide, (v) => { hide = v; setHideMode(v); }, 'Hide amounts')}
				</div>
			</section>

			<!-- ---- Banks -->
			<section id="banks" class="card stagger-in" style="--i: 1">
				<h2>Banks</h2>
				<p class="lead">pennywise runs each bank's fetcher on this PC. Logins stay in the fetcher's own <code>.env</code> file (mode 600) and never come back to this page. Open a bank to set it up.</p>
				<ul class="banks">
					{#each store.banks as b (b.id)}
						{@const job = store.jobLines[`install:${b.id}`] ?? []}
						<li>
							<button class="bank-head" aria-expanded={openBank === b.id} onclick={() => (openBank = openBank === b.id ? null : b.id)}>
								<BankMark bank={b.txdb} size={16} />
								<span class="b">{b.label}</span>
								<span class="state" class:credit={b.installed} class:dim2={!b.installed}>
									{!b.configured ? 'not set up' : !b.dirOk ? 'folder not found' : !b.installed ? 'not installed' : b.login === 'qr' ? 'ready · QR login' : 'ready · OTP login'}
								</span>
								<span class="dim2"><Icon name={openBank === b.id ? 'down' : 'right'} size={16} /></span>
							</button>
							{#if openBank === b.id}
								<div class="bank-body" transition:slide={{ duration: 280, easing: quintOut }}>
									<label class="field">
										<span class="label">Fetcher folder</span>
										<span class="row-input">
											<input bind:value={dirs[b.id]} spellcheck="false" />
											<button class="btn" onclick={() => saveDir(b.id)}>{b.configured ? 'Save' : 'Add bank'}</button>
										</span>
										<span class="hint">The folder that holds <code>src/main.py</code>, for example {defaultDir(b.id)}.</span>
									</label>

									{#if b.configured}
										{#if b.env.length > 0}
											<div class="field">
												<span class="label">Login</span>
												{#each b.env as f (f.key)}
													<label class="env">
														<span>{f.label}</span>
														<input
															type={f.secret ? 'password' : 'text'}
															placeholder={f.saved ? '•••• saved' : f.required ? 'required' : 'optional'}
															value={values[b.id]?.[f.key] ?? ''}
															oninput={(e) => setValue(b.id, f.key, (e.currentTarget as HTMLInputElement).value)}
															autocomplete="off"
															spellcheck="false"
														/>
													</label>
												{/each}
												<button class="btn primary" disabled={!values[b.id] || Object.keys(values[b.id]).length === 0} onclick={() => saveEnv(b.id)}>Save login</button>
											</div>
										{:else}
											<p class="hint">{b.label} logs in with a QR scan in its app. Nothing to type here.</p>
										{/if}

										<div class="field">
											<span class="label">Install</span>
											<p class="hint">Makes the fetcher's <code>.venv</code> with uv, installs what it needs and the Playwright Chromium.</p>
											<span class="buttons">
												<button class="btn" disabled={b.installing} onclick={() => install(b.id)}>{b.installing ? 'Installing…' : b.installed ? 'Reinstall' : 'Install'}</button>
												{#if b.installed}<button class="btn" disabled={!!store.running} onclick={() => store.startFetch(b.id)}>Test fetch</button>{/if}
												<button class="btn quiet" onclick={() => removeBank(b.id)}>Remove from pennywise</button>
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

				<div class="set top-rule">
					<div class="what">
						<span class="name">Remind me to fetch after</span>
						<span class="hint">Banks do not send data by themselves. A bank not fetched for this long gets an amber dot on Home and in Accounts, so you know its balance and bills may be old.</span>
					</div>
					{@render chips([[24, '1 day'], [48, '2 days'], [96, '4 days'], [168, '1 week']], store.staleHours, (v) => store.setStaleHours(Number(v)), 'Remind me to fetch after')}
				</div>
				<ul class="fresh" aria-label="Last fetch of each bank">
					{#each store.banks.filter((b: any) => b.configured) as b (b.id)}
						{@const f = store.freshOf(b)}
						<li><span class="dot {f}" aria-hidden="true"></span><BankMark bank={b.txdb} size={12} /><span>{b.label}</span><span class="dim2">{ago(store.lastFetched[b.txdb], store.now)}</span><span class="st {f}">{f === 'stale' ? 'fetch due' : freshnessText[f].toLowerCase()}</span></li>
					{/each}
				</ul>
			</section>

			<!-- ---- Calendar -->
			<section id="calendar" class="card stagger-in" style="--i: 2">
				<h2>Card due dates in your calendar</h2>
				<p class="lead">Your phone's or PC's calendar app shows each credit card bill's due date as an event, with a reminder at 9 AM the day before. It updates by itself after each fetch, and a bill you pay drops off.</p>
				{#if upcoming.length}
					<ul class="preview" aria-label="What your calendar gets now">
						{#each upcoming as c (c.last4)}
							<li>
								<span class="day"><b>{M.formatDate(c.dueDate).split('-')[0]}</b>{M.formatDate(c.dueDate).split('-')[1] ?? ''}</span>
								<span class="ev">{c.bank ?? 'Card'} ••{c.last4} card bill due{#if cal?.amounts}<span class="num">{' · ₹' + M.formatGrouped(Math.round(M.billParts(c).payNow))}</span>{/if}</span>
								<span class="hint">reminder the day before</span>
							</li>
						{/each}
					</ul>
				{:else}
					<p class="hint">No card bill is due now, so the calendar would be empty today.</p>
				{/if}
				{#if cal}
					<Switch checked={cal.enabled} label="Add due dates to my calendar" hint={cal.enabled ? 'On. Follow the steps below once.' : 'Off. Nothing can read your due dates.'} onchange={(v) => setCal({ enabled: v })} />
					{#if cal.enabled}
						<Switch checked={cal.amounts} label="Show the amount in each event" hint="Off keeps your bill amounts out of your calendar account (Google, iCloud)." onchange={(v) => setCal({ amounts: v })} />
						<ol class="steps">
							<li>
								<b>Copy the link.</b>
								{#if calUrl}
									<span class="link-row">
										<input class="feed" readonly value={calUrl} onfocus={(e) => (e.currentTarget as HTMLInputElement).select()} aria-label="Calendar link" />
										<button class="btn primary" onclick={copyCal}>Copy link</button>
									</span>
									<span class="hint">The link is shown this once. It holds a key: keep it to yourself.</span>
								{:else}
									<span class="hint">The link ends in …{cal.tokenHint}. It is hidden after it is made. Use New link below to see a link again.</span>
								{/if}
							</li>
							<li>
								<b>Add it to your calendar as a subscription.</b>
								<span class="hint">Google Calendar: on calendar.google.com, Other calendars › + › From URL, paste. iPhone: Settings › Calendar › Accounts › Add Account › Other › Add Subscribed Calendar, paste.{#if calUrl} On this PC: <a class="inline" href={calUrl.replace(/^https?:/, 'webcal:')}>open it in your calendar app</a>.{/if}</span>
							</li>
							<li>
								<b>Keep this PC reachable.</b>
								<span class="hint">The calendar app asks this PC for updates about every 6 hours. It must reach it: the same Wi-Fi, or Tailscale.</span>
							</li>
						</ol>
						<div class="set top-rule">
							<div class="what"><span class="name">Make a new link</span><span class="hint">Use this if someone else got the link. Calendars that use the old link stop updating, so add the new one again.</span></div>
							<button class="btn quiet" onclick={() => confirm('Make a new link? Calendars that use the old link stop getting updates.') && setCal({ rotate: true })}>New link</button>
						</div>
					{/if}
				{/if}
			</section>

			{#if store.cashewTracks}
			<!-- ---- Cashew accounts -->
			<section id="cashew" class="card stagger-in" style="--i: 3">
				<h2>Cashew accounts</h2>
				<p class="lead">Each bank account's payments go to one account in Cashew. Pick the Cashew account by its name in Cashew. The list of names comes from the last Cashew sync.</p>
				{#if cashewAcc}
					<datalist id="cashew-wallets">{#each cashewAcc.wallets as w (w)}<option value={w}></option>{/each}</datalist>
					<ul class="cmap">
						{#each cashewAcc.accounts.filter((a: any) => !a.closed) as a (a.id)}
							{@const missing = a.wallet && cashewAcc.wallets.length && !cashewAcc.wallets.includes(a.wallet)}
							<li>
								<span class="cm-bank"><BankMark bank={a.bank} size={12} /><b>{a.name || a.bank}</b><span class="hint">{a.type === 'credit' ? 'card' : 'account'} ••{a.last4}</span></span>
								<span class="cm-arrow" aria-hidden="true">→</span>
								<input class="cm-in" list="cashew-wallets" value={a.wallet} placeholder="No Cashew account" aria-label="Cashew account for {a.bank} ••{a.last4}"
									name="cashew-account-{a.id}" autocomplete="off" data-1p-ignore data-lpignore="true" data-bwignore data-form-type="other"
									onchange={(e) => setCashewAcc(a.id, (e.currentTarget as HTMLInputElement).value.trim())} />
								{#if a.override}<button class="link" onclick={() => setCashewAcc(a.id, '')} title="Back to {a.default || 'none'}">Reset</button>{/if}
								{#if missing}<span class="warn-t">Cashew has no account with this name</span>{:else if !a.wallet}<span class="warn-t">Not sent to Cashew</span>{/if}
							</li>
						{/each}
					</ul>
				{:else}
					<p class="hint">Loading…</p>
				{/if}
			</section>
			{/if}

			<!-- ---- Security -->
			<section id="security" class="card stagger-in" style="--i: 3">
				<h2>Security</h2>
				<p class="lead">Bank passwords and keys are never shown again after you save them. Changing one asks for your pennywise password, and works only over https. Each change is written to a log on this PC (the name of the setting, never the value).</p>
				<div class="set">
					<div class="what"><span class="name">Passcode</span><span class="hint">6 digits. Log in with it instead of the password. It also encrypts the data saved on each device. That data locks after 5 minutes away, and the passcode opens it offline. 10 wrong tries on a device remove that device's saved data.</span></div>
				</div>
				<div class="pw-row">
					<input type="password" inputmode="numeric" maxlength="6" autocomplete="off" placeholder="6 digits" bind:value={newCode} aria-label="New passcode" />
					<button class="btn" disabled={newCode.length !== 6} onclick={setPasscode}>Set passcode</button>
				</div>
				<div class="set top-rule">
					<div class="what"><span class="name">Passkeys</span><span class="hint">Log in and unlock with this device's fingerprint, face or screen lock. The passcode still opens the data saved for offline use.</span></div>
				</div>
				{#if pk?.passkeys.length}
					<ul class="cmap">
						{#each pk.passkeys as k (k.id)}<li><span class="cm-bank"><b>{k.name}</b></span><span></span><span></span><button class="link" onclick={() => removePk(k.id)}>Remove</button></li>{/each}
					</ul>
				{/if}
				{#if !pk?.host}
					<p class="hint">Passkeys are off. Set <code>passkey_host</code> (for example <code>omarchy.local</code>) in the config on the PC.</p>
				{:else if !pkHere}
					<p class="hint">Browsers allow passkeys only on a name, not an IP address. Open <a class="inline" href="https://{pk.host}:{location.port}">https://{pk.host}:{location.port}</a> to add or use one.</p>
				{:else}
					<div class="pw-row">
						<input placeholder="Name, for example Phone" bind:value={pkName} aria-label="Passkey name" />
						<button class="btn" onclick={addPk}>Add a passkey</button>
					</div>
				{/if}
				<div class="set top-rule">
					<div class="what"><span class="name">Change the pennywise password</span><span class="hint">Other browsers and phones then log in again.</span></div>
				</div>
				<div class="pw-row">
					<input type="password" autocomplete="new-password" placeholder="New password" bind:value={newPw} aria-label="New password" />
					<input type="password" autocomplete="new-password" placeholder="Same again" bind:value={newPw2} aria-label="New password again" />
					<button class="btn" disabled={!newPw} onclick={changePassword}>Change</button>
				</div>
				<div class="set top-rule">
					<div class="what"><span class="name">Sign out everywhere</span><span class="hint">Every other browser and phone must log in again. Use it if a phone is lost.</span></div>
					<button class="btn quiet" onclick={signOutAll}>Sign out all</button>
				</div>
				<div class="set top-rule">
					<div class="what"><span class="name">Reset the app on this device</span><span class="hint">Use it when this phone shows "offline" or an old page while the PC is on. Drops the saved page and the saved copy of the data; the login, passcode and passkeys stay.</span></div>
					<button class="btn quiet" onclick={resetDevice}>Reset</button>
				</div>
				<p class="hint">Log: ~/.local/state/penniwise/audit.log</p>
			</section>

			<!-- ---- Privacy & about -->
			<section id="about" class="card stagger-in" style="--i: 3">
				<h2>Privacy &amp; about</h2>
				<h3 class="sub-h">What leaves this PC</h3>
				<ul class="out">
					<li><b>Bank fetchers.</b> When you press Fetch, the fetcher opens your bank's own website ({store.banks.filter((b: any) => b.configured).map((b: any) => b.label).join(', ') || 'none set up'}) in a browser on this PC. Nothing else is sent to the bank.</li>
					<li><b>Receipt reader.</b> {about?.reader ? 'Reads photos with a model on this PC (127.0.0.1). The photos stay here.' : 'Not set up. When set up, it reads photos with a model on this PC.'}</li>
					{#if cal?.enabled}<li><b>Calendar.</b> Your calendar app fetches due dates from this PC{cal.amounts ? ', with amounts' : ', without amounts'}.</li>{/if}
					{#if store.developer && store.modules.cashew}<li><b>Cashew sync (developer).</b> Opens the Cashew web app (cashewapp.web.app) in your browser, with the rows to add in the link.</li>{/if}
					<li><b>pennywise itself.</b> No telemetry, no update checks, no ads, no outside fonts. Your phone talks only to this PC.</li>
				</ul>
				<div class="facts">
					<span class="k">Version</span><button class="version" onclick={tapVersion}>pennywise {about?.version ?? ''}{about?.schema ? ` · schema v${about.schema}` : ''}</button>
					{#if about?.dataFolder}<span class="k">Data folder</span><code>{about.dataFolder}</code>{/if}
				</div>
				<button class="btn" onclick={logout}>Log out</button>
			</section>

			<!-- ---- Developer (7 taps on the version) -->
			{#if store.developer}
				<section id="developer" class="card stagger-in" style="--i: 4">
					<h2>Developer</h2>
					<p class="lead">Features for the owner's own setup. They stay hidden for everyone else.</p>
					<Switch checked={!!store.modules.cashew} label="Cashew sync" hint="Shows the Cashew marks on rows and the sync to your own Cashew app." onchange={(v) => setDeveloper(true, { cashew: v })} />
					<button class="btn quiet" onclick={() => setDeveloper(false)}>Turn off developer mode</button>
				</section>
			{/if}
		</div>
	</div>
</main>

{#if reauthRetry}
	<Sheet title="Your password" sub="Type your pennywise password to change this setting." onclose={() => (reauthRetry = null)}>
		<form onsubmit={(e) => { e.preventDefault(); sendReauth(); }}>
			<!-- svelte-ignore a11y_autofocus -->
			<input class="reauth-in" type="password" autocomplete="current-password" bind:value={reauthPw} aria-label="Password" autofocus />
			{#if reauthErr}<p class="warn-t">{reauthErr}</p>{/if}
		</form>
		{#snippet foot()}
			<span class="grow"></span>
			<button class="btn" onclick={() => (reauthRetry = null)}>Cancel</button>
			<button class="btn primary" disabled={!reauthPw} onclick={sendReauth}>Continue</button>
		{/snippet}
	</Sheet>
{/if}

<style>
	.cmap { list-style: none; margin: 8px 0 0; padding: 0; }
	.cmap li { display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr) auto; align-items: center; gap: 4px 12px; padding: 8px 0; border-top: 1px solid var(--sep); }
	.cm-bank { display: flex; align-items: center; gap: 8px; min-width: 0; }
	.cm-bank b { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.cm-arrow { color: var(--dim-2); }
	.cm-in, .pw-row input, .reauth-in { min-width: 0; height: 36px; padding: 0 12px; border: 1px solid var(--sep); border-radius: 8px; background: var(--chip); color: var(--fg); font: inherit; }
	.reauth-in { width: 100%; box-sizing: border-box; }
	.warn-t { grid-column: 1 / -1; color: var(--pending); font-size: 12px; }
	.pw-row { display: flex; flex-wrap: wrap; gap: 8px; margin: 4px 0 8px; }
	.pw-row input { flex: 1 1 160px; }
	@media (max-width: 560px) { .cmap li { grid-template-columns: minmax(0, 1fr) auto; } .cm-arrow { display: none; } .cm-in { grid-column: 1 / -1; } }

	.page {
		width: min(100%, 640px);
		margin: 0 auto;
		padding: 12px 12px 64px;
	}
	.page.wide {
		width: 100%;
		max-width: 1040px;
		padding: 24px 28px 64px;
	}
	.layout {
		display: grid;
		gap: 16px;
	}
	.page.wide .layout {
		grid-template-columns: 200px minmax(0, 1fr);
		gap: 28px;
		align-items: start;
	}
	h1 {
		margin: 0 0 4px;
		font-size: var(--t-xl);
	}
	/* the section list: sticky beside the sections */
	.toc {
		position: sticky;
		top: 24px;
		display: grid;
		gap: 2px;
	}
	.toc h1 {
		margin-bottom: 12px;
	}
	.toc a {
		padding: 8px 12px;
		border-radius: 8px;
		color: var(--dim-1);
		font-size: 14px;
		font-weight: 600;
		text-decoration: none;
	}
	.toc a:hover {
		background: var(--fill-hover);
		color: var(--fg);
	}
	.toc a.on {
		background: var(--chip-active);
		color: var(--accent-text);
	}
	.sections {
		display: grid;
		gap: 16px;
		min-width: 0;
	}
	section {
		display: grid;
		gap: 12px;
		scroll-margin-top: 24px;
	}
	h2 {
		margin: 0;
		font-size: var(--t-md);
		font-weight: 600;
	}
	.lead {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--dim-1);
	}
	.hint {
		font-size: 12px;
		line-height: 1.45;
		color: var(--dim-2);
	}
	/* one setting: what it is and does (left), its control (right; under it on a phone) */
	.set {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 12px 20px;
		padding: 8px 0;
	}
	.what {
		flex: 1 1 260px;
		min-width: 0;
		display: grid;
		gap: 2px;
	}
	.name {
		font-size: 14px;
		font-weight: 600;
	}
	.top-rule {
		border-top: 1px solid var(--sep);
		padding-top: 16px;
	}
	.wrap {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}
	kbd {
		padding: 0 4px;
		border-radius: 5px;
		background: var(--chip);
		font-family: var(--mono);
		font-size: 11px;
	}
	code {
		font-family: var(--mono);
		font-size: 13px;
		color: var(--fg);
		overflow-wrap: anywhere;
	}
	/* banks */
	.banks {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 4px;
	}
	.bank-head {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 52px;
		padding: 0 12px;
		border-radius: 16px;
		text-align: left;
		font-size: 15px;
	}
	.bank-head:hover {
		background: var(--fill-hover);
	}
	.state {
		flex: 1;
		text-align: right;
		font-size: 13px;
	}
	.bank-body {
		display: grid;
		gap: 16px;
		padding: 8px 12px 16px 44px;
	}
	.field {
		display: grid;
		gap: 8px;
	}
	.field p {
		margin: 0;
	}
	.label {
		font-size: 12px;
		font-weight: 600;
		letter-spacing: 0.04em;
		color: var(--dim-3);
	}
	.row-input,
	.link-row {
		display: flex;
		gap: 8px;
	}
	input {
		flex: 1;
		min-width: 0;
		height: 42px;
		padding: 0 16px;
		border-radius: 16px;
		background: var(--raised);
		border: 1px solid transparent;
		font-size: 14px;
	}
	input:focus {
		border-color: var(--accent);
	}
	input::placeholder {
		color: var(--dim-4);
	}
	.env {
		display: grid;
		gap: 4px;
		font-size: 13px;
		color: var(--dim-1);
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
	.btn {
		min-height: 40px;
		padding: 0 16px;
		border-radius: 16px;
		font-size: 14px;
		font-weight: 600;
		background: var(--chip);
		white-space: nowrap;
		justify-self: start;
	}
	.btn:hover:not(:disabled) {
		background: var(--chip-hover);
	}
	.btn:disabled {
		opacity: 0.45;
	}
	.btn.primary {
		color: var(--accent-text);
		background: var(--accent-container);
	}
	.btn.quiet {
		background: none;
		color: var(--dim-1);
		box-shadow: inset 0 0 0 1px var(--sep);
	}
	.btn.quiet:hover:not(:disabled) {
		background: var(--fill-hover);
	}
	.log {
		margin: 0;
		max-height: 220px;
		overflow: auto;
		padding: 12px;
		border-radius: 16px;
		background: var(--sunken);
		font-family: var(--mono);
		font-size: 12px;
		white-space: pre-wrap;
		color: var(--dim-1);
	}
	/* last fetch of each bank, under the reminder */
	.fresh {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 2px;
	}
	.fresh li {
		display: grid;
		grid-template-columns: 8px auto 1fr auto auto;
		align-items: center;
		gap: 8px;
		min-height: 30px;
		font-size: 13px;
	}
	.fresh .dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--dim-3);
	}
	.dot.fresh {
		background: var(--credit);
	}
	.dot.stale,
	.dot.mismatch {
		background: var(--pending);
	}
	.dot.failed {
		background: var(--debit);
	}
	.st {
		font-size: 12px;
		color: var(--dim-2);
		min-width: 92px;
		text-align: right;
	}
	.st.stale,
	.st.mismatch {
		color: var(--pending);
	}
	.st.failed {
		color: var(--debit);
	}
	/* calendar */
	.preview {
		list-style: none;
		margin: 0;
		padding: 4px;
		display: grid;
		gap: 4px;
		border-radius: 16px;
		background: var(--sunken);
	}
	.preview li {
		display: grid;
		grid-template-columns: 44px minmax(0, 1fr);
		grid-template-rows: auto auto;
		column-gap: 12px;
		align-items: center;
		padding: 8px 12px;
		border-radius: 8px;
		background: var(--raised);
	}
	.day {
		grid-row: 1 / span 2;
		display: grid;
		justify-items: center;
		font-size: 11px;
		color: var(--dim-2);
	}
	.day b {
		font-size: 18px;
		line-height: 1.1;
		color: var(--fg);
	}
	.ev {
		font-size: 13px;
		font-weight: 600;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.steps {
		margin: 0;
		padding-left: 24px;
		display: grid;
		gap: 12px;
		font-size: 14px;
	}
	.steps li {
		padding-left: 4px;
	}
	.steps li > b {
		display: block;
		margin-bottom: 8px;
	}
	.steps li::marker {
		color: var(--accent-text);
		font-weight: 600;
	}
	.feed {
		font-family: var(--mono);
		font-size: 12px;
		border: 1px solid var(--sep);
	}
	.inline {
		color: var(--accent-text);
		font-weight: 600;
	}
	/* privacy & about */
	.sub-h {
		margin: 0;
		font-size: 13px;
	}
	.out {
		margin: 0;
		padding-left: 20px;
		display: grid;
		gap: 8px;
		font-size: 13px;
		line-height: 1.5;
		color: var(--dim-1);
	}
	.out b {
		color: var(--fg);
	}
	.facts {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		gap: 8px 16px;
		align-items: baseline;
		font-size: 13px;
	}
	.facts .k {
		color: var(--dim-2);
	}
	.version {
		justify-self: start;
		padding: 0;
		font-size: 13px;
		color: var(--fg);
		user-select: none;
		-webkit-user-select: none;
	}
	@media (max-width: 639px) {
		.bank-body {
			padding-left: 12px;
		}
		.link-row {
			flex-wrap: wrap;
		}
		.fresh li {
			grid-template-columns: 8px auto 1fr auto;
		}
		.fresh .st {
			grid-column: 3 / -1;
			text-align: left;
			min-width: 0;
			margin-top: -8px;
		}
	}
</style>

<script lang="ts">
	import '#lib/tokens.css';
	import { onMount } from 'svelte';
	import { version } from '$app/env';
	import { clientLog } from '#lib/clientlog.ts';
	import { agoFine } from '#lib/insights.ts';
	import { afterNavigate } from '$app/navigation';
	import { reduced } from '#lib/motion.ts';
	import { store } from '#lib/store.svelte.ts';
	import { api, load, setUnauthorizedHandler } from '#lib/api.ts';
	import { applyPrefs, hideLabel, toggleAmounts } from '#lib/prefs.ts';
	import Toasts from '#lib/ui/Toasts.svelte';
	import Login from '#lib/sections/Login.svelte';
	import Rail from '#lib/shell/Rail.svelte';
	import Activity from '#lib/shell/Activity.svelte';
	import LoginDialog from '#lib/shell/LoginDialog.svelte';
	import CommandPalette from '#lib/shell/CommandPalette.svelte';
	import TabBar from '#lib/shell/TabBar.svelte';
	import KeyHelp from '#lib/shell/KeyHelp.svelte';
	import Lock from '#lib/shell/Lock.svelte';
	import * as L from '#lib/lock.ts';

	let { children } = $props();
	let auth = $state<'checking' | 'in' | 'out' | 'locked' | 'setup'>('checking');
	let serverPasscode = false;

	function start() {
		// the server has a passcode and this device is not locked with it yet: offer it once per visit
		if (serverPasscode && !L.hasLock() && !sessionStorage.getItem('pw.lock.skip')) {
			auth = 'setup';
			return;
		}
		auth = 'in';
		store.init();
	}
	function afterSetup() {
		auth = 'in';
		store.init();
		store.resaveCache();
	}

	// Locked again after 5 minutes away (hidden) or without a touch or key: the key leaves memory, and a
	// reload drops the data shown, so the passcode is needed again.
	const IDLE = 5 * 60 * 1000;
	let last = Date.now();
	function relock() {
		if (!L.hasLock() || auth !== 'in') return;
		L.lock();
		location.reload();
	}
	$effect(() => {
		const touch = () => (last = Date.now());
		const vis = () => {
			if (document.visibilityState === 'visible' && Date.now() - last > IDLE) relock();
			else if (document.visibilityState === 'hidden') last = Date.now();
		};
		const t = setInterval(() => Date.now() - last > IDLE && relock(), 30_000);
		for (const ev of ['pointerdown', 'keydown', 'wheel', 'touchstart']) window.addEventListener(ev, touch, { passive: true });
		document.addEventListener('visibilitychange', vis);
		return () => {
			clearInterval(t);
			for (const ev of ['pointerdown', 'keydown', 'wheel', 'touchstart']) window.removeEventListener(ev, touch);
			document.removeEventListener('visibilitychange', vis);
		};
	});

	// Pose to pose: the new page eases in once it is drawn. No view transition: that froze the old page
	// until the new one (a long list) was built, so a switch felt stuck. The animation runs on the
	// compositor, so it costs nothing while the page renders.
	let contentEl = $state<HTMLElement>();
	afterNavigate((nav) => {
		if (nav.type === 'enter' || !contentEl || reduced() || nav.from?.url.pathname === nav.to?.url.pathname) return;
		// opacity only: a transform here would move every fixed bar and sheet inside the page while it runs
		contentEl.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 180, easing: 'cubic-bezier(0.16, 1, 0.3, 1)' });
	});

	// Offline: read only. The flag drives the styles below and the api guard (lib/api).
	$effect(() => {
		if (store.offline) document.documentElement.dataset.offline = '1';
		else delete document.documentElement.dataset.offline;
	});
	const lastSync = $derived(store.cachedAt ? agoFine(store.cachedAt, store.now) : '');

	// The loading page (app.html) fades out once there is something to show: the login, or the first data.
	$effect(() => {
		if (auth === 'checking' || (auth === 'in' && store.loading && !store.snap)) return;
		const el = document.getElementById('splash');
		if (!el) return;
		// let the logo finish its one play (the p draws, the balloon lifts: about 1.1 s from page start),
		// even when the data is ready sooner; a reload shows no logo (app.html marks it quiet), so no wait
		const wait = reduced() || el.classList.contains('quiet') ? 0 : Math.max(0, 1150 - performance.now());
		setTimeout(() => {
			el.classList.add('gone');
			setTimeout(() => el.remove(), 400);
		}, wait);
	});

	// Global keys: h hides or shows the amounts (the last mode chosen at the eye: all, or bank balances).
	function keys(e: KeyboardEvent) {
		const el = e.target as HTMLElement | null;
		const typing = !!el && (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement || el.isContentEditable);
		if (typing || e.ctrlKey || e.metaKey || e.altKey) return;
		if (e.key === 'h') {
			e.preventDefault();
			const m = toggleAmounts();
			store.toast(m ? hideLabel(m) + '. Press h to show them.' : 'Amounts shown.', '', undefined, 'amounts');
		}
	}

	// A page saved by the service worker from an older build asks for script files the new build no
	// longer has (a route then fails to open, and the page looked offline). Drop the saved page and load
	// the new one, once per tab.
	function staleBuild() {
		try {
			if (sessionStorage.getItem('pw:staleReload')) return;
			sessionStorage.setItem('pw:staleReload', '1');
		} catch {
			/* no storage: reload anyway */
		}
		const done = () => location.reload();
		if ('caches' in window) caches.keys().then((ks) => Promise.all(ks.filter((k) => k.startsWith('pw-shell')).map((k) => caches.delete(k)))).then(done, done);
		else done();
	}
	// The build this page is from against the server's: different (a saved page from an older build) →
	// drop the service worker and its saved files, load the new page once.
	async function checkBuild() {
		try {
			const res = await fetch('/_app/version.json', { cache: 'no-store' });
			if (!res.ok) return;
			const v = (await res.json()).version;
			if (v && v !== version) {
				const regs = (await navigator.serviceWorker?.getRegistrations?.()) ?? [];
				await Promise.all(regs.map((r) => r.unregister()));
				staleBuild();
			}
		} catch {
			/* offline: keep the saved page */
		}
	}
	const STALE = /dynamically imported module|Importing a module script failed|Unable to preload CSS|error loading dynamically/i;
	onMount(async () => {
		applyPrefs();
		// The phone app never turns sideways (the manifest says portrait; this also holds an app installed
		// before that). Only an installed app may lock; elsewhere the call fails quietly.
		if (matchMedia('(display-mode: standalone)').matches) {
			(screen.orientation as unknown as { lock?: (o: string) => Promise<void> })?.lock?.('portrait')?.catch(() => {});
		}
		window.addEventListener('vite:preloadError', (e) => {
			e.preventDefault();
			staleBuild();
		});
		window.addEventListener('unhandledrejection', (e) => {
			if (STALE.test(String((e.reason as Error)?.message ?? e.reason))) staleBuild();
			else clientLog('promise', e.reason);
		});
		window.addEventListener('error', (e) => clientLog('error', e.error ?? e.message));
		checkBuild();
		// An app brought back from the background (the phone app is rarely closed) checks again, else it kept
		// an old build for days (2026-12-07). At most once a minute.
		let lastCheck = Date.now();
		document.addEventListener('visibilitychange', () => {
			if (document.visibilityState !== 'visible' || Date.now() - lastCheck < 60_000) return;
			lastCheck = Date.now();
			checkBuild();
		});
		setTimeout(() => {
			try {
				sessionStorage.removeItem('pw:staleReload');
			} catch {
				/* ignore */
			}
		}, 15_000);
		setUnauthorizedHandler(() => (auth = L.hasLock() && !L.unlocked() ? 'locked' : 'out'));
		if (L.hasLock() && !L.unlocked()) {
			auth = 'locked';
			return;                                   // boot() runs after the passcode
		}
		await boot();
	});
	async function unlocked() {
		auth = 'checking';
		last = Date.now();
		await boot();
	}
	async function boot() {
		// Data saved before (this device was logged in): draw it at once and ask the server in the
		// background. An unreachable PC no longer holds the page on the logo; a logged-out session still
		// shows the login (over the data, as a 401 later would).
		const saved = !!load('pw.cachedAt');
		if (saved) start();
		try {
			const s = await api.get<{ loggedIn: boolean; passcode?: boolean }>('/session');
			serverPasscode = !!s.passcode;
			if (s.loggedIn) {
				if (!saved) start();
				else if (serverPasscode && !L.hasLock() && !sessionStorage.getItem('pw.lock.skip')) auth = 'setup';
			} else auth = 'out';
		} catch {
			// Server not reachable: show the cached data read-only.
			if (!saved) start();
			store.offline = true;
		}
	}
</script>

<svelte:window onkeydown={keys} />

{#if auth === 'in'}
	<div class="app" class:wide={store.wide}>
		{#if store.wide}<Rail />{/if}
		<div class="content" bind:this={contentEl}>
			{#if store.offline}<div class="offline-bar" role="status"><b>Offline</b> · read only{#if lastSync} · last synced {lastSync}{/if} · syncs when the PC is reachable</div>{/if}
			<div class="activity"><Activity /></div>
			{@render children()}
		</div>
	</div>
	{#if !store.wide}<TabBar />{/if}
	<LoginDialog />
	<CommandPalette />
	{#if store.wide}<KeyHelp />{/if}
{:else if auth === 'out'}
	<Login onlogin={start} />
{:else if auth === 'locked'}
	<Lock mode="unlock" ondone={unlocked} />
{:else if auth === 'setup'}
	<Lock mode="setup" ondone={afterSetup} onskip={() => { sessionStorage.setItem('pw.lock.skip', '1'); auth = 'in'; store.init(); }} />
{/if}
<Toasts />

<style>
	.offline-bar { position: sticky; top: 0; z-index: 30; padding: 8px 16px; background: color-mix(in srgb, var(--pending) 18%, var(--bg)); color: var(--fg); font-size: 12px; text-align: center; }
	.offline-bar b { color: var(--pending); }
	:global(html[data-offline] [data-edit]) { opacity: .45; pointer-events: none; }
	.app.wide {
		display: flex;
		min-height: 100dvh;
	}
	.content {
		flex: 1;
		min-width: 0;
	}
	.activity {
		position: sticky;
		top: 0;
		z-index: 30;
		padding: 0 8px;
	}
	.activity:empty {
		display: none;
	}
	.app:not(.wide) .content {
		padding-bottom: calc(72px + env(safe-area-inset-bottom));
	}
	.app.wide .activity {
		padding: 12px 24px 0;
	}
	/* Only the floating status pill (or nothing): no room taken. The wide
	   selector is repeated so it beats `.app.wide .activity`; else the 12px
	   top padding went away when the sync pill ended and the page jumped. */
	.activity:not(:has(:global(.bar))),
	.app.wide .activity:not(:has(:global(.bar))) {
		padding: 0;
	}
</style>

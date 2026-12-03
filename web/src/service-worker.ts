// App shell cache: the page opens at once, also offline. Files are cached
// as they are first fetched; the shell is refreshed from the network on each
// load. /api is never cached here (the page keeps the last snapshot itself).
import { immutable } from '$app/manifest';
const sw = self as unknown as ServiceWorkerGlobalScope;
// The app shell and the files the page loads first are stored at install,
// so a cold start on the phone opens from the cache. Hashed build files
// change names on each build, so old ones are simply never asked for.
const CACHE = 'pw-shell-v7';
const IMG = 'pw-img-v1';
// small reads (about, banks, calendar, …): the last answer, for when the PC is out of reach
const API = 'pw-api-v1';
const API_KEEP = /^\/api\/(about|banks|calendar|passkeys|receipts\/(pending|reader)|cashew\/(reconcile|accounts))$/;

/** The page and every /_app/ file it names (scripts, styles, preloads). */
async function shellFiles(): Promise<string[]> {
	const out = ['/', '/icon.svg', '/icon-192.png', '/manifest.webmanifest', '/fonts/jbm-nf-Regular.woff2', '/fonts/jbm-nf-Bold.woff2', '/fonts/figtree.woff2'];
	try {
		const html = await (await fetch('/', { cache: 'no-store' })).text();
		for (const m of html.matchAll(/["'](\/_app\/[^"']+)["']/g)) out.push(m[1]);
	} catch {
		/* offline at install: cache as files are fetched */
	}
	// every page's scripts, also pages not opened yet: offline, a page first opened must still load
	for (const f of immutable) out.push('/' + f.path.replace(/^\//, ''));
	return [...new Set(out)];
}

sw.addEventListener('install', (event) => {
	event.waitUntil(
		caches
			.open(CACHE)
			.then(async (c) => {
				for (const f of await shellFiles()) await c.add(f).catch(() => undefined);
			})
			.then(() => sw.skipWaiting())
	);
});

sw.addEventListener('activate', (event) => {
	event.waitUntil(
		caches
			.keys()
			.then((keys) => Promise.all(keys.filter((k) => k !== CACHE && k !== IMG && k !== API).map((k) => caches.delete(k))))
			.then(() => sw.clients.claim())
	);
});

sw.addEventListener('fetch', (event) => {
	const req = event.request;
	if (req.method !== 'GET') return;
	const url = new URL(req.url);
	if (url.origin !== location.origin) return;
	// bill photos, product photos and small reads: the network first, the copy saved last time when the PC is out of reach
	const store = /^\/api\/receipts\/[^/]+\/(image|items\/\d+\/photo)$/.test(url.pathname) ? IMG : API_KEEP.test(url.pathname) ? API : null;
	if (store) {
		// The PC out of reach often hangs (no answer) rather than fails: after 2 s the saved copy shows,
		// and a late answer still updates the saved copy for next time.
		event.respondWith(
			(async () => {
				const c = await caches.open(store);
				const hit = await c.match(req, { ignoreVary: true });
				const net = fetch(req).then((res) => {
					if (res.ok) {
						const copy = res.clone();
						c.put(req, copy);
					}
					return res;
				});
				event.waitUntil(net.then(() => undefined, () => undefined));
				if (!hit) return net.catch(() => Response.error());
				const late = new Promise<Response>((ok) => setTimeout(() => ok(hit), 2000));
				return Promise.race([net.then((r) => (r.ok || r.status === 304 ? r : hit), () => hit), late]);
			})()
		);
		return;
	}
	if (url.pathname.startsWith('/api/')) return;
	const put = (res: Response) => {
		if (res.ok) {
			const copy = res.clone();
			caches.open(CACHE).then((c) => c.put(req.mode === 'navigate' ? '/' : req, copy));
		}
		return res;
	};
	if (req.mode === 'navigate') {
		// The saved page at once (the PC may be out of reach: a network-first load waited for the browser
		// to give up); the new page is fetched behind it for the next open. Nothing saved yet: the network.
		event.respondWith(
			caches.match('/').then((hit) => {
				const net = fetch(req).then(put);
				if (hit) {
					// The new page when the PC answers within 1.5 s (a saved page from an older build names
					// script files the new build no longer has); else the saved page at once.
					event.waitUntil(net.catch(() => undefined));
					const late = new Promise<Response>((ok) => setTimeout(() => ok(hit), 1500));
					return Promise.race([net.then((r) => (r.ok ? r : hit)).catch(() => hit), late]);
				}
				return net.catch(() => Response.error());
			})
		);
		return;
	}
	// Hashed build files never change; others are refreshed in the background.
	event.respondWith(
		caches.match(req).then((hit) => {
			const net = fetch(req).then(put);
			return hit ?? net;
		})
	);
});

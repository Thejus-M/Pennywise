// App shell cache: the page opens at once, also offline. Files are cached
// as they are first fetched; the shell is refreshed from the network on each
// load. /api is never cached here (the page keeps the last snapshot itself).
const sw = self as unknown as ServiceWorkerGlobalScope;
const CACHE = 'pw-shell-v1';

sw.addEventListener('install', (event) => {
	event.waitUntil(
		caches
			.open(CACHE)
			.then((c) => c.addAll(['/', '/icon.svg', '/fonts/jbm-nf-Regular.woff2', '/fonts/jbm-nf-Bold.woff2']))
			.then(() => sw.skipWaiting())
	);
});

sw.addEventListener('activate', (event) => {
	event.waitUntil(
		caches
			.keys()
			.then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
			.then(() => sw.clients.claim())
	);
});

sw.addEventListener('fetch', (event) => {
	const req = event.request;
	if (req.method !== 'GET') return;
	const url = new URL(req.url);
	if (url.origin !== location.origin || url.pathname.startsWith('/api/')) return;
	const put = (res: Response) => {
		if (res.ok) {
			const copy = res.clone();
			caches.open(CACHE).then((c) => c.put(req.mode === 'navigate' ? '/' : req, copy));
		}
		return res;
	};
	if (req.mode === 'navigate') {
		event.respondWith(fetch(req).then(put).catch(async () => (await caches.match('/')) ?? Response.error()));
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

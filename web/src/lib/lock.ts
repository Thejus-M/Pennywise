// The passcode lock of this device: the data saved for offline use (IndexedDB, lib/cache) is encrypted with
// a key made from the 6-digit passcode (PBKDF2-SHA256, AES-GCM). The key lives only in memory: after a
// reload or a lock, the passcode must be typed again before the saved data can be read.

const SALT = 'pw.lock.salt';
const CHECK = 'pw.lock.check';
const FAILS = 'pw.lock.fails';
const ROUNDS = 300_000;
export const MAX_FAILS = 10;

let key: CryptoKey | null = null;

function b64(u: Uint8Array): string {
	let s = '';
	for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode(...u.subarray(i, i + 0x8000));   // in chunks: a big snapshot overflowed the stack
	return btoa(s);
}
const unb64 = (s: string): Uint8Array<ArrayBuffer> => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
function ls(k: string): string | null {
	try { return localStorage.getItem(k); } catch { return null; }
}
function lsSet(k: string, v: string | null) {
	try { if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, v); } catch { /* blocked */ }
}

const WRAP_A = 'pw.lock.a';      // the data key, sealed with the passcode
const WRAP_B = 'pw.lock.b';      // the data key, sealed with this device's key on the PC (passkey unlock)
const DEVICE = 'pw.device';

/** This device's id (asks the PC for its key, which opens the saved data after a passkey login). */
export function deviceId(): string {
	let d = ls(DEVICE);
	if (!d) {
		d = crypto.randomUUID();
		lsSet(DEVICE, d);
	}
	return d;
}

/** This device has a passcode lock. */
export function hasLock(): boolean {
	return !!ls(SALT) && !!ls(CHECK) && !!ls(WRAP_A);
}
/** A passkey can open this device's saved data too. */
export function hasPasskeyWrap(): boolean {
	return !!ls(WRAP_B);
}
export function unlocked(): boolean {
	return !!key;
}
export function fails(): number {
	return Number(ls(FAILS)) || 0;
}

async function derive(passcode: string, salt: Uint8Array<ArrayBuffer>): Promise<CryptoKey> {
	const base = await crypto.subtle.importKey('raw', new TextEncoder().encode(passcode), 'PBKDF2', false, ['deriveKey']);
	return crypto.subtle.deriveKey({ name: 'PBKDF2', hash: 'SHA-256', salt, iterations: ROUNDS }, base, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
}
const hexKey = (hex: string) => crypto.subtle.importKey('raw', Uint8Array.from(hex.match(/../g)!.map((h) => parseInt(h, 16))), 'AES-GCM', false, ['encrypt', 'decrypt']);
const rawKey = (b: string) => crypto.subtle.importKey('raw', unb64(b), 'AES-GCM', false, ['encrypt', 'decrypt']);

export async function seal(text: string, k: CryptoKey | null = key): Promise<string> {
	if (!k) throw new Error('locked');
	const iv = crypto.getRandomValues(new Uint8Array(12));
	const ct = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, k, new TextEncoder().encode(text)));
	return 'enc1:' + b64(iv) + ':' + b64(ct);
}
export async function unseal(v: string, k: CryptoKey | null = key): Promise<string | null> {
	if (!k || !v.startsWith('enc1:')) return null;
	const [, iv, ct] = v.split(':');
	try {
		const pt = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: unb64(iv) }, k, unb64(ct));
		return new TextDecoder().decode(pt);
	} catch {
		return null;
	}
}

/** Turn the lock on for this device (or change its passcode): a new random data key, sealed with the
 *  passcode, and with the PC's key for this device when given (so a passkey can open it). The caller saves
 *  the data again. */
export async function setup(passcode: string, deviceKeyHex = ''): Promise<void> {
	const salt = crypto.getRandomValues(new Uint8Array(16));
	const raw = b64(crypto.getRandomValues(new Uint8Array(32)));
	const dk = await rawKey(raw);
	lsSet(SALT, b64(salt));
	lsSet(WRAP_A, await seal(raw, await derive(passcode, salt)));
	lsSet(WRAP_B, deviceKeyHex ? await seal(raw, await hexKey(deviceKeyHex)) : null);
	lsSet(CHECK, await seal('pennywise', dk));
	lsSet(FAILS, null);
	key = dk;
}

async function openWith(wrap: string | null, k: CryptoKey): Promise<boolean> {
	const raw = wrap ? await unseal(wrap, k) : null;
	if (!raw) return false;
	const dk = await rawKey(raw);
	if ((await unseal(ls(CHECK) ?? '', dk)) !== 'pennywise') return false;
	key = dk;
	lsSet(FAILS, null);
	return true;
}

/** 'ok', 'wrong', or 'wiped' (too many wrong tries: the saved data is gone). */
export async function unlock(passcode: string, wipe: () => Promise<void>): Promise<'ok' | 'wrong' | 'wiped'> {
	const salt = ls(SALT);
	if (!hasLock() || !salt) return 'ok';
	if (await openWith(ls(WRAP_A), await derive(passcode, unb64(salt)))) return 'ok';
	const n = fails() + 1;
	lsSet(FAILS, String(n));
	if (n >= MAX_FAILS) {
		await wipe();
		forget();
		return 'wiped';
	}
	return 'wrong';
}

/** After a passkey login: the PC's key for this device opens the saved data. */
export async function unlockWithDeviceKey(hex: string): Promise<boolean> {
	return openWith(ls(WRAP_B), await hexKey(hex));
}

/** Lock now: the key leaves memory. */
export function lock() {
	key = null;
}
/** Turn the lock off on this device (its saved data must be wiped by the caller). */
export function forget() {
	key = null;
	for (const k of [SALT, CHECK, FAILS, WRAP_A, WRAP_B]) lsSet(k, null);
}

import { describe, expect, it } from 'vitest';
import { seal, setup, unseal } from './lock';

describe('device lock', () => {
	it('seals with the passcode key and opens only with it', async () => {
		await setup('123456');
		const v = await seal('{"transactions":[1]}');
		expect(v.startsWith('enc1:')).toBe(true);
		expect(v).not.toContain('transactions');
		expect(await unseal(v)).toBe('{"transactions":[1]}');
		const other = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
		expect(await unseal(v, other)).toBeNull();
		const big = 'x'.repeat(3_000_000);                // a real snapshot is megabytes
		expect(await unseal(await seal(big))).toBe(big);
	});
});

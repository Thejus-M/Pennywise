import { describe, expect, it } from 'vitest';
import { photoUrls } from './photo.ts';

describe('photoUrls', () => {
	it('gives each bill thumb, full photo, page and product photo once', () => {
		const urls = photoUrls([
			{ id: 'rcpt-a', items: [{ line: 1, photo: true }, { line: 2 }, { line: 3, photo: true }] },
			{ id: 'rcpt-b', pages: [{ id: 'rcpt-c' }] },
			{ id: 'rcpt-a', items: [] },
			{},
		]);
		expect(urls).toEqual([
			'/api/receipts/rcpt-a/image?thumb=1',
			'/api/receipts/rcpt-a/image',
			'/api/receipts/rcpt-a/items/1/photo',
			'/api/receipts/rcpt-a/items/3/photo',
			'/api/receipts/rcpt-b/image?thumb=1',
			'/api/receipts/rcpt-b/image',
			'/api/receipts/rcpt-c/image?thumb=1',
			'/api/receipts/rcpt-c/image',
		]);
	});
});

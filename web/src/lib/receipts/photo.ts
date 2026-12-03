/* eslint-disable @typescript-eslint/no-explicit-any */
/** The first bill line with a product photo (txdb item-photos), or null. */
export function productLine(receipt: any): any | null {
	return (receipt?.items ?? []).find((i: any) => i.photo) ?? null;
}

/** A bill's thumbnail: its first product photo, else the bill's own photo. */
export function billThumb(receipt: any): string {
	const it = productLine(receipt);
	return it ? `/api/receipts/${encodeURIComponent(receipt.id)}/items/${it.line}/photo` : `/api/receipts/${receipt.id}/image?thumb=1`;
}

/** Every photo URL a bill shows (thumbnail, full photo, its pages, each product photo), to save for offline use. */
export function photoUrls(receipts: any[]): string[] {
	const out = new Set<string>();
	for (const r of receipts ?? []) {
		if (!r?.id) continue;
		for (const id of [r.id, ...(r.pages ?? []).map((p: any) => p?.id).filter(Boolean)]) {
			out.add(`/api/receipts/${id}/image?thumb=1`);
			out.add(`/api/receipts/${id}/image`);
		}
		for (const i of r.items ?? []) if (i.photo) out.add(`/api/receipts/${encodeURIComponent(r.id)}/items/${i.line}/photo`);
	}
	return [...out];
}

const FEE = /\b(fees?|charges?|handling|delivery|shipping|packaging|packing|tip|convenience|surge|cess|gst|tax)\b/i;

/** The bill's products: its lines that are not a fee or a charge read as an item. */
export function productItems(receipt: any): any[] {
	return (receipt?.items ?? []).filter((i: any) => !FEE.test(String(i.description ?? '')));
}

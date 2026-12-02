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

const FEE = /\b(fees?|charges?|handling|delivery|shipping|packaging|packing|tip|convenience|surge|cess|gst|tax)\b/i;

/** The bill's products: its lines that are not a fee or a charge read as an item. */
export function productItems(receipt: any): any[] {
	return (receipt?.items ?? []).filter((i: any) => !FEE.test(String(i.description ?? '')));
}

export type PagerItem =
	| { key: string; page: number; isCurrent: boolean; variant: "primary" | "ghost" }
	| { key: string; page: null }

const SHOW_ALL_UP_TO = 4

function wantedPages(current: number, total: number): number[] {
	if (total <= SHOW_ALL_UP_TO) return Array.from({ length: total }, (_, index) => index + 1)
	const wanted = new Set([1, 2, current, total - 1, total])
	return [...wanted].filter((page) => page >= 1 && page <= total).sort((a, b) => a - b)
}

export function buildPageNumbers(current: number, total: number): PagerItem[] {
	const items: PagerItem[] = []
	let previous = 0
	for (const page of wantedPages(current, total)) {
		if (page - previous > 1) items.push({ key: `gap-${page}`, page: null })
		const isCurrent = page === current
		const variant = isCurrent ? "primary" : "ghost"
		items.push({ key: `page-${page}`, page, isCurrent, variant })
		previous = page
	}
	return items
}

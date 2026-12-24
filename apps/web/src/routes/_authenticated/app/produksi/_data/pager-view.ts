import type { PagerProps } from "../_components/pager.tsx"
import { formatCount } from "./format.ts"
import { buildPageNumbers } from "./page-numbers.ts"

export type PageMeta = {
	page: number
	pageSize: number
	totalPages: number
	totalItems: number
	isTotalExact: boolean
	hasNext: boolean
}

export function toPagerProps(
	meta: PageMeta,
	shown: number,
	noun: string,
	goTo: (page: number) => void,
): PagerProps {
	const first = (meta.page - 1) * meta.pageSize + 1
	const total = meta.isTotalExact
		? formatCount(meta.totalItems)
		: `lebih dari ${formatCount(meta.totalItems - 1)}`
	return {
		summary: `Menampilkan ${formatCount(first)} sampai ${formatCount(first + shown - 1)} dari ${total} ${noun}`,
		items: buildPageNumbers(meta.page, meta.totalPages),
		hasPrevious: meta.page > 1,
		hasNext: meta.hasNext,
		onPrevious: () => goTo(meta.page - 1),
		onNext: () => goTo(meta.page + 1),
		onPage: goTo,
	}
}

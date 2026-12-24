import type { MapPadding } from "@web/components/features/map"

const WIDE_ABOVE = 860

export function selectPadding(width: number): MapPadding {
	return width > WIDE_ABOVE
		? { top: 60, bottom: 60, left: 340, right: 430 }
		: { top: 60, bottom: 380, left: 40, right: 40 }
}

export function homePadding(width: number): MapPadding {
	return width > WIDE_ABOVE
		? { top: 30, bottom: 30, left: 330, right: 420 }
		: { top: 80, bottom: 380, left: 10, right: 10 }
}

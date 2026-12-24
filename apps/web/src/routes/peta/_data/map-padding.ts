import type { MapPadding } from "@web/components/features/map"

const WIDE_ABOVE = 900
const CARD_ROOM = 440
const CARD_SHARE = 0.4

export function isWide(width: number): boolean {
	return width > WIDE_ABOVE
}

function cardRoom(width: number): number {
	return Math.min(CARD_ROOM, Math.round(width * CARD_SHARE))
}

export function selectPadding(width: number, height: number): MapPadding {
	if (isWide(width)) return { top: 80, bottom: 80, left: 60, right: cardRoom(width) }
	return { top: 170, bottom: Math.round(height * 0.45), left: 30, right: 30 }
}

export function homePadding(width: number, height: number): MapPadding {
	if (isWide(width)) return { top: 20, bottom: 20, left: 20, right: cardRoom(width) }
	return { top: 150, bottom: Math.round(height * 0.44), left: 6, right: 6 }
}

const COMPARE_ROOM = 680
const COMPARE_SHARE = 0.5
const COMPARE_TOP_NARROW = 210

export function comparePadding(width: number, height: number): MapPadding {
	if (isWide(width)) {
		return {
			top: 80,
			bottom: 80,
			left: 60,
			right: Math.min(COMPARE_ROOM, Math.round(width * COMPARE_SHARE)),
		}
	}
	return { top: COMPARE_TOP_NARROW, bottom: Math.round(height * 0.45), left: 30, right: 30 }
}

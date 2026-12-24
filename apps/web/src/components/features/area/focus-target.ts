const MAX_FRAMES = 30

export const FOCUS_TARGET = {
	card: "card",
	compareBar: "compare-bar",
} as const

export function removeFocusTarget(areaId: number): string {
	return `remove-${areaId}`
}

export function neighborOf(ids: readonly number[], removedId: number): number | null {
	const index = ids.indexOf(removedId)
	if (index === -1) return null
	return ids[index + 1] ?? ids[index - 1] ?? null
}

function findTarget(name: string): HTMLElement | null {
	return document.querySelector<HTMLElement>(`[data-focus-target='${name}']`)
}

export function focusNow(name: string): boolean {
	const node = findTarget(name)
	node?.focus({ preventScroll: true })
	return node !== null
}

export function focusSoon(name: string, frames = MAX_FRAMES): void {
	requestAnimationFrame(() => {
		if (!focusNow(name) && frames > 1) focusSoon(name, frames - 1)
	})
}

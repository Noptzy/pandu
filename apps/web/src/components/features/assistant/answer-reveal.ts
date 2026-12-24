import { countWords } from "./answer-text.ts"
import { assistantActions, assistantStore } from "./assistant-store.ts"

export const WORD_MS = 28
export const CELEBRATE_MS = 1600

const STILL = "(prefers-reduced-motion: reduce)"

let ticking: ReturnType<typeof setInterval> | null = null
let resting: ReturnType<typeof setTimeout> | null = null

function prefersStill(): boolean {
	return window.matchMedia?.(STILL).matches ?? true
}

function show(turnId: number, shownWords: number | null): void {
	assistantActions.update(turnId, (turn) => ({ ...turn, shownWords }))
}

export function celebrate(): void {
	if (resting) clearTimeout(resting)
	assistantActions.celebrate(true)
	resting = setTimeout(() => assistantActions.celebrate(false), CELEBRATE_MS)
}

export function finishReveal(): void {
	if (ticking) clearInterval(ticking)
	ticking = null
	const writing = assistantStore.get().turns.filter((turn) => turn.shownWords !== null)
	if (writing.length === 0) return
	for (const turn of writing) show(turn.id, null)
	celebrate()
}

export function startReveal(turnId: number, text: string): void {
	finishReveal()
	if (prefersStill()) {
		celebrate()
		return
	}
	const total = countWords(text)
	const startedAt = performance.now()
	show(turnId, 0)
	ticking = setInterval(() => {
		const shown = Math.floor((performance.now() - startedAt) / WORD_MS)
		if (shown >= total) finishReveal()
		else show(turnId, shown)
	}, WORD_MS)
}

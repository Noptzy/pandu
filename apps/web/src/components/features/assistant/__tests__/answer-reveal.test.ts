import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { CELEBRATE_MS, finishReveal, startReveal, WORD_MS } from "../answer-reveal.ts"
import { assistantActions, assistantStore } from "../assistant-store.ts"

const shown = () => assistantStore.get().turns[0]?.shownWords
const TEXT = "satu dua tiga empat lima"

function stubStill(matches: boolean) {
	vi.stubGlobal("matchMedia", () => ({ matches }))
}

beforeEach(() => {
	vi.useFakeTimers()
	assistantActions.clear()
})

afterEach(() => {
	finishReveal()
	vi.runAllTimers()
	vi.useRealTimers()
	vi.unstubAllGlobals()
})

describe("startReveal", () => {
	it("menulis kata demi kata lalu merayakan sebentar", () => {
		stubStill(false)
		const id = assistantActions.begin("halo")
		startReveal(id, TEXT)
		expect(shown()).toBe(0)
		vi.advanceTimersByTime(WORD_MS * 3)
		expect(shown()).toBeGreaterThan(0)
		vi.advanceTimersByTime(WORD_MS * 10)
		expect(shown()).toBeNull()
		expect(assistantStore.get().celebrating).toBe(true)
		vi.advanceTimersByTime(CELEBRATE_MS)
		expect(assistantStore.get().celebrating).toBe(false)
	})

	it("langsung menampilkan semuanya saat gerak dikurangi", () => {
		stubStill(true)
		startReveal(assistantActions.begin("halo"), TEXT)
		expect(shown()).toBeNull()
	})

	it("menampilkan sisa jawaban saat dihentikan", () => {
		stubStill(false)
		startReveal(assistantActions.begin("halo"), TEXT)
		finishReveal()
		expect(shown()).toBeNull()
	})
})

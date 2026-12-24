import { afterEach, describe, expect, it, vi } from "vitest"
import { focusFieldSoon } from "../focus-field-soon.ts"

afterEach(() => {
	vi.useRealTimers()
	document.body.replaceChildren()
})

describe("focusFieldSoon", () => {
	it("memfokuskan kolom setelah giliran render berikutnya", () => {
		vi.useFakeTimers()
		const input = document.createElement("input")
		input.name = "email"
		document.body.append(input)
		focusFieldSoon("email")
		expect(input).not.toHaveFocus()
		vi.runAllTimers()
		expect(input).toHaveFocus()
	})

	it("diam saja bila kolom belum ada", () => {
		vi.useFakeTimers()
		focusFieldSoon("tidak-ada")
		expect(() => vi.runAllTimers()).not.toThrow()
	})
})

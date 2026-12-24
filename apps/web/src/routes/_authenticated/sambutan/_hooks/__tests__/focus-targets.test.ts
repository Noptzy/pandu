import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { focusAnswer, focusHeading } from "../focus-targets.ts"

beforeEach(() => {
	vi.useFakeTimers()
	document.body.innerHTML = `
		<h1 id="h-jenis" tabindex="-1">Jenis</h1>
		<input type="radio" name="stage" value="baru" />
		<button data-trigger-for="areaId">Kecamatan</button>
		<input type="radio" name="fnbType" value="kopi" />
	`
})

afterEach(() => {
	vi.useRealTimers()
	document.body.innerHTML = ""
})

describe("focusAnswer", () => {
	it("focuses the first radio of a group by name", () => {
		focusAnswer("stage")
		expect(document.activeElement).toHaveAttribute("name", "stage")
		focusAnswer("fnbType")
		expect(document.activeElement).toHaveAttribute("name", "fnbType")
	})

	it("focuses the district trigger", () => {
		focusAnswer("areaId")
		expect(document.activeElement).toHaveTextContent("Kecamatan")
	})

	it("does nothing when the element is not on the page", () => {
		focusAnswer("customers")
		expect(document.activeElement).toBe(document.body)
	})
})

describe("focusHeading", () => {
	it("focuses the heading of the step after a short delay", () => {
		focusHeading(1)
		expect(document.activeElement).toBe(document.body)
		vi.advanceTimersByTime(100)
		expect(document.activeElement?.id).toBe("h-jenis")
	})

	it("does nothing when the heading is missing", () => {
		focusHeading(3)
		vi.advanceTimersByTime(100)
		expect(document.activeElement).toBe(document.body)
	})
})

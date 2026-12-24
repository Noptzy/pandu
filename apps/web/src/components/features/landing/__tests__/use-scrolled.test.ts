import { act, renderHook } from "@testing-library/react"
import { afterEach, describe, expect, it } from "vitest"
import { NAV_SCROLL_THRESHOLD_PX, useScrolled } from "../use-scrolled.ts"

function scrollTo(y: number) {
	act(() => {
		Object.defineProperty(window, "scrollY", { value: y, configurable: true })
		window.dispatchEvent(new Event("scroll"))
	})
}

afterEach(() => scrollTo(0))

describe("useScrolled", () => {
	it("menyala setelah melewati batas dan mati lagi di atas", () => {
		const { result } = renderHook(useScrolled)
		expect(result.current).toBe(false)
		scrollTo(NAV_SCROLL_THRESHOLD_PX)
		expect(result.current).toBe(false)
		scrollTo(NAV_SCROLL_THRESHOLD_PX + 1)
		expect(result.current).toBe(true)
		scrollTo(0)
		expect(result.current).toBe(false)
	})
})

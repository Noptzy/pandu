import { act, renderHook } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useOrbColors } from "../use-orb-colors.ts"

const root = document.documentElement
const FALLBACK = { body: "#5c3256", edge: "#ece0f0", feature: "#2a1027" }

function setVariables(values: Record<string, string>) {
	for (const [name, value] of Object.entries(values)) root.style.setProperty(name, value)
}

beforeEach(() => {
	root.classList.remove("dark")
	root.removeAttribute("style")
})

afterEach(() => {
	root.classList.remove("dark")
	root.removeAttribute("style")
	vi.restoreAllMocks()
})

describe("useOrbColors", () => {
	it("falls back to the logo colors when the page defines nothing", () => {
		expect(renderHook(() => useOrbColors()).result.current).toEqual(FALLBACK)
	})

	it("reads the logo variables at runtime", () => {
		setVariables({ "--plum": "#112233", "--lilac-pale": "#445566", "--orb-feature": "#778899" })
		expect(renderHook(() => useOrbColors()).result.current).toEqual({
			body: "#112233",
			edge: "#445566",
			feature: "#778899",
		})
	})

	it("ignores variables that are not colors", () => {
		setVariables({ "--plum": "var(--missing)", "--lilac-pale": "banana" })
		expect(renderHook(() => useOrbColors()).result.current).toEqual(FALLBACK)
	})

	it("lets props override single colors and ignores invalid overrides", () => {
		const { result } = renderHook(() => useOrbColors({ body: "#000000", edge: "oops" }))
		expect(result.current).toEqual({ ...FALLBACK, body: "#000000" })
	})

	it("picks up new colors when the dark class is toggled", async () => {
		setVariables({ "--plum": "#111111" })
		const { result } = renderHook(() => useOrbColors())
		expect(result.current.body).toBe("#111111")
		await act(async () => {
			root.style.setProperty("--plum", "#c4a0c8")
			root.classList.add("dark")
		})
		expect(result.current.body).toBe("#c4a0c8")
		await act(async () => {
			root.style.setProperty("--plum", "#111111")
			root.classList.remove("dark")
		})
		expect(result.current.body).toBe("#111111")
	})

	it("keeps the same object when nothing changed", async () => {
		const { result, rerender } = renderHook(() => useOrbColors())
		const before = result.current
		rerender()
		await act(async () => {
			root.classList.add("dark")
		})
		expect(result.current).toBe(before)
	})

	it("stops watching the page on unmount", () => {
		const disconnect = vi.spyOn(MutationObserver.prototype, "disconnect")
		renderHook(() => useOrbColors()).unmount()
		expect(disconnect).toHaveBeenCalled()
	})
})

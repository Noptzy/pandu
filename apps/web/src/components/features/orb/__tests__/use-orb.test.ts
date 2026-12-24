import { renderHook } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useOrb } from "../use-orb.ts"
import { stubReducedMotion } from "./fake-observers.ts"

const root = document.documentElement

beforeEach(() => {
	stubReducedMotion(true)
	root.removeAttribute("style")
})

afterEach(() => {
	vi.unstubAllGlobals()
	root.removeAttribute("style")
})

describe("useOrb", () => {
	it("defaults to a decorative idle orb of 64 pixels", () => {
		const { result } = renderHook(() => useOrb({}))
		expect(result.current.rootProps).toEqual({ "aria-hidden": true })
		expect(result.current.hostStyle).toEqual({ width: "64px", height: "64px" })
		expect(result.current.eyes[0]?.height).toBe(26)
		expect(result.current.hasCanvas).toBe(true)
	})

	it("labels the orb for assistive technology", () => {
		const { result } = renderHook(() => useOrb({ label: "Asisten PANDU" }))
		expect(result.current.rootProps).toEqual({ role: "img", "aria-label": "Asisten PANDU" })
	})

	it("sizes the host from a number or a css length", () => {
		expect(renderHook(() => useOrb({ size: 30 })).result.current.hostStyle.width).toBe("30px")
		expect(renderHook(() => useOrb({ size: "4rem" })).result.current.hostStyle.height).toBe("4rem")
	})

	it("changes the eyes with the state", () => {
		const { result, rerender } = renderHook((props) => useOrb(props), {
			initialProps: { state: "idle" as const } as Parameters<typeof useOrb>[0],
		})
		const idleHeight = result.current.eyes[0]?.height
		rerender({ state: "done" })
		expect(result.current.eyes[0]?.height).not.toBe(idleHeight)
	})

	it("paints the fallback gradient and eyes from the logo colors", () => {
		root.style.setProperty("--plum", "#112233")
		root.style.setProperty("--lilac-pale", "#445566")
		root.style.setProperty("--orb-feature", "#778899")
		const { result } = renderHook(() => useOrb({}))
		expect(result.current.fallbackStyle.background).toBe(
			"radial-gradient(circle at 34% 30%, #445566, #112233 72%)",
		)
		expect(result.current.eyeFill).toBe("#778899")
	})

	it("lets the caller replace colors", () => {
		const { result } = renderHook(() => useOrb({ colors: { feature: "#000000" } }))
		expect(result.current.eyeFill).toBe("#000000")
	})

	it("returns two eyes keyed left and right", () => {
		const { result } = renderHook(() => useOrb({ state: "error" }))
		expect(result.current.eyes.map((eye) => eye.key)).toEqual(["left", "right"])
	})
})

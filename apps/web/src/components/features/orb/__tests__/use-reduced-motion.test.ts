import { act, renderHook } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { useReducedMotion } from "../use-reduced-motion.ts"
import { stubReducedMotion } from "./fake-observers.ts"

afterEach(() => vi.unstubAllGlobals())

describe("useReducedMotion", () => {
	it("is false when the visitor has no preference", () => {
		stubReducedMotion(false)
		expect(renderHook(() => useReducedMotion()).result.current).toBe(false)
	})

	it("is true when the visitor asks for reduced motion", () => {
		stubReducedMotion(true)
		expect(renderHook(() => useReducedMotion()).result.current).toBe(true)
	})

	it("follows a change of the setting", () => {
		const motion = stubReducedMotion(false)
		const { result } = renderHook(() => useReducedMotion())
		act(() => motion.set(true))
		expect(result.current).toBe(true)
		act(() => motion.set(false))
		expect(result.current).toBe(false)
	})

	it("stops listening on unmount", () => {
		const motion = stubReducedMotion(false)
		const { unmount } = renderHook(() => useReducedMotion())
		expect(motion.listeners()).toBe(1)
		unmount()
		expect(motion.listeners()).toBe(0)
	})

	it("is false in an environment without matchMedia", () => {
		vi.stubGlobal("matchMedia", undefined)
		expect(renderHook(() => useReducedMotion()).result.current).toBe(false)
	})
})

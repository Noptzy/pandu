import { act, renderHook } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { createCooldown } from "../create-cooldown.ts"
import { useCooldown } from "../use-cooldown.ts"

beforeEach(() => {
	vi.useFakeTimers()
})

afterEach(() => {
	vi.useRealTimers()
})

describe("useCooldown", () => {
	it("is inactive until a wait starts, then follows it down to zero", () => {
		const cooldown = createCooldown()
		const { result } = renderHook(() => useCooldown(cooldown))
		expect(result.current).toEqual({ remaining: 0, active: false })
		act(() => cooldown.start(2))
		expect(result.current).toEqual({ remaining: 2, active: true })
		act(() => {
			vi.advanceTimersByTime(2000)
		})
		expect(result.current).toEqual({ remaining: 0, active: false })
	})

	it("goes inactive at once when the wait is cleared", () => {
		const cooldown = createCooldown()
		const { result } = renderHook(() => useCooldown(cooldown))
		act(() => cooldown.start(30))
		act(() => cooldown.clear())
		expect(result.current.active).toBe(false)
	})
})

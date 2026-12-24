import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { createCooldown } from "../create-cooldown.ts"

beforeEach(() => {
	vi.useFakeTimers()
})

afterEach(() => {
	vi.useRealTimers()
})

describe("createCooldown", () => {
	it("starts idle", () => {
		expect(createCooldown().store.get().remaining).toBe(0)
	})

	it("counts down whole seconds and stops by itself", () => {
		const cooldown = createCooldown()
		cooldown.start(3)
		expect(cooldown.store.get().remaining).toBe(3)
		vi.advanceTimersByTime(1000)
		expect(cooldown.store.get().remaining).toBe(2)
		vi.advanceTimersByTime(1000)
		expect(cooldown.store.get().remaining).toBe(1)
		vi.advanceTimersByTime(1000)
		expect(cooldown.store.get().remaining).toBe(0)
		expect(vi.getTimerCount()).toBe(0)
	})

	it("rounds a fraction up so the button never unlocks early", () => {
		const cooldown = createCooldown()
		cooldown.start(1.2)
		expect(cooldown.store.get().remaining).toBe(2)
	})

	it("restarts from the new value when asked again while counting", () => {
		const cooldown = createCooldown()
		cooldown.start(10)
		vi.advanceTimersByTime(4000)
		cooldown.start(30)
		expect(cooldown.store.get().remaining).toBe(30)
		expect(vi.getTimerCount()).toBe(1)
	})

	it("can be cleared at once and leaves no timer behind", () => {
		const cooldown = createCooldown()
		cooldown.start(20)
		cooldown.clear()
		expect(cooldown.store.get().remaining).toBe(0)
		expect(vi.getTimerCount()).toBe(0)
	})

	it.each([0, -5, Number.NaN, Number.NEGATIVE_INFINITY])("ignores the useless wait %s", (value) => {
		const cooldown = createCooldown()
		cooldown.start(value)
		expect(cooldown.store.get().remaining).toBe(0)
		expect(vi.getTimerCount()).toBe(0)
	})

	it("caps an absurd wait at five minutes", () => {
		const cooldown = createCooldown()
		cooldown.start(999_999_999)
		expect(cooldown.store.get().remaining).toBe(300)
		cooldown.start(Number.POSITIVE_INFINITY)
		expect(cooldown.store.get().remaining).toBe(0)
	})

	it("keeps counting from the clock when the tab slept through the timer", () => {
		const cooldown = createCooldown()
		cooldown.start(60)
		vi.setSystemTime(Date.now() + 45_000)
		vi.advanceTimersByTime(250)
		expect(cooldown.store.get().remaining).toBe(15)
	})

	it("keeps separate counters apart", () => {
		const first = createCooldown()
		const second = createCooldown()
		first.start(5)
		expect(second.store.get().remaining).toBe(0)
	})
})

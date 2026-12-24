import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { withDeadline } from "../deadline.ts"
import { NETWORK_REASON, NetworkError } from "../errors.ts"

beforeEach(() => {
	vi.useFakeTimers()
})

afterEach(() => {
	vi.useRealTimers()
})

describe("withDeadline", () => {
	it("returns the result when the work finishes first", async () => {
		const work = new Promise<string>((resolve) => setTimeout(() => resolve("selesai"), 100))
		const result = withDeadline(work, 500)
		await vi.advanceTimersByTimeAsync(100)
		await expect(result).resolves.toBe("selesai")
	})

	it("rejects with a timeout NetworkError when the work is too slow", async () => {
		const result = withDeadline(new Promise<string>(() => undefined), 500)
		const failure = result.catch((error: unknown) => error)
		await vi.advanceTimersByTimeAsync(500)
		expect(await failure).toBeInstanceOf(NetworkError)
		expect(await failure).toMatchObject({ reason: NETWORK_REASON.timeout })
	})

	it("passes the original error through when the work fails first", async () => {
		const boom = new Error("gagal")
		const result = withDeadline(Promise.reject(boom), 500)
		await expect(result).rejects.toBe(boom)
	})

	it("leaves no timer behind after success or failure", async () => {
		await withDeadline(Promise.resolve(1), 500)
		await withDeadline(Promise.reject(new Error("x")), 500).catch(() => undefined)
		expect(vi.getTimerCount()).toBe(0)
	})
})

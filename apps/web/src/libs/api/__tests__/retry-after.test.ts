import { describe, expect, it } from "vitest"
import { parseRetryAfter } from "../retry-after.ts"

describe("parseRetryAfter", () => {
	it.each([
		["60", 60],
		["0", 0],
		[" 5 ", 5],
		["120", 120],
		["999999999", 999_999_999],
	])("reads %j as %i seconds", (value, seconds) => {
		expect(parseRetryAfter(value)).toBe(seconds)
	})

	it.each([
		null,
		"",
		"   ",
		"abc",
		"-1",
		"1.5",
		"1e3",
		"1000000000",
		"Wed, 21 Oct 2026 07:28:00 GMT",
		"60 detik",
	])("ignores %j", (value) => {
		expect(parseRetryAfter(value)).toBeNull()
	})
})

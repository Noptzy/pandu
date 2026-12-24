import { describe, expect, it } from "vitest"
import { isRecord } from "../is-record.ts"

describe("isRecord", () => {
	it.each([[{}], [{ data: 1 }], [Object.create(null)]])("accepts the object %j", (value) => {
		expect(isRecord(value)).toBe(true)
	})

	it.each([
		[null],
		[undefined],
		[[]],
		[[{ data: 1 }]],
		["text"],
		[""],
		[0],
		[Number.NaN],
		[true],
		[() => undefined],
		[Symbol("x")],
	])("rejects %s", (value) => {
		expect(isRecord(value)).toBe(false)
	})
})

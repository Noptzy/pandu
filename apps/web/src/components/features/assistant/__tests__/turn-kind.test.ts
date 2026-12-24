import { describe, expect, it } from "vitest"
import { areasOf, kindOf } from "../turn-kind.ts"
import { answered, mapOf, rowOf, stepsOf } from "./turn-samples.ts"

describe("kindOf", () => {
	it.each([
		["compare", answered({ map: mapOf(1, [1, 2]) })],
		["fewest", answered({ map: mapOf(1, [1, 2]), steps: stepsOf("Menghitung pesaing") })],
		["explain", answered({ map: mapOf(1) })],
		["overview", answered({ map: mapOf(null) })],
		["production", answered({ production: [rowOf({})] })],
		["stock", answered({ steps: stepsOf("Mengecek stok Dimsum") })],
		["other", answered({})],
		["unknown", answered({ steps: [] })],
	])("mengenali jawaban %s", (kind, turn) => {
		expect(kindOf(turn)).toBe(kind)
	})
})

describe("areasOf", () => {
	it("mendahulukan yang dibandingkan daripada yang dipilih", () => {
		expect(areasOf(answered({ map: mapOf(9, [1, 2]) }))).toEqual([1, 2])
		expect(areasOf(answered({ map: mapOf(9) }))).toEqual([9])
		expect(areasOf(answered({ map: null }))).toEqual([])
	})
})

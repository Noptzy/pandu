import { buildComparison } from "@web/test-utils/card-fixtures.ts"
import { buildSummaries } from "@web/test-utils/peta-fixtures.ts"
import { describe, expect, it } from "vitest"
import type { Turn } from "../assistant-turns.ts"
import { toFollowUps } from "../follow-ups.ts"
import { answered, mapOf, rowOf, stepsOf } from "./turn-samples.ts"

const areas = buildSummaries()

function next(turn: Turn, isGuest = false) {
	return toFollowUps({ turn, areas, comparison: buildComparison([1, 2, 3]), isGuest })
}

describe("toFollowUps", () => {
	it("menanyakan kelemahan pemenang setelah membandingkan", () => {
		expect(next(answered({ map: mapOf(1, [1, 2, 3]) }))[0]).toMatch(/^Kenapa nilai .+ rendah\?$/)
	})

	it("menawarkan membandingkan hasil pencarian dan peringkat teratas", () => {
		const fewest = answered({ map: mapOf(1, [1, 2]), steps: stepsOf("Menghitung pesaing") })
		expect(next(fewest)[0]).toMatch(/^Bandingkan .+ dan .+$/)
		expect(next(answered({ map: mapOf(null) }))[0]).toMatch(/^Bandingkan .+, .+, dan .+ untuk/)
	})

	it("menanyakan menu yang dilewati karena stoknya paling banyak", () => {
		const production = [
			rowOf({}),
			rowOf({ name: "Es Kopi Aren", stock: 30, quantity: 0 }),
			rowOf({ name: "Dimsum Ayam", stock: 46, quantity: 0 }),
		]
		expect(next(answered({ production }))).toEqual(["Kenapa Dimsum Ayam tidak dibuat?"])
		expect(next(answered({ production: [rowOf({})] }))).toEqual([])
	})

	it("tidak menawarkan produksi kepada tamu", () => {
		const unknown = answered({ steps: [] })
		expect(next(unknown, true)).not.toContain("Susun produksi besok")
		expect(next(unknown, false)).toContain("Susun produksi besok")
	})

	it("diam saat data pendukungnya belum ada", () => {
		const facts = { areas: [], comparison: null, isGuest: true }
		expect(toFollowUps({ ...facts, turn: answered({ map: mapOf(1, [1, 2]) }) })).toEqual([])
		expect(toFollowUps({ ...facts, turn: answered({ map: mapOf(null) }) })).toEqual([])
	})
})

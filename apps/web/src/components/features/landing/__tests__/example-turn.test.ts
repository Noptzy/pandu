import type { AreaDetail, AreaFactor } from "@web/libs/api"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { buildComparison } from "@web/test-utils/card-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { describe, expect, it } from "vitest"
import { EXAMPLE_QUESTION, loadExampleTurn, toExampleTurn } from "../example-turn.ts"

setupApiServer()

const comparison = buildComparison([1, 2, 3])

function withWeakest(key: AreaFactor["key"]) {
	const areas = comparison.areas.map((area) => ({
		...area,
		factors: area.factors.map((factor) => ({ ...factor, value: factor.key === key ? 1 : 80 })),
	}))
	return { ...comparison, areas }
}

describe("toExampleTurn", () => {
	it("menulis jawaban dari angka perbandingan", () => {
		const turn = toExampleTurn(comparison)
		const winner = comparison.areas.find((area) => area.id === comparison.winner.id) as AreaDetail
		expect(turn?.question).toBe(EXAMPLE_QUESTION)
		expect(turn?.answer).toContain(`**${winner.name}** paling cocok untuk kedai kopi`)
		expect(turn?.map?.select).toBe(winner.id)
		expect(turn?.map?.compare).toHaveLength(3)
	})

	it("menjelaskan persaingan dengan jumlah kafe", () => {
		expect(toExampleTurn(withWeakest("competition"))?.answer).toMatch(
			/nilainya cuma 1 karena sudah ada [\d.]+ kafe di sana/,
		)
		expect(toExampleTurn(withWeakest("access"))?.answer).not.toContain("karena sudah ada")
	})

	it("tidak mengarang contoh saat datanya kurang", () => {
		const areas = comparison.areas.map((area) => ({ ...area, factors: [] }))
		expect(toExampleTurn({ ...comparison, areas })).toBeNull()
	})
})

describe("loadExampleTurn", () => {
	it("melewati contoh saat salah satu kecamatan tidak ada di daftar", async () => {
		expect(await loadExampleTurn(createTestQueryClient())).toBeNull()
	})
})

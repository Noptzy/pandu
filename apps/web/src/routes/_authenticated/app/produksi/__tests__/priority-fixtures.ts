import type { Approval } from "@web/libs/api"
import { apiServer } from "@web/test-utils/api-server"
import { HttpResponse, http } from "msw"
import type { Priority, PriorityItem, SavedWeights } from "../_apis/production.ts"
import { CRITERIA, PRESET_WEIGHTS, type WeightMap } from "../_constants/criteria.ts"

type ItemSeed = { name: string; ratings: number[] } & Partial<PriorityItem>

export function makeItem(seed: ItemSeed, weights: WeightMap, rank: number): PriorityItem {
	const { ratings, ...rest } = seed
	const contributions = CRITERIA.map((criterion, index) => ({
		criterion: criterion.key,
		label: criterion.label,
		weight: weights[criterion.key],
		contribution: ((ratings[index] ?? 0) * weights[criterion.key]) / 100,
	}))
	return {
		rank,
		menuItemId: `id-${seed.name}`,
		unit: "porsi",
		score: contributions.reduce((sum, entry) => sum + entry.contribution, 0),
		contributions,
		stock: 4,
		dailySales: 20,
		quantity: 19,
		note: null,
		...rest,
	}
}

export const SEEDS: ItemSeed[] = [
	{
		name: "Es Kopi Susu",
		ratings: [1, 1, 0.91, 0.567, 0.92, 1],
		unit: "gelas",
		dailySales: 38,
		quantity: 40,
	},
	{ name: "Rice Bowl Ayam", ratings: [0.86, 0.62, 0.74, 0.6, 0.55, 0.8], stock: 6, quantity: 31 },
	{
		name: "Dimsum Ayam",
		ratings: [0.62, 0.52, 0.4, 0.3, 0.6, 0.4],
		stock: 46,
		quantity: 0,
		note: "Stok 46 cukup 2,6 hari, masa simpan 2 hari",
	},
]

export function makePriority(
	overrides: Partial<Priority> = {},
	weights: WeightMap = PRESET_WEIGHTS.terlaris,
	seeds: ItemSeed[] = SEEDS,
): Priority {
	const items = seeds.map((seed, index) => makeItem(seed, weights, index + 1))
	return {
		planDate: "2026-12-25",
		preset: "terlaris",
		periodDays: 30,
		salesRows: 412,
		items,
		totalQuantity: items.reduce((sum, item) => sum + item.quantity, 0),
		...overrides,
	}
}

export const SAVED_TERLARIS: SavedWeights = { preset: "terlaris", weights: PRESET_WEIGHTS.terlaris }

export const PLAN_APPROVAL: Approval = {
	id: "11111111-1111-4111-8111-111111111111",
	kind: "save_production_plan",
	status: "pending",
	title: "Simpan rencana produksi Jumat, 25 Desember",
	description: "Jumlah produksi disimpan setelah kamu setuju",
	details: [{ label: "Es Kopi Susu", value: "40 gelas" }],
	requestedAt: "2026-12-24T01:00:00Z",
}

export function mockPriority(priority: Priority = makePriority()): void {
	apiServer.use(http.get("/api/production/priority", () => HttpResponse.json({ data: priority })))
}

export function mockWeights(saved: SavedWeights = SAVED_TERLARIS): void {
	apiServer.use(http.get("/api/production/weights", () => HttpResponse.json({ data: saved })))
}

import type { AreaComparison, AreaDetail } from "@web/libs/api"
import { HttpResponse, http } from "msw"
import { COBLONG_DETAIL } from "./api-fixtures.ts"
import { problemResponse } from "./api-handlers.ts"
import { apiServer } from "./api-server.ts"
import { AREA_NAMES } from "./peta-fixtures.ts"

export const SIX_FACTORS: AreaDetail["factors"] = [
	{ key: "demand", code: "D", label: "Permintaan", value: 83, weight: 20, contribution: 16.55 },
	{
		key: "fit",
		code: "F",
		label: "Kecocokan pelanggan",
		value: 17,
		weight: 20,
		contribution: 3.45,
	},
	{ key: "purchasing", code: "P", label: "Daya beli", value: 52, weight: 10, contribution: 5.17 },
	{ key: "competition", code: "K", label: "Persaingan", value: 10, weight: 20, contribution: 2.07 },
	{ key: "access", code: "A", label: "Akses", value: 76, weight: 15, contribution: 11.38 },
	{
		key: "attractors",
		code: "G",
		label: "Penarik keramaian",
		value: 100,
		weight: 15,
		contribution: 15,
	},
]

export const FULL_DETAIL: AreaDetail = {
	...COBLONG_DETAIL,
	factors: SIX_FACTORS,
	competitors: 263,
	competitorsCertain: 223,
	reasons: [
		"Pembangkit kunjungan: Pembangkit kunjungan (kampus, kantor): 20 kampus, 150 kantor.",
		"Potensi permintaan: Calon pelanggan sekitar 96.890 orang.",
	],
	risks: ["Kecocokan konsumen lemah: Porsi usia 15–34 31,1%."],
}

export function mockDetail(detail: Partial<AreaDetail> = {}, delayMs = 0): void {
	apiServer.use(
		http.get("/api/areas/:id", async () => {
			if (delayMs > 0) await new Promise((resolve) => setTimeout(resolve, delayMs))
			return HttpResponse.json({ data: { ...FULL_DETAIL, ...detail } })
		}),
	)
}

export function mockDetailProblem(status: number, code: string, field?: string): void {
	apiServer.use(
		http.get("/api/areas/:id", () =>
			problemResponse({
				status,
				code,
				errors: field
					? [{ location: "path.id", code: field, detail: "Rincian dari server." }]
					: undefined,
			}),
		),
	)
}

export function mockCompareProblem(status: number, code: string, field?: string): void {
	apiServer.use(
		http.get("/api/areas/compare", () =>
			problemResponse({
				status,
				code,
				errors: field
					? [{ location: "query.ids", code: field, detail: "Rincian dari server." }]
					: undefined,
			}),
		),
	)
}

const COMPARE_SCORES = [60, 75, 55] as const

export function buildComparison(
	ids: readonly number[],
	profile: AreaComparison["profile"] = "coffee",
): AreaComparison {
	const areas = ids.map((id, index) => ({
		...FULL_DETAIL,
		id,
		name: AREA_NAMES[id] ?? `Kecamatan ${id}`,
		score: COMPARE_SCORES[index] ?? 50,
		factors: SIX_FACTORS.map((factor) => ({
			...factor,
			value: factor.code === "K" ? factor.value + index * 10 : factor.value - index * 10,
		})),
	}))
	const [winner] = [...areas].sort((a, b) => b.score - a.score)
	return {
		profile,
		areas,
		winner: { id: winner?.id ?? 0, name: winner?.name ?? "", score: winner?.score ?? 0 },
		strongest: { key: "attractors", code: "G", label: "Penarik keramaian", value: 100 },
		weakest: { key: "competition", code: "K", label: "Persaingan", value: 10 },
		summary: `${winner?.name} unggul dengan skor ${winner?.score}. Paling kuat di penarik keramaian (100).`,
	}
}

export function mockCompare(options: { delayMs?: number; reverse?: boolean } = {}): URL[] {
	const calls: URL[] = []
	apiServer.use(
		http.get("/api/areas/compare", async ({ request }) => {
			const url = new URL(request.url)
			calls.push(url)
			if (options.delayMs) await new Promise((resolve) => setTimeout(resolve, options.delayMs))
			const ids = (url.searchParams.get("ids") ?? "").split(",").map(Number)
			const profile = url.searchParams.get("profile") === "eatery" ? "eatery" : "coffee"
			const comparison = buildComparison(ids, profile)
			if (options.reverse) comparison.areas.reverse()
			return HttpResponse.json({ data: comparison })
		}),
	)
	return calls
}

import type { AreaDetail, AreaProfile, AreaSummary } from "@web/libs/api"
import { HttpResponse, http } from "msw"
import { KIARACONDONG_DETAIL } from "./api-fixtures.ts"
import { apiServer } from "./api-server.ts"

export const AREA_NAMES = [
	"Sukasari",
	"Coblong",
	"Babakan Ciparay",
	"Bojongloa Kaler",
	"Andir",
	"Cicendo",
	"Sukajadi",
	"Cidadap",
	"Bandung Wetan",
	"Astanaanyar",
	"Regol",
	"Batununggal",
	"Lengkong",
	"Cibeunying Kidul",
	"Bandung Kulon",
	"Kiaracondong",
	"Bojongloa Kidul",
	"Cibeunying Kaler",
	"Sumur Bandung",
	"Antapani",
	"Bandung Kidul",
	"Buahbatu",
	"Rancasari",
	"Arcamanik",
	"Cibiru",
	"Ujungberung",
	"Gedebage",
	"Panyileukan",
	"Cinambo",
	"Mandalajati",
] as const

const COFFEE_RANKS = [
	23, 12, 5, 2, 16, 11, 21, 30, 28, 26, 20, 6, 19, 4, 3, 1, 9, 25, 13, 29, 18, 7, 24, 8, 10, 14, 15,
	17, 27, 22,
]

const COFFEE_SCORES = [
	44, 54, 61, 68, 48, 54, 45, 28, 37, 40, 48, 61, 48, 62, 67, 70, 55, 41, 51, 28, 48, 60, 43, 56,
	54, 51, 49, 48, 38, 44,
]

const AREA_COUNT = AREA_NAMES.length
const VERDICTS = ["Kurang potensial", "Perlu cek lapangan", "Potensial"] as const

function verdictOf(score: number): { verdict: AreaSummary["verdict"]; verdictLabel: string } {
	if (score >= 65) return { verdict: "promising", verdictLabel: VERDICTS[2] }
	if (score >= 45) return { verdict: "needs_field_check", verdictLabel: VERDICTS[1] }
	return { verdict: "not_promising", verdictLabel: VERDICTS[0] }
}

export function buildAreas(profile: AreaProfile): AreaSummary[] {
	const areas = AREA_NAMES.map((name, id) => {
		const coffee = profile === "coffee"
		const rank = coffee ? (COFFEE_RANKS[id] ?? 1) : AREA_COUNT + 1 - (COFFEE_RANKS[id] ?? 1)
		const score = (COFFEE_SCORES[id] ?? 0) - (coffee ? 0 : 3)
		return {
			id,
			name,
			rank,
			score,
			scoreClass: 4 - Math.floor((rank - 1) / 6),
			densityPerKm2: 10 + id,
			densityRank: id + 1,
			areaKm2: 4.2,
			counts: { cafe: 10 + id, restaurant: 20 + id, snack: 5, total: 35 + id * 2 },
			...verdictOf(score),
		}
	})
	return areas.sort((first, second) => first.rank - second.rank)
}

export function buildDetail(id: number, profile: AreaProfile): AreaDetail {
	const summary = buildAreas(profile).find((area) => area.id === id) ?? buildAreas(profile)[0]
	return {
		...KIARACONDONG_DETAIL,
		...summary,
	}
}

export function mockThirtyAreas(): void {
	apiServer.use(
		http.get("/api/areas", ({ request }) => {
			const profile =
				new URL(request.url).searchParams.get("profile") === "eatery" ? "eatery" : "coffee"
			return HttpResponse.json({ data: buildAreas(profile) })
		}),
		http.get("/api/areas/:id", ({ request, params }) => {
			const profile =
				new URL(request.url).searchParams.get("profile") === "eatery" ? "eatery" : "coffee"
			return HttpResponse.json({ data: buildDetail(Number(params.id), profile) })
		}),
	)
}

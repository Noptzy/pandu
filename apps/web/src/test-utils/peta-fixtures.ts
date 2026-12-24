import type { AreaProfile, AreaSummary, MapAreas, MapPoints } from "@web/libs/api"
import { HttpResponse, http } from "msw"
import { geoJsonResponse } from "./api-handlers.ts"
import { apiServer } from "./api-server.ts"

export const AREA_NAMES = [
	"Kiaracondong",
	"Bojongloa Kaler",
	"Bandung Kulon",
	"Cibeunying Kidul",
	"Babakan Ciparay",
	"Batununggal",
	"Buahbatu",
	"Arcamanik",
	"Bojongloa Kidul",
	"Cibiru",
	"Cicendo",
	"Coblong",
	"Sumur Bandung",
	"Ujungberung",
	"Gedebage",
	"Andir",
	"Panyileukan",
	"Bandung Kidul",
	"Lengkong",
	"Regol",
	"Sukajadi",
	"Mandalajati",
	"Sukasari",
	"Rancasari",
	"Cibeunying Kaler",
	"Astanaanyar",
	"Cinambo",
	"Bandung Wetan",
	"Antapani",
	"Cidadap",
] as const

const VERDICTS = [
	{ verdict: "not_promising", verdictLabel: "Kurang potensial" },
	{ verdict: "not_promising", verdictLabel: "Kurang potensial" },
	{ verdict: "needs_field_check", verdictLabel: "Perlu cek lapangan" },
	{ verdict: "needs_field_check", verdictLabel: "Perlu cek lapangan" },
	{ verdict: "promising", verdictLabel: "Potensial" },
] as const

const CLASS_SIZE = 6
const DENSITY_STEP = 7

export function buildSummaries(
	count: number = AREA_NAMES.length,
	profile: AreaProfile = "coffee",
): AreaSummary[] {
	return Array.from({ length: count }, (_, index) => {
		const rank = profile === "coffee" ? index + 1 : count - index
		const scoreClass = Math.min(4, Math.max(0, 4 - Math.floor((rank - 1) / CLASS_SIZE)))
		const densityRank = ((index * DENSITY_STEP) % count) + 1
		const tier = VERDICTS[scoreClass]
		return {
			id: index,
			name: AREA_NAMES[index % AREA_NAMES.length] ?? `Kecamatan ${index}`,
			score: 90 - rank,
			rank,
			scoreClass,
			verdict: tier?.verdict ?? "not_promising",
			verdictLabel: tier?.verdictLabel ?? "Kurang potensial",
			densityPerKm2: 200 - densityRank * 5,
			densityRank,
			areaKm2: 4.2,
			counts: { cafe: 29 + index, restaurant: 45 + index, snack: 12, total: 86 + index * 2 },
		}
	})
}

export function buildMapAreas(count: number = AREA_NAMES.length): MapAreas {
	return {
		type: "FeatureCollection",
		features: Array.from({ length: count }, (_, id) => {
			const x = 107.5 + (id % 6) * 0.03
			const y = -6.95 + Math.floor(id / 6) * 0.03
			return {
				type: "Feature" as const,
				id,
				properties: { id, name: AREA_NAMES[id % AREA_NAMES.length] ?? `Kecamatan ${id}` },
				geometry: {
					type: "Polygon" as const,
					coordinates: [
						[
							[x, y],
							[x + 0.03, y],
							[x + 0.03, y + 0.03],
							[x, y + 0.03],
							[x, y],
						],
					],
				},
			}
		}),
	}
}

export function buildMapPoints(): MapPoints {
	return {
		type: "FeatureCollection",
		features: [
			{
				type: "Feature",
				geometry: { type: "Point", coordinates: [107.51, -6.94] },
				properties: { kind: "cafe", layer: "fnb", name: "Kopi Satu" },
			},
			{
				type: "Feature",
				geometry: { type: "Point", coordinates: [107.52, -6.94] },
				properties: { kind: "restaurant", layer: "fnb", name: "Warung Dua" },
			},
			{
				type: "Feature",
				geometry: { type: "Point", coordinates: [107.53, -6.94] },
				properties: { kind: "campus", layer: "crowd_puller", name: "Kampus Tiga" },
			},
		],
	}
}

type PetaApiOptions = {
	count?: number
	coffee?: AreaSummary[]
	eatery?: AreaSummary[]
}

export function mockPetaApi(options: PetaApiOptions = {}) {
	const count = options.count ?? AREA_NAMES.length
	const coffee = options.coffee ?? buildSummaries(count, "coffee")
	const eatery = options.eatery ?? buildSummaries(count, "eatery")
	apiServer.use(
		http.get("/api/areas", ({ request }) => {
			const profile = new URL(request.url).searchParams.get("profile")
			return HttpResponse.json({ data: profile === "eatery" ? eatery : coffee })
		}),
		http.get("/api/map/areas", () => geoJsonResponse(buildMapAreas(count))),
		http.get("/api/map/points", () => geoJsonResponse(buildMapPoints())),
	)
}

export function pick<T>(list: readonly T[], index: number): T {
	const item = list[index]
	if (item === undefined) throw new Error(`indeks ${index} kosong`)
	return item
}

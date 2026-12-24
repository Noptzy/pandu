import { type Map as MapLibreMap, Marker } from "maplibre-gl"
import {
	type AreaMetric,
	type AreaMetrics,
	type AreaMode,
	type AreaSpot,
	COMPARE_LETTERS,
} from "./map-types.ts"

const RANK_COUNT = 5

export const MAX_LETTERS = COMPARE_LETTERS.length

export type MarkerSpec = { id: number; text: string; kind: "rank" | "letter" }

export function rankedIds(metrics: Record<number, AreaMetric>, count: number): number[] {
	return Object.entries(metrics)
		.map(([id, metric]) => ({ id: Number(id), rank: metric.rank }))
		.sort((a, b) => a.rank - b.rank)
		.slice(0, count)
		.map((entry) => entry.id)
}

export function markerSpecs(
	mode: AreaMode,
	metrics: AreaMetrics,
	letters: readonly number[],
	showRanks = true,
): MarkerSpec[] {
	const ranks = rankedIds(metrics[mode], showRanks ? RANK_COUNT : 0)
		.map((id, index): MarkerSpec => ({ id, text: String(index + 1), kind: "rank" }))
		.filter((spec) => !letters.includes(spec.id))
	const marks = letters.map(
		(id, index): MarkerSpec => ({
			id,
			text: COMPARE_LETTERS[index] ?? String(index + 1),
			kind: "letter",
		}),
	)
	return [...ranks, ...marks]
}

function markerLabel(spec: MarkerSpec, name: string): string {
	return `${name}, ${spec.kind === "rank" ? "peringkat" : "pilihan"} ${spec.text}`
}

function buildMarker(
	map: MapLibreMap,
	spec: MarkerSpec,
	spot: AreaSpot,
	onSelect: ((id: number) => void) | undefined,
): Marker {
	const element = document.createElement("button")
	element.type = "button"
	element.className = `pk-ring ${spec.kind}`
	element.textContent = spec.text
	element.setAttribute("aria-label", markerLabel(spec, spot.name))
	element.addEventListener("click", (event) => {
		event.stopPropagation()
		onSelect?.(spec.id)
	})
	return new Marker({ element }).setLngLat(spot.center).addTo(map)
}

export function drawMarkers(
	map: MapLibreMap,
	previous: readonly Marker[],
	specs: readonly MarkerSpec[],
	spots: ReadonlyMap<number, AreaSpot>,
	onSelect: ((id: number) => void) | undefined,
): Marker[] {
	for (const marker of previous) marker.remove()
	return specs.flatMap((spec) => {
		const spot = spots.get(spec.id)
		return spot ? [buildMarker(map, spec, spot, onSelect)] : []
	})
}

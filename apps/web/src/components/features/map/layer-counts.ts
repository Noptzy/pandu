import type { MapPoints } from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { LAYER_GROUPS, type LayerSwatch } from "./layer-items.ts"
import type { LayerKey } from "./map-types.ts"

type PointKind = MapPoints["features"][number]["properties"]["kind"]

const KIND_BY_LAYER: Readonly<Record<LayerKey, PointKind>> = {
	kafe: "cafe",
	resto: "restaurant",
	kudapan: "snack",
	kampus: "campus",
	kantor: "office",
	mal: "mall",
	sekolah: "school",
}

export type LayerCounts = Readonly<Record<LayerKey, number>>

export type LayerRowView = {
	readonly key: LayerKey
	readonly label: string
	readonly swatch: LayerSwatch
	readonly count: string
	readonly selected: boolean
}

export type LayerGroupView = {
	readonly id: string
	readonly title: string
	readonly rows: readonly LayerRowView[]
}

export function countLayerPoints(points: MapPoints): LayerCounts {
	const tally = new Map<PointKind, number>()
	for (const feature of points.features) {
		const kind = feature.properties.kind
		tally.set(kind, (tally.get(kind) ?? 0) + 1)
	}
	const read = (key: LayerKey) => tally.get(KIND_BY_LAYER[key]) ?? 0
	return {
		kafe: read("kafe"),
		resto: read("resto"),
		kudapan: read("kudapan"),
		kampus: read("kampus"),
		kantor: read("kantor"),
		mal: read("mal"),
		sekolah: read("sekolah"),
	}
}

export function toLayerGroups(
	selected: Readonly<Record<LayerKey, boolean>>,
	counts: LayerCounts,
): readonly LayerGroupView[] {
	return LAYER_GROUPS.map((group) => ({
		id: group.id,
		title: group.title,
		rows: group.items.map((item) => ({
			key: item.key,
			label: item.label,
			swatch: item.swatch,
			count: formatWhole(counts[item.key]),
			selected: selected[item.key],
		})),
	}))
}

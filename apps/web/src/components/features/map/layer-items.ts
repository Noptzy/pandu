import type { LayerKey } from "./map-types.ts"

export type LayerSwatch = "kafe" | "resto" | "kudapan" | "ring"

export type LayerItem = {
	readonly key: LayerKey
	readonly label: string
	readonly swatch: LayerSwatch
}

export type LayerGroup = {
	readonly id: string
	readonly title: string
	readonly items: readonly LayerItem[]
}

export const LAYER_GROUPS: readonly LayerGroup[] = [
	{
		id: "fnb",
		title: "Titik usaha F&B",
		items: [
			{ key: "kafe", label: "Kafe", swatch: "kafe" },
			{ key: "resto", label: "Restoran", swatch: "resto" },
			{ key: "kudapan", label: "Kedai camilan", swatch: "kudapan" },
		],
	},
	{
		id: "pullers",
		title: "Penarik keramaian",
		items: [
			{ key: "kampus", label: "Kampus", swatch: "ring" },
			{ key: "kantor", label: "Kantor", swatch: "ring" },
			{ key: "mal", label: "Mal", swatch: "ring" },
			{ key: "sekolah", label: "Sekolah", swatch: "ring" },
		],
	},
]

export const LAYERS_COPY = {
	trigger: "Lapisan peta",
	panelLabel: "Pilih lapisan peta",
} as const

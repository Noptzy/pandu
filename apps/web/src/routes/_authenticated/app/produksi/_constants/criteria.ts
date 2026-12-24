export const CRITERIA = [
	{ key: "jual", label: "Rata-rata penjualan", isCost: false },
	{ key: "margin", label: "Margin per porsi", isCost: false },
	{ key: "tumbuh", label: "Pertumbuhan penjualan", isCost: false },
	{ key: "putar", label: "Perputaran stok", isCost: false },
	{ key: "biaya", label: "Biaya produksi per porsi", isCost: true },
	{ key: "basi", label: "Risiko basi atau tidak terjual", isCost: true },
] as const

export type CriterionKey = (typeof CRITERIA)[number]["key"]

export type WeightMap = Record<CriterionKey, number>

export const PRESET_IDS = ["terlaris", "untung", "modal"] as const

export type PresetId = (typeof PRESET_IDS)[number]

export type WeightChoice = PresetId | "custom"

export const PRESET_WEIGHTS: Record<PresetId, WeightMap> = {
	terlaris: { jual: 35, margin: 15, tumbuh: 20, putar: 15, biaya: 5, basi: 10 },
	untung: { jual: 20, margin: 35, tumbuh: 10, putar: 10, biaya: 15, basi: 10 },
	modal: { jual: 15, margin: 15, tumbuh: 10, putar: 25, biaya: 15, basi: 20 },
}

export const CHOICE_LABELS: Record<WeightChoice, string> = {
	terlaris: "Fokus terlaris",
	untung: "Fokus keuntungan",
	modal: "Fokus efisiensi modal",
	custom: "Atur sendiri",
}

export function asChoice(value: string): WeightChoice {
	return PRESET_IDS.find((preset) => preset === value) ?? "custom"
}

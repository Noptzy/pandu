export const SECTION_IDS = {
	score: "skor",
	kitchen: "produksi",
	data: "data",
} as const

export const LANDING_NAV_LINKS = [
	{ hash: SECTION_IDS.score, label: "Cara menilai" },
	{ hash: SECTION_IDS.kitchen, label: "Produksi" },
	{ hash: SECTION_IDS.data, label: "Data dan pertanyaan" },
] as const

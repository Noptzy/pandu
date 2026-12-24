export const CARD_STATE = {
	loading: "loading",
	error: "error",
	ready: "ready",
} as const

export type CardState = (typeof CARD_STATE)[keyof typeof CARD_STATE]

export const AREA_CARD_COPY = {
	loading: "Memuat rincian kecamatan",
	problemTitle: "Rincian belum bisa dimuat",
	retry: "Coba lagi",
	missing: "Kecamatan ini tidak ditemukan. Pilih kecamatan lain dari daftar atau dari peta.",
	factorsTitle: "Enam faktor, dibanding kecamatan lain",
	reasonsTitle: "Kenapa skornya begini",
	risksTitle: "Cek dulu di lapangan",
	source:
		"Skor dihitung rumus dari OpenStreetMap, Overture Maps, BPS, dan Open Data Kota Bandung, Desember 2026",
	confidence: "Keyakinan data",
	weight: "Bobot",
	competitionHint: "makin sedikit pesaing makin tinggi",
	compareAdd: "Bandingkan",
	compareRemove: "Dibandingkan",
	save: "Simpan ke incaran",
} as const

export const DENSITY_CARD_COPY = {
	scoresTitle: "Skor area ini untuk usahamu",
	competitorsTitle: "Pesaing yang sudah ada",
	source: "Titik dari OpenStreetMap dan Overture Maps, Desember 2026",
	listNoun: "usaha",
	areaUnit: "km²",
	viewScore: "Lihat skor",
	customersLead: "Sekitar",
	customersTail: "calon pelanggan tinggal di kecamatan ini",
	certainTail: "pasti terpetakan",
	extraLead: "ditambah",
	extraTail: "yang belum pasti dan dihitung setengah",
} as const

export const COMPETITOR_NOUN = {
	kopi: "kafe",
	makan: "restoran",
} as const

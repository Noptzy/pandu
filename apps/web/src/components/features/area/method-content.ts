import type { ScoreRamp } from "@web/components/ui"
import type { AreaFactorKey } from "@web/libs/api"

export const METHOD_PROFILES = ["kopi", "makan"] as const

export type MethodProfile = (typeof METHOD_PROFILES)[number]

export const CRITERION_KEYS = [
	"demand",
	"fit",
	"competition",
	"access",
	"attractors",
	"purchasing",
] as const satisfies readonly AreaFactorKey[]

export type CriterionKey = (typeof CRITERION_KEYS)[number]

export type CriterionWeights = Readonly<Record<CriterionKey, number>>

export const DEFAULT_WEIGHTS: Readonly<Record<MethodProfile, CriterionWeights>> = {
	kopi: { demand: 20, fit: 20, competition: 20, access: 15, attractors: 15, purchasing: 10 },
	makan: { demand: 20, fit: 20, competition: 20, access: 15, attractors: 15, purchasing: 10 },
}

export const WEIGHT_BAR_MAX = 25

export const PROFILE_LABELS: Readonly<Record<MethodProfile, string>> = {
	kopi: "kedai kopi",
	makan: "warung makan",
}

export type Criterion = {
	readonly name: string
	readonly hint: string
}

export const CRITERIA: Readonly<Record<CriterionKey, Criterion>> = {
	demand: {
		name: "Permintaan",
		hint: "Usia kerja ditambah setengah jumlah pelajar dan mahasiswa",
	},
	fit: {
		name: "Kecocokan pelanggan",
		hint: "Porsi pelajar dan warga usia 15 sampai 34 tahun",
	},
	competition: {
		name: "Persaingan",
		hint: "Usaha sejenis per 1.000 calon pelanggan, makin sedikit makin tinggi",
	},
	access: {
		name: "Akses",
		hint: "Halte, jalan utama, dan jarak ke jalan besar",
	},
	attractors: {
		name: "Penarik keramaian",
		hint: "Kampus, kantor, mal, dan sekolah",
	},
	purchasing: {
		name: "Daya beli",
		hint: "Pendidikan tinggi, pekerjaan formal, dan data kesejahteraan",
	},
}

export type VerdictTier = {
	readonly id: string
	readonly minScore: number
	readonly label: string
	readonly ramp: ScoreRamp
}

export const VERDICT_TIERS: readonly VerdictTier[] = [
	{ id: "sangat-potensial", minScore: 80, label: "sangat potensial", ramp: 4 },
	{ id: "potensial", minScore: 65, label: "potensial", ramp: 3 },
	{ id: "perlu-cek", minScore: 50, label: "perlu cek lapangan", ramp: 2 },
	{ id: "kurang-potensial", minScore: 0, label: "kurang potensial", ramp: 1 },
]

export type MethodFact = {
	readonly id: string
	readonly label: string
	readonly text: string
}

export const METHOD_FACTS: readonly MethodFact[] = [
	{
		id: "sumber",
		label: "Sumber",
		text: "Titik usaha dari OpenStreetMap dan Overture Maps, penduduk dari BPS dan Open Data Kota Bandung. Warung kecil dan PKL mungkin belum semua terpetakan, jadi titik yang meragukan dihitung setengah.",
	},
	{
		id: "batasan",
		label: "Batasan",
		text: "PANDU alat bantu keputusan, bukan jaminan usahamu ramai. Pakai sebagai daftar pendek, lalu cek langsung ke lokasi. Versi ini khusus Kota Bandung.",
	},
	{
		id: "privasi",
		label: "Privasi",
		text: "Tanpa akun, PANDU tidak mengumpulkan data pribadimu. Menyimpan incaran memerlukan akun, dan yang disimpan hanya nama, email, profil usaha, dan area incaranmu. Tanpa iklan, tanpa menjual data. Akun bisa dihapus kapan saja.",
	},
	{
		id: "biaya",
		label: "Biaya",
		text: "Gratis sepenuhnya untuk UMKM. Tidak ada paket berbayar dan tidak ada masa uji coba.",
	},
]

export type AssistantPoint = {
	readonly id: string
	readonly text: string
}

export const METHOD_COPY = {
	title: "Cara PANDU menilai area",
	lead: "Setiap kecamatan dinilai dari enam faktor yang diambil dari data terbuka. Skornya dihitung rumus, bukan AI, dan bobotnya terlihat. Setelah daftar, bobot bisa kamu ubah sesuai prioritasmu.",
	rankingNote:
		"Warna di peta mengikuti peringkat: 6 kecamatan teratas memakai warna paling mencolok, 6 terbawah paling samar.",
	assistantTitle: "Asisten bekerja, kamu yang memutuskan",
	assistantPoints: [
		{
			id: "rencana",
			text: "Asisten memecah permintaanmu jadi langkah, lalu memakai alat yang sama: cari wilayah, hitung skor, bandingkan area",
		},
		{
			id: "angka",
			text: "Angka skor selalu dari rumus. Asisten hanya merencanakan dan menjelaskan",
		},
		{
			id: "persetujuan",
			text: "Menyimpan, menghapus, dan mengekspor selalu menunggu persetujuanmu",
		},
	],
	dataTitle: "Data dan privasi",
	attribution:
		"Data peta © kontributor OpenStreetMap (ODbL) dan Overture Maps Foundation (CDLA-Permissive-2.0). Statistik penduduk dari BPS dan Open Data Kota Bandung. Peta dasar dari OpenFreeMap.",
} as const

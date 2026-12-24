export type FaqItem = {
	readonly id: string
	readonly question: string
	readonly answer: string
}

export const FAQ_ITEMS: readonly FaqItem[] = [
	{
		id: "akun",
		question: "Perlu akun untuk melihat peta?",
		answer:
			"Tidak. Peta, skor, dan asisten bisa dipakai tanpa akun. Akun dipakai untuk menyimpan area incaran dan menyusun produksi harian.",
	},
	{
		id: "skor",
		question: "Seberapa bisa dipercaya skornya?",
		answer:
			"Skor membandingkan kecamatan satu dengan yang lain di Bandung, lengkap dengan tingkat keyakinan datanya. Pakai untuk memilih beberapa calon, lalu cek langsung ke lokasi.",
	},
	{
		id: "asisten",
		question: "Apakah asisten bisa mengubah dataku sendiri?",
		answer:
			"Tidak. Sebelum menyimpan atau menghapus apa pun, asisten bertanya dulu dan menunggu kamu menekan tombolnya.",
	},
	{
		id: "gratis",
		question: "Kenapa gratis?",
		answer:
			"PANDU dibuat untuk membantu UMKM Bandung memulai dengan data. Tidak ada paket berbayar dan tidak ada masa uji coba yang habis.",
	},
]

export const DATA_SOURCES = [
	{
		id: "titik",
		name: "Titik usaha",
		text: "OpenStreetMap dan Overture Maps, diperbarui Desember 2026",
	},
	{
		id: "penduduk",
		name: "Penduduk dan calon pelanggan",
		text: "BPS dan Open Data Kota Bandung",
	},
	{
		id: "skor",
		name: "Skor",
		text: "Enam faktor dengan bobot yang terlihat. AI hanya menjelaskan hasilnya",
	},
	{
		id: "usaha",
		name: "Data usahamu",
		text: "Tidak dijual dan tidak dipakai untuk iklan",
	},
] as const

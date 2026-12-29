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
			"Tidak perlu. Peta, skor, dan asisten bebas dipakai. Akun baru dibutuhkan kalau kamu mau menyimpan area incaran atau menyusun produksi harian.",
	},
	{
		id: "skor",
		question: "Seberapa bisa dipercaya skornya?",
		answer:
			"Anggap sebagai saringan awal. Skor membandingkan satu kecamatan dengan yang lain di Bandung, lengkap dengan tingkat keyakinan datanya. Pilih beberapa yang bagus, lalu tetap datangi lokasinya.",
	},
	{
		id: "penjualan",
		question: "Belum pernah catat penjualan, bisa pakai?",
		answer:
			"Bisa, mulai saja dari sekarang. Catat satu per satu, atau impor berkas CSV dan Excel kalau sudah ada. Porsi baru bisa dihitung setelah ada penjualan yang tercatat.",
	},
	{
		id: "asisten",
		question: "Apakah asisten bisa mengubah dataku sendiri?",
		answer:
			"Tidak bisa. Sebelum menyimpan atau menghapus apa pun, asisten tanya dulu dan menunggu kamu menekan tombolnya.",
	},
	{
		id: "gratis",
		question: "Kenapa gratis?",
		answer:
			"Karena PANDU memang dibuat untuk bantu UMKM Bandung mulai pakai data. Tidak ada paket berbayar, tidak ada masa coba yang habis.",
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

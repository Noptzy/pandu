export const WELCOME_STEPS = [
	{
		headingId: "h-tahap",
		name: "Tahap usaha",
		title: "Usahamu sekarang di tahap mana?",
		lead: "Jawabanmu menentukan apa yang PANDU tampilkan pertama kali",
	},
	{
		headingId: "h-jenis",
		name: "Jenis usaha",
		title: "Usaha F&B apa yang kamu jalankan?",
		lead: "Pesaing dan calon pelanggan dihitung sesuai jenis usahamu",
	},
	{
		headingId: "h-pelanggan",
		name: "Pelanggan",
		title: "Siapa pelangganmu, dan berapa kisaran harganya?",
		lead: "Ini mengatur bobot kecocokan pelanggan dan daya beli",
	},
	{
		headingId: "h-selesai",
		name: "Ringkasan",
		title: "Peta sudah disesuaikan untuk usahamu",
		lead: "Jawaban ini bisa diubah kapan saja di Pengaturan",
	},
] as const

export const WELCOME_ACTIONS = {
	back: "Kembali",
	next: ["Lanjut", "Lanjut", "Lihat hasil", "Mulai pakai PANDU"],
	skip: "Lewati",
	skipLabel: "Lewati, pakai pengaturan umum",
	cancel: "Batal",
	cancelLabel: "Batal, kembali ke Pengaturan",
} as const

export const WELCOME_ERRORS = {
	stage: {
		title: "Pilih tahap usahamu",
		text: "Pilih salah satu dari tiga pilihan supaya peta bisa disesuaikan.",
		inline: "Pilih salah satu dari tiga pilihan",
	},
	areaId: {
		title: "Pilih kecamatan",
		text: "Kecamatan lokasi usahamu dipakai untuk menghitung pesaing di sekitarmu.",
		inline: "Pilih kecamatan lokasi usahamu",
	},
	fnbType: {
		title: "Pilih jenis usahamu",
		text: "Jenis usaha menentukan siapa yang dihitung sebagai pesaing.",
		inline: "Pilih satu jenis usaha",
	},
	saved: {
		title: "Periksa jawabanmu",
		text: "Ada jawaban yang belum diterima. Perbaiki lalu lanjut.",
	},
	noName: "Nama usahamu belum termuat. Muat ulang halaman lalu coba lagi.",
	incomplete: "Ada jawaban yang belum lengkap. Periksa lagi lalu lanjut.",
} as const

export const STAGE_COPY = {
	groupLabel: "Tahap usaha",
	areaLabel: "Kecamatan lokasi usahamu sekarang",
	areaPlaceholder: "Pilih kecamatan",
	areaLoading: "Memuat daftar kecamatan…",
	areaFailed: "Daftar kecamatan belum bisa dimuat.",
	retry: "Coba lagi",
} as const

export const CUSTOMER_COPY = {
	customersLabel: "Pelanggan utama",
	customersHint: "Boleh pilih lebih dari satu",
	priceLabel: "Kisaran harga menu",
	noneChosen: "Belum dipilih",
} as const

export const SUMMARY_COPY = {
	rows: {
		stage: "Tahap usaha",
		area: "Lokasi sekarang",
		type: "Jenis usaha",
		customers: "Pelanggan utama",
		price: "Kisaran harga",
		profile: "Profil skor",
	},
	profileSuffix: "6 faktor",
} as const

export const PREVIEW_COPY = {
	label: "Peta yang menyesuaikan jawabanmu",
	defaultTitle: "Peta F&B Kota Bandung",
	defaultText:
		"Makin terang warnanya, makin rapat kafe dan restorannya. Warna berubah mengikuti jawabanmu.",
	scoredText: "Makin terang warnanya, makin tinggi skornya.",
	densityMap: "Peta kecamatan Kota Bandung, warna kepadatan usaha F&B",
	scoreMap: "Peta kecamatan Kota Bandung, warna skor",
} as const

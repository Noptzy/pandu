export const PAGE_COPY = {
	title: "Peta",
	mapLabel: "Peta F&B Kota Bandung",
	loading: "Memuat peta",
	retry: "Coba lagi",
	mapFailed:
		"Peta belum bisa dimuat. Pencarian dan panel tetap bisa dipakai, muat ulang halaman untuk mencoba lagi",
} as const

export const TOOLS_COPY = {
	label: "Pencarian dan lapisan peta",
	searchLabel: "Cari kecamatan",
	noMatch: "Tidak ada kecamatan bernama",
	score: "Skor",
	layersToggle: "Tampilkan pengaturan lapisan",
	colorTitle: "Warna kecamatan",
	layersTitle: "Lapisan titik",
} as const

export const PROFILE_ITEMS = [
	{ id: "kopi", label: "Kedai kopi" },
	{ id: "makan", label: "Warung makan" },
] as const

export const PANEL_COPY = {
	label: "Rincian, incaran, dan perbandingan",
	tabsLabel: "Isi panel",
	close: "Tutup panel",
	reopen: "Buka panel rincian",
	rincian: "Rincian",
	incaran: "Incaran",
	banding: "Bandingkan",
} as const

export const DETAIL_COPY = {
	emptyTitle: "Pilih kecamatan di peta",
	emptyText: "Klik salah satu kecamatan atau cari namanya untuk melihat skor dan alasannya.",
	rank: "peringkat",
	of: "dari",
	scoreUnit: "dari 100",
	cafes: "kafe",
	and: "dan",
	restaurants: "restoran",
	about: "sekitar",
	customers: "calon pelanggan",
	compare: "Bandingkan",
	compared: "Sedang dibandingkan",
	save: "Simpan ke incaran",
	saved: "Sudah di incaran",
	saveNote: "Disimpan dari peta",
	savedToast: "disimpan ke incaran",
	alreadyTitle: "Sudah ada di incaran",
	alreadyText: "Area ini sudah tersimpan untuk jenis usaha yang sama.",
	saveFailedTitle: "Belum bisa disimpan",
} as const

export const WATCHLIST_COPY = {
	loading: "Memuat daftar incaran",
	problemTitle: "Daftar incaran belum bisa dimuat",
	missing: "Daftar incaran tidak ditemukan.",
	emptyTitle: "Belum ada area incaran",
	emptyText: "Simpan area dari tab Rincian supaya mudah dibandingkan nanti.",
	remove: "Hapus",
	removeSuffix: "dari incaran",
	dialogDescription: "Catatan untuk area ini ikut terhapus",
	dialogWarning: "Tidak bisa dibatalkan. Skor area tetap bisa dilihat lagi di peta.",
	cancel: "Batal",
	confirm: "Hapus",
	removedToast: "dihapus dari incaran",
	goneToast: "sudah tidak ada di incaran",
	removeFailedTitle: "Belum bisa dihapus",
} as const

export const COMPARE_TAB_COPY = {
	emptyTitle: "Pilih 2 atau 3 kecamatan",
	picked: "sudah dipilih.",
	emptyText: "Buka Rincian sebuah kecamatan lalu tekan Bandingkan.",
	ask: "Minta asisten menjelaskan",
} as const

export const WATCHLIST_FOCUS = "watchlist"

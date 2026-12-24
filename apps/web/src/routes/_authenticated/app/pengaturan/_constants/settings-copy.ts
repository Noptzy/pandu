export const PAGE_COPY = { title: "Pengaturan" } as const

export const NAME_COPY = {
	title: "Nama usaha",
	description: "Tampil di Ringkasan dan laporan",
	save: "Simpan nama",
} as const

export const PROFILE_CARD_COPY = {
	title: "Profil usaha",
	description: "Menentukan warna peta dan bobot awal",
	retake: "Ubah jawaban",
	loading: "Memuat profil usaha…",
	failed: "Profil usaha belum bisa dimuat.",
	retry: "Coba lagi",
} as const

export const AREA_COPY = {
	none: "Belum ada",
	loading: "Memuat…",
	failed: "Belum bisa dimuat",
} as const

export const UNSET_ANSWER = "Belum diisi"

export const SAVE_COPY = {
	saved: "Nama usaha disimpan",
	failed: "Nama usaha belum tersimpan",
	incomplete: "Jawaban awalmu belum lengkap. Pilih Ubah jawaban dulu.",
} as const

export const ACCOUNT_COPY = {
	title: "Akun",
	description: "Dipakai untuk masuk ke PANDU",
	name: "Nama",
	email: "Email",
} as const

export const DELETE_COPY = {
	title: "Hapus usaha",
	description:
		"Akun, menu, penjualan, bobot, dan daftar incaran ikut terhapus. Tidak bisa dibatalkan.",
	action: "Hapus usaha",
	dialogDescription: "Semua menu, penjualan, bobot, dan daftar incaran ikut terhapus",
	warning:
		"Tidak bisa dibatalkan. Akunmu ikut terhapus, jadi kamu tidak bisa masuk lagi memakai akun ini.",
	cancel: "Batal",
} as const

export function deleteTitle(businessName: string): string {
	return `Hapus ${businessName}?`
}

export function confirmLabel(businessName: string): string {
	return `Ketik ${businessName} persis untuk memastikan`
}

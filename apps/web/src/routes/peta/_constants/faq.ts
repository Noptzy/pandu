import type { FaqItem } from "@web/components/features/landing/faq-items.ts"

export type { FaqItem }

export const METHOD_FAQ: readonly FaqItem[] = [
	{
		id: "akun",
		question: "Perlu akun untuk melihat peta?",
		answer:
			"Tidak. Peta, skor, dan asisten bisa dipakai tanpa akun. Akun dipakai untuk menyimpan incaran, mengubah bobot, dan menyusun produksi harian.",
	},
	{
		id: "skor",
		question: "Seberapa bisa dipercaya skornya?",
		answer:
			"Skor membandingkan kecamatan satu dengan yang lain di Bandung, lengkap dengan tingkat keyakinan datanya. Gunakan untuk memilih daftar pendek, lalu cek ke lokasi.",
	},
	{
		id: "usaha-berjalan",
		question: "Usahaku sudah jalan, PANDU masih berguna?",
		answer:
			"Ya. Kamu bisa memantau pesaing di sekitar lokasimu dan menyusun prioritas produksi menu harian dari data penjualanmu sendiri.",
	},
	{
		id: "hp",
		question: "Bisa dibuka di HP?",
		answer: "Bisa. Di HP, daftar dan rincian kecamatan muncul dari bawah layar.",
	},
]

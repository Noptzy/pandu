export const RESET_COPY = {
	title: "Atur ulang kata sandi",
	text: "Buat kata sandi baru untuk akunmu.",
	submit: "Simpan kata sandi",
	newLink: "Minta tautan baru",
} as const

export type ResetProblem = { readonly title: string; readonly text: string }

export const RESET_PROBLEMS = {
	missing: {
		title: "Tautan ini belum lengkap",
		text: "Halaman ini hanya bisa dipakai lewat tautan di email. Buka lagi tautan itu, atau minta tautan baru.",
	},
	rejected: {
		title: "Tautan ini sudah tidak berlaku",
		text: "Tautan hanya berlaku 30 menit dan sekali pakai. Minta tautan baru, lalu buka dari email yang paling akhir.",
	},
} as const satisfies Record<string, ResetProblem>

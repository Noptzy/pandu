import { REGISTER_STEP, type RegisterStep } from "../_stores/register-store.ts"

export const ACCOUNT_COPY = {
	title: "Buat akun PANDU",
	text: "Gratis untuk UMKM. Langkah 1 dari 2, data akunmu.",
} as const

export const BUSINESS_COPY = {
	title: "Apa nama usahamu?",
	text: "Langkah 2 dari 2. Boleh nama rencana kalau belum buka.",
} as const

export const STEP_STATUS: Record<RegisterStep, string> = {
	[REGISTER_STEP.account]: "",
	[REGISTER_STEP.business]: "Langkah 2 dari 2, nama usaha",
}

export const SUBMIT_LABEL = "Buat akun"

export const AGREEMENT_LINK_TEXT = "cara PANDU memakai data"

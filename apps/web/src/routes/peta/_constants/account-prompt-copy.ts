import type { AccountPromptKind } from "../_stores/account-prompt-store.ts"

export const ACCOUNT_PROMPT_TITLES: Readonly<Record<AccountPromptKind, string>> = {
	save: "Menyimpan incaran butuh akun gratis",
	compare: "Menyimpan perbandingan butuh akun gratis",
}

export const ACCOUNT_PROMPT_COPY = {
	description: "Supaya incaran dan perbandinganmu tidak hilang saat browser ditutup",
	body: "Cukup email dan kata sandi. Tanpa kartu, tanpa paket berbayar.",
	login: "Masuk",
	register: "Daftar gratis",
} as const

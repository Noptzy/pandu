export const AUTH_MESSAGES = {
	nameRequired: "Tulis namamu dulu.",
	nameTooShort: "Nama minimal 2 huruf.",
	nameTooLong: "Nama terlalu panjang, paling banyak 80 karakter.",
	nameInvalid: "Nama berisi karakter yang tidak bisa dipakai. Hapus lalu tulis ulang.",
	emailRequired: "Tulis emailmu dulu.",
	emailTooLong: "Email terlalu panjang. Pakai email yang lebih pendek.",
	emailInvalid: "Tulis email dengan format nama@domain.id",
	passwordRequired: "Tulis kata sandimu dulu.",
	passwordTooShort: "Kata sandi minimal 12 karakter.",
	passwordTooLong: "Kata sandi terlalu panjang, paling banyak 128 karakter.",
	businessRequired: "Tulis nama usahamu dulu.",
	businessTooShort: "Nama usaha minimal 2 huruf.",
	businessTooLong: "Nama usaha terlalu panjang, paling banyak 80 karakter.",
	businessInvalid: "Nama usaha berisi karakter yang tidak bisa dipakai.",
	agreementRequired: "Centang persetujuan dulu untuk membuat akun",
} as const

export type NameMessages = {
	required: string
	tooShort: string
	tooLong: string
	invalid: string
}

export const PERSON_NAME_MESSAGES: NameMessages = {
	required: AUTH_MESSAGES.nameRequired,
	tooShort: AUTH_MESSAGES.nameTooShort,
	tooLong: AUTH_MESSAGES.nameTooLong,
	invalid: AUTH_MESSAGES.nameInvalid,
}

export const BUSINESS_NAME_MESSAGES: NameMessages = {
	required: AUTH_MESSAGES.businessRequired,
	tooShort: AUTH_MESSAGES.businessTooShort,
	tooLong: AUTH_MESSAGES.businessTooLong,
	invalid: AUTH_MESSAGES.businessInvalid,
}

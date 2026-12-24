import { describe, expect, it } from "vitest"
import {
	agreementSchema,
	businessNameSchema,
	emailProblem,
	emailSchema,
	existingPasswordProblem,
	existingPasswordSchema,
	NAME_MAX_LENGTH,
	nameProblem,
	newPasswordProblem,
	newPasswordSchema,
	personNameSchema,
} from "../auth-fields.ts"
import { AUTH_MESSAGES, BUSINESS_NAME_MESSAGES, PERSON_NAME_MESSAGES } from "../auth-messages.ts"

const LONG_EMAIL = `${"a".repeat(64)}@${"b".repeat(63)}.${"c".repeat(63)}.${"d".repeat(58)}.id`

describe("nameProblem", () => {
	it.each(["Rani Lestari", "Kopi Senja 88", "李小", "Ni", "  Rani  ", "a".repeat(NAME_MAX_LENGTH)])(
		"menerima %j",
		(name) => {
			expect(nameProblem(name, PERSON_NAME_MESSAGES)).toBeNull()
		},
	)

	it.each(["", "   ", "\n\t "])("meminta nama untuk %j", (name) => {
		expect(nameProblem(name, PERSON_NAME_MESSAGES)).toBe(AUTH_MESSAGES.nameRequired)
	})

	it.each(["A", "1234", "😀😀", "- -", "李"])("menolak %j karena kurang dari 2 huruf", (name) => {
		expect(nameProblem(name, PERSON_NAME_MESSAGES)).toBe(AUTH_MESSAGES.nameTooShort)
	})

	it("menolak 81 karakter dan 10.000 karakter", () => {
		expect(nameProblem("a".repeat(81), PERSON_NAME_MESSAGES)).toBe(AUTH_MESSAGES.nameTooLong)
		expect(nameProblem("a".repeat(10_000), PERSON_NAME_MESSAGES)).toBe(AUTH_MESSAGES.nameTooLong)
	})

	it("menghitung emoji sebagai satu karakter saat memeriksa panjang", () => {
		expect(nameProblem(`${"a".repeat(78)}😀😀`, PERSON_NAME_MESSAGES)).toBeNull()
		expect(nameProblem(`${"a".repeat(79)}😀😀`, PERSON_NAME_MESSAGES)).toBe(
			AUTH_MESSAGES.nameTooLong,
		)
	})

	it.each(["Ra\u0000ni", "Ra\tni", "Ra\nni", "\u0007Rani", `\u0000${"a".repeat(100)}`])(
		"menolak karakter kontrol di %j sebelum cek panjang",
		(name) => {
			expect(nameProblem(name, PERSON_NAME_MESSAGES)).toBe(AUTH_MESSAGES.nameInvalid)
		},
	)

	it("memakai teks nama usaha untuk nama usaha", () => {
		expect(nameProblem("", BUSINESS_NAME_MESSAGES)).toBe(AUTH_MESSAGES.businessRequired)
		expect(nameProblem("K", BUSINESS_NAME_MESSAGES)).toBe(AUTH_MESSAGES.businessTooShort)
		expect(nameProblem("k".repeat(81), BUSINESS_NAME_MESSAGES)).toBe(AUTH_MESSAGES.businessTooLong)
		expect(nameProblem("Kopi\u0000", BUSINESS_NAME_MESSAGES)).toBe(AUTH_MESSAGES.businessInvalid)
	})
})

describe("emailProblem", () => {
	it("menerima email biasa dan memangkas spasi di tepi", () => {
		expect(emailProblem("rani@kopisenja.id")).toBeNull()
		expect(emailProblem("  rani@kopisenja.id \n")).toBeNull()
		expect(emailProblem("RANI@KOPISENJA.ID")).toBeNull()
	})

	it("menerima email tepat 254 karakter dan menolak 255", () => {
		expect(LONG_EMAIL).toHaveLength(254)
		expect(emailProblem(LONG_EMAIL)).toBeNull()
		expect(emailProblem(`x${LONG_EMAIL}`)).toBe(AUTH_MESSAGES.emailTooLong)
		expect(emailProblem("a".repeat(10_000))).toBe(AUTH_MESSAGES.emailTooLong)
	})

	it.each(["", "   "])("meminta email untuk %j", (email) => {
		expect(emailProblem(email)).toBe(AUTH_MESSAGES.emailRequired)
	})

	it.each(["rani", "rani@kopi", "räni@kopi.id", "rani@kópi.id", "rani@kopi.id.", "ra ni@kopi.id"])(
		"menolak format %j",
		(email) => {
			expect(emailProblem(email)).toBe(AUTH_MESSAGES.emailInvalid)
		},
	)
})

describe("newPasswordProblem", () => {
	it.each([12, 13, 64, 128])("menerima %i karakter", (length) => {
		expect(newPasswordProblem("k".repeat(length))).toBeNull()
	})

	it("menolak 11 karakter dan menerima 12 persis", () => {
		expect(newPasswordProblem("k".repeat(11))).toBe(AUTH_MESSAGES.passwordTooShort)
		expect(newPasswordProblem("k".repeat(12))).toBeNull()
	})

	it("menolak 129 karakter dan 10.000 karakter", () => {
		expect(newPasswordProblem("k".repeat(129))).toBe(AUTH_MESSAGES.passwordTooLong)
		expect(newPasswordProblem("k".repeat(10_000))).toBe(AUTH_MESSAGES.passwordTooLong)
	})

	it("menghitung emoji sebagai satu karakter", () => {
		expect(newPasswordProblem("😀".repeat(11))).toBe(AUTH_MESSAGES.passwordTooShort)
		expect(newPasswordProblem("😀".repeat(12))).toBeNull()
		expect(newPasswordProblem("😀".repeat(128))).toBeNull()
		expect(newPasswordProblem("😀".repeat(129))).toBe(AUTH_MESSAGES.passwordTooLong)
	})

	it.each(["", " ", " ".repeat(12), "\n".repeat(20)])("meminta kata sandi untuk %j", (password) => {
		expect(newPasswordProblem(password)).toBe(AUTH_MESSAGES.passwordRequired)
	})

	it("tidak memangkas spasi di tepi kata sandi", () => {
		expect(newPasswordProblem(`${" ".repeat(6)}abcdef`)).toBeNull()
	})
})

describe("existingPasswordProblem", () => {
	it("hanya meminta kata sandi terisi tanpa memeriksa panjang", () => {
		expect(existingPasswordProblem("x")).toBeNull()
		expect(existingPasswordProblem("k".repeat(10_000))).toBeNull()
		expect(existingPasswordProblem("")).toBe(AUTH_MESSAGES.passwordRequired)
		expect(existingPasswordProblem("   ")).toBe(AUTH_MESSAGES.passwordRequired)
	})
})

describe("skema zod", () => {
	it("membawa pesan ke isu pertama", () => {
		const result = personNameSchema.safeParse("A")
		expect(result.success).toBe(false)
		expect(result.error?.issues[0]?.message).toBe(AUTH_MESSAGES.nameTooShort)
	})

	it("menerima nilai yang valid tanpa mengubahnya", () => {
		expect(personNameSchema.parse("Rani")).toBe("Rani")
		expect(businessNameSchema.parse("Kopi Senja")).toBe("Kopi Senja")
		expect(emailSchema.parse("rani@kopisenja.id")).toBe("rani@kopisenja.id")
		expect(newPasswordSchema.parse("k".repeat(12))).toBe("k".repeat(12))
		expect(existingPasswordSchema.parse("a")).toBe("a")
	})

	it("menolak nama usaha 1 huruf", () => {
		expect(businessNameSchema.safeParse("K").success).toBe(false)
	})

	it("menolak nilai bukan teks", () => {
		expect(emailSchema.safeParse(undefined).success).toBe(false)
		expect(newPasswordSchema.safeParse(12).success).toBe(false)
	})

	it("hanya menerima persetujuan yang dicentang", () => {
		expect(agreementSchema.safeParse(true).success).toBe(true)
		const rejected = agreementSchema.safeParse(false)
		expect(rejected.success).toBe(false)
		expect(rejected.error?.issues[0]?.message).toBe(AUTH_MESSAGES.agreementRequired)
	})
})

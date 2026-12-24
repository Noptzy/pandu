import { describe, expect, it } from "vitest"
import { codePointLength, EMAIL_MAX_LENGTH, isEmailFormatValid } from "../email-rules.ts"

const LABEL_63 = "b".repeat(63)

describe("isEmailFormatValid", () => {
	it.each([
		"rani@kopisenja.id",
		"a@b.co",
		"user+tag@sub.example.com",
		"o'brien@warung.id",
		"RANI@KOPISENJA.ID",
		"a_b-c@x-y.id",
		`${"a".repeat(64)}@kopi.id`,
		`rani@${LABEL_63}.id`,
		"nama.belakang@kopi.co.id",
	])("menerima %s", (email) => {
		expect(isEmailFormatValid(email)).toBe(true)
	})

	it.each([
		"",
		"tanpa-at",
		"@kopi.id",
		"rani@",
		"rani@kopi",
		"rani@kopi.c",
		"rani@kopi.123",
		".rani@kopi.id",
		"rani.@kopi.id",
		"ra..ni@kopi.id",
		"räni@kopi.id",
		"rani@kópi.id",
		"rani@-kopi.id",
		"rani@kopi-.id",
		"rani@kopi..id",
		"ra ni@kopi.id",
		"rani@kopi.id ",
		"rani@@kopi.id",
		"a@b@c.co",
		"😀@kopi.id",
		`${"a".repeat(65)}@kopi.id`,
		`rani@${"b".repeat(64)}.id`,
	])("menolak %j", (email) => {
		expect(isEmailFormatValid(email)).toBe(false)
	})
})

describe("codePointLength", () => {
	it("menghitung emoji sebagai satu karakter seperti server", () => {
		expect(codePointLength("😀")).toBe(1)
		expect(codePointLength("😀".repeat(12))).toBe(12)
		expect(codePointLength("")).toBe(0)
	})

	it("memakai batas email 254", () => {
		expect(EMAIL_MAX_LENGTH).toBe(254)
	})
})

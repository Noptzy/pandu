import { describe, expect, it } from "vitest"
import {
	ACCOUNT_FIELDS,
	accountSchema,
	BUSINESS_FIELDS,
	businessSchema,
	EMPTY_ACCOUNT,
	EMPTY_BUSINESS,
	toRegisterPayload,
} from "../register-schema.ts"

const VALID_ACCOUNT = { name: "Rani Lestari", email: "rani@kopisenja.id", password: "k".repeat(12) }

describe("accountSchema", () => {
	it("menerima akun yang lengkap", () => {
		expect(accountSchema.safeParse(VALID_ACCOUNT).success).toBe(true)
	})

	it("melaporkan setiap kolom yang salah pada kolomnya sendiri", () => {
		const result = accountSchema.safeParse({ name: "R", email: "x", password: "pendek" })
		const fields = result.error?.issues.map((issue) => issue.path[0])
		expect(fields).toEqual(["name", "email", "password"])
	})

	it("menolak kata sandi 11 dan 129 karakter", () => {
		expect(accountSchema.safeParse({ ...VALID_ACCOUNT, password: "k".repeat(11) }).success).toBe(
			false,
		)
		expect(accountSchema.safeParse({ ...VALID_ACCOUNT, password: "k".repeat(129) }).success).toBe(
			false,
		)
		expect(accountSchema.safeParse({ ...VALID_ACCOUNT, password: "k".repeat(128) }).success).toBe(
			true,
		)
	})

	it("menolak isian awal yang kosong", () => {
		expect(accountSchema.safeParse(EMPTY_ACCOUNT).success).toBe(false)
	})
})

describe("businessSchema", () => {
	it("menerima nama usaha dan persetujuan", () => {
		expect(businessSchema.safeParse({ businessName: "Kopi Senja", agreed: true }).success).toBe(
			true,
		)
	})

	it("menolak nama usaha 1 huruf dan persetujuan yang belum dicentang", () => {
		const result = businessSchema.safeParse({ businessName: "K", agreed: false })
		expect(result.error?.issues.map((issue) => issue.path[0])).toEqual(["businessName", "agreed"])
	})

	it("menolak nama usaha 10.000 karakter", () => {
		expect(
			businessSchema.safeParse({ businessName: "k".repeat(10_000), agreed: true }).success,
		).toBe(false)
	})

	it("mulai dengan persetujuan yang belum dicentang", () => {
		expect(EMPTY_BUSINESS).toEqual({ businessName: "", agreed: false })
	})
})

describe("toRegisterPayload", () => {
	it("memangkas nama, email, dan nama usaha tetapi tidak kata sandi", () => {
		expect(
			toRegisterPayload(
				{ name: "  Rani  ", email: " rani@kopi.id ", password: " rahasia panjang " },
				{ businessName: "  Kopi Senja ", agreed: true },
			),
		).toEqual({
			name: "Rani",
			email: "rani@kopi.id",
			password: " rahasia panjang ",
			businessName: "Kopi Senja",
		})
	})

	it("tidak mengirim persetujuan ke server", () => {
		const payload = toRegisterPayload(VALID_ACCOUNT, { businessName: "Kopi", agreed: true })
		expect(Object.keys(payload).sort()).toEqual(["businessName", "email", "name", "password"])
	})

	it("memisahkan kolom langkah akun dan langkah usaha", () => {
		expect(ACCOUNT_FIELDS).toEqual(["name", "email", "password"])
		expect(BUSINESS_FIELDS).toEqual(["businessName", "agreed"])
	})
})

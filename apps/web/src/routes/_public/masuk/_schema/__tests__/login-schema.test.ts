import { describe, expect, it } from "vitest"
import { EMPTY_LOGIN, loginSchema, toLoginPayload } from "../login-schema.ts"

const valid = { email: "rani@kopi.id", password: "a" }

describe("loginSchema", () => {
	it("menerima email yang valid walau berspasi dan berhuruf besar", () => {
		expect(loginSchema.safeParse({ ...valid, email: "  RANI@Kopisenja.ID " }).success).toBe(true)
	})

	it.each(["", "   ", "rani", "räni@kopi.id", "a".repeat(10_000)])("menolak email %j", (email) => {
		expect(loginSchema.safeParse({ ...valid, email }).success).toBe(false)
	})

	it("tidak memeriksa panjang kata sandi saat masuk", () => {
		expect(loginSchema.safeParse(valid).success).toBe(true)
		expect(loginSchema.safeParse({ ...valid, password: "x".repeat(10_000) }).success).toBe(true)
	})

	it.each(["", "     "])("menolak kata sandi kosong %j", (password) => {
		expect(loginSchema.safeParse({ ...valid, password }).success).toBe(false)
	})

	it("menolak isian kosong dan badan tanpa kolom", () => {
		expect(loginSchema.safeParse(EMPTY_LOGIN).success).toBe(false)
		expect(loginSchema.safeParse({}).success).toBe(false)
	})
})

describe("toLoginPayload", () => {
	it("memangkas email tetapi tidak menyentuh kata sandi", () => {
		expect(toLoginPayload({ email: "  rani@kopi.id \n", password: " rahasia panjang " })).toEqual({
			email: "rani@kopi.id",
			password: " rahasia panjang ",
		})
	})
})

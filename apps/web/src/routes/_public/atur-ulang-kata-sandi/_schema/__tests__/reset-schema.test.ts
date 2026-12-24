import { describe, expect, it } from "vitest"
import { EMPTY_RESET, RESET_FIELDS, resetSchema } from "../reset-schema.ts"

function errorOf(password: string): string | undefined {
	return resetSchema.safeParse({ password }).error?.issues[0]?.message
}

describe("resetSchema", () => {
	it.each(["a".repeat(12), "a".repeat(128), "kata sandi dengan spasi", "🔒".repeat(12)])(
		"menerima kata sandi yang sah: %s",
		(password) => {
			expect(errorOf(password)).toBeUndefined()
		},
	)

	it.each(["", " ".repeat(20)])("meminta kata sandi saat kosong: %j", (password) => {
		expect(errorOf(password)).toBe("Tulis kata sandimu dulu.")
	})

	it("menolak yang terlalu pendek, dihitung per karakter", () => {
		expect(errorOf("a".repeat(11))).toBe("Kata sandi minimal 12 karakter.")
		expect(errorOf("🔒".repeat(11))).toBe("Kata sandi minimal 12 karakter.")
	})

	it("menolak yang terlalu panjang", () => {
		expect(errorOf("a".repeat(129))).toBe("Kata sandi terlalu panjang, paling banyak 128 karakter.")
	})

	it("hanya punya satu isian kosong", () => {
		expect(RESET_FIELDS).toEqual(["password"])
		expect(EMPTY_RESET).toEqual({ password: "" })
	})
})

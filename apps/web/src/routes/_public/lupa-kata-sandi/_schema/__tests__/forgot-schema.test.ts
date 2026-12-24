import { describe, expect, it } from "vitest"
import { FORGOT_FIELDS, forgotSchema } from "../forgot-schema.ts"

function errorOf(email: string): string | undefined {
	return forgotSchema.safeParse({ email }).error?.issues[0]?.message
}

describe("forgotSchema", () => {
	it("menerima alamat email yang wajar, juga dengan spasi di tepinya", () => {
		expect(errorOf("rani@kopisenja.id")).toBeUndefined()
		expect(errorOf("  rani@kopisenja.id  ")).toBeUndefined()
	})

	it.each(["", "   "])("meminta email saat kosong: %j", (value) => {
		expect(errorOf(value)).toBe("Tulis emailmu dulu.")
	})

	it.each(["rani", "rani@", "@kopi.id", "rani@kopi", "ra ni@kopi.id", "😀@kopi.id"])(
		"menolak bentuk yang salah: %s",
		(value) => {
			expect(errorOf(value)).toBe("Tulis email dengan format nama@domain.id")
		},
	)

	it("menolak email yang terlalu panjang", () => {
		expect(errorOf(`${"a".repeat(260)}@kopi.id`)).toBe(
			"Email terlalu panjang. Pakai email yang lebih pendek.",
		)
	})

	it("hanya punya satu isian", () => {
		expect(FORGOT_FIELDS).toEqual(["email"])
	})
})

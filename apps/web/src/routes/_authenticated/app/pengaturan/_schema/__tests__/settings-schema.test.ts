import { describe, expect, it } from "vitest"
import {
	DELETE_FIELDS,
	deleteSchema,
	EMPTY_DELETE,
	matchesBusinessName,
	PROFILE_FIELDS,
	profileSchema,
} from "../settings-schema.ts"

function errorOf(name: string): string | undefined {
	return profileSchema.safeParse({ name }).error?.issues[0]?.message
}

describe("profileSchema", () => {
	it("menerima nama usaha yang wajar", () => {
		expect(errorOf("Kopi Senja")).toBeUndefined()
		expect(errorOf("Kedai 88 ☕")).toBeUndefined()
	})

	it.each([
		["   ", "Tulis nama usahamu dulu."],
		["K", "Nama usaha minimal 2 huruf."],
		["1234", "Nama usaha minimal 2 huruf."],
		["k".repeat(81), "Nama usaha terlalu panjang, paling banyak 80 karakter."],
		["Kopi\u0007", "Nama usaha berisi karakter yang tidak bisa dipakai."],
	])("menolak %j", (name, message) => {
		expect(errorOf(name)).toBe(message)
	})
})

describe("matchesBusinessName", () => {
	it("menerima ketikan yang sama, spasi tepi diabaikan", () => {
		expect(matchesBusinessName("Kopi Senja", "Kopi Senja")).toBe(true)
		expect(matchesBusinessName("  Kopi Senja  ", "Kopi Senja")).toBe(true)
	})

	it.each(["", "kopi senja", "Kopi Senj", "Kopi  Senja", "Kopi Senja!"])("menolak %j", (typed) => {
		expect(matchesBusinessName(typed, "Kopi Senja")).toBe(false)
	})

	it("tidak pernah cocok saat nama usahanya belum termuat", () => {
		expect(matchesBusinessName("", "")).toBe(false)
	})
})

describe("delete form shape", () => {
	it("punya satu isian teks", () => {
		expect(DELETE_FIELDS).toEqual(["confirmName"])
		expect(PROFILE_FIELDS).toEqual(["name"])
		expect(deleteSchema.safeParse(EMPTY_DELETE).success).toBe(true)
		expect(deleteSchema.safeParse({ confirmName: null }).success).toBe(false)
	})
})

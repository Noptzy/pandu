import { describe, expect, it } from "vitest"
import { parseWhole, wholeBetween } from "../whole-number.ts"

describe("parseWhole", () => {
	it.each([
		["0", 0],
		["18000", 18000],
		[" 18.000 ", 18000],
		["1.000.000", 1000000],
	])("membaca %s", (text, value) => expect(parseWhole(text)).toBe(value))

	it.each(["", " ", "-1", "1,5", "1.5", "18.00", "Rp2000", "1e5"])("menolak %s", (text) => {
		expect(parseWhole(text)).toBeNull()
	})
})

describe("wholeBetween", () => {
	const schema = wholeBetween(1, 10, "salah")

	it("menerima batas bawah dan atas", () => {
		expect(schema.safeParse("1").success).toBe(true)
		expect(schema.safeParse("10").success).toBe(true)
	})

	it("menolak di luar batas dengan pesan", () => {
		expect(schema.safeParse("0").error?.issues[0]?.message).toBe("salah")
		expect(schema.safeParse("11").success).toBe(false)
	})
})

import { describe, expect, it } from "vitest"
import { parseCustomers, parseFnbType, parsePriceRange, parseStage } from "../answer-parsers.ts"

describe("answer parsers", () => {
	it("accepts every known value and returns it unchanged", () => {
		expect(parseStage("cabang")).toBe("cabang")
		expect(parseFnbType("online")).toBe("online")
		expect(parsePriceRange("premium")).toBe("premium")
	})

	it.each(["", " baru", "BARU", "__proto__", "constructor", "toString"])(
		"rejects the unknown word %j",
		(value) => {
			expect(parseStage(value)).toBeNull()
			expect(parseFnbType(value)).toBeNull()
			expect(parsePriceRange(value)).toBeNull()
		},
	)

	it("keeps the known customers in order and drops the rest", () => {
		expect(parseCustomers(["keluarga", "bukan", "mahasiswa", ""])).toEqual([
			"keluarga",
			"mahasiswa",
		])
	})

	it("returns an empty list for an empty or hostile list", () => {
		expect(parseCustomers([])).toEqual([])
		expect(parseCustomers(["<script>", "Mahasiswa"])).toEqual([])
	})
})

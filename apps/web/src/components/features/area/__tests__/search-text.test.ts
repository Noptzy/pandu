import { describe, expect, it } from "vitest"
import { matchesSearch, normalizeSearch } from "../search-text.ts"

describe("normalizeSearch", () => {
	it("mengabaikan huruf besar kecil dan spasi tepi", () => {
		expect(normalizeSearch("  CoBlong \t")).toBe("coblong")
	})

	it("merapatkan spasi di tengah", () => {
		expect(normalizeSearch("Bandung    Kulon")).toBe("bandung kulon")
	})

	it("membuang aksen ringan", () => {
		expect(normalizeSearch("Cibéunyíng")).toBe("cibeunying")
		expect(normalizeSearch("e\u0301")).toBe("e")
	})

	it("mengubah teks hanya spasi menjadi kosong", () => {
		expect(normalizeSearch(" \n\t ")).toBe("")
	})

	it("menjaga emoji dan huruf non-Latin tetap utuh", () => {
		expect(normalizeSearch("☕ 日本")).toBe("☕ 日本")
	})
})

describe("matchesSearch", () => {
	it("cocok dengan semua nama saat pencarian kosong", () => {
		expect(matchesSearch("Coblong", "")).toBe(true)
	})

	it("cocok pada sebagian nama di mana pun", () => {
		expect(matchesSearch("Cibeunying Kidul", "beunying")).toBe(true)
		expect(matchesSearch("Cibeunying Kidul", "kidul")).toBe(true)
		expect(matchesSearch("Cibeunying Kidul", "lengkong")).toBe(false)
	})

	it("memperlakukan % dan _ sebagai huruf biasa", () => {
		expect(matchesSearch("Coblong", "%")).toBe(false)
		expect(matchesSearch("Coblong", "_")).toBe(false)
		expect(matchesSearch("Co_blong", "_")).toBe(true)
	})

	it("tidak menafsirkan tanda regex", () => {
		expect(matchesSearch("Coblong", ".*")).toBe(false)
		expect(matchesSearch("Coblong", "(")).toBe(false)
	})

	it("tidak macet pada teks 5000 karakter", () => {
		expect(matchesSearch("Coblong", normalizeSearch("a".repeat(5000)))).toBe(false)
	})
})

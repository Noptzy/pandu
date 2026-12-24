import { describe, expect, it } from "vitest"
import { passwordLevel, passwordWords } from "../password-strength.ts"

describe("passwordLevel", () => {
	it.each([
		["", 0],
		["pendek", 1],
		["hurufsajadua", 2],
		["123456789012", 2],
		["hurufdanangka1", 3],
		["enam belas huruf", 3],
	])("%j bernilai %i", (password, level) => {
		expect(passwordLevel(password)).toBe(level)
	})

	it("menghitung emoji sebagai satu karakter seperti server", () => {
		expect(passwordLevel("🍜".repeat(11))).toBe(1)
		expect(passwordLevel("🍜".repeat(12))).toBe(2)
	})
})

describe("passwordWords", () => {
	it("menyebut sisa karakter yang kurang", () => {
		expect(passwordWords("")).toBe("Minimal 12 karakter")
		expect(passwordWords("sepuluhhrf")).toBe("Kurang 2 karakter lagi")
	})

	it("memuji hanya kata sandi yang kuat", () => {
		expect(passwordWords("hurufsajadua")).toBe("Cukup, lebih kuat kalau ada angka")
		expect(passwordWords("hurufdanangka1")).toBe("Kuat")
	})
})

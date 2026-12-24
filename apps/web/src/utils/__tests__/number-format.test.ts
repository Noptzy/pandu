import { describe, expect, it } from "vitest"
import {
	formatDecimal,
	formatThousands,
	formatThousandsWords,
	formatWhole,
	NO_VALUE,
} from "../number-format.ts"

const UNKNOWN_VALUES = [
	Number.NaN,
	Number.POSITIVE_INFINITY,
	Number.NEGATIVE_INFINITY,
	null as unknown as number,
	undefined as unknown as number,
]

describe("formatDecimal", () => {
	it("memakai koma desimal Indonesia dengan satu angka di belakang koma", () => {
		expect(formatDecimal(16.55)).toBe("16,6")
		expect(formatDecimal(7.19)).toBe("7,2")
		expect(formatDecimal(0)).toBe("0")
	})

	it("memberi pemisah ribuan pada angka ekstrem", () => {
		expect(formatDecimal(1234567.89)).toBe("1.234.567,9")
	})
})

describe("formatWhole", () => {
	it("membulatkan dan memberi pemisah ribuan", () => {
		expect(formatWhole(133548)).toBe("133.548")
		expect(formatWhole(0.4)).toBe("0")
		expect(formatWhole(-5)).toBe("-5")
	})

	it("menulis nol sebagai nol yang sah", () => {
		expect(formatWhole(0)).toBe("0")
	})
})

describe("formatThousands", () => {
	it("menyingkat ribuan menjadi rb", () => {
		expect(formatThousands(96890)).toBe("97 rb")
		expect(formatThousands(1000)).toBe("1 rb")
	})

	it("menulis angka kecil apa adanya agar tidak menjadi 0 rb", () => {
		expect(formatThousands(300)).toBe("300")
		expect(formatThousands(0)).toBe("0")
	})

	it("menahan angka negatif di nol", () => {
		expect(formatThousands(-1)).toBe("0")
	})

	it("menangani jutaan", () => {
		expect(formatThousands(2_500_000)).toBe("2.500 rb")
	})
})

describe("formatThousandsWords", () => {
	it("menulis ribu dengan kata lengkap", () => {
		expect(formatThousandsWords(96890)).toBe("97 ribu")
		expect(formatThousandsWords(500)).toBe("500")
	})
})

describe("nilai yang tidak diketahui", () => {
	it.each([
		["formatDecimal", formatDecimal],
		["formatWhole", formatWhole],
		["formatThousands", formatThousands],
		["formatThousandsWords", formatThousandsWords],
	])("%s menulis tanda strip, bukan nol", (_name, format) => {
		for (const value of UNKNOWN_VALUES) expect(format(value)).toBe(NO_VALUE)
	})

	it("memakai tanda strip biasa", () => {
		expect(NO_VALUE).toBe("-")
	})
})

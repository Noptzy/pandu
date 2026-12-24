import { describe, expect, it } from "vitest"
import { petaSearchSchema } from "../peta-search.ts"

describe("petaSearchSchema", () => {
	it("menerima pencarian kosong", () => {
		expect(petaSearchSchema.parse({})).toEqual({})
	})

	it("menerima mode dan kecamatan yang sah, termasuk nomor 0", () => {
		expect(petaSearchSchema.parse({ mode: "makan", area: 0 })).toEqual({ mode: "makan", area: 0 })
		expect(petaSearchSchema.parse({ mode: "sebaran", area: 29 })).toEqual({
			mode: "sebaran",
			area: 29,
		})
	})

	it("membuang mode yang tidak dikenal tanpa melempar galat", () => {
		for (const mode of ["", "gelap", 3, null, ["kopi"], { a: 1 }]) {
			expect(petaSearchSchema.parse({ mode }).mode).toBeUndefined()
		}
	})

	it("membuang nomor kecamatan yang bukan bilangan bulat tak negatif", () => {
		for (const area of [-1, 1.5, "abc", "3", Number.NaN, Number.POSITIVE_INFINITY, null, [1]]) {
			expect(petaSearchSchema.parse({ area }).area).toBeUndefined()
		}
	})

	it("menjaga pertanyaan dari halaman depan dan membuang kunci asing", () => {
		const parsed = petaSearchSchema.parse({ tanya: "kopi dekat kampus", sembarang: "x" })
		expect(parsed).toEqual({ tanya: "kopi dekat kampus" })
	})

	it("membuang pertanyaan yang bukan teks", () => {
		expect(petaSearchSchema.parse({ tanya: 5 }).tanya).toBeUndefined()
	})
})

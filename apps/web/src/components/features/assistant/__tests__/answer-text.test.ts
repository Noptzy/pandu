import { describe, expect, it } from "vitest"
import { countWords, plainAnswer, toParagraphs } from "../answer-text.ts"

const TEXT = "Dari ketiganya, **Coblong** paling cocok.\n\nPersaingannya padat."

describe("toParagraphs", () => {
	it("memisahkan paragraf dan menandai bagian tebal", () => {
		const [first, second] = toParagraphs(TEXT, null)
		expect(first?.segments.map((segment) => [segment.text, segment.strong])).toEqual([
			["Dari ketiganya, ", false],
			["Coblong", true],
			[" paling cocok.", false],
		])
		expect(second?.segments[0]?.text).toBe("Persaingannya padat.")
	})

	it("menampilkan kata sedikit demi sedikit tanpa paragraf kosong", () => {
		expect(toParagraphs(TEXT, 0)).toEqual([])
		const shown = toParagraphs(TEXT, 3)
		expect(shown).toHaveLength(1)
		expect(shown[0]?.segments.map((segment) => segment.text).join("")).toBe(
			"Dari ketiganya, Coblong",
		)
	})

	it("menampilkan semuanya saat jumlah katanya tercapai", () => {
		expect(toParagraphs(TEXT, countWords(TEXT))).toEqual(toParagraphs(TEXT, null))
	})

	it("memperlakukan HTML sebagai teks dan aman untuk isi kosong", () => {
		expect(toParagraphs("<b>x</b>", null)[0]?.segments[0]?.text).toBe("<b>x</b>")
		expect(toParagraphs(" \n ", null)).toEqual([])
	})
})

describe("plainAnswer", () => {
	it("menyalin tanpa tanda bintang", () => {
		expect(plainAnswer(TEXT)).toBe("Dari ketiganya, Coblong paling cocok.\n\nPersaingannya padat.")
	})
})

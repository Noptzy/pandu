import { describe, expect, it } from "vitest"
import { DATA_SOURCES, FAQ_ITEMS } from "../faq-items.ts"

describe("FAQ_ITEMS", () => {
	it("holds the five questions of the design in order", () => {
		expect(FAQ_ITEMS.map((item) => item.question)).toEqual([
			"Perlu akun untuk melihat peta?",
			"Seberapa bisa dipercaya skornya?",
			"Belum pernah catat penjualan, bisa pakai?",
			"Apakah asisten bisa mengubah dataku sendiri?",
			"Kenapa gratis?",
		])
	})

	it("gives every item text for both question and answer", () => {
		for (const item of FAQ_ITEMS) {
			expect(item.question.trim().length).toBeGreaterThan(0)
			expect(item.answer.trim().length).toBeGreaterThan(0)
		}
	})

	it("never repeats an id and keeps ids kebab-case", () => {
		const ids = FAQ_ITEMS.map((item) => item.id)
		expect(new Set(ids).size).toBe(ids.length)
		for (const id of ids) {
			expect(id).toMatch(/^[a-z]+(-[a-z]+)*$/)
		}
	})

	it("writes plain copy without exclamation marks or stray spaces", () => {
		for (const item of FAQ_ITEMS) {
			for (const text of [item.question, item.answer]) {
				expect(text).not.toContain("!")
				expect(text).toBe(text.trim())
				expect(text).not.toContain("  ")
			}
		}
	})

	it("ends questions with a question mark and answers with a period", () => {
		for (const item of FAQ_ITEMS) {
			expect(item.question.endsWith("?")).toBe(true)
			expect(item.answer.endsWith(".")).toBe(true)
		}
	})

	it("names every data source once", () => {
		const ids = DATA_SOURCES.map((source) => source.id)
		expect(new Set(ids).size).toBe(ids.length)
		expect(DATA_SOURCES.map((source) => source.text).join(" ")).toContain("OpenStreetMap")
	})
})

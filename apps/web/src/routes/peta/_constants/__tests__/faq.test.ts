import { describe, expect, it } from "vitest"
import { METHOD_FAQ } from "../faq.ts"

describe("METHOD_FAQ", () => {
	it("holds the four questions of the prototype drawer in order", () => {
		expect(METHOD_FAQ.map((item) => item.question)).toEqual([
			"Perlu akun untuk melihat peta?",
			"Seberapa bisa dipercaya skornya?",
			"Usahaku sudah jalan, PANDU masih berguna?",
			"Bisa dibuka di HP?",
		])
	})

	it("gives every item text for both question and answer", () => {
		for (const item of METHOD_FAQ) {
			expect(item.question.trim().length).toBeGreaterThan(0)
			expect(item.answer.trim().length).toBeGreaterThan(0)
		}
	})

	it("never repeats an id and keeps ids kebab-case", () => {
		const ids = METHOD_FAQ.map((item) => item.id)
		expect(new Set(ids).size).toBe(ids.length)
		for (const id of ids) {
			expect(id).toMatch(/^[a-z]+(-[a-z]+)*$/)
		}
	})

	it("writes plain copy without exclamation marks, stray spaces or jargon", () => {
		for (const item of METHOD_FAQ) {
			for (const text of [item.question, item.answer]) {
				expect(text).not.toContain("!")
				expect(text).toBe(text.trim())
				expect(text).not.toContain("  ")
				expect(text).not.toMatch(/SAW|OSM|API|JSON/)
			}
		}
	})

	it("ends questions with a question mark and answers with a period", () => {
		for (const item of METHOD_FAQ) {
			expect(item.question.endsWith("?")).toBe(true)
			expect(item.answer.endsWith(".")).toBe(true)
		}
	})

	it("tells people that viewing the map needs no account but saving does", () => {
		const account = METHOD_FAQ.find((item) => item.id === "akun")
		expect(account?.answer).toMatch(/^Tidak\./)
		expect(account?.answer).toContain("menyimpan incaran")
	})

	it("says how the drawer behaves on a phone", () => {
		const phone = METHOD_FAQ.find((item) => item.id === "hp")
		expect(phone?.answer).toContain("dari bawah layar")
	})
})

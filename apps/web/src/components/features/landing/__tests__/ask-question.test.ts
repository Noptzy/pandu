import { describe, expect, it } from "vitest"
import { ASK_MAX_LENGTH, normalizeQuestion } from "../ask-question.ts"

describe("normalizeQuestion", () => {
	it("memakai batas 300 karakter seperti prototipe", () => {
		expect(ASK_MAX_LENGTH).toBe(300)
	})

	it("mengembalikan kosong untuk teks kosong", () => {
		expect(normalizeQuestion("")).toBe("")
	})

	it("mengembalikan kosong untuk spasi, tab, dan baris baru saja", () => {
		expect(normalizeQuestion("   \t\n  ")).toBe("")
	})

	it("memangkas spasi di kedua ujung dan menjaga spasi di dalam", () => {
		expect(normalizeQuestion("  kedai   kopi \n")).toBe("kedai   kopi")
	})

	it("membiarkan teks tepat 300 karakter", () => {
		const text = "a".repeat(300)
		expect(normalizeQuestion(text)).toBe(text)
	})

	it("memotong teks lebih dari 300 karakter", () => {
		expect(normalizeQuestion("a".repeat(301))).toHaveLength(300)
		expect(normalizeQuestion("b".repeat(5000))).toHaveLength(300)
	})

	it("memangkas lagi spasi yang tersisa di ujung potongan", () => {
		const text = `${"a".repeat(299)} bbb`
		expect(normalizeQuestion(text)).toBe("a".repeat(299))
	})

	it("memotong sebelum memangkas spasi di awal", () => {
		expect(normalizeQuestion(`   ${"a".repeat(400)}`)).toHaveLength(300)
	})

	it("menjaga karakter khusus apa adanya", () => {
		const text = `kopi & susu? 100% #1 "a" <b> / \\ + = ~ é 🍜`
		expect(normalizeQuestion(text)).toBe(text)
	})
})

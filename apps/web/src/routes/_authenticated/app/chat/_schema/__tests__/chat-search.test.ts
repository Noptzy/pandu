import { describe, expect, it } from "vitest"
import { chatSearchSchema } from "../chat-search.ts"

describe("chatSearchSchema", () => {
	it("menerima pertanyaan yang diteruskan", () => {
		expect(chatSearchSchema.parse({ tanya: "Susun produksi" })).toEqual({ tanya: "Susun produksi" })
	})

	it("mengabaikan nilai yang bukan teks dan kunci asing", () => {
		expect(chatSearchSchema.parse({ tanya: 12, lain: "x" })).toEqual({ tanya: undefined })
		expect(chatSearchSchema.parse({})).toEqual({})
	})
})

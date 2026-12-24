import { describe, expect, it } from "vitest"
import { importFileProblem, MAX_IMPORT_BYTES, toBase64 } from "../import-file.ts"

describe("importFileProblem", () => {
	it("menerima csv dan xlsx berhuruf besar", () => {
		expect(importFileProblem({ name: "a.CSV", size: 10 })).toBeNull()
		expect(importFileProblem({ name: "b.xlsx", size: MAX_IMPORT_BYTES })).toBeNull()
	})

	it.each([
		["foto.png", 10, "CSV atau Excel"],
		["lama.xls", 10, "CSV atau Excel"],
		["kosong.csv", 0, "tidak berisi"],
		["besar.csv", MAX_IMPORT_BYTES + 1, "terlalu besar"],
	])("menolak %s", (name, size, message) => {
		expect(importFileProblem({ name, size })).toContain(message)
	})
})

describe("toBase64", () => {
	it("menyandikan isi file termasuk huruf non-latin", async () => {
		const text = "tanggal,produk\n2026-12-16,Kopi Śusu ☕"
		const encoded = await toBase64(new Blob([text]))
		expect(Buffer.from(encoded, "base64").toString("utf8")).toBe(text)
	})

	it("menangani file besar tanpa meluap", async () => {
		const encoded = await toBase64(new Blob(["x".repeat(200_000)]))
		expect(Buffer.from(encoded, "base64")).toHaveLength(200_000)
	})
})

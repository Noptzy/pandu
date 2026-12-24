import { describe, expect, it } from "vitest"
import { confirmLabel, DELETE_COPY, deleteTitle } from "../settings-copy.ts"

describe("settings-copy", () => {
	it("menyebut nama usaha di judul dan label konfirmasi", () => {
		expect(deleteTitle("Kopi Senja")).toBe("Hapus Kopi Senja?")
		expect(confirmLabel("Kopi Senja")).toBe("Ketik Kopi Senja persis untuk memastikan")
	})

	it("memberi tahu terus terang bahwa akunnya ikut terhapus", () => {
		expect(DELETE_COPY.description).toContain("Akun")
		expect(DELETE_COPY.warning).toContain("Akunmu ikut terhapus")
		expect(DELETE_COPY.warning).toContain("Tidak bisa dibatalkan")
	})
})

import { describe, expect, it } from "vitest"
import * as copy from "../dashboard-copy.ts"

describe("teks halaman peta dashboard", () => {
	it("tidak memuat em dash dan tidak ada teks kosong", () => {
		const texts = JSON.stringify(Object.values(copy))
		expect(texts).not.toContain("—")
		expect(texts).not.toContain('""')
	})

	it("hanya menawarkan dua jenis usaha", () => {
		expect(copy.PROFILE_ITEMS.map((item) => item.id)).toEqual(["kopi", "makan"])
	})
})

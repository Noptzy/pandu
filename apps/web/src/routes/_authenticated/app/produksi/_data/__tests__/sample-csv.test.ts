import { describe, expect, it } from "vitest"
import { buildSampleCsv } from "../sample-csv.ts"

const NOW = new Date("2026-12-24T05:00:00Z")
const lines = (csv: string) => csv.trimEnd().split("\r\n")

describe("buildSampleCsv", () => {
	it("memakai kolom yang dibaca server dan menu pemilik", () => {
		const csv = lines(buildSampleCsv([{ name: "Seblak", price: 1000 }], NOW))
		expect(csv[0]).toBe("tanggal,produk,jumlah,pendapatan")
		expect(csv[1]).toBe("2026-12-23,Seblak,6,6000")
		expect(csv).toHaveLength(4)
	})

	it("memakai contoh saat menu kosong", () => {
		expect(buildSampleCsv([], NOW)).toContain("Es Kopi Susu")
	})

	it("mengutip koma dan tanda petik", () => {
		expect(buildSampleCsv([{ name: 'Nasi "A", pedas', price: 1 }], NOW)).toContain(
			'"Nasi ""A"", pedas"',
		)
	})

	it("melewati nama yang bisa dibaca sebagai rumus", () => {
		expect(buildSampleCsv([{ name: "=HYPERLINK(1)", price: 1 }], NOW)).not.toContain("HYPERLINK")
	})
})

import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { describe, expect, it } from "vitest"
import { profileRows } from "../profile-rows.ts"

function values(rows: { value: string }[]) {
	return rows.map((row) => row.value)
}

describe("profileRows", () => {
	it("menuliskan lima jawaban awal dengan kata yang sama seperti di ringkasan", () => {
		const rows = profileRows(SAVED_BUSINESS, "Kiaracondong")
		expect(rows).toHaveLength(5)
		expect(rows[0]).toMatchObject({ value: "Kiaracondong" })
		expect(values(rows).every((value) => value.length > 0)).toBe(true)
		expect(values(rows)).not.toContain("mahasiswa")
		expect(values(rows)).not.toContain("kopi")
	})

	it("menyebut yang belum diisi, bukan kode mentah atau kosong", () => {
		const empty = {
			...SAVED_BUSINESS,
			stage: null,
			fnbType: null,
			priceRange: null,
			customers: [],
		}
		expect(values(profileRows(empty, "Belum ada"))).toEqual([
			"Belum ada",
			"Belum diisi",
			"Belum diisi",
			"Belum dipilih",
			"Belum diisi",
		])
	})

	it("menyembunyikan nilai asing dari server", () => {
		const odd = {
			...SAVED_BUSINESS,
			stage: "???",
			fnbType: "kendaraan",
			customers: ["alien"],
		} as unknown as typeof SAVED_BUSINESS
		const shown = values(profileRows(odd, "x")).join("|")
		expect(shown).not.toMatch(/\?\?\?|kendaraan|alien/)
	})

	it("menggabungkan beberapa jenis pelanggan", () => {
		const two = { ...SAVED_BUSINESS, customers: ["mahasiswa", "keluarga"] }
		const shown = profileRows(two as typeof SAVED_BUSINESS, "x")[3]?.value
		expect(shown).toContain(", ")
	})
})

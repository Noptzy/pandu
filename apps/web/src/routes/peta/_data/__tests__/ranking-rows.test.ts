import { buildSummaries, pick } from "@web/test-utils/peta-fixtures.ts"
import { describe, expect, it } from "vitest"
import { buildRankingRows, filterRankingRows } from "../ranking-rows.ts"

const coffee = buildSummaries(30, "coffee")
const reversed = [...coffee].reverse()

describe("buildRankingRows", () => {
	it("mengurutkan kedai kopi dari peringkat 1 walau data datang terbalik", () => {
		const rows = buildRankingRows(reversed, "kopi")
		expect(rows.map((row) => row.rank)).toEqual(Array.from({ length: 30 }, (_, i) => i + 1))
		expect(rows[0]?.name).toBe("Kiaracondong")
	})

	it("mengurutkan warung makan menurut peringkat profilnya", () => {
		const rows = buildRankingRows(buildSummaries(30, "eatery"), "makan")
		expect(rows[0]?.rank).toBe(1)
		expect(rows[0]?.id).toBe(29)
	})

	it("mengurutkan kepadatan menurut peringkat kepadatan", () => {
		const rows = buildRankingRows(coffee, "sebaran")
		expect(rows.map((row) => row.rank)).toEqual(Array.from({ length: 30 }, (_, i) => i + 1))
		expect(rows[0]?.value).toBe("195")
		expect(rows[0]?.caption).toBe("86 usaha, 4,2 km²")
	})

	it("memakai vonis sebagai keterangan pada mode skor", () => {
		const row = buildRankingRows(coffee, "kopi")[0]
		expect(row?.caption).toBe("Potensial, 29 kafe")
		expect(row?.value).toBe("89")
		expect(row?.ramp).toBe(4)
	})

	it("mewarnai kepadatan dari peringkat kepadatan, bukan kelas skor", () => {
		const rows = buildRankingRows(coffee, "sebaran")
		expect(rows[0]?.ramp).toBe(4)
		expect(rows[29]?.ramp).toBe(0)
	})

	it("membuat label bacaan lengkap untuk pembaca layar", () => {
		expect(buildRankingRows(coffee, "kopi")[0]?.label).toBe(
			"Kiaracondong, peringkat 1, 89, Potensial, 29 kafe",
		)
	})

	it("menghitung restoran pada mode warung makan", () => {
		expect(buildRankingRows(buildSummaries(30, "eatery"), "makan")[0]?.caption).toBe(
			"Potensial, 74 restoran",
		)
	})

	it("menulis ribuan dengan titik, luas dengan koma, dan nol apa adanya", () => {
		const crowded = {
			...pick(coffee, 0),
			areaKm2: 12.96,
			counts: { cafe: 0, restaurant: 0, snack: 1_234, total: 1_234 },
		}
		expect(buildRankingRows([crowded], "kopi")[0]?.caption).toBe("Potensial, 0 kafe")
		expect(buildRankingRows([crowded], "sebaran")[0]?.caption).toBe("1.234 usaha, 13 km²")
	})

	it("mematahkan peringkat sama dengan nomor kecamatan", () => {
		const tied = [
			{ ...pick(coffee, 5), rank: 1, id: 9 },
			{ ...pick(coffee, 0), rank: 1, id: 2 },
		]
		expect(buildRankingRows(tied, "kopi").map((row) => row.id)).toEqual([2, 9])
	})

	it("menangani daftar kosong dan satu kecamatan", () => {
		expect(buildRankingRows([], "kopi")).toEqual([])
		expect(buildRankingRows(buildSummaries(1), "kopi")).toHaveLength(1)
	})

	it("tidak mengubah daftar masukan", () => {
		const before = reversed.map((summary) => summary.id)
		buildRankingRows(reversed, "kopi")
		expect(reversed.map((summary) => summary.id)).toEqual(before)
	})

	it("menyimpan nama sangat panjang apa adanya", () => {
		const long = { ...pick(coffee, 0), name: "K".repeat(200) }
		expect(buildRankingRows([long], "kopi")[0]?.name).toHaveLength(200)
	})
})

describe("filterRankingRows", () => {
	const rows = buildRankingRows(coffee, "kopi")

	it("mengembalikan semua baris untuk pencarian kosong atau hanya spasi", () => {
		expect(filterRankingRows(rows, "")).toHaveLength(30)
		expect(filterRankingRows(rows, "   ")).toHaveLength(30)
	})

	it("mencari tanpa beda huruf besar kecil dan spasi tepi", () => {
		expect(filterRankingRows(rows, "  COBLONG ").map((row) => row.name)).toEqual(["Coblong"])
	})

	it("menjaga urutan peringkat pada hasil saring", () => {
		expect(filterRankingRows(rows, "bandung").map((row) => row.rank)).toEqual([3, 13, 18, 28])
	})

	it("mengembalikan kosong bila tidak ada yang cocok", () => {
		expect(filterRankingRows(rows, "zzz")).toEqual([])
	})
})

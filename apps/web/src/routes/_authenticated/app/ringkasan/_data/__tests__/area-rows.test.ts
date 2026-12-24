import { watched } from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { COBLONG } from "@web/test-utils/api-fixtures.ts"
import { describe, expect, it } from "vitest"
import { areasTitle, ownAreaRow, watchlistRows } from "../area-rows.ts"

describe("ownAreaRow", () => {
	it("menyebut pesaing sesuai jenis usaha", () => {
		expect(ownAreaRow(COBLONG, 30, "coffee")).toMatchObject({
			title: "Coblong, lokasimu sekarang",
			detail: "Peringkat 12 dari 30, ada 223 kafe",
			isOwn: true,
			search: { area: 1, mode: "kopi" },
		})
		expect(ownAreaRow(COBLONG, 30, "eatery")).toMatchObject({
			detail: "Peringkat 12 dari 30, ada 475 restoran",
			search: { area: 1, mode: "makan" },
		})
	})
})

describe("watchlistRows", () => {
	it("menggabung jenis usaha dan catatan, tanpa koma sisa bila catatan kosong", () => {
		const [noted, blank] = watchlistRows([
			{ ...watched(1), note: " Dekat kampus " },
			{ ...watched(2), note: "  " },
		])
		expect(noted?.detail).toBe("Kedai kopi, dekat kampus")
		expect(blank?.detail).toBe("Kedai kopi")
	})

	it("menampilkan paling banyak lima", () => {
		expect(watchlistRows(Array.from({ length: 9 }, (_, index) => watched(index)))).toHaveLength(5)
	})
})

describe("areasTitle", () => {
	it.each([
		[0, false, "Area incaran"],
		[0, true, "Lokasimu"],
		[3, false, "3 area incaran"],
		[3, true, "Lokasimu dan 3 area incaran"],
	])("%i incaran, lokasi sendiri %s", (count, hasOwn, title) => {
		expect(areasTitle(count, hasOwn)).toBe(title)
	})
})

import { menuFormValues } from "@web/routes/_authenticated/app/produksi/_schema/menu.ts"
import { describe, expect, it } from "vitest"
import { menuReviewRows } from "../menu-review.ts"

const shownValue = (label: string, rows: ReturnType<typeof menuReviewRows>) =>
	rows.find((row) => row.label === label)?.value

describe("menuReviewRows", () => {
	it("merangkum isian sebelum disimpan", () => {
		const rows = menuReviewRows({
			...menuFormValues(null),
			name: " Seblak ",
			price: "18.000",
			cost: "7000",
			stock: "3",
		})
		expect(shownValue("Nama menu", rows)).toBe("Seblak")
		expect(shownValue("Harga jual", rows)).toBe("Rp18.000")
		expect(shownValue("Margin", rows)).toBe("61%")
		expect(shownValue("Stok", rows)).toBe("3 porsi")
	})

	it("tidak rusak saat isian kosong", () => {
		expect(shownValue("Margin", menuReviewRows(menuFormValues(null)))).toBe("0%")
	})
})

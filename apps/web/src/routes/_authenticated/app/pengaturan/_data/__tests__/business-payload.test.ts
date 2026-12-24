import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { describe, expect, it } from "vitest"
import { toBusinessPayload } from "../business-payload.ts"

describe("toBusinessPayload", () => {
	it("menyimpan semua jawaban dan hanya mengganti nama yang sudah dirapikan", () => {
		expect(toBusinessPayload(SAVED_BUSINESS, "  Kopi Pagi  ")).toEqual({
			name: "Kopi Pagi",
			stage: "jalan",
			areaId: 15,
			fnbType: "kopi",
			customers: ["mahasiswa"],
			priceRange: "menengah",
		})
	})

	it("mengirim null saat kecamatannya belum dipilih", () => {
		const { areaId: _unused, ...withoutArea } = SAVED_BUSINESS
		expect(toBusinessPayload(withoutArea, "Kopi")?.areaId).toBeNull()
		expect(toBusinessPayload({ ...SAVED_BUSINESS, areaId: 0 }, "Kopi")?.areaId).toBe(0)
	})

	it.each(["stage", "fnbType", "priceRange"] as const)(
		"tidak mengarang jawaban saat %s belum ada",
		(key) => {
			expect(toBusinessPayload({ ...SAVED_BUSINESS, [key]: null }, "Kopi")).toBeNull()
		},
	)
})

import { AREA_PROFILE } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import {
	CUSTOMER_OPTIONS,
	FNB_OPTIONS,
	PRICE_OPTIONS,
	STAGE_OPTIONS,
	STAGE_SUMMARY,
} from "../welcome-options.ts"
import { CUSTOMER, FNB_TYPE, PRICE_RANGE, STAGE } from "../welcome-values.ts"

function values(options: readonly { value: string }[]): string[] {
	return options.map((option) => option.value)
}

describe("welcome options", () => {
	it("offers every value of each question exactly once, in prototype order", () => {
		expect(values(STAGE_OPTIONS)).toEqual(Object.values(STAGE))
		expect(values(FNB_OPTIONS)).toEqual(Object.values(FNB_TYPE))
		expect(values(CUSTOMER_OPTIONS)).toEqual(Object.values(CUSTOMER))
		expect(values(PRICE_OPTIONS)).toEqual(Object.values(PRICE_RANGE))
	})

	it("maps coffee and drinks to the coffee profile and the rest to the eatery profile", () => {
		const profiles = Object.fromEntries(FNB_OPTIONS.map((option) => [option.value, option.profile]))
		expect(profiles).toEqual({
			kopi: AREA_PROFILE.coffee,
			minuman: AREA_PROFILE.coffee,
			makan: AREA_PROFILE.eatery,
			roti: AREA_PROFILE.eatery,
			camilan: AREA_PROFILE.eatery,
			online: AREA_PROFILE.eatery,
		})
	})

	it("gives every option a label", () => {
		for (const option of [
			...STAGE_OPTIONS,
			...FNB_OPTIONS,
			...CUSTOMER_OPTIONS,
			...PRICE_OPTIONS,
		]) {
			expect(option.label.length).toBeGreaterThan(0)
		}
	})

	it("describes the three price tiers in rupiah", () => {
		expect(PRICE_OPTIONS.map((option) => option.description)).toEqual([
			"di bawah Rp15 rb",
			"Rp15 rb sampai Rp35 rb",
			"di atas Rp35 rb",
		])
	})

	it("writes a short stage label for the summary and the tags", () => {
		expect(STAGE_SUMMARY).toEqual({
			baru: "Baru mau buka",
			jalan: "Sudah jalan",
			cabang: "Mau buka cabang",
		})
	})
})

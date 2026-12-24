import {
	EMPTY_ANSWERS,
	type WelcomeAnswers,
} from "@web/routes/_authenticated/sambutan/_constants/welcome-values.ts"
import { describe, expect, it } from "vitest"
import { buildPayload, welcomePayloadSchema } from "../welcome-payload.ts"

const BASE: WelcomeAnswers = {
	stage: "jalan",
	areaId: 15,
	fnbType: "kopi",
	customers: ["mahasiswa"],
	priceRange: "premium",
}

describe("buildPayload", () => {
	it("builds the body the API expects", () => {
		expect(buildPayload("Kopi Senja", BASE)).toEqual({
			ok: true,
			payload: {
				name: "Kopi Senja",
				stage: "jalan",
				areaId: 15,
				fnbType: "kopi",
				customers: ["mahasiswa"],
				priceRange: "premium",
			},
		})
	})

	it("forces the district to null for a new business even if one was picked before", () => {
		const result = buildPayload("Kopi Senja", { ...BASE, stage: "baru" })
		expect(result).toMatchObject({ ok: true, payload: { stage: "baru", areaId: null } })
	})

	it("trims the name and keeps an 80 character Unicode name", () => {
		const name = "é".repeat(80)
		expect(buildPayload(`  ${name}  `, BASE)).toMatchObject({ ok: true, payload: { name } })
	})

	it.each([undefined, "", "   "])("rejects the name %j", (name) => {
		expect(buildPayload(name, BASE)).toEqual({ ok: false, field: "name" })
	})

	it("rejects a running business without a district", () => {
		expect(buildPayload("Kopi", { ...BASE, areaId: null })).toEqual({ ok: false, field: "areaId" })
	})

	it("rejects a missing stage or type", () => {
		expect(buildPayload("Kopi", { ...BASE, stage: null })).toEqual({ ok: false, field: "stage" })
		expect(buildPayload("Kopi", { ...BASE, fnbType: null })).toEqual({
			ok: false,
			field: "fnbType",
		})
	})

	it("accepts district 0 and 29 but not 30 or -1 or a fraction", () => {
		expect(buildPayload("Kopi", { ...BASE, areaId: 0 }).ok).toBe(true)
		expect(buildPayload("Kopi", { ...BASE, areaId: 29 }).ok).toBe(true)
		expect(buildPayload("Kopi", { ...BASE, areaId: 30 }).ok).toBe(false)
		expect(buildPayload("Kopi", { ...BASE, areaId: -1 }).ok).toBe(false)
		expect(buildPayload("Kopi", { ...BASE, areaId: 1.5 }).ok).toBe(false)
	})

	it("sends an empty customer list and removes duplicates", () => {
		expect(buildPayload("Kopi", { ...BASE, customers: [] })).toMatchObject({
			payload: { customers: [] },
		})
		expect(buildPayload("Kopi", { ...BASE, customers: ["keluarga", "keluarga"] })).toMatchObject({
			payload: { customers: ["keluarga"] },
		})
	})

	it("fills in nothing for empty answers", () => {
		expect(buildPayload("Kopi", EMPTY_ANSWERS).ok).toBe(false)
	})
})

describe("welcomePayloadSchema", () => {
	it("refuses a word the API does not know", () => {
		expect(
			welcomePayloadSchema.safeParse({ ...BASE, name: "Kopi", priceRange: "mahal" }).success,
		).toBe(false)
	})
})

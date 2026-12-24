import { welcomePayloadSchema } from "@web/routes/_authenticated/sambutan/_schema/welcome-payload.ts"
import { describe, expect, it } from "vitest"
import {
	ANSWER_FIELD,
	AREA_COUNT,
	CUSTOMER,
	DEFAULT_ANSWERS,
	EMPTY_ANSWERS,
	FNB_TYPE,
	PRICE_RANGE,
	QUESTION_COUNT,
	STAGE,
	WELCOME_STEP,
} from "../welcome-values.ts"

describe("welcome values", () => {
	it("keeps the exact words the API accepts", () => {
		expect(Object.values(STAGE)).toEqual(["baru", "jalan", "cabang"])
		expect(Object.values(FNB_TYPE)).toEqual([
			"kopi",
			"makan",
			"minuman",
			"roti",
			"camilan",
			"online",
		])
		expect(Object.values(CUSTOMER)).toEqual([
			"mahasiswa",
			"pekerja_kantor",
			"keluarga",
			"wisatawan",
		])
		expect(Object.values(PRICE_RANGE)).toEqual(["ekonomis", "menengah", "premium"])
	})

	it("names every answer field the API reports errors on", () => {
		expect(Object.values(ANSWER_FIELD)).toEqual([
			"stage",
			"areaId",
			"fnbType",
			"customers",
			"priceRange",
		])
	})

	it("counts 30 districts and 3 questions before the summary", () => {
		expect(AREA_COUNT).toBe(30)
		expect(QUESTION_COUNT).toBe(3)
		expect(WELCOME_STEP.summary).toBe(QUESTION_COUNT)
	})

	it("starts empty except for the middle price range", () => {
		expect(EMPTY_ANSWERS).toEqual({
			stage: null,
			areaId: null,
			fnbType: null,
			customers: [],
			priceRange: "menengah",
		})
	})

	it("makes the skip answers a payload the API accepts", () => {
		expect(welcomePayloadSchema.safeParse({ name: "Kopi Senja", ...DEFAULT_ANSWERS }).success).toBe(
			true,
		)
	})
})

import {
	EMPTY_ANSWERS,
	type WelcomeAnswers,
} from "@web/routes/_authenticated/sambutan/_constants/welcome-values.ts"
import { describe, expect, it } from "vitest"
import { checkStep } from "../step-validation.ts"

function answers(patch: Partial<WelcomeAnswers>): WelcomeAnswers {
	return { ...EMPTY_ANSWERS, ...patch }
}

describe("checkStep", () => {
	it("asks for a stage first", () => {
		const check = checkStep(0, answers({}))
		expect(check).toMatchObject({
			ok: false,
			field: "stage",
			toast: { title: "Pilih tahap usahamu" },
		})
	})

	it("needs no district for a new business", () => {
		expect(checkStep(0, answers({ stage: "baru" }))).toEqual({ ok: true })
	})

	it.each(["jalan", "cabang"] as const)("needs a district for the %s stage", (stage) => {
		const check = checkStep(0, answers({ stage }))
		expect(check).toMatchObject({ ok: false, field: "areaId", toast: { title: "Pilih kecamatan" } })
		expect(checkStep(0, answers({ stage, areaId: 0 }))).toEqual({ ok: true })
	})

	it("accepts district 0 as an answer", () => {
		expect(checkStep(0, answers({ stage: "jalan", areaId: 0 }))).toEqual({ ok: true })
	})

	it("asks for a type on the second step", () => {
		expect(checkStep(1, answers({}))).toMatchObject({
			ok: false,
			field: "fnbType",
			message: "Pilih satu jenis usaha",
		})
		expect(checkStep(1, answers({ fnbType: "online" }))).toEqual({ ok: true })
	})

	it("lets the customers and summary steps pass without answers", () => {
		expect(checkStep(2, answers({}))).toEqual({ ok: true })
		expect(checkStep(3, answers({}))).toEqual({ ok: true })
	})
})

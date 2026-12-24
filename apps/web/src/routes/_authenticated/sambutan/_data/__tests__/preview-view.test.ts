import {
	EMPTY_ANSWERS,
	type WelcomeAnswers,
} from "@web/routes/_authenticated/sambutan/_constants/welcome-values.ts"
import { buildAreas, buildDetail } from "@web/test-utils/sambutan-fixtures"
import { describe, expect, it } from "vitest"
import { buildPreview } from "../preview-view.ts"

const COFFEE = buildAreas("coffee")

function answers(patch: Partial<WelcomeAnswers>): WelcomeAnswers {
	return { ...EMPTY_ANSWERS, ...patch }
}

function preview(patch: Partial<WelcomeAnswers>, withDetail = false) {
	const detail =
		withDetail && patch.areaId != null ? buildDetail(patch.areaId, "coffee") : undefined
	return buildPreview({ answers: answers(patch), areas: COFFEE, detail })
}

describe("buildPreview", () => {
	it("starts as the spread map of the city, also without API data", () => {
		const expected = {
			mode: "sebaran",
			title: "Peta F&B Kota Bandung",
			mapLabel: "Peta kecamatan Kota Bandung, warna kepadatan usaha F&B",
			focusId: null,
			top: [],
		}
		expect(preview({ stage: "baru" })).toMatchObject(expected)
		expect(
			buildPreview({ answers: answers({}), areas: undefined, detail: undefined }),
		).toMatchObject(expected)
	})

	it.each([
		["kopi", "kopi", "Skor tertinggi untuk kedai kopi"],
		["makan", "makan", "Skor tertinggi untuk warung makan"],
	] as const)("scores the map for %s", (fnbType, mode, title) => {
		const view = preview({ stage: "baru", fnbType })
		expect(view).toMatchObject({
			mode,
			title,
			text: "Makin terang warnanya, makin tinggi skornya.",
		})
		expect(view.top).toHaveLength(3)
	})

	it("lists the three best areas in order", () => {
		expect(preview({ fnbType: "kopi" }).top.map((area) => area.name)).toEqual([
			"Kiaracondong",
			"Bojongloa Kaler",
			"Bandung Kulon",
		])
	})

	it("focuses the chosen kecamatan and reads its counts from the detail", () => {
		const view = preview({ stage: "jalan", areaId: 15, fnbType: "kopi" }, true)
		expect(view).toMatchObject({ focusId: 15, title: "Usahamu di Kiaracondong" })
		expect(view.text).toBe(
			"Ada 25 kafe dan 35 restoran di kecamatan ini. Skornya 70 untuk kedai kopi.",
		)
	})

	it("leaves out the score before a type is chosen and the counts while loading", () => {
		expect(preview({ stage: "cabang", areaId: 1 }, true).text).toBe(
			"Ada 11 kafe dan 21 restoran di kecamatan ini.",
		)
		expect(preview({ stage: "jalan", areaId: 15 }).text).toBe("")
	})

	it("ignores a district kept from before the stage became new", () => {
		expect(preview({ stage: "baru", areaId: 15 }).focusId).toBeNull()
	})
})

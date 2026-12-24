import { buildAreas } from "@web/test-utils/sambutan-fixtures"
import { describe, expect, it } from "vitest"
import { toDistrictItems } from "../district-items.ts"

describe("toDistrictItems", () => {
	it("lists 30 districts in alphabetical order with string ids", () => {
		const items = toDistrictItems(buildAreas("coffee"))
		expect(items).toHaveLength(30)
		expect(items[0]).toEqual({ id: "4", label: "Andir" })
		expect(items.map((item) => item.label)).toEqual(
			[...items.map((item) => item.label)].sort((a, b) => a.localeCompare(b, "id")),
		)
	})

	it("returns the same names for both profiles", () => {
		expect(toDistrictItems(buildAreas("eatery"))).toEqual(toDistrictItems(buildAreas("coffee")))
	})

	it("handles an empty list", () => {
		expect(toDistrictItems([])).toEqual([])
	})

	it("does not change the list it was given", () => {
		const areas = buildAreas("coffee")
		const before = areas.map((area) => area.id)
		toDistrictItems(areas)
		expect(areas.map((area) => area.id)).toEqual(before)
	})
})

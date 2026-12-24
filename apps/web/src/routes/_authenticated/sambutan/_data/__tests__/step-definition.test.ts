import { describe, expect, it } from "vitest"
import { stepDefinition } from "../step-definition.ts"

describe("stepDefinition", () => {
	it("returns the step at the index", () => {
		expect(stepDefinition(0).name).toBe("Tahap usaha")
		expect(stepDefinition(3).name).toBe("Ringkasan")
	})

	it.each([-5, 99, Number.NaN, Number.POSITIVE_INFINITY])("clamps the odd index %s", (index) => {
		expect(stepDefinition(index).headingId).toMatch(/^h-/)
	})
})

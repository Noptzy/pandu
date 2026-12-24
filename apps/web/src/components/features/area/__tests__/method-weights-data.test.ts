import { readFileSync } from "node:fs"
import { resolve } from "node:path"
import { describe, expect, it } from "vitest"
import { z } from "zod"
import {
	CRITERION_KEYS,
	DEFAULT_WEIGHTS,
	METHOD_PROFILES,
	WEIGHT_BAR_MAX,
} from "../method-content.ts"

const weightsSchema = z.object({
	D: z.number(),
	F: z.number(),
	P: z.number(),
	K: z.number(),
	A: z.number(),
	G: z.number(),
})

const defaultWeightsFile = z.object({ coffee: weightsSchema, eatery: weightsSchema })

const published = defaultWeightsFile.parse(
	JSON.parse(
		readFileSync(
			resolve(
				import.meta.dirname,
				"../../../../../../api/crates/testkit/fixtures/default-weights.json",
			),
			{
				encoding: "utf8",
			},
		),
	),
)

function byFactorKey(weights: z.infer<typeof weightsSchema>) {
	return {
		demand: weights.D,
		fit: weights.F,
		purchasing: weights.P,
		competition: weights.K,
		access: weights.A,
		attractors: weights.G,
	}
}

const sum = (values: readonly number[]) => values.reduce((total, value) => total + value, 0)

describe("DEFAULT_WEIGHTS", () => {
	it("matches default-weights.json for the coffee profile", () => {
		expect(DEFAULT_WEIGHTS.kopi).toEqual(byFactorKey(published.coffee))
	})

	it("matches default-weights.json for the eatery profile", () => {
		expect(DEFAULT_WEIGHTS.makan).toEqual(byFactorKey(published.eatery))
	})

	it("sums to exactly 100 for every profile", () => {
		for (const profile of METHOD_PROFILES) {
			expect(sum(CRITERION_KEYS.map((key) => DEFAULT_WEIGHTS[profile][key]))).toBe(100)
		}
	})

	it("has six whole, positive weights per profile that fit the bar scale", () => {
		for (const profile of METHOD_PROFILES) {
			for (const key of CRITERION_KEYS) {
				const weight = DEFAULT_WEIGHTS[profile][key]
				expect(Number.isInteger(weight)).toBe(true)
				expect(weight).toBeGreaterThan(0)
				expect(weight).toBeLessThanOrEqual(WEIGHT_BAR_MAX)
			}
		}
	})
})

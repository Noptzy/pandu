import { renderHook } from "@testing-library/react"
import {
	METHOD_COPY,
	METHOD_FACTS,
	type MethodProfile,
} from "@web/components/features/area/method-content.ts"
import { METHOD_FAQ } from "@web/routes/peta/_constants/faq.ts"
import { describe, expect, it } from "vitest"
import { useMethodDrawer } from "../use-method-drawer.ts"

function viewFor(profile: MethodProfile) {
	return renderHook(() => useMethodDrawer(profile)).result.current
}

describe("useMethodDrawer", () => {
	it("titles the weights section after the coffee profile", () => {
		expect(viewFor("kopi").weightsTitle).toBe("Bobot bawaan kedai kopi")
	})

	it("titles the weights section after the eatery profile", () => {
		expect(viewFor("makan").weightsTitle).toBe("Bobot bawaan warung makan")
	})

	it("totals the weights to 100 for both profiles", () => {
		expect(viewFor("kopi").weightsTotal).toBe("Total 100")
		expect(viewFor("makan").weightsTotal).toBe("Total 100")
	})

	it("lists six criteria in the prototype order with plain names", () => {
		expect(viewFor("kopi").weights.map((row) => row.name)).toEqual([
			"Permintaan",
			"Kecocokan pelanggan",
			"Persaingan",
			"Akses",
			"Penarik keramaian",
			"Daya beli",
		])
	})

	it("carries the published weights as numbers", () => {
		expect(viewFor("kopi").weights.map((row) => row.value)).toEqual([20, 20, 20, 15, 15, 10])
		expect(viewFor("makan").weights.map((row) => row.value)).toEqual([20, 20, 20, 15, 15, 10])
	})

	it("scales each bar against the 25 point maximum", () => {
		expect(viewFor("kopi").weights.map((row) => row.barWidth)).toEqual([
			"80%",
			"80%",
			"80%",
			"60%",
			"60%",
			"40%",
		])
	})

	it("gives every row a hint and a unique key", () => {
		const rows = viewFor("kopi").weights
		expect(rows.every((row) => row.hint.length > 0)).toBe(true)
		expect(new Set(rows.map((row) => row.key)).size).toBe(rows.length)
	})

	it("writes the four verdict tiers the way the prototype does", () => {
		expect(viewFor("kopi").tiers.map((tier) => tier.text)).toEqual([
			"80 ke atas: sangat potensial",
			"65 ke atas: potensial",
			"50 ke atas: perlu cek lapangan",
			"di bawah 50: kurang potensial",
		])
	})

	it("pairs each verdict with a score ramp from darkest to lightest", () => {
		expect(viewFor("kopi").tiers.map((tier) => tier.ramp)).toEqual([4, 3, 2, 1])
	})

	it("passes the fixed copy, facts and questions through unchanged", () => {
		const view = viewFor("kopi")
		expect(view.title).toBe(METHOD_COPY.title)
		expect(view.lead).toBe(METHOD_COPY.lead)
		expect(view.rankingNote).toBe(METHOD_COPY.rankingNote)
		expect(view.assistantTitle).toBe(METHOD_COPY.assistantTitle)
		expect(view.assistantPoints).toEqual(METHOD_COPY.assistantPoints)
		expect(view.dataTitle).toBe(METHOD_COPY.dataTitle)
		expect(view.facts).toEqual(METHOD_FACTS)
		expect(view.faq).toEqual(METHOD_FAQ)
		expect(view.attribution).toBe(METHOD_COPY.attribution)
	})

	it("follows the profile when it changes between renders", () => {
		const { result, rerender } = renderHook(
			(props: { profile: MethodProfile }) => useMethodDrawer(props.profile),
			{ initialProps: { profile: "kopi" } },
		)

		expect(result.current.weightsTitle).toBe("Bobot bawaan kedai kopi")
		rerender({ profile: "makan" })
		expect(result.current.weightsTitle).toBe("Bobot bawaan warung makan")
	})

	it("returns the same content for the same profile every time", () => {
		expect(viewFor("makan")).toEqual(viewFor("makan"))
	})
})

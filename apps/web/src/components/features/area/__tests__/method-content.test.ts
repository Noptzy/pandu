import { describe, expect, it } from "vitest"
import {
	CRITERIA,
	CRITERION_KEYS,
	METHOD_COPY,
	METHOD_FACTS,
	METHOD_PROFILES,
	PROFILE_LABELS,
	VERDICT_TIERS,
} from "../method-content.ts"

describe("profiles and criteria", () => {
	it("knows exactly the coffee and eatery profiles, each with a plain label", () => {
		expect(METHOD_PROFILES).toEqual(["kopi", "makan"])
		expect(PROFILE_LABELS).toEqual({ kopi: "kedai kopi", makan: "warung makan" })
	})

	it("lists the six criteria once each in the prototype order", () => {
		expect(CRITERION_KEYS).toEqual([
			"demand",
			"fit",
			"competition",
			"access",
			"attractors",
			"purchasing",
		])
		expect(Object.keys(CRITERIA).sort()).toEqual([...CRITERION_KEYS].sort())
	})

	it("names the criteria in plain Indonesian", () => {
		expect(CRITERION_KEYS.map((key) => CRITERIA[key].name)).toEqual([
			"Permintaan",
			"Kecocokan pelanggan",
			"Persaingan",
			"Akses",
			"Penarik keramaian",
			"Daya beli",
		])
	})

	it("gives every criterion a trimmed hint without exclamation marks", () => {
		for (const key of CRITERION_KEYS) {
			const { name, hint } = CRITERIA[key]
			for (const text of [name, hint]) {
				expect(text.length).toBeGreaterThan(0)
				expect(text).toBe(text.trim())
				expect(text).not.toContain("!")
			}
		}
	})

	it("explains that fewer competitors means a higher competition score", () => {
		expect(CRITERIA.competition.hint).toContain("makin sedikit makin tinggi")
	})
})

describe("VERDICT_TIERS", () => {
	it("uses the 80, 65, 50 thresholds with 0 as the floor", () => {
		expect(VERDICT_TIERS.map((tier) => tier.minScore)).toEqual([80, 65, 50, 0])
	})

	it("names the four verdicts from the product spec", () => {
		expect(VERDICT_TIERS.map((tier) => tier.label)).toEqual([
			"sangat potensial",
			"potensial",
			"perlu cek lapangan",
			"kurang potensial",
		])
	})

	it("orders tiers from high to low with a strictly darker ramp for a higher score", () => {
		for (let index = 1; index < VERDICT_TIERS.length; index += 1) {
			const higher = VERDICT_TIERS[index - 1]
			const lower = VERDICT_TIERS[index]
			expect(higher?.minScore).toBeGreaterThan(lower?.minScore ?? Number.POSITIVE_INFINITY)
			expect(higher?.ramp).toBeGreaterThan(lower?.ramp ?? Number.POSITIVE_INFINITY)
		}
	})

	it("never repeats an id and keeps ids kebab-case", () => {
		const ids = VERDICT_TIERS.map((tier) => tier.id)
		expect(new Set(ids).size).toBe(ids.length)
		for (const id of ids) {
			expect(id).toMatch(/^[a-z]+(-[a-z]+)*$/)
		}
	})
})

describe("data and privacy copy", () => {
	const factText = (id: string) => METHOD_FACTS.find((fact) => fact.id === id)?.text ?? ""

	it("credits every data source in the sources fact", () => {
		for (const source of ["OpenStreetMap", "Overture Maps", "BPS", "Open Data Kota Bandung"]) {
			expect(factText("sumber")).toContain(source)
		}
	})

	it("promises no personal data without an account and says saving needs one", () => {
		expect(factText("privasi")).toContain("Tanpa akun, PANDU tidak mengumpulkan data pribadimu")
		expect(factText("privasi")).toContain("Menyimpan incaran memerlukan akun")
	})

	it("lists every field an account stores, including the name", () => {
		expect(factText("privasi")).toContain("hanya nama, email, profil usaha, dan area incaranmu")
	})

	it("states the price and the limit of the tool", () => {
		expect(factText("biaya")).toContain("Gratis")
		expect(factText("batasan")).toContain("bukan jaminan")
	})

	it("credits OpenStreetMap, Overture, BPS, Open Data Kota Bandung and OpenFreeMap with licences", () => {
		for (const credit of [
			"OpenStreetMap (ODbL)",
			"Overture Maps Foundation (CDLA-Permissive-2.0)",
			"BPS",
			"Open Data Kota Bandung",
			"OpenFreeMap",
		]) {
			expect(METHOD_COPY.attribution).toContain(credit)
		}
	})

	it("keeps facts unique, trimmed and free of exclamation marks", () => {
		const ids = METHOD_FACTS.map((fact) => fact.id)
		expect(new Set(ids).size).toBe(ids.length)
		for (const fact of METHOD_FACTS) {
			for (const text of [fact.label, fact.text]) {
				expect(text).toBe(text.trim())
				expect(text).not.toContain("!")
				expect(text).not.toContain("  ")
			}
		}
	})

	it("says the score comes from a formula and that approvals stay with the owner", () => {
		expect(METHOD_COPY.lead).toContain("dihitung rumus, bukan AI")
		expect(METHOD_COPY.assistantPoints.map((point) => point.text).join(" ")).toContain(
			"menunggu persetujuanmu",
		)
	})

	it("gives every assistant point a unique kebab-case id", () => {
		const ids = METHOD_COPY.assistantPoints.map((point) => point.id)
		expect(new Set(ids).size).toBe(ids.length)
		for (const id of ids) expect(id).toMatch(/^[a-z]+(-[a-z]+)*$/)
	})
})

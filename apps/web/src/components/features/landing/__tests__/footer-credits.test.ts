import { describe, expect, it } from "vitest"
import { FOOTER_TAGLINE, MAP_CREDIT_SEGMENTS } from "../footer-credits.ts"

describe("footer credits", () => {
	it("reads as the exact attribution sentence of the prototype", () => {
		const sentence = MAP_CREDIT_SEGMENTS.map((segment) => segment.text).join("")
		expect(sentence).toBe(
			"Data peta © kontributor OpenStreetMap (ODbL), Overture Maps Foundation (CDLA-Permissive-2.0). Peta dasar dari OpenFreeMap.",
		)
	})

	it("links OpenStreetMap, Overture Maps Foundation and OpenFreeMap over https", () => {
		const links = MAP_CREDIT_SEGMENTS.filter((segment) => segment.href)
		expect(links.map((segment) => segment.text)).toEqual([
			"OpenStreetMap",
			"Overture Maps Foundation",
			"OpenFreeMap",
		])
		for (const link of links) {
			expect(link.href).toMatch(/^https:\/\//)
		}
	})

	it("sends OpenStreetMap to its copyright page", () => {
		const osm = MAP_CREDIT_SEGMENTS.find((segment) => segment.text === "OpenStreetMap")
		expect(osm?.href).toBe("https://www.openstreetmap.org/copyright")
	})

	it("has no empty segment and no repeated segment text, so text can serve as a key", () => {
		const texts = MAP_CREDIT_SEGMENTS.map((segment) => segment.text)
		expect(texts.every((text) => text.length > 0)).toBe(true)
		expect(new Set(texts).size).toBe(texts.length)
	})

	it("keeps the tagline with the project name and year", () => {
		expect(FOOTER_TAGLINE).toBe(
			"Platform Analisis Navigasi Dukungan Keputusan UMKM, Kota Bandung 2026",
		)
	})
})

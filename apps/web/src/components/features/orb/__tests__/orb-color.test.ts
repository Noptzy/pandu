import { describe, expect, it } from "vitest"
import {
	applyColorOverrides,
	cssColorToOklab,
	parseCssColor,
	readOrbColors,
	rgbToOklab,
	sameOrbColors,
} from "../orb-color.ts"

const FALLBACK = { body: "#5c3256", edge: "#ece0f0", feature: "#2a1027" }

describe("parseCssColor", () => {
	it("reads six digit, three digit and eight digit hex", () => {
		expect(parseCssColor("#5c3256")).toEqual([92, 50, 86])
		expect(parseCssColor("#fff")).toEqual([255, 255, 255])
		expect(parseCssColor("#5c3256ff")).toEqual([92, 50, 86])
		expect(parseCssColor("#abcd")).toEqual([170, 187, 204])
	})

	it("reads comma and space separated rgb with optional alpha", () => {
		expect(parseCssColor("rgb(92, 50, 86)")).toEqual([92, 50, 86])
		expect(parseCssColor("rgb(92 50 86)")).toEqual([92, 50, 86])
		expect(parseCssColor("rgba(92, 50, 86, 0.5)")).toEqual([92, 50, 86])
		expect(parseCssColor("rgb(92 50 86 / 40%)")).toEqual([92, 50, 86])
	})

	it("reads percentages and clamps out of range channels", () => {
		expect(parseCssColor("rgb(100% 0% 50%)")).toEqual([255, 0, 128])
		expect(parseCssColor("rgb(300, -5, 86)")).toEqual([255, 0, 86])
	})

	it("trims whitespace around the value", () => {
		expect(parseCssColor("  #5c3256 \n")).toEqual([92, 50, 86])
	})

	it("rejects empty, malformed and unsupported values", () => {
		for (const bad of [
			"",
			"   ",
			"#12",
			"#12345",
			"#gggggg",
			"plum",
			"var(--plum)",
			"rgb(1, 2)",
			"hsl(0 0% 0%)",
		]) {
			expect(parseCssColor(bad)).toBeNull()
		}
	})
})

describe("rgbToOklab", () => {
	it("maps the logo plum to the same OKLab values as the prototype", () => {
		const [l, a, b] = rgbToOklab([92, 50, 86])
		expect(l).toBeCloseTo(0.384, 3)
		expect(a).toBeCloseTo(0.071, 3)
		expect(b).toBeCloseTo(-0.0371, 3)
	})

	it("maps white and black to the lightness extremes", () => {
		const [white] = rgbToOklab([255, 255, 255])
		const [black, blackA, blackB] = rgbToOklab([0, 0, 0])
		expect(white).toBeCloseTo(1, 6)
		expect([black, blackA, blackB]).toEqual([0, 0, 0])
	})
})

describe("cssColorToOklab", () => {
	it("falls back to a neutral color for values it cannot read", () => {
		expect(cssColorToOklab("not-a-color")).toEqual([1, 0, 0])
	})

	it("converts readable values", () => {
		expect(cssColorToOklab("#ece0f0")[0]).toBeCloseTo(0.9209, 3)
	})
})

describe("readOrbColors", () => {
	it("reads the logo variables from the page", () => {
		const values: Record<string, string> = {
			"--plum": " #123456 ",
			"--lilac-pale": "rgb(1 2 3)",
			"--orb-feature": "#0a0a0a",
		}
		expect(readOrbColors((name) => values[name] ?? "")).toEqual({
			body: "#123456",
			edge: "rgb(1 2 3)",
			feature: "#0a0a0a",
		})
	})

	it("falls back to the prototype colors when variables are missing or unreadable", () => {
		expect(readOrbColors(() => "")).toEqual(FALLBACK)
		expect(readOrbColors(() => "var(--missing)")).toEqual(FALLBACK)
	})
})

describe("applyColorOverrides", () => {
	it("replaces only the valid overrides", () => {
		expect(applyColorOverrides(FALLBACK, { body: "#111111", edge: "nonsense" })).toEqual({
			body: "#111111",
			edge: "#ece0f0",
			feature: "#2a1027",
		})
	})

	it("returns the base colors without overrides", () => {
		expect(applyColorOverrides(FALLBACK)).toEqual(FALLBACK)
		expect(applyColorOverrides(FALLBACK, { body: undefined })).toEqual(FALLBACK)
	})
})

describe("sameOrbColors", () => {
	it("compares all three colors", () => {
		expect(sameOrbColors(FALLBACK, { ...FALLBACK })).toBe(true)
		expect(sameOrbColors(FALLBACK, { ...FALLBACK, feature: "#000000" })).toBe(false)
		expect(sameOrbColors(FALLBACK, { ...FALLBACK, body: "#000000" })).toBe(false)
	})
})

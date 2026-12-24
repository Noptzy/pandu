import type { OrbColors, OrbLab, OrbRgb } from "./orb-types.ts"

const HEX = /^#(?:([0-9a-f]{3,4})|([0-9a-f]{6})|([0-9a-f]{8}))$/i
const FUNCTIONAL =
	/^rgba?\(\s*([+-]?[\d.]+%?)[\s,]+([+-]?[\d.]+%?)[\s,]+([+-]?[\d.]+%?)(?:[\s,/]+[\d.]+%?)?\s*\)$/i
const NEUTRAL_LAB: OrbLab = [1, 0, 0]

const SOURCES: Record<keyof OrbColors, { variable: string; fallback: string }> = {
	body: { variable: "--plum", fallback: "#5c3256" },
	edge: { variable: "--lilac-pale", fallback: "#ece0f0" },
	feature: { variable: "--orb-feature", fallback: "#2a1027" },
}

function channel(token: string): number {
	const value = token.endsWith("%")
		? (Number.parseFloat(token) / 100) * 255
		: Number.parseFloat(token)
	return Math.round(Math.min(255, Math.max(0, value)))
}

function parseHex(digits: string): OrbRgb {
	const full = digits.length <= 4 ? [...digits].map((digit) => digit + digit).join("") : digits
	return [
		Number.parseInt(full.slice(0, 2), 16),
		Number.parseInt(full.slice(2, 4), 16),
		Number.parseInt(full.slice(4, 6), 16),
	]
}

export function parseCssColor(input: string): OrbRgb | null {
	const text = input.trim()
	const hex = HEX.exec(text)
	if (hex) return parseHex(hex[1] ?? hex[2] ?? hex[3] ?? "")
	const functional = FUNCTIONAL.exec(text)
	if (!functional) return null
	const [, red = "", green = "", blue = ""] = functional
	return [channel(red), channel(green), channel(blue)]
}

function linearize(byte: number): number {
	const unit = byte / 255
	return unit <= 0.04045 ? unit / 12.92 : ((unit + 0.055) / 1.055) ** 2.4
}

export function rgbToOklab(rgb: OrbRgb): OrbLab {
	const [red, green, blue] = rgb.map(linearize) as [number, number, number]
	const l = Math.cbrt(0.4122214708 * red + 0.5363325363 * green + 0.0514459929 * blue)
	const m = Math.cbrt(0.2119034982 * red + 0.6806995451 * green + 0.1073969566 * blue)
	const s = Math.cbrt(0.0883024619 * red + 0.2817188376 * green + 0.6299787005 * blue)
	return [
		0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
		1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
		0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
	]
}

export function cssColorToOklab(input: string): OrbLab {
	const rgb = parseCssColor(input)
	return rgb ? rgbToOklab(rgb) : NEUTRAL_LAB
}

export function readOrbColors(readVariable: (name: string) => string): OrbColors {
	const resolve = (key: keyof OrbColors) => {
		const { variable, fallback } = SOURCES[key]
		const value = readVariable(variable).trim()
		return parseCssColor(value) ? value : fallback
	}
	return { body: resolve("body"), edge: resolve("edge"), feature: resolve("feature") }
}

export function applyColorOverrides(base: OrbColors, overrides?: Partial<OrbColors>): OrbColors {
	const pick = (key: keyof OrbColors) => {
		const value = overrides?.[key]
		return value && parseCssColor(value) ? value : base[key]
	}
	return { body: pick("body"), edge: pick("edge"), feature: pick("feature") }
}

export function sameOrbColors(a: OrbColors, b: OrbColors): boolean {
	return a.body === b.body && a.edge === b.edge && a.feature === b.feature
}

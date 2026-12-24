import { readFileSync } from "node:fs"
import { resolve } from "node:path"
import { describe, expect, it } from "vitest"
import { BODY_TEXT_RATIO, contrastRatio, tokenValue } from "./contrast.ts"

const SRC = resolve(import.meta.dirname, "../..")
const tokens = readFileSync(resolve(SRC, "styles/tokens.css"), "utf8")
const theme = readFileSync(resolve(SRC, "styles.css"), "utf8")

function block(selector: string): string {
	const start = tokens.indexOf(`${selector} {`)
	const end = tokens.indexOf("\n}", start)
	return start === -1 ? "" : tokens.slice(start, end)
}

describe.each([":root", ".dark"])("scrim tokens in %s", (selector) => {
	it.each(["--scrim", "--scrim-soft"])("defines %s as a translucent color", (name) => {
		expect(block(selector)).toMatch(new RegExp(`${name}: rgba\\(\\d+, \\d+, \\d+, 0?\\.\\d+\\);`))
	})

	it("keeps the dialog scrim darker than the sheet scrim", () => {
		const alpha = (name: string) =>
			Number(new RegExp(`${name}: rgba\\([^)]*, ([\\d.]+)\\)`).exec(block(selector))?.[1])
		expect(alpha("--scrim")).toBeGreaterThan(alpha("--scrim-soft"))
	})
})

describe("theme registration", () => {
	it.each([
		["--color-scrim", "--scrim"],
		["--color-scrim-soft", "--scrim-soft"],
	])("exposes %s so bg-scrim utilities resolve", (utility, token) => {
		expect(theme).toContain(`${utility}: var(${token});`)
	})
})

const TEXT_SURFACES = ["--background", "--surface", "--surface-2", "--surface-3", "--accent-soft"]

describe.each([":root", ".dark"])("kontras teks pada %s", (selector) => {
	it.each(["--text", "--text-muted", "--text-faint"])(
		"menjaga %s di atas 4,5:1 pada setiap permukaan",
		(text) => {
			const color = tokenValue(block(selector), text)
			expect(color).not.toBe("")
			for (const surface of TEXT_SURFACES) {
				const ratio = contrastRatio(color, tokenValue(block(selector), surface))
				expect(ratio, `${text} pada ${surface}`).toBeGreaterThanOrEqual(BODY_TEXT_RATIO)
			}
		},
	)

	it("membuat teks samar lebih lemah dari teks redup dan teks utama", () => {
		const surface = tokenValue(block(selector), "--surface")
		const ratio = (name: string) => contrastRatio(tokenValue(block(selector), name), surface)
		expect(ratio("--text-faint")).toBeLessThan(ratio("--text-muted"))
		expect(ratio("--text-muted")).toBeLessThan(ratio("--text"))
	})
})

describe("pembantu kontras", () => {
	it("memberi 21:1 untuk hitam di atas putih dan 1:1 untuk warna yang sama", () => {
		expect(contrastRatio("#000000", "#ffffff")).toBeCloseTo(21, 5)
		expect(contrastRatio("#7b6a76", "#7b6a76")).toBeCloseTo(1, 5)
	})

	it("tidak bergantung pada urutan argumen", () => {
		expect(contrastRatio("#726170", "#f6f0eb")).toBeCloseTo(contrastRatio("#f6f0eb", "#726170"), 8)
	})

	it("mengenali nilai lama --text-faint yang gagal pada permukaan kedua", () => {
		expect(contrastRatio("#7b6a76", "#f6f0eb")).toBeLessThan(BODY_TEXT_RATIO)
	})
})

import { afterEach, beforeEach, describe, expect, it } from "vitest"
import {
	blankStyle,
	isDarkMode,
	readMapTokens,
	readToken,
	STYLE_URLS,
	styleFor,
} from "../map-styles.ts"

const root = document.documentElement

beforeEach(() => {
	root.classList.remove("dark")
	root.removeAttribute("style")
})

afterEach(() => {
	root.classList.remove("dark")
	root.removeAttribute("style")
})

describe("isDarkMode", () => {
	it("mengikuti kelas dark pada html", () => {
		expect(isDarkMode()).toBe(false)
		root.classList.add("dark")
		expect(isDarkMode()).toBe(true)
	})
})

describe("readToken", () => {
	it("membaca variabel css dan memangkas spasi", () => {
		root.style.setProperty("--background", "  #fff9f5 ")
		expect(readToken("--background")).toBe("#fff9f5")
	})

	it("mengembalikan string kosong untuk variabel yang tidak ada", () => {
		expect(readToken("--tidak-ada")).toBe("")
	})
})

describe("readMapTokens", () => {
	it("memetakan setiap variabel ke bidang yang tepat", () => {
		const tokens = readMapTokens((name) => `nilai${name}`)
		expect(tokens.scores).toEqual([
			"nilai--score-0",
			"nilai--score-1",
			"nilai--score-2",
			"nilai--score-3",
			"nilai--score-4",
		])
		expect(tokens.genRing).toBe("nilai--gen-ring")
		expect(tokens.kafe).toBe("nilai--cat-kafe")
		expect(tokens.kafeLine).toBe("nilai--cat-kafe-line")
		expect(tokens.resto).toBe("nilai--cat-resto")
		expect(tokens.restoLine).toBe("nilai--cat-resto-line")
		expect(tokens.kudapan).toBe("nilai--cat-kudapan")
		expect(tokens.kudapanLine).toBe("nilai--cat-kudapan-line")
		expect(tokens.text).toBe("nilai--text")
		expect(tokens.surface).toBe("nilai--surface")
		expect(tokens.background).toBe("nilai--background")
	})

	it("membaca dari dokumen secara bawaan", () => {
		root.style.setProperty("--score-2", "#abcdef")
		expect(readMapTokens().scores[2]).toBe("#abcdef")
	})
})

describe("blankStyle", () => {
	it("membuat gaya kosong dengan latar dari token", () => {
		expect(blankStyle("#123456")).toEqual({
			version: 8,
			sources: {},
			layers: [{ id: "bg", type: "background", paint: { "background-color": "#123456" } }],
		})
	})

	it("membaca latar dari dokumen bila tidak diberi", () => {
		root.style.setProperty("--background", "#0a0a0a")
		const layer = blankStyle().layers[0]
		expect(layer).toMatchObject({ paint: { "background-color": "#0a0a0a" } })
	})
})

describe("styleFor", () => {
	it("memilih gaya terang dan gelap OpenFreeMap", () => {
		expect(styleFor(false, false)).toBe(STYLE_URLS.light)
		expect(styleFor(true, false)).toBe(STYLE_URLS.dark)
		expect(STYLE_URLS.light).toBe("https://tiles.openfreemap.org/styles/positron")
		expect(STYLE_URLS.dark).toBe("https://tiles.openfreemap.org/styles/dark")
	})

	it("memakai gaya kosong saat cadangan aktif, terang maupun gelap", () => {
		expect(styleFor(false, true)).toMatchObject({ version: 8, sources: {} })
		expect(styleFor(true, true)).toMatchObject({ version: 8, sources: {} })
	})
})

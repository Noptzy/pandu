import { describe, expect, it } from "vitest"
import { defaultsOf, RASA, RASA_DEFAULTS } from "../rasa.ts"

describe("RASA_DEFAULTS", () => {
	it("memakai angka yang sama dengan desain", () => {
		expect(RASA_DEFAULTS).toEqual({
			orb: {
				tubuh: "#5c3256",
				tepi: "#ece0f0",
				mata: "#2a1027",
				aliran: 0.6,
				seimbang: 0.62,
			},
		})
	})

	it("menaruh setiap slider di dalam rentangnya", () => {
		for (const group of Object.values(RASA)) {
			for (const control of Object.values(group)) {
				if (!Array.isArray(control)) continue
				const [value, min, max] = control
				expect(value).toBeGreaterThanOrEqual(min)
				expect(value).toBeLessThanOrEqual(max)
			}
		}
	})

	it("menulis setiap warna sebagai hex enam digit", () => {
		const colors = Object.values(RASA_DEFAULTS.orb).filter(
			(value): value is string => typeof value === "string",
		)
		expect(colors).toHaveLength(3)
		for (const color of colors) expect(color).toMatch(/^#[\da-f]{6}$/)
	})

	it("mematikan gradien pada semua pemilih warna", () => {
		const pickers = Object.values(RASA.orb).filter((control) => !Array.isArray(control))
		expect(pickers).toHaveLength(3)
		for (const picker of pickers) expect(picker).toMatchObject({ allowGradient: false })
	})
})

describe("defaultsOf", () => {
	it("mengambil elemen pertama dari slider", () => {
		expect(defaultsOf([5, 0, 10, 1])).toBe(5)
	})

	it("mengambil default dari pemilih warna", () => {
		expect(defaultsOf({ type: "color", default: "#fff" })).toBe("#fff")
	})

	it("menelusuri kelompok bersarang", () => {
		const config = { a: { b: [2, 0, 3], c: { type: "color", default: "#000" } }, d: [7, 0, 9] }
		expect(defaultsOf(config)).toEqual({ a: { b: 2, c: "#000" }, d: 7 })
	})

	it("mengembalikan objek kosong untuk kelompok kosong", () => {
		expect(defaultsOf({})).toEqual({})
	})

	it("meneruskan nilai tunggal apa adanya", () => {
		expect(defaultsOf(3)).toBe(3)
		expect(defaultsOf("teks")).toBe("teks")
		expect(defaultsOf(null)).toBeNull()
	})

	it("tidak mengubah konfigurasi asal", () => {
		const config = { x: [1, 0, 2] }
		defaultsOf(config)
		expect(config).toEqual({ x: [1, 0, 2] })
	})
})

import { describe, expect, it, vi } from "vitest"
import { LAYER_ID } from "../map-layers.ts"
import { STYLE_URLS } from "../map-styles.ts"
import {
	loaded,
	registerControllerLifecycle,
	root,
	start,
	toggleDark,
} from "./controller-harness.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

registerControllerLifecycle()

describe("gaya cadangan", () => {
	it("beralih ke gaya kosong setelah 7 detik tanpa gaya termuat", () => {
		const onFallback = vi.fn()
		const { map } = start({ onFallback })
		vi.advanceTimersByTime(6999)
		expect(map.setStyle).not.toHaveBeenCalled()
		vi.advanceTimersByTime(1)
		expect(map.setStyle).toHaveBeenCalledTimes(1)
		expect(map.setStyle).toHaveBeenCalledWith(
			expect.objectContaining({
				version: 8,
				sources: {},
				layers: [expect.objectContaining({ id: "bg" })],
			}),
			{ diff: false },
		)
		expect(onFallback).toHaveBeenCalledTimes(1)
	})

	it("beralih saat gaya gagal diambil dan hanya sekali", () => {
		const onFallback = vi.fn()
		const { map } = start({ onFallback })
		map.emit("error", { error: new Error("Failed to fetch") })
		map.emit("error", { error: new Error("style request failed") })
		vi.advanceTimersByTime(7000)
		expect(map.setStyle).toHaveBeenCalledTimes(1)
		expect(onFallback).toHaveBeenCalledTimes(1)
	})

	it("mengabaikan galat yang bukan soal gaya", () => {
		const { map } = start()
		map.emit("error", { error: new Error("tile 404") })
		map.emit("error", { error: undefined })
		map.emit("error", {})
		expect(map.setStyle).not.toHaveBeenCalled()
	})

	it("mengabaikan galat setelah gaya termuat", () => {
		const { map } = loaded()
		map.emit("error", { error: new Error("Failed to fetch") })
		expect(map.setStyle).not.toHaveBeenCalled()
	})

	it("menggambar lapisan data di atas gaya kosong tanpa label", () => {
		const { map } = start()
		vi.advanceTimersByTime(7000)
		map.glyphs = undefined
		map.loadStyle()
		expect(map.layers.has(LAYER_ID.fill)).toBe(true)
		expect(map.layers.has(LAYER_ID.label)).toBe(false)
	})
})

describe("terjemahan kontrol", () => {
	it("memasang teks kontrol berbahasa Indonesia", () => {
		const { map } = start()
		expect(map.options.locale).toMatchObject({
			"NavigationControl.ZoomIn": "Perbesar peta",
			"NavigationControl.ZoomOut": "Perkecil peta",
			"NavigationControl.ResetBearing": "Hadapkan peta ke utara",
			"AttributionControl.ToggleAttribution": "Tampilkan atau sembunyikan sumber data peta",
		})
	})
})

describe("pergantian tema", () => {
	it("mengganti gaya ke gelap lalu kembali ke terang", async () => {
		const { map } = loaded()
		await toggleDark(true)
		expect(map.setStyle).toHaveBeenLastCalledWith(STYLE_URLS.dark, { diff: false })
		await toggleDark(false)
		expect(map.setStyle).toHaveBeenLastCalledWith(STYLE_URLS.light, { diff: false })
		expect(map.setStyle).toHaveBeenCalledTimes(2)
	})

	it("memasang ulang lapisan dengan warna tema baru setelah gaya termuat", async () => {
		const { map } = loaded()
		await toggleDark(true)
		expect(map.layers.size).toBe(0)
		map.loadStyle()
		expect(map.layers.has(LAYER_ID.fill)).toBe(true)
		expect(map.addSource).toHaveBeenCalledTimes(8)
	})

	it("mengabaikan perubahan kelas lain pada html", async () => {
		const { map } = loaded()
		root.classList.add("kelas-lain")
		await vi.advanceTimersByTimeAsync(0)
		root.classList.remove("kelas-lain")
		await vi.advanceTimersByTimeAsync(0)
		expect(map.setStyle).not.toHaveBeenCalled()
	})

	it("tetap memakai gaya kosong bila sudah beralih ke cadangan", async () => {
		const { map } = start()
		vi.advanceTimersByTime(7000)
		map.setStyle.mockClear()
		await toggleDark(true)
		expect(map.setStyle).toHaveBeenCalledWith(expect.objectContaining({ version: 8 }), {
			diff: false,
		})
	})

	it("memasang ulang batas 7 detik saat tema berganti dan gaya baru tak kunjung termuat", async () => {
		const onFallback = vi.fn()
		const { map } = loaded({ onFallback })
		vi.advanceTimersByTime(60_000)
		expect(map.setStyle).not.toHaveBeenCalled()
		await toggleDark(true)
		map.setStyle.mockClear()
		vi.advanceTimersByTime(6999)
		expect(onFallback).not.toHaveBeenCalled()
		vi.advanceTimersByTime(1)
		expect(map.setStyle).toHaveBeenCalledWith(expect.objectContaining({ version: 8 }), {
			diff: false,
		})
		expect(onFallback).toHaveBeenCalledTimes(1)
	})

	it("membatalkan batas bila gaya tema baru termuat tepat waktu", async () => {
		const onFallback = vi.fn()
		const { map } = loaded({ onFallback })
		await toggleDark(true)
		map.loadStyle()
		vi.advanceTimersByTime(60_000)
		expect(onFallback).not.toHaveBeenCalled()
	})

	it("tidak beralih ke cadangan bila batas lama habis setelah tema berganti dan gaya termuat", async () => {
		const { map } = start()
		vi.advanceTimersByTime(3000)
		map.loadStyle()
		await toggleDark(true)
		map.loadStyle()
		vi.advanceTimersByTime(60_000)
		expect(map.setStyle).toHaveBeenCalledTimes(1)
	})

	it("berhenti mengamati setelah dihancurkan", async () => {
		const { controller, map } = loaded()
		controller.destroy()
		await toggleDark(true)
		expect(map.setStyle).not.toHaveBeenCalled()
	})
})

import type { Map as MapLibreMap } from "maplibre-gl"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { watchStyle } from "../map-style-watch.ts"
import { STYLE_TIMEOUT_MS } from "../map-styles.ts"
import { FakeMap } from "./fake-maplibre.ts"

beforeEach(() => vi.useFakeTimers())
afterEach(() => {
	vi.useRealTimers()
	document.documentElement.classList.remove("dark")
})

function start(addLayers = () => true) {
	const map = new FakeMap({})
	const onFallback = vi.fn()
	const stop = watchStyle(map as unknown as MapLibreMap, { addLayers, onFallback })
	return { map, onFallback, stop }
}

describe("watchStyle", () => {
	it("memakai latar polos sekali saja bila gaya peta terlalu lama", () => {
		const { map, onFallback } = start()
		vi.advanceTimersByTime(STYLE_TIMEOUT_MS)
		map.emit("error", { error: new Error("Failed to fetch style") })
		expect(onFallback).toHaveBeenCalledOnce()
		expect(map.setStyle).toHaveBeenCalledOnce()
	})

	it("mengabaikan galat lain dan galat setelah gaya termuat", () => {
		const { map, onFallback } = start()
		map.emit("error", { error: new Error("ikon hilang") })
		map.loadStyle()
		map.emit("error", { error: new Error("Failed to fetch tile") })
		vi.advanceTimersByTime(STYLE_TIMEOUT_MS)
		expect(onFallback).not.toHaveBeenCalled()
	})

	it("mengikuti tema dan berhenti setelah peta dilepas", async () => {
		const { map, stop } = start()
		map.loadStyle()
		document.documentElement.classList.add("dark")
		await vi.advanceTimersByTimeAsync(0)
		expect(map.setStyle).toHaveBeenCalledOnce()
		stop()
		document.documentElement.classList.remove("dark")
		await vi.advanceTimersByTimeAsync(STYLE_TIMEOUT_MS)
		expect(map.setStyle).toHaveBeenCalledOnce()
	})
})

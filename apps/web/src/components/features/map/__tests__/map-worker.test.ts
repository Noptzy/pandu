import { setWorkerUrl } from "maplibre-gl"
import { describe, expect, it, vi } from "vitest"
import { configureMapWorker } from "../map-worker.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

describe("configureMapWorker", () => {
	it("menunjuk MapLibre ke berkas worker yang ikut terbundel", () => {
		configureMapWorker()
		expect(setWorkerUrl).toHaveBeenLastCalledWith(expect.stringContaining("maplibre-gl-worker"))
	})

	it("aman dipanggil berulang", () => {
		configureMapWorker()
		configureMapWorker()
		expect(setWorkerUrl).toHaveBeenLastCalledWith(expect.any(String))
	})
})

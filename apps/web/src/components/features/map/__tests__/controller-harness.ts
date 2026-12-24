import { afterEach, beforeEach, vi } from "vitest"
import { createMapController } from "../map-controller.ts"
import { indexAreas } from "../map-geometry.ts"
import type { AreaMapController, AreaMapOptions } from "../map-types.ts"
import { lastMap, resetFakes } from "./fake-maplibre.ts"
import { areas, options } from "./map-fixtures.ts"

export const root = document.documentElement

const spots = indexAreas(areas)
let created: AreaMapController[] = []

export function corners(id: number) {
	const [west, south, east, north] = spots.get(id)?.bounds ?? [0, 0, 0, 0]
	return [
		[west, south],
		[east, north],
	]
}

export function start(overrides: Partial<AreaMapOptions> = {}) {
	const controller = createMapController(document.createElement("div"), options(overrides))
	created.push(controller)
	return { controller, map: lastMap() }
}

export function loaded(overrides: Partial<AreaMapOptions> = {}) {
	const started = start(overrides)
	started.map.loadStyle()
	return started
}

export async function toggleDark(on: boolean) {
	root.classList.toggle("dark", on)
	await vi.advanceTimersByTimeAsync(0)
}

export function registerControllerLifecycle() {
	beforeEach(() => {
		resetFakes()
		vi.useFakeTimers()
		root.classList.remove("dark")
	})

	afterEach(() => {
		for (const controller of created) controller.destroy()
		created = []
		root.classList.remove("dark")
		vi.useRealTimers()
	})
}

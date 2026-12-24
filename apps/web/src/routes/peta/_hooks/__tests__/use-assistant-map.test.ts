import { renderHook } from "@testing-library/react"
import type { AssistantMapEffect } from "@web/components/features/assistant"
import {
	controllerActions,
	controllerStore,
} from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useAssistantMap } from "../use-assistant-map.ts"

const bus = vi.hoisted(() => ({
	listeners: new Set<(effect: unknown) => void>(),
}))

vi.mock("@web/components/features/assistant", () => ({
	onAssistantMap: (listener: (effect: unknown) => void) => {
		bus.listeners.add(listener)
		return () => bus.listeners.delete(listener)
	},
}))
vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	controllerActions.clear()
	resetRouteApi()
	bus.listeners.clear()
})

afterEach(() => vi.unstubAllGlobals())

function emit(effect: Partial<AssistantMapEffect>) {
	for (const listener of bus.listeners) {
		listener({ mode: null, select: null, compare: [], ...effect })
	}
}

function searchAfter(previous: Record<string, unknown> = {}) {
	return routeApiState.navigate.mock.calls.at(-1)?.[0].search(previous)
}

describe("useAssistantMap", () => {
	it("mengubah mode dan kecamatan dalam satu perpindahan alamat", () => {
		renderHook(() => useAssistantMap())
		emit({ mode: "makan", select: 0 })
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
		expect(searchAfter({ tanya: "x" })).toEqual({ tanya: "x", mode: "makan", area: 0 })
	})

	it("menyimpan mode bawaan sebagai kosong di alamat", () => {
		resetRouteApi({ mode: "makan" })
		renderHook(() => useAssistantMap())
		emit({ mode: "kopi" })
		expect(searchAfter({ mode: "makan" })).toEqual({ mode: undefined })
	})

	it("mengingat profil sebelum pindah ke sebaran", () => {
		resetRouteApi({ mode: "makan" })
		renderHook(() => useAssistantMap())
		emit({ mode: "sebaran" })
		expect(mapStore.get().rememberedProfile).toBe("makan")
	})

	it("mengisi pembanding dan membuka kartunya di layar lebar", () => {
		renderHook(() => useAssistantMap())
		emit({ compare: [1, 2, 3, 4, 5] })
		expect(mapStore.get().compareIds).toEqual([1, 2, 3])
		expect(mapStore.get().panelView).toBe("compare")
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("mengabaikan perbandingan yang hanya berisi satu kecamatan", () => {
		renderHook(() => useAssistantMap())
		emit({ compare: [1] })
		expect(mapStore.get().compareIds).toEqual([])
	})

	it("hanya menyorot peta di ponsel agar percakapan tidak tertutup", () => {
		vi.stubGlobal("innerWidth", 375)
		const select = vi.fn()
		controllerStore.setState(() => ({ controller: { select } as never }))
		renderHook(() => useAssistantMap())
		emit({ select: 4, compare: [4, 5] })
		expect(select).toHaveBeenCalledWith(4, expect.objectContaining({ fly: true }))
		expect(mapStore.get().panelView).toBe("detail")
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("berhenti mendengarkan setelah halaman ditutup", () => {
		renderHook(() => useAssistantMap()).unmount()
		expect(bus.listeners.size).toBe(0)
	})
})

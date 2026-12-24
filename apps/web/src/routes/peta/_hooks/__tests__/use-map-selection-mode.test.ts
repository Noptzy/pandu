import { renderHook } from "@testing-library/react"
import { controllerActions } from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useMapSelection } from "../use-map-selection.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)
vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

beforeEach(() => {
	mapActions.reset()
	controllerActions.clear()
	resetRouteApi()
})

afterEach(() => {
	document.body.replaceChildren()
})

function lastSearch(previous: Record<string, unknown>) {
	const call = routeApiState.navigate.mock.calls.at(-1)
	return call?.[0].search(previous)
}

function setup() {
	return renderHook(() => useMapSelection()).result.current
}

function openCompare() {
	for (const id of [1, 2]) mapActions.toggleCompare(id)
	mapActions.showCompare()
}

describe("clear dan closePanel", () => {
	it("clear menghapus kecamatan dari alamat saja", () => {
		setup().clear()
		expect(lastSearch({ mode: "makan", area: 2 })).toEqual({ mode: "makan", area: undefined })
	})

	it("closePanel menutup perbandingan dan menghapus kecamatan terpilih", () => {
		resetRouteApi({ area: 2 })
		openCompare()
		setup().closePanel()
		expect(mapStore.get().panelView).toBe("detail")
		expect(lastSearch({ area: 2 })).toEqual({ area: undefined })
	})

	it("closePanel tidak menyentuh alamat bila tidak ada kecamatan terpilih", () => {
		openCompare()
		setup().closePanel()
		expect(mapStore.get().panelView).toBe("detail")
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})
})

describe("setMode", () => {
	it("menaruh mode di alamat", () => {
		setup().setMode("makan")
		expect(lastSearch({ area: 1 })).toEqual({ area: 1, mode: "makan" })
	})

	it("membuang mode dari alamat untuk mode bawaan", () => {
		setup().setMode("kopi")
		expect(lastSearch({ mode: "makan" })).toEqual({ mode: undefined })
	})

	it("mengabaikan mode yang tidak dikenal", () => {
		setup().setMode("gelap")
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("mengingat profil aktif saat pindah ke kepadatan", () => {
		resetRouteApi({ mode: "makan" })
		setup().setMode("sebaran")
		expect(mapStore.get().rememberedProfile).toBe("makan")
	})

	it("mengingat profil dari alamat, bukan dari pilihan lama, saat pindah ke kepadatan", () => {
		mapActions.rememberProfile("makan")
		resetRouteApi({})
		setup().setMode("sebaran")
		expect(mapStore.get().rememberedProfile).toBe("kopi")
	})

	it("tidak mengubah profil yang diingat bila sudah di kepadatan atau pindah ke profil lain", () => {
		mapActions.rememberProfile("makan")
		resetRouteApi({ mode: "sebaran" })
		setup().setMode("sebaran")
		setup().setMode("kopi")
		expect(mapStore.get().rememberedProfile).toBe("makan")
	})
})

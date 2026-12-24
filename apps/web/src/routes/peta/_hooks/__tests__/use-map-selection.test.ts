import { renderHook, waitFor } from "@testing-library/react"
import { controllerActions } from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { makeController } from "@web/test-utils/fake-controller.ts"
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

function addCard() {
	const heading = document.createElement("h2")
	heading.tabIndex = -1
	heading.setAttribute("data-focus-target", "card")
	document.body.append(heading)
	return heading
}

describe("kembali ke rincian", () => {
	it("keluar dari perbandingan saat memilih dari daftar", () => {
		openCompare()
		setup().selectFromList(3)
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("keluar dari perbandingan saat memilih kecamatan yang sudah terpilih", () => {
		resetRouteApi({ area: 3 })
		openCompare()
		setup().selectFromList(3)
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("keluar dari perbandingan saat memilih dari peta", () => {
		openCompare()
		setup().selectFromMap(5)
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("keluar dari perbandingan saat memilih kecamatan yang sama dari peta", () => {
		resetRouteApi({ area: 5 })
		openCompare()
		setup().selectFromMap(5)
		expect(mapStore.get().panelView).toBe("detail")
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})
})

describe("selectFromList", () => {
	it("mengarahkan alamat ke kecamatan dan menjaga parameter lain", () => {
		setup().selectFromList(3)
		expect(lastSearch({ mode: "makan", tanya: "kopi" })).toEqual({
			mode: "makan",
			tanya: "kopi",
			area: 3,
		})
	})

	it("menerima kunci berupa teks angka dan nomor 0", () => {
		const selection = setup()
		selection.selectFromList("5")
		expect(lastSearch({})).toEqual({ area: 5 })
		selection.selectFromList(0)
		expect(lastSearch({})).toEqual({ area: 0 })
	})

	it("mengabaikan kunci yang bukan bilangan bulat", () => {
		const selection = setup()
		for (const key of ["abc", "", " ", "-1", "1.5", 1.5, -2, Number.NaN])
			selection.selectFromList(key)
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("memusatkan ulang peta bila kecamatan yang sama dipilih lagi", () => {
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		controllerActions.set(controller)
		resetRouteApi({ area: 4 })
		setup().selectFromList(4)
		expect(routeApiState.navigate).not.toHaveBeenCalled()
		expect(select).toHaveBeenCalledWith(4, expect.objectContaining({ fly: true }))
	})

	it("tidak error saat peta belum siap", () => {
		resetRouteApi({ area: 4 })
		expect(() => setup().selectFromList(4)).not.toThrow()
	})

	it("memindahkan fokus ke judul kartu begitu kartu muncul", async () => {
		setup().selectFromList(3)
		const heading = addCard()
		await waitFor(() => expect(heading).toHaveFocus())
	})
})

describe("selectFromMap", () => {
	it("menandai pilihan di peta tanpa terbang lalu mengarahkan alamat", () => {
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		controllerActions.set(controller)
		setup().selectFromMap(7)
		expect(select).toHaveBeenCalledWith(7)
		expect(lastSearch({})).toEqual({ area: 7 })
	})

	it("tidak melakukan apa pun pada peta untuk kecamatan yang sudah terpilih", () => {
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		controllerActions.set(controller)
		resetRouteApi({ area: 7 })
		setup().selectFromMap(7)
		expect(select).not.toHaveBeenCalled()
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("tidak error saat peta belum siap", () => {
		expect(() => setup().selectFromMap(2)).not.toThrow()
	})

	it("memindahkan fokus ke judul kartu", async () => {
		const heading = addCard()
		setup().selectFromMap(2)
		await waitFor(() => expect(heading).toHaveFocus())
	})
})

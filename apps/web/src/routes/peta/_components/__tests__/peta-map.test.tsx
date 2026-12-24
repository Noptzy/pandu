import { act, render, screen } from "@testing-library/react"
import {
	FakeMap,
	lastMap,
	resetFakes,
} from "@web/components/features/map/__tests__/fake-maplibre.ts"
import { settleImport } from "@web/components/features/map/__tests__/settle-import.ts"
import { controllerStore } from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { PetaMap } from "../peta-map.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)
vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

beforeEach(() => {
	resetFakes()
	mapActions.reset()
	resetRouteApi()
})

async function setup() {
	const { wrapper } = createPetaWrapper()
	const view = render(<PetaMap />, { wrapper })
	await settleImport()
	return view
}

function sourceFeatures(id: string): number {
	const spec = JSON.parse(JSON.stringify(lastMap().sources.get(id)?.spec ?? null))
	return spec?.data?.features?.length ?? -1
}

describe("PetaMap", () => {
	it("membuat tepat satu peta di wilayah bernama dan menyerahkan pengendalinya", async () => {
		await setup()
		expect(screen.getByRole("region", { name: "Peta kecamatan" })).toBeVisible()
		expect(FakeMap.instances).toHaveLength(1)
		expect(controllerStore.get().controller).not.toBeNull()
	})

	it("memasang kontrol zoom di kiri bawah", async () => {
		await setup()
		expect(lastMap().addControl).toHaveBeenCalledWith(expect.anything(), "bottom-left")
	})

	it("memuat 30 polygon, titik F&B, dan penarik keramaian dari API", async () => {
		await setup()
		act(() => lastMap().loadStyle())
		expect(sourceFeatures("areas")).toBe(30)
		expect(sourceFeatures("fnb")).toBe(2)
		expect(sourceFeatures("pullers")).toBe(1)
	})

	it("tidak membuat peta baru saat state lain berubah", async () => {
		await setup()
		act(() => {
			mapActions.setSearchText("cobl")
			mapActions.setHover(3)
		})
		expect(FakeMap.instances).toHaveLength(1)
	})

	it("membingkai seluruh Bandung saat pertama muncul", async () => {
		await setup()
		expect(lastMap().fitBounds).toHaveBeenCalledTimes(1)
	})

	it("mengarahkan klik polygon ke alamat tanpa menggeser kamera", async () => {
		const view = await setup()
		act(() => lastMap().loadStyle())
		const fits = lastMap().fitBounds.mock.calls.length
		act(() => lastMap().emit("click:area-fill", { features: [{ properties: { id: 6 } }] }))
		expect(routeApiState.navigate.mock.calls.at(-1)?.[0].search({})).toEqual({ area: 6 })
		resetRouteApi({ area: 6 })
		view.rerender(<PetaMap />)
		expect(lastMap().fitBounds.mock.calls.length).toBe(fits)
	})

	it("menggeser kamera ke kecamatan bila pilihan datang dari tempat lain", async () => {
		const view = await setup()
		act(() => lastMap().loadStyle())
		const fits = lastMap().fitBounds.mock.calls.length
		resetRouteApi({ area: 6 })
		view.rerender(<PetaMap />)
		expect(lastMap().fitBounds.mock.calls.length).toBe(fits + 1)
	})

	it("menyimpan hover dari peta ke store", async () => {
		await setup()
		act(() => lastMap().loadStyle())
		act(() =>
			lastMap().emit("mousemove:area-fill", {
				features: [{ properties: { id: 4 } }],
				point: {},
				lngLat: {},
			}),
		)
		expect(mapStore.get().hoverAreaId).toBe(4)
	})

	it("hanya menampilkan catatan peta cadangan saat peta jalan gagal", async () => {
		await setup()
		expect(screen.queryByRole("status")).toBeNull()
		act(() => lastMap().emit("error", { error: { message: "Failed to fetch style" } }))
		expect(screen.getByRole("status")).toHaveTextContent(
			"Peta jalan tidak termuat. Batas kecamatan dan titik usaha tetap tampil",
		)
	})

	it("menampilkan catatan bila modul peta gagal dibuat, tanpa membuat halaman galat", async () => {
		FakeMap.failWith = new Error("Failed to initialize WebGL")
		await setup()
		expect(screen.getByRole("status")).toHaveTextContent("Peta belum bisa dimuat")
		expect(screen.getByRole("status")).toHaveTextContent("Daftar kecamatan tetap bisa dipakai")
		expect(screen.queryByRole("alert")).toBeNull()
	})

	it("menghancurkan peta dan membersihkan pengendali saat dilepas", async () => {
		const view = await setup()
		view.unmount()
		expect(lastMap().remove).toHaveBeenCalledTimes(1)
		expect(controllerStore.get().controller).toBeNull()
	})
})

import { act, renderHook } from "@testing-library/react"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useSidePanel } from "../use-side-panel.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

function setup() {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useSidePanel(), { wrapper })
}

describe("useSidePanel", () => {
	it("menampilkan ajakan memilih kecamatan bila belum ada pilihan", () => {
		const { result } = setup()
		expect(result.current.kind).toBe("empty")
		expect(result.current.label).toBe("Rincian kecamatan")
		expect(result.current.prompt).toMatchObject({
			title: "Pilih kecamatan untuk melihat rinciannya",
			hint: "Klik satu kecamatan di daftar atau di peta.",
			onAction: null,
		})
		expect(result.current.areaCard).toBeNull()
		expect(result.current.densityCard).toBeNull()
		expect(result.current.showCompare).toBe(false)
	})

	it("menampilkan rincian untuk kecamatan terpilih, termasuk nomor 0", () => {
		resetRouteApi({ area: 0 })
		const { result } = setup()
		expect(result.current.kind).toBe("detail")
		expect(result.current.areaCard).toEqual({ id: 0 })
		expect(result.current.densityCard).toBeNull()
		expect(result.current.prompt).toBeNull()
	})

	it("memberi pesan ramah, bukan diam, untuk nomor yang tidak ada di daftar", () => {
		resetRouteApi({ area: 999 })
		const { result } = setup()
		expect(result.current.kind).toBe("missing")
		expect(result.current.areaCard).toBeNull()
		expect(result.current.prompt).toMatchObject({
			title: "Kecamatan di tautan ini tidak ada",
			actionLabel: "Hapus pilihan",
		})
	})

	it.each([30, 31, 1000, 32767])(
		"menganggap nomor %i di luar 0 sampai 29 sebagai tidak dikenal",
		(id) => {
			resetRouteApi({ area: id })
			expect(setup().result.current.kind).toBe("missing")
		},
	)

	it("menghapus nomor dari alamat lewat tombol pada pesan", () => {
		resetRouteApi({ area: 999 })
		const { result } = setup()
		act(() => result.current.prompt?.onAction?.())
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({ area: 999 })).toEqual({
			area: undefined,
		})
	})

	it("memilih kartu kepadatan saat mode kepadatan", () => {
		resetRouteApi({ mode: "sebaran", area: 29 })
		const { result } = setup()
		expect(result.current).toMatchObject({
			kind: "detail",
			areaCard: null,
			densityCard: { id: 29 },
		})
	})

	it("memilih tampilan perbandingan bila diminta dengan dua area", () => {
		const { result } = setup()
		act(() => {
			mapActions.toggleCompare(1)
			mapActions.toggleCompare(2)
			mapActions.showCompare()
		})
		expect(result.current.kind).toBe("compare")
		expect(result.current.showCompare).toBe(true)
	})

	it("kembali ke rincian saat satu area dikeluarkan hingga tinggal satu", () => {
		resetRouteApi({ area: 3 })
		const { result } = setup()
		act(() => {
			mapActions.toggleCompare(1)
			mapActions.toggleCompare(2)
			mapActions.showCompare()
			mapActions.toggleCompare(2)
		})
		expect(result.current.kind).toBe("detail")
		expect(result.current.areaCard).toEqual({ id: 3 })
		expect(result.current.showCompare).toBe(false)
	})
})

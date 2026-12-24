import { act, renderHook, waitFor } from "@testing-library/react"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockDetail, mockDetailProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useAreaDensityCard } from "../use-area-density-card.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	resetRouteApi({ mode: "sebaran", area: 0 })
	mockDetail()
})

function setup(areaId = 0) {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useAreaDensityCard(areaId), { wrapper })
}

function search(previous: Record<string, unknown> = {}) {
	return routeApiState.navigate.mock.calls.at(-1)?.[0].search(previous)
}

describe("useAreaDensityCard", () => {
	it("memberi judul kepadatan lebih dulu, lalu kalimat jumlah dan luas setelah data tiba", async () => {
		const { result } = setup()
		expect(result.current.header).toMatchObject({
			title: "Kiaracondong",
			rankLine: "Terpadat ke-1 dari 30 kecamatan",
			value: "195",
			verdict: null,
		})
		await waitFor(() => expect(result.current.body).not.toBeNull())
		expect(result.current.body?.sentence).toContain("seluas 7,2 km²")
	})

	it("menyediakan skor kedua profil dari daftar tanpa permintaan tambahan", () => {
		const { result } = setup()
		expect(result.current.scores).toEqual([
			{ mode: "kopi", label: "Kedai kopi", value: "89", ariaLabel: "Kedai kopi, skor 89" },
			{ mode: "makan", label: "Warung makan", value: "60", ariaLabel: "Warung makan, skor 60" },
		])
	})

	it("pindah ke mode profil terakhir lewat tombol utama", () => {
		mapActions.rememberProfile("makan")
		resetRouteApi({ mode: "sebaran", area: 0 })
		const { result } = setup()
		expect(result.current.primaryLabel).toBe("Lihat skor warung makan")
		act(() => result.current.showProfile())
		expect(search()).toEqual({ mode: "makan" })
	})

	it("pindah ke mode pilihan lewat showScore", () => {
		const { result } = setup()
		act(() => result.current.showScore("makan"))
		expect(search()).toEqual({ mode: "makan" })
	})

	it("melaporkan 404 tanpa coba lagi", async () => {
		mockDetailProblem(404, "NOT_FOUND")
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.problem?.onRetry).toBeNull()
	})

	it("tidak membuat judul bila kecamatan tidak ada di daftar", () => {
		expect(setup(404).result.current.header).toBeNull()
	})
})

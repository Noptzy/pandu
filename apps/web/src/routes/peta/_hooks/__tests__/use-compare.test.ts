import { act, renderHook, waitFor } from "@testing-library/react"
import { accountPromptStore } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { buildComparison, mockCompare, mockCompareProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { HttpResponse, http } from "msw"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useCompare } from "../use-compare.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	accountPromptStore.setState(() => ({ kind: null }))
})

afterEach(() => {
	document.body.replaceChildren()
})

function pick(...ids: number[]) {
	for (const id of ids) mapActions.toggleCompare(id)
	mapActions.showCompare()
}

function setup() {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useCompare(), { wrapper })
}

describe("useCompare", () => {
	it("memuat perbandingan dengan nomor berurutan dan profil kedai kopi", async () => {
		const calls = mockCompare()
		pick(20, 11, 18)
		const { result } = setup()
		expect(result.current.isLoading).toBe(true)
		expect(result.current.heading.title).toBe("Perbandingan 3 kecamatan")
		await waitFor(() => expect(result.current.view).not.toBeNull())
		expect(result.current.isLoading).toBe(false)
		expect(calls[0]?.searchParams.get("ids")).toBe("20,11,18")
		expect(calls[0]?.searchParams.get("profile")).toBe("coffee")
		expect(result.current.view?.columns.map((column) => column.letter)).toEqual(["A", "B", "C"])
	})

	it("memakai profil warung makan dari alamat", async () => {
		const calls = mockCompare()
		resetRouteApi({ mode: "makan" })
		pick(1, 2)
		const { result } = setup()
		await waitFor(() => expect(result.current.view).not.toBeNull())
		expect(calls[0]?.searchParams.get("profile")).toBe("eatery")
	})

	it("tidak meminta ke server bila pilihan kurang dari dua", async () => {
		const calls = mockCompare()
		mapActions.toggleCompare(11)
		const { wrapper, queryClient } = createPetaWrapper()
		const { result } = renderHook(() => useCompare(), { wrapper })
		await act(async () => undefined)
		expect(queryClient.isFetching()).toBe(0)
		expect(calls).toHaveLength(0)
		expect(result.current.view).toBeNull()
		expect(result.current.isLoading).toBe(true)
	})

	it("melaporkan galat server dengan pesan ramah dan bisa dicoba lagi", async () => {
		mockCompareProblem(503, "UNAVAILABLE")
		pick(1, 2)
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.problem).toMatchObject({
			title: "Perbandingan belum bisa dimuat",
			message: "Layanan sedang bermasalah, coba lagi sebentar.",
			retryLabel: "Coba lagi",
			resetLabel: "Kosongkan pilihan",
		})
		mockCompare()
		act(() => result.current.problem?.onRetry?.())
		await waitFor(() => expect(result.current.view).not.toBeNull())
		expect(result.current.problem).toBeNull()
	})

	it("melaporkan 404 dan 422 tanpa tombol coba lagi", async () => {
		mockCompareProblem(404, "NOT_FOUND")
		pick(1, 2)
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.problem?.onRetry).toBeNull()
		expect(result.current.problem?.message).toContain("Salah satu kecamatan tidak ditemukan")
	})

	it("menyediakan tombol kosongkan pilihan pada galat", async () => {
		mockCompareProblem(500, "INTERNAL_ERROR")
		pick(1, 2)
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		act(() => result.current.problem?.onReset?.())
		expect(mapStore.get().compareIds).toEqual([])
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("memberi pesan sendiri bila perbandingan datang tanpa satu pun kolom", async () => {
		apiServer.use(
			http.get("/api/areas/compare", () => HttpResponse.json({ data: buildComparison([50, 51]) })),
		)
		pick(1, 2)
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.view).toBeNull()
		expect(result.current.problem?.message).toContain("Belum ada kecamatan yang bisa dibandingkan")
		expect(result.current.problem?.onRetry).toBeNull()
		expect(result.current.problem?.onReset).toBeTypeOf("function")
	})

	it("menutup perbandingan tanpa berpindah alamat bila tidak ada kecamatan terpilih", () => {
		mockCompare()
		pick(1, 2)
		const { result } = setup()
		act(() => result.current.close())
		expect(mapStore.get().panelView).toBe("detail")
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("menutup perbandingan sambil menutup kecamatan yang terbuka", () => {
		mockCompare()
		resetRouteApi({ area: 7 })
		pick(1, 2)
		const { result } = setup()
		act(() => result.current.close())
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
	})

	it("membuka ajakan masuk untuk menyimpan perbandingan", () => {
		mockCompare()
		pick(1, 2, 3)
		const { result } = setup()
		act(() => result.current.save())
		expect(accountPromptStore.get().kind).toBe("compare")
	})
})

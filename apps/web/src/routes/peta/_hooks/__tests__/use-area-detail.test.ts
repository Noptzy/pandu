import { act, renderHook, waitFor } from "@testing-library/react"
import { REQUEST_TIMEOUT_MS } from "@web/libs/api"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mockDetail, mockDetailProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { delay, HttpResponse, http } from "msw"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useAreaDetail } from "../use-area-detail.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	mockDetail()
})

function setup(areaId = 0) {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useAreaDetail(areaId), { wrapper })
}

describe("useAreaDetail", () => {
	it("memuat lalu berisi", async () => {
		const { result } = setup()
		expect(result.current.isLoading).toBe(true)
		await waitFor(() => expect(result.current.isLoading).toBe(false))
		expect(result.current.detail?.name).toBe("Coblong")
		expect(result.current.problem).toBeNull()
	})

	it("mengikuti profil yang dipilih", async () => {
		resetRouteApi({ mode: "makan" })
		const { result } = setup()
		expect(result.current.profile).toBe("makan")
		await waitFor(() => expect(result.current.isLoading).toBe(false))
	})

	it("gagal dengan pesan ramah dan bisa dicoba lagi saat galat server", async () => {
		mockDetailProblem(500, "INTERNAL_ERROR")
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.isLoading).toBe(false)
		expect(result.current.problem).toMatchObject({
			title: "Rincian belum bisa dimuat",
			message: "Layanan sedang bermasalah, coba lagi sebentar.",
			retryLabel: "Coba lagi",
		})
		mockDetail()
		act(() => result.current.problem?.onRetry?.())
		await waitFor(() => expect(result.current.problem).toBeNull())
		await waitFor(() => expect(result.current.detail).not.toBeNull())
	})

	it("menandai 404 sebagai tidak bisa dicoba lagi dengan pesan khusus", async () => {
		mockDetailProblem(404, "NOT_FOUND")
		const { result } = setup(404)
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.problem?.onRetry).toBeNull()
		expect(result.current.problem?.message).toMatch(/tidak ditemukan/)
	})

	it("menandai 422 sebagai tidak bisa dicoba lagi", async () => {
		mockDetailProblem(422, "VALIDATION_FAILED", "ID_OUT_OF_RANGE")
		const { result } = setup(99)
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.problem).toMatchObject({
			message: "Nomor kecamatan tidak ada dalam daftar.",
			onRetry: null,
		})
	})

	it("mematikan tombol kosongkan karena kartu rincian tidak punya aksi itu", async () => {
		mockDetailProblem(500, "INTERNAL_ERROR")
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.problem?.onReset).toBeNull()
	})
})

describe("useAreaDetail saat server tidak menjawab", () => {
	afterEach(() => {
		vi.useRealTimers()
	})

	it("menyerah setelah satu batas waktu dengan pesan ramah dan tetap menawarkan Coba lagi", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		let calls = 0
		apiServer.use(
			http.get("/api/areas/:id", async () => {
				calls += 1
				await delay("infinite")
				return HttpResponse.json({})
			}),
		)
		const { result } = setup()
		await act(async () => {
			await vi.advanceTimersByTimeAsync(REQUEST_TIMEOUT_MS * 4)
		})
		expect(result.current.problem).toMatchObject({
			message: "Layanan sedang bermasalah, coba lagi sebentar.",
			title: "Rincian belum bisa dimuat",
		})
		expect(result.current.problem?.onRetry).toBeTypeOf("function")
		expect(calls).toBe(1)
	})
})

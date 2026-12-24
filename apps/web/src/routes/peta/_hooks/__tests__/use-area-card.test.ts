import { act, renderHook, waitFor } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { toastStore } from "@web/components/ui/toast-store.ts"
import { accountPromptStore } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockDetail, mockDetailProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useAreaCard } from "../use-area-card.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	clearToasts()
	resetRouteApi()
	accountPromptStore.setState(() => ({ kind: null }))
	mockDetail()
})

function setup(areaId = 0) {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useAreaCard(areaId), { wrapper })
}

describe("useAreaCard", () => {
	it("menyiapkan judul dari daftar lebih dulu, lalu isi dari rincian", async () => {
		const { result } = setup()
		expect(result.current.isLoading).toBe(true)
		expect(result.current.body).toBeNull()
		expect(result.current.header).toMatchObject({
			title: "Kiaracondong",
			rankLine: "Peringkat 1 dari 30 untuk kedai kopi",
			value: "89",
		})
		await waitFor(() => expect(result.current.body).not.toBeNull())
		expect(result.current.isLoading).toBe(false)
		expect(result.current.body?.sentence).toContain("Keyakinan data tinggi")
		expect(result.current.body?.factors?.items).toHaveLength(6)
	})

	it("tidak membuat judul bila kecamatan tidak ada di daftar", () => {
		expect(setup(404).result.current.header).toBeNull()
	})

	it("mengikuti profil warung makan", async () => {
		resetRouteApi({ mode: "makan" })
		const { result } = setup()
		expect(result.current.header?.rankLine).toBe("Peringkat 30 dari 30 untuk warung makan")
		await waitFor(() => expect(result.current.body).not.toBeNull())
	})

	it("memberi label dan ikon tombol perbandingan sesuai status", () => {
		const { result } = setup()
		expect(result.current.compare).toMatchObject({
			label: "Bandingkan",
			icon: "cols",
			pressed: false,
		})
		act(() => result.current.compare.toggle())
		expect(result.current.compare).toMatchObject({
			label: "Dibandingkan",
			pressed: true,
			icon: "check",
		})
		expect(mapStore.get().compareIds).toEqual([0])
	})

	it("memunculkan toast saat perbandingan sudah penuh", () => {
		for (const id of [5, 6, 7]) mapActions.toggleCompare(id)
		const { result } = setup()
		act(() => result.current.compare.toggle())
		expect(toastStore.get().items[0]?.title).toBe("Maksimal 3 kecamatan")
	})

	it("membuka ajakan masuk untuk simpan incaran", () => {
		const { result } = setup()
		expect(result.current.save.label).toBe("Simpan ke incaran")
		act(() => result.current.save.open())
		expect(accountPromptStore.get().kind).toBe("save")
	})

	it("menutup rincian dengan menghapus kecamatan dari alamat", () => {
		const { result } = setup()
		act(() => result.current.close())
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({ area: 0 })).toEqual({
			area: undefined,
		})
	})

	it("melaporkan galat dengan pesan ramah", async () => {
		mockDetailProblem(500, "INTERNAL_ERROR")
		const { result } = setup()
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		expect(result.current.problem?.onRetry).toBeTypeOf("function")
		expect(result.current.header?.title).toBe("Kiaracondong")
	})
})

import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { accountPromptStore } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { buildComparison, mockCompare, mockCompareProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { CompareCard } from "../compare-card.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	accountPromptStore.setState(() => ({ kind: null }))
	for (const id of [11, 18, 20]) mapActions.toggleCompare(id)
	mapActions.showCompare()
})

function setup() {
	const { wrapper } = createPetaWrapper()
	return render(<CompareCard />, { wrapper })
}

async function table() {
	return await screen.findByRole("table", { name: "Perbandingan kecamatan" })
}

describe("CompareCard saat jaringan atau server bermasalah", () => {
	it("memberi pesan ramah saat jaringan putus dan pulih lewat Coba lagi", async () => {
		apiServer.use(http.get("/api/areas/compare", () => HttpResponse.error()))
		setup()
		const alert = await screen.findByRole("alert", {}, { timeout: 8000 })
		expect(alert).toHaveTextContent("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(document.body).not.toHaveTextContent(/failed to fetch|network|ECONN/i)
		mockCompare()
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		await table()
	}, 12000)

	it("menyebut waktu tunggu saat 429 dengan Retry-After dan tetap bisa dicoba lagi", async () => {
		apiServer.use(
			http.get("/api/areas/compare", () => {
				const rejected = problemResponse({ status: 429, code: "TOO_MANY_REQUESTS" })
				return new HttpResponse(rejected.body, {
					status: 429,
					headers: { "Content-Type": "application/problem+json", "Retry-After": "30" },
				})
			}),
		)
		setup()
		const alert = await screen.findByRole("alert")
		expect(alert).toHaveTextContent("Terlalu sering mencoba. Coba lagi dalam 30 detik.")
		expect(screen.getByRole("button", { name: "Coba lagi" })).toBeVisible()
		expect(screen.getByRole("button", { name: "Kosongkan pilihan" })).toBeVisible()
	})

	it("memberi pesan sendiri bila perbandingan datang tanpa satu pun kolom", async () => {
		apiServer.use(
			http.get("/api/areas/compare", () => HttpResponse.json({ data: buildComparison([50, 51]) })),
		)
		setup()
		const alert = await screen.findByRole("alert")
		expect(alert).toHaveTextContent("Belum ada kecamatan yang bisa dibandingkan")
		expect(screen.queryByRole("table")).toBeNull()
		expect(screen.queryByRole("button", { name: "Coba lagi" })).toBeNull()
		await userEvent.click(screen.getByRole("button", { name: "Kosongkan pilihan" }))
		expect(mapStore.get().compareIds).toEqual([])
	})
})

describe("CompareCard menyimpan perbandingan", () => {
	it("membuka ajakan masuk bernama perbandingan saat Simpan perbandingan ditekan", async () => {
		mockCompare()
		setup()
		await table()
		await userEvent.click(screen.getByRole("button", { name: "Simpan perbandingan" }))
		expect(accountPromptStore.get().kind).toBe("compare")
	})

	it("tetap tersedia walau tabel belum termuat atau gagal", async () => {
		mockCompareProblem(500, "INTERNAL_ERROR")
		setup()
		await screen.findByRole("alert", {}, { timeout: 8000 })
		await userEvent.click(screen.getByRole("button", { name: "Simpan perbandingan" }))
		expect(accountPromptStore.get().kind).toBe("compare")
	}, 12000)
})

describe("CompareCard saat satu kecamatan dikeluarkan", () => {
	it("tidak berkedip ke kerangka dan memindahkan fokus ke tombol kolom tetangga", async () => {
		mockCompare({ delayMs: 120 })
		setup()
		await table()
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Lengkong" }))
		expect(screen.queryByRole("status", { name: "Memuat perbandingan" })).toBeNull()
		expect(screen.getByRole("table", { name: "Perbandingan kecamatan" })).toBeVisible()
		expect(screen.queryByRole("button", { name: "Keluarkan Lengkong" })).toBeNull()
		expect(screen.getByRole("button", { name: "Keluarkan Sukajadi" })).toHaveFocus()
		await waitFor(() => expect(screen.getByText(/dengan skor/)).toBeVisible())
		expect(screen.getByRole("button", { name: "Keluarkan Sukajadi" })).toHaveFocus()
	})

	it("memilih kolom sebelumnya bila kolom terakhir yang dikeluarkan", async () => {
		mockCompare()
		setup()
		await table()
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Sukajadi" }))
		expect(screen.getByRole("button", { name: "Keluarkan Lengkong" })).toHaveFocus()
	})

	it("menyembunyikan ringkasan dan penanda unggul lama selama data baru belum tiba", async () => {
		mockCompare({ delayMs: 150 })
		setup()
		await table()
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Lengkong" }))
		expect(screen.queryByText("Lengkong unggul")).toBeNull()
		expect(screen.queryByText("Unggul")).toBeNull()
	})
})

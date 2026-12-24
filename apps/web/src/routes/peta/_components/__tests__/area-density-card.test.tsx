import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockDetail, mockDetailProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { AreaDensityCard } from "../area-density-card.tsx"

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
	return render(<AreaDensityCard areaId={areaId} />, { wrapper })
}

function lastSearch(previous: Record<string, unknown> = {}) {
	const calls = routeApiState.navigate.mock.calls
	return calls[calls.length - 1]?.[0].search(previous)
}

vi.setConfig({ testTimeout: 30_000 })

describe("AreaDensityCard", () => {
	it("menampilkan kepadatan, peringkat kepadatan, jenis usaha, dan luas", async () => {
		setup()
		expect(
			await screen.findByText(/223 kafe, 475 restoran, dan 60 kedai camilan .+ seluas 7,2 km²/),
		).toBeVisible()
		expect(screen.getByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(screen.getByText("Terpadat ke-1 dari 30 kecamatan")).toBeVisible()
		expect(screen.getByText("195")).toBeVisible()
		expect(screen.getByText("titik usaha per km²")).toBeVisible()
	})

	it("menjelaskan pesaing yang sudah ada dengan bahasa biasa", async () => {
		setup()
		expect(
			await screen.findByText(
				"223 kafe pasti terpetakan, ditambah 40 yang belum pasti dan dihitung setengah",
			),
		).toBeVisible()
		expect(
			screen.getByText("Sekitar 97 ribu calon pelanggan tinggal di kecamatan ini"),
		).toBeVisible()
		expect(screen.getByText(/Titik dari OpenStreetMap dan Overture Maps/)).toBeVisible()
	})

	it("memakai kata restoran saat profil terakhir adalah warung makan", async () => {
		mapActions.rememberProfile("makan")
		setup()
		expect(await screen.findByText(/223 restoran pasti terpetakan/)).toBeVisible()
		expect(screen.getByRole("button", { name: "Lihat skor warung makan" })).toBeVisible()
	})

	it("menampilkan skor kedai kopi dan warung makan dan pindah mode saat ditekan", async () => {
		setup()
		await screen.findByText(/223 kafe, 475 restoran/)
		await userEvent.click(screen.getByRole("button", { name: "Warung makan, skor 60" }))
		expect(lastSearch()).toEqual({ mode: "makan" })
		await userEvent.click(screen.getByRole("button", { name: "Kedai kopi, skor 89" }))
		expect(lastSearch({ mode: "makan" })).toEqual({ mode: undefined })
	})

	it("kembali ke skor profil lewat tombol utama", async () => {
		setup()
		await userEvent.click(await screen.findByRole("button", { name: "Lihat skor kedai kopi" }))
		expect(lastSearch()).toEqual({ mode: undefined })
	})

	it("menutup rincian dengan menghapus kecamatan dari alamat", async () => {
		setup()
		await userEvent.click(screen.getByRole("button", { name: "Tutup rincian" }))
		expect(lastSearch({ area: 0, mode: "sebaran" })).toEqual({ area: undefined, mode: "sebaran" })
	})

	it("menampilkan kerangka saat memuat", async () => {
		mockDetail({}, 100)
		setup()
		expect(screen.getByRole("status", { name: "Memuat rincian kecamatan" })).toBeVisible()
		await screen.findByText(/223 kafe, 475 restoran/)
	})

	it("menampilkan pesan ramah dan Coba lagi saat gagal, tanpa teks server", async () => {
		mockDetailProblem(503, "UNAVAILABLE")
		setup()
		const alert = await screen.findByRole("alert")
		expect(alert).toHaveTextContent("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(screen.getByRole("button", { name: "Coba lagi" })).toBeVisible()
		expect(document.body).not.toHaveTextContent("Rincian dari server.")
	})

	it("memberi pesan ramah saat kecamatan tidak ditemukan", async () => {
		mockDetailProblem(404, "NOT_FOUND")
		setup()
		expect(await screen.findByRole("alert")).toHaveTextContent("Kecamatan ini tidak ditemukan.")
		expect(screen.queryByRole("button", { name: "Coba lagi" })).toBeNull()
	})

	it("tetap rapi dengan angka nol dan tanpa calon pelanggan", async () => {
		mockDetail({
			counts: { cafe: 0, restaurant: 0, snack: 0, total: 0 },
			competitors: 0,
			competitorsCertain: 0,
			potentialCustomers: 0,
		})
		setup()
		expect(await screen.findByText(/0 kafe, 0 restoran, dan 0 kedai camilan/)).toBeVisible()
		expect(screen.getByText("0 kafe pasti terpetakan")).toBeVisible()
		expect(screen.getByText("Sekitar 0 calon pelanggan tinggal di kecamatan ini")).toBeVisible()
	})
})

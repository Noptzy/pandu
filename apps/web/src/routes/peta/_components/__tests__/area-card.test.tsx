import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import { toastStore } from "@web/components/ui/toast-store.ts"
import { accountPromptStore } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockDetail, mockDetailProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { AreaCard } from "../area-card.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	clearToasts()
	resetRouteApi()
	accountPromptStore.setState(() => ({ kind: null }))
	resetRouteApi({ area: 0 })
	mockDetail()
})

function setup(areaId = 0) {
	const { wrapper } = createPetaWrapper()
	return render(<AreaCard areaId={areaId} />, { wrapper })
}

describe("AreaCard berisi", () => {
	it("menampilkan skor, vonis, kalimat ringkas, dan sumber data", async () => {
		const view = setup()
		expect(await screen.findByText(/Keyakinan data tinggi/)).toBeVisible()
		expect(screen.getByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(screen.getByText("Potensial.")).toBeVisible()
		expect(
			screen.getByText(/Ada 223 kafe dan 475 restoran untuk sekitar 97 ribu calon pelanggan/),
		).toBeVisible()
		expect(screen.getByText(/OpenStreetMap, Overture Maps, BPS/)).toBeVisible()
		expect(view.container.innerHTML).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(|hsl\(/i)
	})

	it("menampilkan enam faktor berurutan dengan bobot dan sumbangan", async () => {
		setup()
		await screen.findByText(/Keyakinan data tinggi/)
		const factors = screen.getByRole("heading", { name: /Enam faktor/ }).closest("section")
		const rows = within(factors as HTMLElement).getAllByRole("listitem")
		expect(rows.map((row) => row.firstElementChild?.textContent)).toEqual([
			"Permintaan",
			"Kecocokan pelanggan",
			"Persaingan",
			"Akses",
			"Penarik keramaian",
			"Daya beli",
		])
		expect(within(rows[0] as HTMLElement).getByText(/Bobot 20/)).toBeVisible()
		expect(
			within(rows[2] as HTMLElement).getByText(/makin sedikit pesaing makin tinggi/),
		).toBeVisible()
	})

	it("membersihkan judul alasan yang tertulis dua kali dan menampilkan risiko", async () => {
		setup()
		expect(
			await screen.findByText("Pembangkit kunjungan (kampus, kantor): 20 kampus, 150 kantor."),
		).toBeVisible()
		expect(screen.getByRole("heading", { name: "Cek dulu di lapangan" })).toBeVisible()
		expect(screen.getByText(/Kecocokan konsumen lemah/)).toBeVisible()
	})

	it("menyembunyikan bagian alasan dan risiko yang kosong", async () => {
		mockDetail({ reasons: [], risks: [] })
		setup()
		await screen.findByText(/Keyakinan data tinggi/)
		expect(screen.queryByRole("heading", { name: "Kenapa skornya begini" })).toBeNull()
		expect(screen.queryByRole("heading", { name: "Cek dulu di lapangan" })).toBeNull()
	})

	it("membungkus teks alasan yang sangat panjang tanpa meluber", async () => {
		const long = `Alasan ${"panjang".repeat(400)}`
		mockDetail({ reasons: [long] })
		setup()
		const item = await screen.findByText(long)
		expect(item.closest("ul")).toHaveClass("[overflow-wrap:anywhere]")
	})

	it("menahan angka ekstrem tanpa merusak tampilan", async () => {
		mockDetail({
			potentialCustomers: 9_876_543_210,
			counts: { cafe: 1_234_567, restaurant: 0, snack: 0, total: 1_234_567 },
		})
		setup()
		expect(
			await screen.findByText(/Ada 1\.234\.567 kafe dan 0 restoran untuk sekitar 9\.876\.543 ribu/),
		).toBeVisible()
	})
})

describe("AreaCard memuat dan gagal", () => {
	it("menampilkan kerangka bernama saat memuat lalu menggantinya dengan isi", async () => {
		mockDetail({}, 120)
		setup()
		expect(screen.getByRole("status", { name: "Memuat rincian kecamatan" })).toBeVisible()
		expect(screen.getByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		await screen.findByText(/Keyakinan data tinggi/)
		expect(screen.queryByRole("status", { name: "Memuat rincian kecamatan" })).toBeNull()
	})

	it("menampilkan pesan ramah tanpa teks server saat 500, lalu pulih lewat Coba lagi", async () => {
		mockDetailProblem(500, "INTERNAL_ERROR")
		setup()
		const alert = await screen.findByRole("alert")
		expect(alert).toHaveTextContent("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(document.body).not.toHaveTextContent("Rincian dari server.")
		mockDetail()
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(await screen.findByText(/Keyakinan data tinggi/)).toBeVisible()
		expect(screen.queryByRole("alert")).toBeNull()
	})

	it("memberi pesan ramah tanpa tombol coba lagi saat kecamatan tidak ditemukan", async () => {
		mockDetailProblem(404, "NOT_FOUND")
		setup()
		const alert = await screen.findByRole("alert")
		expect(alert).toHaveTextContent("Kecamatan ini tidak ditemukan.")
		expect(screen.queryByRole("button", { name: "Coba lagi" })).toBeNull()
		expect(screen.getByRole("button", { name: "Tutup rincian" })).toBeVisible()
	})

	it("menerjemahkan galat 422 menjadi kalimat isian tanpa coba lagi", async () => {
		mockDetailProblem(422, "VALIDATION_FAILED", "INVALID_ID")
		setup()
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Nomor kecamatan harus berupa angka bulat.",
		)
		expect(screen.queryByRole("button", { name: "Coba lagi" })).toBeNull()
	})
})

describe("AreaCard tindakan", () => {
	it("menambah dan mengeluarkan kecamatan dari perbandingan", async () => {
		setup()
		await userEvent.click(await screen.findByRole("button", { name: "Bandingkan" }))
		expect(mapStore.get().compareIds).toEqual([0])
		expect(screen.getByRole("button", { name: "Dibandingkan" })).toHaveAttribute(
			"aria-pressed",
			"true",
		)
		await userEvent.click(screen.getByRole("button", { name: "Dibandingkan" }))
		expect(mapStore.get().compareIds).toEqual([])
	})

	it("memberi tahu dengan ramah saat perbandingan sudah berisi tiga kecamatan", async () => {
		mapActions.toggleCompare(5)
		mapActions.toggleCompare(6)
		mapActions.toggleCompare(7)
		setup()
		await userEvent.click(await screen.findByRole("button", { name: "Bandingkan" }))
		expect(mapStore.get().compareIds).toEqual([5, 6, 7])
		expect(toastStore.get().items[0]).toMatchObject({
			kind: "info",
			title: "Maksimal 3 kecamatan",
		})
	})

	it("membuka ajakan masuk saat menekan simpan ke incaran", async () => {
		setup()
		await userEvent.click(await screen.findByRole("button", { name: "Simpan ke incaran" }))
		expect(accountPromptStore.get().kind).toBe("save")
	})

	it("bisa dioperasikan dengan papan ketik saja", async () => {
		setup()
		await screen.findByText(/Keyakinan data tinggi/)
		await userEvent.tab()
		expect(screen.getByRole("button", { name: "Tutup rincian" })).toHaveFocus()
		await userEvent.tab()
		expect(screen.getByRole("button", { name: "Bandingkan" })).toHaveFocus()
		await userEvent.keyboard("{Enter}")
		await waitFor(() => expect(mapStore.get().compareIds).toEqual([0]))
	})
})

describe("AreaCard data kosong", () => {
	it("tidak membuat bagian faktor bila API tidak mengirim faktor", async () => {
		mockDetail({ factors: [], confidence: "" })
		setup()
		await screen.findByText(/calon pelanggan\./)
		expect(screen.queryByRole("heading", { name: /Enam faktor/ })).toBeNull()
		expect(screen.queryByText(/Keyakinan data/)).toBeNull()
	})
})

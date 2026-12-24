import { act, render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { accountPromptStore } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare, mockCompareProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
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

describe("CompareCard berisi", () => {
	it("menampilkan judul, ringkasan dari API, dan tabel tiga kecamatan", async () => {
		mockCompare()
		setup()
		const grid = await table()
		expect(
			screen.getByRole("heading", { level: 2, name: "Perbandingan 3 kecamatan" }),
		).toBeVisible()
		expect(screen.getByText("Untuk kedai kopi, skor dari rumus yang sama")).toBeVisible()
		expect(screen.getByText("Lengkong unggul")).toBeVisible()
		expect(screen.getByText(/dengan skor 75/)).toBeVisible()
		const headers = within(grid).getAllByRole("columnheader")
		expect(headers).toHaveLength(4)
		expect(headers[1]).toHaveTextContent("A")
		expect(headers[1]).toHaveTextContent("Coblong")
		expect(headers[2]).toHaveTextContent("B")
		expect(headers[3]).toHaveTextContent("C")
	})

	it("menyorot pemenang dan menandai nilai tertinggi di tiap baris faktor", async () => {
		mockCompare()
		setup()
		const grid = await table()
		const winner = within(grid).getAllByRole("columnheader")[2]
		expect(winner).toHaveAttribute("data-highlighted", "true")
		expect(winner).toHaveTextContent("Unggul")
		expect(within(grid).getAllByRole("columnheader")[1]).not.toHaveAttribute("data-highlighted")
		const demand = within(grid).getByRole("row", { name: /Permintaan/ })
		expect(within(demand).getByText("(Tertinggi)").closest("td")).toHaveTextContent("83")
		const competition = within(grid).getByRole("row", { name: /Persaingan/ })
		expect(within(competition).getByText("(Tertinggi)").closest("td")).toHaveTextContent("30")
	})

	it("menampilkan skor, vonis, jumlah kafe, dan calon pelanggan", async () => {
		mockCompare()
		setup()
		const grid = await table()
		expect(
			within(within(grid).getByRole("row", { name: /^Skor/ })).getAllByRole("cell"),
		).toHaveLength(3)
		expect(within(grid).getByRole("row", { name: /Vonis/ })).toHaveTextContent("Perlu cek lapangan")
		expect(within(grid).getByRole("row", { name: /^Kafe/ })).toHaveTextContent("223")
		expect(within(grid).getByRole("row", { name: /Calon pelanggan/ })).toHaveTextContent("97 ribu")
	})

	it("memakai profil warung makan dan baris restoran", async () => {
		resetRouteApi({ mode: "makan" })
		const calls = mockCompare()
		setup()
		const grid = await table()
		expect(calls[0]?.searchParams.get("profile")).toBe("eatery")
		expect(calls[0]?.searchParams.get("ids")).toBe("11,18,20")
		expect(screen.getByText("Untuk warung makan, skor dari rumus yang sama")).toBeVisible()
		expect(within(grid).getByRole("row", { name: /^Restoran/ })).toHaveTextContent("475")
	})

	it("membungkus nama kecamatan sangat panjang dan tetap memakai token warna", async () => {
		mockCompare()
		const view = setup()
		await table()
		expect(view.container.innerHTML).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(|hsl\(/i)
		expect(within(view.container).getAllByRole("columnheader")[1]?.innerHTML).toContain(
			"[overflow-wrap:anywhere]",
		)
	})
})

describe("CompareCard tindakan", () => {
	it("mengeluarkan satu kecamatan lalu memuat ulang tabel dua kolom", async () => {
		const calls = mockCompare()
		setup()
		await table()
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Lengkong" }))
		await waitFor(() => expect(calls.at(-1)?.searchParams.get("ids")).toBe("11,20"))
		await waitFor(() =>
			expect(screen.getByRole("heading", { level: 2 })).toHaveTextContent(
				"Perbandingan 2 kecamatan",
			),
		)
		expect(mapStore.get().compareIds).toEqual([11, 20])
		expect(mapStore.get().panelView).toBe("compare")
	})

	it("kembali ke rincian saat tinggal satu kecamatan", async () => {
		mockCompare()
		setup()
		await table()
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Coblong" }))
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Lengkong" }))
		expect(mapStore.get().compareIds).toEqual([20])
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("menutup perbandingan dan juga rincian yang terbuka", async () => {
		mockCompare()
		resetRouteApi({ area: 11 })
		setup()
		await table()
		await userEvent.click(screen.getByRole("button", { name: "Tutup perbandingan" }))
		expect(mapStore.get().panelView).toBe("detail")
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({ area: 11 })).toEqual({
			area: undefined,
		})
	})

	it("bisa dioperasikan dengan papan ketik", async () => {
		mockCompare()
		setup()
		await table()
		act(() => screen.getByRole("button", { name: "Tutup perbandingan" }).focus())
		await userEvent.tab()
		expect(screen.getByRole("button", { name: "Keluarkan Coblong" })).toHaveFocus()
		await userEvent.keyboard("{Enter}")
		expect(mapStore.get().compareIds).toEqual([18, 20])
	})
})

describe("CompareCard memuat dan gagal", () => {
	it("menampilkan kerangka bernama saat memuat", async () => {
		mockCompare({ delayMs: 100 })
		setup()
		expect(screen.getByRole("status", { name: "Memuat perbandingan" })).toBeVisible()
		expect(screen.getByRole("heading", { level: 2 })).toHaveTextContent("Perbandingan 3 kecamatan")
		await table()
	})

	it("menampilkan pesan ramah saat server galat dan pulih lewat Coba lagi", async () => {
		mockCompareProblem(500, "INTERNAL_ERROR")
		setup()
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(document.body).not.toHaveTextContent("Rincian dari server.")
		mockCompare()
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		await table()
	})

	it("menangani kecamatan yang hilang (404) dengan pilihan mengosongkan pilihan", async () => {
		mockCompareProblem(404, "NOT_FOUND")
		setup()
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Salah satu kecamatan tidak ditemukan.",
		)
		expect(screen.queryByRole("button", { name: "Coba lagi" })).toBeNull()
		await userEvent.click(screen.getByRole("button", { name: "Kosongkan pilihan" }))
		expect(mapStore.get().compareIds).toEqual([])
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("menerjemahkan galat 422 jumlah kecamatan tanpa teks server", async () => {
		mockCompareProblem(422, "VALIDATION_FAILED", "AREA_COUNT")
		setup()
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Pilih dua sampai tiga kecamatan untuk dibandingkan.",
		)
		expect(document.body).not.toHaveTextContent("Rincian dari server.")
		expect(screen.queryByRole("button", { name: "Coba lagi" })).toBeNull()
	})
})

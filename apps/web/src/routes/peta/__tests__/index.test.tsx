import { screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { resetFakes } from "@web/components/features/map/__tests__/fake-maplibre.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mockPetaApi } from "@web/test-utils/peta-fixtures.ts"
import { renderPeta } from "@web/test-utils/render-peta.tsx"
import { delay, HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { layerActions } from "../_stores/layers-store.ts"
import { mapActions } from "../_stores/map-store.ts"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

const LOAD_MS = 5000
const FRIENDLY = "Layanan sedang bermasalah, coba lagi sebentar."

beforeEach(() => {
	resetFakes()
	mapActions.reset()
	mockPetaApi()
})

describe("rute /peta", () => {
	it("memuat data lalu menampilkan halaman berisi", async () => {
		renderPeta("/peta")
		expect(await screen.findByRole("listbox", {}, { timeout: LOAD_MS })).toBeVisible()
	})

	it("menampilkan rangka memuat, bukan layar kosong, selama data datang", async () => {
		apiServer.use(
			http.get("/api/areas", async () => {
				await delay(150)
				return HttpResponse.json({ data: [] })
			}),
		)
		renderPeta("/peta")
		expect(
			await screen.findByRole(
				"status",
				{ name: "Memuat peta dan daftar kecamatan" },
				{ timeout: LOAD_MS },
			),
		).toHaveAttribute("aria-busy", "true")
		expect(
			await screen.findByText("Data kecamatan belum tersedia", {}, { timeout: LOAD_MS }),
		).toBeVisible()
	})

	it("menampilkan keadaan kosong ramah bila API mengembalikan nol kecamatan", async () => {
		mockPetaApi({ count: 0 })
		renderPeta("/peta")
		expect(
			await screen.findByText("Data kecamatan belum tersedia", {}, { timeout: LOAD_MS }),
		).toBeVisible()
		expect(screen.queryByRole("listbox")).toBeNull()
	})

	it("menampilkan galat 404 dengan pesan ramah dan tombol coba lagi yang memulihkan halaman", async () => {
		let healthy = false
		apiServer.use(
			http.get("/api/map/areas", () =>
				healthy
					? HttpResponse.json({ type: "FeatureCollection", features: [] })
					: problemResponse({ status: 404, code: "NOT_FOUND" }),
			),
		)
		renderPeta("/peta")
		expect(await screen.findByRole("alert", {}, { timeout: LOAD_MS })).toHaveTextContent(
			"Data tidak ditemukan.",
		)
		healthy = true
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(await screen.findByRole("listbox", {}, { timeout: LOAD_MS })).toBeVisible()
	})

	it("menyembunyikan teks server saat terjadi galat 500", async () => {
		apiServer.use(
			http.get("/api/areas", () =>
				problemResponse({
					status: 500,
					code: "INTERNAL_ERROR",
					detail: "panic at db.rs:42 password=rahasia",
				}),
			),
		)
		renderPeta("/peta")
		expect(await screen.findByRole("alert", {}, { timeout: 10000 })).toHaveTextContent(FRIENDLY)
		expect(document.body).not.toHaveTextContent("rahasia")
		expect(document.body).not.toHaveTextContent("db.rs")
	}, 15000)

	it("menampilkan pesan ramah saat jaringan putus", async () => {
		apiServer.use(http.get("/api/map/points", () => HttpResponse.error()))
		renderPeta("/peta")
		expect(await screen.findByRole("alert", {}, { timeout: 10000 })).toHaveTextContent(FRIENDLY)
		expect(screen.getByRole("link", { name: "Kembali ke beranda" })).toBeVisible()
	}, 15000)

	it("tetap membuka halaman dengan parameter yang tidak dikenal", async () => {
		renderPeta("/peta?sembarang=1&mode=rusak")
		const list = await screen.findByRole("listbox", {}, { timeout: LOAD_MS })
		expect(within(list).getAllByRole("option")).toHaveLength(30)
	})

	it("mengembalikan lapisan peta ke bawaan setiap kali halaman dimasuki", async () => {
		layerActions.set("kafe", false)
		layerActions.set("mal", true)
		renderPeta("/peta")
		await screen.findByRole("listbox", {}, { timeout: LOAD_MS })
		await userEvent.click(screen.getByRole("button", { name: "Lapisan peta" }))
		expect(screen.getByRole("checkbox", { name: /Kafe/ })).toBeChecked()
		expect(screen.getByRole("checkbox", { name: /Mal/ })).not.toBeChecked()
	})

	it("menampilkan layar galat dengan kode bantuan kecil saat server menolak", async () => {
		apiServer.use(
			http.get("/api/map/areas", () => problemResponse({ status: 404, code: "NOT_FOUND" })),
		)
		renderPeta("/peta")
		expect(await screen.findByRole("alert", {}, { timeout: LOAD_MS })).toHaveTextContent(
			"Data tidak ditemukan.",
		)
		expect(screen.getByText("Kode bantuan: 0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21")).toBeVisible()
	})

	it("menampilkan layar galat ramah saat batas kecamatan dari server bentuknya rusak", async () => {
		apiServer.use(
			http.get("/api/map/areas", () =>
				HttpResponse.json({
					type: "FeatureCollection",
					features: [{ type: "Feature", properties: { id: 1, name: "X" }, geometry: null }],
				}),
			),
		)
		renderPeta("/peta")
		expect(await screen.findByRole("alert", {}, { timeout: LOAD_MS })).toHaveTextContent(FRIENDLY)
		expect(document.body).not.toHaveTextContent("TypeError")
	})

	it("memulai dari state bersih setiap kali halaman dimasuki", async () => {
		mapActions.setSearchText("sisa pencarian lama")
		renderPeta("/peta")
		await screen.findByRole("listbox", {}, { timeout: LOAD_MS })
		await waitFor(() =>
			expect(screen.getByRole("textbox", { name: "Cari kecamatan" })).toHaveValue(""),
		)
	})
})

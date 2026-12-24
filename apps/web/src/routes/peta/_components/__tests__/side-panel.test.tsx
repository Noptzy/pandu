import { act, render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockDetail } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { SidePanel } from "../side-panel.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	mockDetail()
})

function setup() {
	const { wrapper } = createPetaWrapper()
	render(<SidePanel />, { wrapper })
}

describe("SidePanel", () => {
	it("menjadi wilayah bernama yang mengajak memilih kecamatan bila kosong", () => {
		setup()
		const panel = screen.getByRole("complementary", { name: "Rincian kecamatan" })
		expect(panel).toHaveAttribute("data-panel", "empty")
		expect(panel).toHaveTextContent("Pilih kecamatan untuk melihat rinciannya")
		expect(panel).toHaveTextContent("Klik satu kecamatan di daftar atau di peta.")
	})

	it("menyembunyikan ajakan di HP karena daftar sudah mengajak", () => {
		setup()
		expect(screen.getByRole("complementary", { name: "Rincian kecamatan" })).toHaveClass(
			"max-[900px]:hidden",
		)
	})

	it("menjadi lembar bawah selebar layar di HP, bukan kotak yang menciut", () => {
		setup()
		const frame = screen.getByRole("complementary", { name: "Rincian kecamatan" })
		for (const name of [
			"max-[900px]:fixed",
			"max-[900px]:left-0",
			"max-[900px]:right-0",
			"max-[900px]:w-auto",
		]) {
			expect(frame.classList.contains(name)).toBe(true)
		}
		expect(frame.className).not.toContain("right-auto")
	})

	it("tidak mengumumkan seluruh isinya, hanya judul kartu yang bersuara", async () => {
		resetRouteApi({ area: 0 })
		setup()
		expect(screen.getByRole("complementary", { name: "Rincian kecamatan" })).not.toHaveAttribute(
			"aria-live",
		)
		await screen.findByText(/Keyakinan data tinggi/)
		const live = document.querySelectorAll("[aria-live]")
		expect(live).toHaveLength(1)
		expect(live[0]?.tagName).toBe("H2")
	})

	it("menampilkan kartu rincian kecamatan terpilih dan tetap terlihat di HP", async () => {
		resetRouteApi({ area: 0 })
		setup()
		const panel = screen.getByRole("complementary", { name: "Rincian kecamatan" })
		expect(panel).toHaveAttribute("data-panel", "detail")
		expect(panel).not.toHaveClass("max-[900px]:hidden")
		expect(screen.getByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(await screen.findByText(/Keyakinan data tinggi/)).toBeVisible()
		expect(screen.queryByText("Pilih kecamatan untuk melihat rinciannya")).toBeNull()
	})

	it("menampilkan kartu kepadatan pada mode kepadatan", async () => {
		resetRouteApi({ mode: "sebaran", area: 0 })
		setup()
		expect(await screen.findByText("Pesaing yang sudah ada")).toBeVisible()
		expect(screen.queryByText("Enam faktor, dibanding kecamatan lain")).toBeNull()
	})

	it("memberi pesan ramah dan tombol hapus pilihan bila nomor kecamatan di alamat tidak ada", async () => {
		resetRouteApi({ area: 404 })
		setup()
		const panel = screen.getByRole("complementary")
		expect(panel).toHaveAttribute("data-panel", "missing")
		expect(panel).not.toHaveClass("max-[900px]:hidden")
		expect(panel).toHaveTextContent("Kecamatan di tautan ini tidak ada")
		expect(panel).toHaveTextContent("Pilih kecamatan dari daftar atau dari peta.")
		await userEvent.click(screen.getByRole("button", { name: "Hapus pilihan" }))
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({ area: 404 })).toEqual({
			area: undefined,
		})
	})

	it("tidak memuat rincian dari server untuk nomor yang tidak dikenal", () => {
		resetRouteApi({ area: 30 })
		setup()
		expect(screen.queryByText("Memuat rincian kecamatan")).toBeNull()
		expect(screen.queryByRole("heading", { level: 2 })).toBeNull()
	})

	it("memperlebar kartu saat membandingkan dua kecamatan", async () => {
		setup()
		act(() => {
			mapActions.toggleCompare(0)
			mapActions.toggleCompare(1)
			mapActions.showCompare()
		})
		const panel = screen.getByRole("complementary", { name: "Rincian kecamatan" })
		expect(panel).toHaveAttribute("data-panel", "compare")
		expect(panel.className).toContain("w-[min(640px,calc(100%-32px))]")
		expect(
			await screen.findByRole("heading", { level: 2, name: "Perbandingan 2 kecamatan" }),
		).toBeVisible()
	})

	it("menutup rincian dengan menghapus kecamatan dari alamat", async () => {
		resetRouteApi({ area: 3 })
		setup()
		await userEvent.click(screen.getByRole("button", { name: "Tutup rincian" }))
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({ area: 3 })).toEqual({
			area: undefined,
		})
	})
})

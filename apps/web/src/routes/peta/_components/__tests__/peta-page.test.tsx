import { act, screen, waitFor, within } from "@testing-library/react"
import { DEFAULT_LAYERS } from "@web/components/features/map"
import {
	FakeMarker,
	lastMap,
	resetFakes,
} from "@web/components/features/map/__tests__/fake-maplibre.ts"
import { LAYER_ID, pullerFilter } from "@web/components/features/map/map-layers.ts"
import { layerActions } from "@web/routes/peta/_stores/layers-store.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { openPeta, searchOf } from "@web/test-utils/open-peta.tsx"
import { mockPetaApi } from "@web/test-utils/peta-fixtures.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

beforeEach(() => {
	resetFakes()
	mapActions.reset()
	layerActions.reset()
	mockPetaApi()
	Element.prototype.scrollIntoView = vi.fn()
})

afterEach(() => document.documentElement.classList.remove("dark"))

vi.setConfig({ testTimeout: 30_000 })

describe("PetaPage", () => {
	it("menyusun bilah atas, daftar 30 kecamatan, peta, dan kartu peringkat satu", async () => {
		const { list, router } = await openPeta()
		expect(screen.getByRole("heading", { level: 1, name: "Peta F&B Kota Bandung" })).toBeVisible()
		expect(within(list).getAllByRole("option")).toHaveLength(30)
		expect(screen.getByRole("region", { name: "Peta kecamatan" })).toBeVisible()
		expect(await screen.findByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(searchOf(router)).toEqual({ area: 0 })
		expect(router.history.length).toBe(1)
		expect(screen.getAllByRole("main")).toHaveLength(1)
	})

	it("tidak membuka kartu apa pun di layar ponsel sampai dipilih", async () => {
		vi.stubGlobal("innerWidth", 375)
		const { router } = await openPeta()
		expect(screen.getByRole("complementary", { name: "Rincian kecamatan" })).toHaveTextContent(
			"Pilih kecamatan untuk melihat rinciannya",
		)
		expect(searchOf(router)).toEqual({})
		vi.unstubAllGlobals()
	})

	it("memilih dari daftar: alamat, sorotan, panel, dan kamera ikut berubah", async () => {
		const { list, router, user } = await openPeta()
		const fits = lastMap().fitBounds.mock.calls.length
		await user.click(within(list).getByRole("option", { name: /Coblong/ }))
		await waitFor(() => expect(searchOf(router)).toEqual({ area: 11 }))
		expect(screen.getByRole("heading", { level: 2, name: "Coblong" })).toBeVisible()
		expect(within(list).getByRole("option", { name: /Coblong/ })).toHaveAttribute(
			"aria-selected",
			"true",
		)
		expect(lastMap().fitBounds.mock.calls.length).toBe(fits + 1)
	})

	it("memilih dari peta: daftar menyorot dan menggulir tanpa menggeser kamera", async () => {
		const { list, router } = await openPeta()
		act(() => lastMap().loadStyle())
		const fits = lastMap().fitBounds.mock.calls.length
		act(() => lastMap().emit("click:area-fill", { features: [{ properties: { id: 2 } }] }))
		await waitFor(() => expect(searchOf(router)).toEqual({ area: 2 }))
		await waitFor(() =>
			expect(within(list).getByRole("option", { name: /Bandung Kulon/ })).toHaveAttribute(
				"aria-selected",
				"true",
			),
		)
		await waitFor(() => expect(Element.prototype.scrollIntoView).toHaveBeenCalled())
		expect(lastMap().fitBounds.mock.calls.length).toBe(fits)
	})

	it("menutup rincian dan menghapus kecamatan dari alamat", async () => {
		const { router, user } = await openPeta("/peta?area=3")
		await user.click(await screen.findByRole("button", { name: "Tutup rincian" }))
		await waitFor(() => expect(searchOf(router)).toEqual({}))
		expect(screen.getByRole("complementary", { name: "Rincian kecamatan" })).toHaveAttribute(
			"data-panel",
			"empty",
		)
	})

	it("mengganti mode lewat bilah atas dan tombol kembali memulihkannya", async () => {
		const { router, user } = await openPeta()
		await waitFor(() => expect(searchOf(router)).toEqual({ area: 0 }))
		await user.click(screen.getByText("Skor warung makan"))
		await waitFor(() => expect(searchOf(router)).toEqual({ area: 0, mode: "makan" }))
		expect(
			await screen.findByRole("listbox", { name: "Peringkat untuk warung makan" }),
		).toBeVisible()
		act(() => router.history.back())
		await waitFor(() => expect(searchOf(router)).toEqual({ area: 0 }))
		expect(await screen.findByRole("listbox", { name: "Peringkat untuk kedai kopi" })).toBeVisible()
	})

	it("membuka tautan yang dibagikan dengan mode dan kecamatan", async () => {
		await openPeta("/peta?mode=sebaran&area=0")
		expect(screen.getByRole("listbox", { name: "Kecamatan terpadat usaha F&B" })).toBeVisible()
		expect(screen.getByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(screen.getByRole("radio", { name: "Kepadatan F&B" })).toBeChecked()
	})

	it("mengganti mode dan kecamatan yang rusak di alamat dengan bawaannya", async () => {
		const { router } = await openPeta("/peta?mode=ngawur&area=-4")
		expect(screen.getByRole("listbox", { name: "Peringkat untuk kedai kopi" })).toBeVisible()
		await waitFor(() => expect(searchOf(router)).toEqual({ area: 0 }))
		expect(screen.getByRole("complementary", { name: "Rincian kecamatan" })).toHaveAttribute(
			"data-panel",
			"detail",
		)
	})

	it("membuka laci Cara menilai dan mengembalikan fokus saat Esc", async () => {
		const { user } = await openPeta()
		const opener = screen.getByRole("button", { name: "Cara menilai" })
		await user.click(opener)
		expect(await screen.findByRole("dialog", { name: "Cara PANDU menilai area" })).toBeVisible()
		expect(screen.getByRole("heading", { level: 3, name: "Bobot bawaan kedai kopi" })).toBeVisible()
		await user.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
		expect(opener).toHaveFocus()
	})

	it("memakai bobot warung makan di laci setelah mode makan dipilih", async () => {
		const { user } = await openPeta("/peta?mode=makan")
		await user.click(screen.getByRole("button", { name: "Cara menilai" }))
		expect(
			await screen.findByRole("heading", { level: 3, name: "Bobot bawaan warung makan" }),
		).toBeVisible()
	})

	it("tetap utuh dalam mode gelap", async () => {
		document.documentElement.classList.add("dark")
		const { list } = await openPeta()
		expect(within(list).getAllByRole("option")).toHaveLength(30)
		expect(screen.getByRole("button", { name: "Ganti ke mode terang" })).toBeVisible()
	})

	it("menampilkan legenda yang mengikuti mode", async () => {
		const { user } = await openPeta()
		expect(screen.getByText("Skor kedai kopi", { selector: "p" })).toBeVisible()
		await user.click(screen.getByText("Kepadatan F&B"))
		expect(await screen.findByText("Paling padat")).toBeVisible()
	})

	it("menyalakan lapisan penarik keramaian dari popover Lapisan peta", async () => {
		const { user } = await openPeta()
		act(() => lastMap().loadStyle())
		await user.click(screen.getByRole("button", { name: "Lapisan peta" }))
		await user.click(screen.getByRole("checkbox", { name: /Kampus/ }))
		expect(lastMap().setFilter).toHaveBeenLastCalledWith(
			LAYER_ID.pullers,
			pullerFilter({ ...DEFAULT_LAYERS, kampus: true }),
		)
	})

	it("membandingkan tiga kecamatan: bilah, huruf di peta, lalu tabel", async () => {
		mockCompare()
		const { list, user } = await openPeta()
		act(() => lastMap().loadStyle())
		for (const name of [/Coblong/, /Cibiru/, /Andir/]) {
			await user.click(within(list).getByRole("option", { name }))
			await user.click(await screen.findByRole("button", { name: "Bandingkan" }))
		}
		const bar = screen.getByRole("region", { name: "Kecamatan yang dibandingkan" })
		expect(within(bar).getAllByRole("listitem")).toHaveLength(3)
		expect(letterMarkers()).toEqual(["A", "B", "C"])
		await user.click(within(bar).getByRole("button", { name: "Lihat perbandingan" }))
		expect(await screen.findByRole("table", { name: "Perbandingan kecamatan" })).toBeVisible()
		expect(screen.queryByRole("region", { name: "Kecamatan yang dibandingkan" })).toBeNull()
		await user.click(within(list).getByRole("option", { name: /Cicendo/ }))
		expect(await screen.findByRole("heading", { level: 2, name: "Cicendo" })).toBeVisible()
	})
})

function letterMarkers() {
	return FakeMarker.instances
		.filter(
			(marker) => marker.element.classList.contains("letter") && !marker.remove.mock.calls.length,
		)
		.map((marker) => marker.element.textContent)
}

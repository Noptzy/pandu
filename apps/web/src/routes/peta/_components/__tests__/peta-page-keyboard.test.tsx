import { screen, waitFor, within } from "@testing-library/react"
import { resetFakes } from "@web/components/features/map/__tests__/fake-maplibre.ts"
import { accountPromptActions } from "@web/routes/peta/_stores/account-prompt-store.ts"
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

const SLOW = { timeout: 20_000 }

beforeEach(() => {
	resetFakes()
	mapActions.reset()
	layerActions.reset()
	accountPromptActions.close()
	mockPetaApi()
	mockCompare()
	Element.prototype.scrollIntoView = vi.fn()
})

afterEach(() => document.documentElement.classList.remove("dark"))

async function chooseForComparison(
	view: Awaited<ReturnType<typeof openPeta>>,
	names: readonly RegExp[],
) {
	for (const name of names) {
		await view.user.click(within(view.list).getByRole("option", { name }))
		await view.user.click(await screen.findByRole("button", { name: /^Bandingkan$/ }))
	}
}

describe("PetaPage fokus dan papan ketik", SLOW, () => {
	it("memindahkan fokus ke judul kartu setelah kecamatan dipilih dari daftar", async () => {
		const view = await openPeta()
		await view.user.click(within(view.list).getByRole("option", { name: /Coblong/ }))
		const heading = await screen.findByRole("heading", { level: 2, name: "Coblong" })
		await waitFor(() => expect(heading).toHaveFocus())
	})

	it("memindahkan fokus ke judul kartu setelah memilih dengan Enter dari daftar", async () => {
		const view = await openPeta()
		await view.user.click(screen.getByRole("textbox", { name: "Cari kecamatan" }))
		await view.user.tab()
		expect(within(view.list).getAllByRole("option")).toContain(document.activeElement)
		await view.user.keyboard("{ArrowDown}{Enter}")
		await screen.findByRole("heading", { level: 2, name: "Bojongloa Kaler" })
		const card = document.querySelector("[data-focus-target='card']")
		await waitFor(() => expect(card).toHaveFocus())
	})

	it("hanya judul kartu yang bersuara, bukan seluruh panel", async () => {
		await openPeta("/peta?area=3")
		await screen.findByRole("heading", { level: 2, name: /Cibeunying Kidul/ })
		const live = document.querySelectorAll("[aria-live]")
		expect(live).toHaveLength(1)
		expect(live[0]?.tagName).toBe("H2")
	})

	it("menutup rincian dengan Esc dan menghapus kecamatan dari alamat", async () => {
		const view = await openPeta("/peta?area=3")
		await screen.findByRole("heading", { level: 2, name: /Cibeunying Kidul/ })
		await view.user.keyboard("{Escape}")
		await waitFor(() => expect(searchOf(view.router)).toEqual({}))
		expect(screen.getByRole("complementary", { name: "Rincian kecamatan" })).toHaveAttribute(
			"data-panel",
			"empty",
		)
	})

	it("tidak menutup pilihan saat Esc dipakai untuk menutup laci Cara menilai", async () => {
		const view = await openPeta("/peta?area=3")
		await screen.findByRole("heading", { level: 2, name: /Cibeunying Kidul/ })
		await view.user.click(screen.getByRole("button", { name: "Cara menilai" }))
		await screen.findByRole("dialog")
		await view.user.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
		expect(searchOf(view.router)).toEqual({ area: 3 })
	})

	it("tidak menutup pilihan saat Esc dipakai di kolom cari", async () => {
		const view = await openPeta("/peta?area=3")
		await screen.findByRole("heading", { level: 2, name: /Cibeunying Kidul/ })
		await view.user.click(screen.getByRole("textbox", { name: "Cari kecamatan" }))
		await view.user.keyboard("{Escape}")
		expect(searchOf(view.router)).toEqual({ area: 3 })
	})
})

describe("PetaPage nomor kecamatan di alamat", SLOW, () => {
	it.each(["/peta?area=30", "/peta?area=999", "/peta?area=32767"])(
		"memberi pesan ramah untuk %s dan tidak memanggil server untuk rinciannya",
		async (url) => {
			const view = await openPeta(url)
			const panel = screen.getByRole("complementary", { name: "Rincian kecamatan" })
			expect(panel).toHaveAttribute("data-panel", "missing")
			expect(panel).toHaveTextContent("Kecamatan di tautan ini tidak ada")
			expect(within(view.list).queryAllByRole("option", { selected: true })).toHaveLength(0)
		},
	)

	it("menghapus nomor yang tidak dikenal lewat tombol Hapus pilihan", async () => {
		const view = await openPeta("/peta?area=99")
		await view.user.click(screen.getByRole("button", { name: "Hapus pilihan" }))
		await waitFor(() => expect(searchOf(view.router)).toEqual({}))
		expect(screen.getByRole("complementary", { name: "Rincian kecamatan" })).toHaveAttribute(
			"data-panel",
			"empty",
		)
	})

	it("tetap bisa memilih kecamatan lain dari daftar sesudah nomor tak dikenal", async () => {
		const view = await openPeta("/peta?area=99")
		await view.user.click(within(view.list).getByRole("option", { name: /Coblong/ }))
		await waitFor(() => expect(searchOf(view.router)).toEqual({ area: 11 }))
		expect(await screen.findByRole("heading", { level: 2, name: "Coblong" })).toBeVisible()
	})

	it("menyebut dipilih di nama baris yang terpilih dan menandainya dengan aria-selected", async () => {
		const view = await openPeta("/peta?area=11")
		const option = within(view.list).getByRole("option", { name: /Coblong.*, dipilih$/ })
		expect(option).toHaveAttribute("aria-selected", "true")
		expect(within(view.list).getAllByRole("option", { selected: true })).toHaveLength(1)
	})
})

describe("PetaPage perbandingan lewat papan ketik", SLOW, () => {
	it("memindahkan fokus ke kartu perbandingan setelah Lihat perbandingan", async () => {
		const view = await openPeta()
		await chooseForComparison(view, [/Coblong/, /Cibiru/])
		await view.user.click(screen.getByRole("button", { name: "Lihat perbandingan" }))
		const heading = await screen.findByRole("heading", { level: 2, name: /Perbandingan 2/ })
		await waitFor(() => expect(heading).toHaveFocus())
	})

	it("menjaga fokus saat satu kecamatan dikeluarkan dari tabel dan setelah tinggal satu", async () => {
		const view = await openPeta()
		await chooseForComparison(view, [/Coblong/, /Cibiru/, /Andir/])
		await view.user.click(screen.getByRole("button", { name: "Lihat perbandingan" }))
		await screen.findByRole("table", { name: "Perbandingan kecamatan" })
		await view.user.click(screen.getByRole("button", { name: "Keluarkan Cibiru" }))
		expect(screen.getByRole("button", { name: "Keluarkan Andir" })).toHaveFocus()
		await view.user.click(screen.getByRole("button", { name: "Keluarkan Coblong" }))
		const bar = await screen.findByRole("region", { name: "Kecamatan yang dibandingkan" })
		await waitFor(() => expect(bar).toHaveFocus())
	})

	it("membuka ajakan masuk bernama perbandingan dari tombol Simpan perbandingan", async () => {
		const view = await openPeta()
		await chooseForComparison(view, [/Coblong/, /Cibiru/])
		await view.user.click(screen.getByRole("button", { name: "Lihat perbandingan" }))
		await screen.findByRole("table", { name: "Perbandingan kecamatan" })
		await view.user.click(screen.getByRole("button", { name: "Simpan perbandingan" }))
		const dialog = await screen.findByRole("dialog")
		expect(dialog).toHaveAccessibleName("Menyimpan perbandingan butuh akun gratis")
		expect(within(dialog).getByRole("link", { name: "Daftar gratis" })).toHaveAttribute(
			"href",
			"/daftar",
		)
	})

	it("menutup perbandingan dengan Esc", async () => {
		const view = await openPeta()
		await chooseForComparison(view, [/Coblong/, /Cibiru/])
		await view.user.click(screen.getByRole("button", { name: "Lihat perbandingan" }))
		await screen.findByRole("table", { name: "Perbandingan kecamatan" })
		await view.user.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("table")).toBeNull())
		expect(screen.getByRole("region", { name: "Kecamatan yang dibandingkan" })).toBeVisible()
	})
})

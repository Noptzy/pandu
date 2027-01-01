import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { ProductionPageModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-production-page.ts"
import { describe, expect, it, vi } from "vitest"
import { HeadActions } from "../head-actions.tsx"

const actions = () => ({
	plan: { isReady: true, isUsed: false, open: vi.fn() },
	menu: { add: vi.fn() },
	upload: { pick: vi.fn(), isChecking: false },
	sample: { download: vi.fn(), isPreparing: false },
})

function show(tab: ProductionPageModel["tab"], page: object = actions()) {
	render(<HeadActions page={{ tab, ...page } as unknown as ProductionPageModel} />)
	return screen.queryAllByRole("button").map((button) => button.textContent)
}

describe("HeadActions", () => {
	it("menyesuaikan tindakan dengan tab", () => {
		expect(show("prioritas")).toEqual(["Pakai rencana"])
	})

	it("menampilkan tambah menu di tab Menu", async () => {
		const page = actions()
		expect(show("menu", page)).toEqual(["Tambah menu"])
		await userEvent.click(screen.getByRole("button"))
		expect(page.menu.add).toHaveBeenCalledOnce()
	})

	it("menampilkan contoh dan impor di tab Penjualan", () => {
		expect(show("penjualan")).toEqual(["Contoh CSV", "Impor CSV"])
	})

	it("tanpa tindakan di tab Bobot", () => {
		expect(show("bobot")).toEqual([])
	})

	it("menahan rencana yang sudah dipakai dan menyembunyikan saat belum siap", () => {
		show("prioritas", { ...actions(), plan: { isReady: false, isUsed: true, open: vi.fn() } })
		expect(screen.getByRole("button", { name: "Rencana dipakai" })).toBeDisabled()
	})

	it("menyembunyikan tombol pakai rencana ketika belum ada menu siap", () => {
		expect(
			show("prioritas", { ...actions(), plan: { isReady: false, isUsed: false, open: vi.fn() } }),
		).toEqual([])
	})
})

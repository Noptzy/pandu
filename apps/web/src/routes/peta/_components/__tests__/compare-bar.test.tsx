import { act, render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { CompareBar } from "../compare-bar.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

afterEach(() => {
	for (const node of document.body.querySelectorAll("[data-extra]")) node.remove()
})

function setup() {
	const { wrapper } = createPetaWrapper()
	return render(<CompareBar />, { wrapper })
}

function pick(...ids: number[]) {
	act(() => {
		for (const id of ids) mapActions.toggleCompare(id)
	})
}

describe("CompareBar", () => {
	it("tidak tampil selama belum ada kecamatan yang dipilih", () => {
		setup()
		expect(screen.queryByRole("region", { name: "Kecamatan yang dibandingkan" })).toBeNull()
	})

	it("menampilkan satu pilihan dengan huruf A dan ajakan memilih lagi", () => {
		setup()
		pick(11)
		const bar = screen.getByRole("region", { name: "Kecamatan yang dibandingkan" })
		expect(within(bar).getAllByRole("listitem")).toHaveLength(1)
		expect(within(bar).getByText("A")).toBeVisible()
		expect(within(bar).getByText("Coblong")).toBeVisible()
		expect(within(bar).getByText("Pilih 1 atau 2 lagi")).toBeVisible()
		expect(within(bar).queryByRole("button", { name: "Lihat perbandingan" })).toBeNull()
	})

	it("menampilkan tombol lihat perbandingan mulai dari dua pilihan", () => {
		setup()
		pick(11, 18)
		expect(screen.getByRole("button", { name: "Lihat perbandingan" })).toBeVisible()
		expect(screen.queryByText("Pilih 1 atau 2 lagi")).toBeNull()
	})

	it("memberi huruf A, B, C menurut urutan pilihan pada tiga kecamatan", () => {
		setup()
		pick(11, 18, 20)
		const items = within(screen.getByRole("list")).getAllByRole("listitem")
		expect(items.map((item) => item.textContent)).toEqual(["ACoblong", "BLengkong", "CSukajadi"])
	})

	it("membuka perbandingan dan menyembunyikan dirinya saat kartu perbandingan tampil", async () => {
		setup()
		pick(11, 18)
		await userEvent.click(screen.getByRole("button", { name: "Lihat perbandingan" }))
		expect(mapStore.get().panelView).toBe("compare")
		expect(screen.queryByRole("region", { name: "Kecamatan yang dibandingkan" })).toBeNull()
	})

	it("mengosongkan semua pilihan", async () => {
		setup()
		pick(11, 18, 20)
		await userEvent.click(screen.getByRole("button", { name: "Hapus semua pilihan perbandingan" }))
		expect(mapStore.get().compareIds).toEqual([])
		expect(screen.queryByRole("region", { name: "Kecamatan yang dibandingkan" })).toBeNull()
	})

	it("memotong nama panjang dengan elipsis dan menyimpan nama lengkap di title", () => {
		setup()
		pick(999)
		const name = screen.getByText("Kecamatan 999")
		expect(name).toHaveClass("truncate")
		expect(name).toHaveAttribute("title", "Kecamatan 999")
	})

	it("menyembunyikan nama di HP tetapi tetap terbaca oleh pembaca layar", () => {
		setup()
		pick(11)
		expect(screen.getByRole("list")).toHaveClass("max-[900px]:sr-only")
	})

	it("bisa dioperasikan dengan papan ketik", async () => {
		setup()
		pick(11, 18)
		await userEvent.tab()
		expect(screen.getByRole("button", { name: "Lihat perbandingan" })).toHaveFocus()
		await userEvent.keyboard("{Enter}")
		expect(mapStore.get().panelView).toBe("compare")
	})

	it("bisa difokuskan lewat kode dan punya sasaran fokus bernama", () => {
		setup()
		pick(11, 18)
		const bar = screen.getByRole("region", { name: "Kecamatan yang dibandingkan" })
		expect(bar).toHaveAttribute("tabindex", "-1")
		expect(bar).toHaveAttribute("data-focus-target", "compare-bar")
		bar.focus()
		expect(bar).toHaveFocus()
	})

	it("memindahkan fokus ke tombol Lihat perbandingan lalu ke kartu perbandingan", async () => {
		const { container } = setup()
		pick(11, 18)
		const heading = document.createElement("h2")
		heading.tabIndex = -1
		heading.setAttribute("data-focus-target", "card")
		heading.setAttribute("data-extra", "")
		container.append(heading)
		await userEvent.click(screen.getByRole("button", { name: "Lihat perbandingan" }))
		await waitFor(() => expect(heading).toHaveFocus())
	})
})

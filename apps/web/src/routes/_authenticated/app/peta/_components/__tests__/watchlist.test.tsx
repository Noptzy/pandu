import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { watchlistItem } from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { toWatchlistRows } from "@web/routes/_authenticated/app/peta/_data/watchlist-view.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { Watchlist } from "../watchlist.tsx"

const base = {
	loadingLabel: "Memuat daftar incaran",
	isLoading: false,
	problem: null,
	isEmpty: false,
	rows: [] as ReturnType<typeof toWatchlistRows>,
	open: vi.fn(),
	askRemove: vi.fn(),
}

const state = vi.hoisted(() => ({ view: {} as object }))

vi.mock("@web/routes/_authenticated/app/peta/_hooks/use-watchlist-tab.ts", () => ({
	useWatchlistTab: () => state.view,
}))

beforeEach(() => {
	vi.clearAllMocks()
})

describe("Watchlist", () => {
	it("membuka dan meminta hapus baris yang dipilih", async () => {
		const rows = toWatchlistRows([watchlistItem({ areaName: "Bojongloa".repeat(8) })])
		state.view = { ...base, rows }
		render(<Watchlist />)
		await userEvent.click(screen.getByRole("button", { name: /Kedai kopi, dekat kampus/ }))
		expect(base.open).toHaveBeenCalledWith(rows[0])
		await userEvent.click(screen.getByRole("button", { name: /^Hapus .* dari incaran$/ }))
		expect(base.askRemove).toHaveBeenCalledWith(rows[0])
	})

	it("mengajak menyimpan saat kosong", () => {
		state.view = { ...base, isEmpty: true }
		render(<Watchlist />)
		expect(screen.getByRole("heading", { name: "Belum ada area incaran" })).toBeInTheDocument()
		expect(screen.queryByRole("list")).toBeNull()
	})

	it("menampilkan kerangka saat memuat", () => {
		state.view = { ...base, isLoading: true }
		render(<Watchlist />)
		expect(screen.getByRole("status", { name: "Memuat daftar incaran" })).toBeInTheDocument()
	})
})

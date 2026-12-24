import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { MapTools } from "../map-tools.tsx"

const base = {
	searchText: "cob",
	setSearchText: vi.fn(),
	onSearchKey: vi.fn(),
	results: [{ id: 11, name: "Coblong", score: "Skor 54" }],
	emptyText: null as string | null,
	pick: vi.fn(),
	mode: "kopi",
	profiles: [
		{ id: "kopi", label: "Kedai kopi" },
		{ id: "makan", label: "Warung makan" },
	],
	setMode: vi.fn(),
	ramps: [0, 1, 2, 3, 4],
	low: "Peringkat bawah",
	high: "Peringkat atas",
	layersOpen: false,
	toggleLayers: vi.fn(),
	layers: [{ key: "mal", label: "Mal", swatch: "ring", count: "31", selected: false }],
	setLayer: vi.fn(),
}

const state = vi.hoisted(() => ({ view: {} as object }))

vi.mock("@web/routes/_authenticated/app/peta/_hooks/use-map-tools.ts", () => ({
	useMapTools: () => state.view,
}))

beforeEach(() => {
	vi.clearAllMocks()
})

describe("MapTools", () => {
	it("menyambungkan pencarian, warna, dan lapisan", async () => {
		state.view = base
		render(<MapTools />)
		await userEvent.click(screen.getByRole("button", { name: /Coblong/ }))
		expect(base.pick).toHaveBeenCalledWith(11)
		await userEvent.click(screen.getByRole("radio", { name: "Warung makan" }))
		expect(base.setMode).toHaveBeenCalledWith("makan")
		await userEvent.click(screen.getByRole("checkbox", { name: /Mal/ }))
		expect(base.setLayer).toHaveBeenCalledWith("mal", true)
		await userEvent.click(screen.getByRole("button", { name: "Tampilkan pengaturan lapisan" }))
		expect(base.toggleLayers).toHaveBeenCalled()
		expect(screen.getByRole("textbox", { name: "Cari kecamatan" })).toHaveValue("cob")
	})

	it("menampilkan pesan saat tidak ada hasil", () => {
		state.view = { ...base, results: [], emptyText: 'Tidak ada kecamatan bernama "zz"' }
		render(<MapTools />)
		expect(screen.getByRole("status")).toHaveTextContent("zz")
		expect(screen.queryByRole("list")).toBeNull()
	})
})

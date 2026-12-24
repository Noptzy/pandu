import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { SidePanel } from "../side-panel.tsx"

const base = {
	tab: "rincian",
	tabs: [
		{ id: "rincian", label: "Rincian", count: null },
		{ id: "incaran", label: "Incaran", count: 12 },
		{ id: "banding", label: "Bandingkan", count: null },
	],
	changeTab: vi.fn(),
	isWide: false,
	closed: false,
	close: vi.fn(),
	reopen: vi.fn(),
}

const state = vi.hoisted(() => ({ view: {} as object }))

vi.mock("@web/routes/_authenticated/app/peta/_hooks/use-side-panel.ts", () => ({
	useSidePanel: () => state.view,
}))
vi.mock("../detail-tab.tsx", () => ({ DetailTab: () => <p>isi rincian</p> }))
vi.mock("../watchlist.tsx", () => ({ Watchlist: () => <p>isi incaran</p> }))
vi.mock("../compare-tab.tsx", () => ({ CompareTab: () => <p>isi banding</p> }))

beforeEach(() => {
	vi.clearAllMocks()
})

describe("SidePanel", () => {
	it("menampilkan isi tab aktif dan meneruskan pergantian tab", async () => {
		state.view = base
		render(<SidePanel />)
		expect(screen.getByText("isi rincian")).toBeInTheDocument()
		expect(screen.getByRole("tab", { name: "Incaran 12" })).toBeInTheDocument()
		await userEvent.click(screen.getByRole("tab", { name: "Bandingkan" }))
		expect(base.changeTab).toHaveBeenCalledWith("banding")
		await userEvent.click(screen.getByRole("button", { name: "Tutup panel" }))
		expect(base.close).toHaveBeenCalled()
	})

	it("menandai panel lebar", () => {
		state.view = { ...base, tab: "banding", isWide: true }
		render(<SidePanel />)
		expect(screen.getByRole("complementary")).toHaveAttribute("data-wide", "true")
		expect(screen.getByText("isi banding")).toBeInTheDocument()
	})

	it("memberi jalan membuka kembali panel yang ditutup", async () => {
		state.view = { ...base, tab: "incaran", closed: true }
		render(<SidePanel />)
		await userEvent.click(screen.getByRole("button", { name: "Buka panel rincian" }))
		expect(base.reopen).toHaveBeenCalled()
	})
})

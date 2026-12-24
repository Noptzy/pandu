import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { toCompareView } from "@web/components/features/area"
import { AREA_COMPARISON } from "@web/test-utils/api-fixtures.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { CompareTab } from "../compare-tab.tsx"

const base = {
	empty: null,
	isLoading: false,
	loadingLabel: "Memuat perbandingan",
	problem: null,
	table: null as ReturnType<typeof toCompareView> | null,
	tableLabel: "Perbandingan kecamatan",
	factorColumn: "Faktor",
	winnerLabel: "Unggul",
	askLabel: "Minta asisten menjelaskan",
	remove: vi.fn(),
	ask: vi.fn(),
}

const state = vi.hoisted(() => ({ view: {} as object }))

vi.mock("@web/routes/_authenticated/app/peta/_hooks/use-compare-tab.ts", () => ({
	useCompareTab: () => state.view,
}))

beforeEach(() => {
	vi.clearAllMocks()
})

describe("CompareTab", () => {
	it("menampilkan tabel, mengeluarkan kecamatan, dan meminta penjelasan", async () => {
		state.view = { ...base, table: toCompareView(AREA_COMPARISON, [15, 1], "kopi") }
		render(<CompareTab />)
		expect(screen.getByRole("table", { name: "Perbandingan kecamatan" })).toBeInTheDocument()
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Coblong" }))
		expect(base.remove).toHaveBeenCalledWith(1)
		await userEvent.click(screen.getByRole("button", { name: "Minta asisten menjelaskan" }))
		expect(base.ask).toHaveBeenCalled()
	})

	it("menjelaskan cara memilih tanpa tombol aksi", () => {
		state.view = { ...base, empty: { title: "Pilih 2 atau 3 kecamatan", text: "Buka Rincian." } }
		render(<CompareTab />)
		expect(screen.getByRole("heading", { name: "Pilih 2 atau 3 kecamatan" })).toBeInTheDocument()
		expect(screen.queryByRole("button")).toBeNull()
	})
})

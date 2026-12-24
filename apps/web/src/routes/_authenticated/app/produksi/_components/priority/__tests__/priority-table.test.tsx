import { render, screen, within } from "@testing-library/react"
import { makePriority } from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { toPriorityRow } from "@web/routes/_authenticated/app/produksi/_data/priority-view.ts"
import { describe, expect, it, vi } from "vitest"
import { PriorityTable } from "../priority-table.tsx"

describe("PriorityTable", () => {
	it("punya judul kolom dan satu baris per menu", () => {
		const rows = makePriority().items.map((item) => ({ ...toPriorityRow(item), isOpen: false }))
		render(<PriorityTable rows={rows} onToggle={vi.fn()} onRowClick={vi.fn()} />)
		const table = screen.getByRole("table", { name: "Prioritas produksi besok" })
		expect(
			within(table)
				.getAllByRole("columnheader")
				.map((cell) => cell.textContent),
		).toEqual(["Menu", "Skor", "Stok", "Laku per hari", "Buat besok", "Rincian"])
		expect(within(table).getAllByRole("row")).toHaveLength(4)
	})

	it("hanya judul kolom bila tidak ada baris", () => {
		render(<PriorityTable rows={[]} onToggle={vi.fn()} onRowClick={vi.fn()} />)
		expect(screen.getAllByRole("row")).toHaveLength(1)
	})
})

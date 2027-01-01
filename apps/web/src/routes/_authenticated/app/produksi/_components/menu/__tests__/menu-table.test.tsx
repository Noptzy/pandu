import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { toMenuRow } from "@web/routes/_authenticated/app/produksi/_data/menu-view.ts"
import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { describe, expect, it, vi } from "vitest"
import { MenuTable } from "../menu-table.tsx"

describe("MenuTable", () => {
	it("menampilkan angka dan tombol ubah bernama per baris", async () => {
		const item = menuItem()
		const onEdit = vi.fn()
		render(<MenuTable rows={[toMenuRow(item)]} onEdit={onEdit} />)
		expect(screen.getByRole("cell", { name: "Rp22.000" })).toBeInTheDocument()
		await userEvent.click(screen.getByRole("button", { name: "Ubah Es Kopi Susu" }))
		expect(onEdit).toHaveBeenCalledWith(item)
	})

	it("memanggil penyesuaian stok cepat saat tombol tambah atau kurang ditekan", async () => {
		const item = menuItem({ stock: 5 })
		const onAdjustStock = vi.fn()
		render(<MenuTable rows={[toMenuRow(item)]} onEdit={vi.fn()} onAdjustStock={onAdjustStock} />)
		await userEvent.click(screen.getByRole("button", { name: "Tambah stok Es Kopi Susu" }))
		await userEvent.click(screen.getByRole("button", { name: "Kurangi stok Es Kopi Susu" }))
		expect(onAdjustStock).toHaveBeenNthCalledWith(1, item, 1)
		expect(onAdjustStock).toHaveBeenNthCalledWith(2, item, -1)
	})

	it("merender kartu tanpa tabel tr/td pada layar sempit", () => {
		const originalMatchMedia = window.matchMedia
		window.matchMedia = vi.fn().mockImplementation((query: string) => ({
			matches: query.includes("860px"),
			media: query,
			onchange: null,
			addEventListener: vi.fn(),
			removeEventListener: vi.fn(),
			dispatchEvent: vi.fn(),
		}))
		try {
			render(<MenuTable rows={[toMenuRow(menuItem())]} onEdit={vi.fn()} />)
			expect(screen.queryByRole("table")).toBeNull()
			expect(screen.getByText("Es Kopi Susu")).toBeInTheDocument()
			expect(screen.getByText("Rp22.000")).toBeInTheDocument()
		} finally {
			window.matchMedia = originalMatchMedia
		}
	})
})

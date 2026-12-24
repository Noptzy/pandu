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
})

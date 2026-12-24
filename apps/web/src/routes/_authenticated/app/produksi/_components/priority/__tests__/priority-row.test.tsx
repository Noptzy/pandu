import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { TableBody } from "@web/components/ui"
import { makePriority } from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { toPriorityRow } from "@web/routes/_authenticated/app/produksi/_data/priority-view.ts"
import { describe, expect, it, vi } from "vitest"
import { PriorityRow } from "../priority-row.tsx"

function setup(isOpen: boolean, index = 0) {
	const item = makePriority().items[index]
	if (!item) throw new Error("fixture kosong")
	const onToggle = vi.fn()
	const onRowClick = vi.fn()
	render(
		<table>
			<TableBody>
				<PriorityRow
					row={{ ...toPriorityRow(item), isOpen }}
					onToggle={onToggle}
					onRowClick={onRowClick}
				/>
			</TableBody>
		</table>,
	)
	return { onToggle, onRowClick, user: userEvent.setup() }
}

describe("PriorityRow", () => {
	it("menampilkan angka baris tanpa rincian saat tertutup", () => {
		setup(false)
		expect(screen.getByText("40")).toBeInTheDocument()
		expect(screen.getByRole("button", { name: /Es Kopi Susu/ })).toHaveAttribute(
			"aria-expanded",
			"false",
		)
		expect(screen.queryByText("Margin per porsi")).toBeNull()
	})

	it("menampilkan sumbangan tiap kriteria saat terbuka", () => {
		setup(true)
		expect(screen.getByText("Margin per porsi")).toBeInTheDocument()
		expect(screen.getByText("1,00 × 15% = 0,150")).toBeInTheDocument()
	})

	it("bisa dibuka lewat papan ketik atau klik di mana saja pada baris", async () => {
		const { onToggle, onRowClick, user } = setup(false)
		await user.tab()
		await user.keyboard("{Enter}")
		expect(onToggle).toHaveBeenCalledExactlyOnceWith("id-Es Kopi Susu")
		await user.click(screen.getByText("40"))
		expect(onRowClick).toHaveBeenLastCalledWith("id-Es Kopi Susu", expect.anything())
	})

	it("mewarnai catatan masa simpan sebagai peringatan", () => {
		setup(false, 2)
		expect(screen.getByText(/masa simpan 2 hari/)).toHaveClass("text-warn")
		expect(screen.getByText("Tidak dibuat")).toBeInTheDocument()
	})
})

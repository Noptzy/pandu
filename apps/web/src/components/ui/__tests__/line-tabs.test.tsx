import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { LineTabs } from "../line-tabs.tsx"

const ITEMS = [
	{ id: "menu", label: "Menu", count: 12 },
	{ id: "jual", label: "Penjualan", count: 0 },
]

function show(onChange = vi.fn()) {
	render(
		<LineTabs label="Bagian" items={ITEMS} value="menu" onChange={onChange}>
			isi menu
		</LineTabs>,
	)
	return onChange
}

describe("LineTabs", () => {
	it("menampilkan jumlah kecuali nol dan panel tab terpilih", () => {
		show()
		expect(screen.getAllByRole("tab").map((tab) => tab.textContent)).toEqual([
			"Menu12",
			"Penjualan",
		])
		expect(screen.getByRole("tabpanel")).toHaveTextContent("isi menu")
	})

	it("berpindah lewat klik dan panah", async () => {
		const onChange = show()
		const user = userEvent.setup()
		await user.click(screen.getByRole("tab", { name: "Penjualan" }))
		expect(onChange).toHaveBeenLastCalledWith("jual")
		screen.getByRole("tab", { name: /Menu/ }).focus()
		await user.keyboard("{ArrowRight}")
		expect(onChange).toHaveBeenLastCalledWith("jual")
	})
})

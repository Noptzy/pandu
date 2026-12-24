import { render, screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { buildComparison } from "@web/test-utils/card-fixtures.ts"
import { describe, expect, it, vi } from "vitest"
import { CompareTable } from "../compare-table.tsx"
import { toCompareView } from "../compare-view.ts"

function setup(ids = [11, 18, 20]) {
	const onRemove = vi.fn()
	const view = toCompareView(buildComparison(ids), ids, "kopi")
	render(
		<CompareTable
			view={view}
			label="Perbandingan kecamatan"
			factorColumn="Faktor"
			winnerLabel="Unggul"
			onRemove={onRemove}
		/>,
	)
	return { onRemove, view }
}

describe("CompareTable", () => {
	it("menyusun satu kolom kepala kosong untuk faktor dan satu kolom per kecamatan", () => {
		const { view } = setup()
		const table = screen.getByRole("table", { name: "Perbandingan kecamatan" })
		expect(within(table).getAllByRole("columnheader")).toHaveLength(4)
		expect(within(table).getAllByRole("row")).toHaveLength(view.rows.length + 1)
	})

	it("menulis huruf, nama, dan pemenang di kepala kolom", () => {
		setup()
		const names = screen.getAllByRole("columnheader").map((header) => header.textContent)
		expect(names).toEqual(["Faktor", "ACoblong", "BLengkong, Unggul", "CSukajadi"])
	})

	it("menaruh satu tombol keluarkan dengan sasaran fokus di tiap kepala kolom", () => {
		setup()
		const [, ...areas] = screen.getAllByRole("columnheader")
		for (const header of areas) expect(within(header).getAllByRole("button")).toHaveLength(1)
		expect(screen.getByRole("button", { name: "Keluarkan Coblong" })).toHaveAttribute(
			"data-focus-target",
			"remove-11",
		)
	})

	it("memberi tanda centang selain warna pada nilai tertinggi", () => {
		setup()
		const demand = screen.getByRole("row", { name: /Permintaan/ })
		expect(
			within(demand)
				.getByText("(Tertinggi)")
				.closest("td")
				?.querySelector("svg[data-icon='check']"),
		).not.toBeNull()
	})

	it("meneruskan nomor kecamatan yang dikeluarkan", async () => {
		const { onRemove } = setup()
		await userEvent.click(screen.getByRole("button", { name: "Keluarkan Sukajadi" }))
		expect(onRemove).toHaveBeenCalledWith(20)
	})

	it("menampilkan dua kolom untuk dua kecamatan", () => {
		setup([11, 18])
		expect(screen.getAllByRole("columnheader")).toHaveLength(3)
	})

	it("memakai tata letak tetap agar tidak melebar di HP", () => {
		setup()
		expect(screen.getByRole("table")).toHaveClass("table-fixed")
	})
})

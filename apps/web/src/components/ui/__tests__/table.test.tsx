import { render, screen, within } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import {
	Table,
	TableBody,
	TableCell,
	TableColumnHeader,
	TableHead,
	TableRow,
	TableRowHeader,
} from "../table.tsx"

function setup(highlighted = false, long = "x") {
	render(
		<Table aria-label="Contoh">
			<TableHead>
				<TableRow>
					<TableColumnHeader highlighted={highlighted}>{long}</TableColumnHeader>
				</TableRow>
			</TableHead>
			<TableBody>
				<TableRow>
					<TableRowHeader>Skor</TableRowHeader>
					<TableCell highlighted={highlighted}>70</TableCell>
				</TableRow>
			</TableBody>
		</Table>,
	)
}

describe("Table", () => {
	it("memakai markah tabel asli dengan kepala kolom dan kepala baris", () => {
		setup()
		const table = screen.getByRole("table", { name: "Contoh" })
		expect(within(table).getByRole("columnheader", { name: "x" })).toHaveAttribute("scope", "col")
		expect(within(table).getByRole("rowheader", { name: "Skor" })).toHaveAttribute("scope", "row")
		expect(within(table).getByRole("cell", { name: "70" })).toBeVisible()
	})

	it("menyorot kolom pemenang hanya bila diminta", () => {
		setup(true)
		expect(screen.getByRole("columnheader")).toHaveAttribute("data-highlighted", "true")
		expect(screen.getByRole("cell")).toHaveClass("bg-accent-soft")
	})

	it("tidak menyorot apa pun secara bawaan", () => {
		setup()
		expect(screen.getByRole("cell")).not.toHaveAttribute("data-highlighted")
		expect(screen.getByRole("columnheader")).not.toHaveClass("bg-accent-soft")
	})

	it("menerima teks sangat panjang tanpa kehilangan isi", () => {
		const long = "K".repeat(300)
		setup(false, long)
		expect(screen.getByRole("columnheader")).toHaveTextContent(long)
	})
})

import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { Cell, HeadCell, ListTable, Thumb } from "../list-table.tsx"

describe("ListTable", () => {
	it("memberi nama tabel dan menyimpan nama panjang di judul", () => {
		const name = "Es kopi ".repeat(30)
		render(
			<ListTable label="Daftar contoh">
				<thead>
					<tr>
						<HeadCell>Menu</HeadCell>
					</tr>
				</thead>
				<tbody>
					<tr>
						<Cell>
							<Thumb icon="cup" name={name} />
						</Cell>
					</tr>
				</tbody>
			</ListTable>,
		)
		expect(screen.getByRole("table", { name: "Daftar contoh" })).toBeInTheDocument()
		expect(screen.getByRole("columnheader", { name: "Menu" })).toBeInTheDocument()
		expect(screen.getByTitle(name.trim(), { exact: false })).toHaveClass("truncate")
	})
})

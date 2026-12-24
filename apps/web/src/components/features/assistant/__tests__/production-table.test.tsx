import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { toProductionRows } from "../production-rows.ts"
import { ProductionTable } from "../production-table.tsx"
import { rowOf } from "./turn-samples.ts"

describe("ProductionTable", () => {
	it("menulis stok, laku per hari, dan jumlah yang dibuat", () => {
		render(<ProductionTable rows={toProductionRows([rowOf({ name: "Seblak", quantity: 1250 })])} />)
		expect(screen.getAllByRole("columnheader").map((head) => head.textContent)).toEqual([
			"Menu",
			"Stok",
			"Laku per hari",
			"Buat besok",
		])
		expect(screen.getAllByRole("cell").map((cell) => cell.textContent)).toEqual([
			"Seblak",
			"0",
			"26",
			"1.250",
		])
	})
})

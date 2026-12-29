import { screen, within } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { Kitchen } from "../kitchen.tsx"
import { KITCHEN_ROWS } from "../kitchen-rows.ts"

describe("Kitchen", () => {
	it("menyebut tabelnya contoh dan memuat semua menu", async () => {
		renderInRouter(<Kitchen />)
		const table = await screen.findByRole("table", { name: "Contoh dari usaha rekaan, Kopi Senja" })
		expect(
			within(table)
				.getAllByRole("rowheader")
				.map((cell) => cell.textContent),
		).toEqual(KITCHEN_ROWS.map((row) => row.name))
		expect(screen.getByRole("link", { name: "Hitung porsi menumu" })).toHaveAttribute(
			"href",
			"/daftar",
		)
	})
})

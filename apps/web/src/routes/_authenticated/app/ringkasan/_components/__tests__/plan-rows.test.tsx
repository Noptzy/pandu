import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { PlanRows } from "../plan-rows.tsx"

const row = (id: string, name: string) => ({
	id,
	name,
	icon: "bowl" as const,
	detail: "Laku 32 per hari, sisa stok 6",
	quantity: "31",
	unit: "porsi",
})

describe("PlanRows", () => {
	it("menampilkan satu baris per menu dan mematahkan nama panjang", () => {
		const name = "Seblak".repeat(20)
		render(<PlanRows rows={[row("a", name), row("b", "Dimsum")]} />)
		expect(screen.getAllByRole("listitem")).toHaveLength(2)
		expect(screen.getByText(name)).toHaveClass("[overflow-wrap:anywhere]")
		expect(screen.getAllByText("31")[0]?.parentElement).toHaveTextContent("31 porsi")
	})
})

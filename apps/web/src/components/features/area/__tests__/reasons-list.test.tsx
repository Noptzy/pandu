import { render, screen, within } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { ReasonsList } from "../reasons-list.tsx"

const ITEMS = [
	{ id: "reason-0", text: "Calon pelanggan banyak." },
	{ id: "reason-1", text: "Calon pelanggan banyak." },
]

describe("ReasonsList", () => {
	it("menampilkan daftar bernama dan tetap menampilkan kalimat yang sama dua kali", () => {
		render(<ReasonsList title="Kenapa skornya begini" items={ITEMS} tone="reason" />)
		const region = screen.getByRole("region", { name: "Kenapa skornya begini" })
		expect(within(region).getAllByRole("listitem")).toHaveLength(2)
	})

	it("memakai warna penanda yang berbeda untuk risiko", () => {
		const { rerender } = render(<ReasonsList title="A" items={ITEMS} tone="reason" />)
		expect(screen.getByRole("list")).toHaveClass("marker:text-accent")
		rerender(<ReasonsList title="A" items={ITEMS} tone="risk" />)
		expect(screen.getByRole("list")).toHaveClass("marker:text-warn")
	})

	it("membungkus kalimat yang sangat panjang dan menerima daftar kosong", () => {
		const { rerender } = render(
			<ReasonsList title="A" items={[{ id: "x", text: "y".repeat(500) }]} tone="reason" />,
		)
		expect(screen.getByRole("list")).toHaveClass("[overflow-wrap:anywhere]")
		rerender(<ReasonsList title="A" items={[]} tone="reason" />)
		expect(screen.queryAllByRole("listitem")).toHaveLength(0)
	})
})

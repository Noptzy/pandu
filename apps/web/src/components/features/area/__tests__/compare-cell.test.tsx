import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { CompareCell } from "../compare-cell.tsx"
import type { CompareCell as CompareCellView } from "../compare-view.ts"

const CELL: CompareCellView = { id: 1, text: "83", scale: "scaleX(0.83)", isBest: false }

describe("CompareCell", () => {
	it("menulis skor dengan angka besar berwarna aksen", () => {
		render(<CompareCell kind="score" cell={{ ...CELL, scale: null }} />)
		expect(screen.getByText("83")).toHaveClass("text-[24px]", "text-accent")
	})

	it("menulis teks biasa dan membungkus teks panjang", () => {
		render(
			<CompareCell
				kind="text"
				cell={{ ...CELL, text: "Perlu cek lapangan ".repeat(20), scale: null }}
			/>,
		)
		expect(screen.getByText(/Perlu cek lapangan/)).toHaveClass("[overflow-wrap:anywhere]")
	})

	it("menampilkan bar dan angka pada baris faktor, dengan penanda tertinggi untuk pembaca layar", () => {
		const { container, rerender } = render(<CompareCell kind="factor" cell={CELL} />)
		expect(container.querySelector("[data-lead]")).toBeNull()
		expect(screen.queryByText("(Tertinggi)")).toBeNull()
		rerender(<CompareCell kind="factor" cell={{ ...CELL, isBest: true }} />)
		expect(container.querySelector("[data-lead='true']")).not.toBeNull()
		expect(screen.getByText("(Tertinggi)")).toHaveClass("sr-only")
		expect(screen.getByText("83", { exact: false })).toHaveClass("font-bold")
	})

	it("tidak menggambar bar bila nilainya tidak ada", () => {
		const { container } = render(
			<CompareCell kind="factor" cell={{ ...CELL, text: "-", scale: null }} />,
		)
		expect(container.querySelector("[aria-hidden='true']")).toBeNull()
		expect(screen.getByText("-")).toBeVisible()
	})
})

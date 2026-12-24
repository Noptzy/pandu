import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { SkeletonPanel } from "../skeleton-panel.tsx"

describe("SkeletonPanel", () => {
	it("menampilkan kotak cari dengan petunjuk yang sama, belum bisa diisi", () => {
		render(<SkeletonPanel />)
		const search = screen.getByRole("textbox", { name: "Cari kecamatan" })

		expect(search).toHaveAttribute("placeholder", "Cari kecamatan, misalnya Coblong")
		expect(search).toHaveAttribute("readonly")
		expect(search).toHaveAttribute("tabindex", "-1")
	})

	it("menggambar sembilan baris tanpa nama atau skor karangan", () => {
		const { container } = render(<SkeletonPanel />)
		const rows = container.querySelectorAll("li")

		expect(rows).toHaveLength(9)
		for (const row of rows) expect(row.textContent).toBe("")
	})
})

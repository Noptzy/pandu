import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { SkeletonTopbar } from "../skeleton-topbar.tsx"

describe("SkeletonTopbar", () => {
	it("menulis judul tanpa mengarang jumlah", () => {
		render(<SkeletonTopbar />)

		expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Peta F&B Kota Bandung")
		expect(screen.queryByText(/titik usaha/)).toBeNull()
	})

	it("menyediakan tempat dua tombol yang belum hidup supaya tautan tidak melompat", () => {
		const { container } = render(<SkeletonTopbar />)

		const holders = container.querySelectorAll("nav > span[aria-hidden=true]")

		expect(holders).toHaveLength(2)
		expect(holders[0]).toHaveClass("invisible")
	})

	it("punya tautan sungguhan yang bekerja sebelum JavaScript jalan", () => {
		render(<SkeletonTopbar />)

		expect(screen.getAllByRole("link").map((link) => link.getAttribute("href"))).toEqual([
			"/",
			"/masuk",
			"/daftar",
		])
		expect(screen.queryByRole("button")).toBeNull()
	})
})

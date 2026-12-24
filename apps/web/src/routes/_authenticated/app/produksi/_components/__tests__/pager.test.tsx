import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { toPagerProps } from "@web/routes/_authenticated/app/produksi/_data/pager-view.ts"
import { describe, expect, it, vi } from "vitest"
import { Pager } from "../pager.tsx"

const meta = (page: number, totalPages: number) => ({
	page,
	pageSize: 10,
	totalPages,
	totalItems: totalPages * 10,
	isTotalExact: true,
	hasNext: page < totalPages,
})

describe("Pager", () => {
	it("mematikan panah di ujung dan menandai halaman aktif", () => {
		render(<Pager {...toPagerProps(meta(1, 1), 10, "menu", vi.fn())} />)
		expect(screen.getByRole("button", { name: "Halaman sebelumnya" })).toBeDisabled()
		expect(screen.getByRole("button", { name: "Halaman berikutnya" })).toBeDisabled()
		expect(screen.getByRole("button", { name: "Halaman 1" })).toHaveAttribute("aria-current")
	})

	it("pindah halaman dan menyingkat daftar panjang", async () => {
		const goTo = vi.fn()
		render(<Pager {...toPagerProps(meta(5, 40), 10, "menu", goTo)} />)
		expect(screen.getAllByText("…")).toHaveLength(2)
		await userEvent.click(screen.getByRole("button", { name: "Halaman berikutnya" }))
		await userEvent.click(screen.getByRole("button", { name: "Halaman 40" }))
		expect(goTo.mock.calls).toEqual([[6], [40]])
	})
})

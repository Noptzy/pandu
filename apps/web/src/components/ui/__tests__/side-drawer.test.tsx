import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { SideDrawer } from "../side-drawer.tsx"

describe("SideDrawer", () => {
	it("tertutup sampai diminta", () => {
		render(
			<SideDrawer label="Riwayat" isOpen={false} onOpenChange={vi.fn()}>
				isi
			</SideDrawer>,
		)
		expect(screen.queryByRole("dialog")).toBeNull()
	})

	it("bernama dan ditutup lewat Escape atau klik di luar", async () => {
		const onOpenChange = vi.fn()
		render(
			<SideDrawer label="Riwayat" isOpen onOpenChange={onOpenChange}>
				isi
			</SideDrawer>,
		)
		expect(screen.getByRole("dialog", { name: "Riwayat" })).toHaveTextContent("isi")
		await userEvent.keyboard("{Escape}")
		expect(onOpenChange).toHaveBeenLastCalledWith(false)
		await userEvent.click(document.body)
		expect(onOpenChange).toHaveBeenCalledTimes(2)
	})
})

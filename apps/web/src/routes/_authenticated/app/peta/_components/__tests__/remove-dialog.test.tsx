import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { RemoveDialog } from "../remove-dialog.tsx"

const view = vi.hoisted(() => ({
	isOpen: true,
	title: "Hapus Coblong dari incaran?",
	isPending: false,
	onOpenChange: vi.fn(),
	cancel: vi.fn(),
	confirm: vi.fn(),
}))

vi.mock("@web/routes/_authenticated/app/peta/_hooks/use-remove-dialog.ts", () => ({
	useRemoveDialog: () => view,
}))

beforeEach(() => {
	view.isOpen = true
	vi.clearAllMocks()
})

describe("RemoveDialog", () => {
	it("memperingatkan lalu memanggil batal atau hapus", async () => {
		render(<RemoveDialog />)
		expect(screen.getByRole("heading", { name: view.title })).toBeInTheDocument()
		expect(screen.getByText(/Tidak bisa dibatalkan/)).toBeInTheDocument()
		expect(screen.getByRole("button", { name: "Batal" })).toHaveFocus()
		await userEvent.click(screen.getByRole("button", { name: "Hapus" }))
		expect(view.confirm).toHaveBeenCalledTimes(1)
		await userEvent.click(screen.getByRole("button", { name: "Batal" }))
		expect(view.cancel).toHaveBeenCalledTimes(1)
	})

	it("tidak tampil saat tertutup", () => {
		view.isOpen = false
		render(<RemoveDialog />)
		expect(screen.queryByRole("dialog")).toBeNull()
	})
})

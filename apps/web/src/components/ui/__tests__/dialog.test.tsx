import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useState } from "react"
import { Button, DialogTrigger } from "react-aria-components"
import { afterEach, describe, expect, it, vi } from "vitest"
import { Dialog } from "../dialog.tsx"

const closeIcon = <svg data-testid="close-icon" aria-hidden="true" />

afterEach(() => document.documentElement.classList.remove("dark"))

function ControlledDialog(props: { description?: string; footer?: boolean }) {
	const [isOpen, setOpen] = useState(false)

	return (
		<>
			<button type="button" onClick={() => setOpen(true)}>
				Buka dialog
			</button>
			<Dialog
				isOpen={isOpen}
				onOpenChange={setOpen}
				title="Hapus incaran"
				description={props.description}
				closeIcon={closeIcon}
				footer={props.footer && <button type="button">Batal</button>}
			>
				<input aria-label="Alasan" />
			</Dialog>
		</>
	)
}

describe("Dialog", () => {
	it("stays out of the document while closed", () => {
		render(<ControlledDialog />)

		expect(screen.queryByRole("dialog")).not.toBeInTheDocument()
	})

	it("opens as a named modal with the title, body and close button", async () => {
		const user = userEvent.setup()
		render(<ControlledDialog description="Catatan ikut terhapus" footer />)

		await user.click(screen.getByRole("button", { name: "Buka dialog" }))

		const dialog = await screen.findByRole("dialog", { name: "Hapus incaran" })
		expect(dialog).toHaveAccessibleDescription("Catatan ikut terhapus")
		expect(screen.getByLabelText("Alasan")).toBeInTheDocument()
		expect(screen.getByRole("button", { name: "Tutup" })).toBeInTheDocument()
		expect(screen.getByRole("button", { name: "Batal" })).toBeInTheDocument()
		expect(screen.getByTestId("close-icon")).toBeInTheDocument()
	})

	it("renders neither description nor footer when they are not given", async () => {
		const user = userEvent.setup()
		render(<ControlledDialog />)

		await user.click(screen.getByRole("button", { name: "Buka dialog" }))

		const dialog = await screen.findByRole("dialog", { name: "Hapus incaran" })
		expect(dialog).not.toHaveAttribute("aria-describedby")
		expect(screen.queryByRole("button", { name: "Batal" })).not.toBeInTheDocument()
	})

	it("closes on Escape and returns focus to the opener", async () => {
		const user = userEvent.setup()
		render(<ControlledDialog />)
		const opener = screen.getByRole("button", { name: "Buka dialog" })

		await user.click(opener)
		await screen.findByRole("dialog")
		await user.keyboard("{Escape}")

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
		await waitFor(() => expect(opener).toHaveFocus())
	})

	it("closes from the Tutup button and returns focus to the opener", async () => {
		const user = userEvent.setup()
		render(<ControlledDialog />)
		const opener = screen.getByRole("button", { name: "Buka dialog" })

		await user.click(opener)
		await user.click(await screen.findByRole("button", { name: "Tutup" }))

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
		await waitFor(() => expect(opener).toHaveFocus())
	})

	it("keeps focus trapped inside while tabbing", async () => {
		const user = userEvent.setup()
		render(<ControlledDialog footer />)

		await user.click(screen.getByRole("button", { name: "Buka dialog" }))
		const dialog = await screen.findByRole("dialog")

		for (let step = 0; step < 6; step += 1) {
			await user.tab()
			expect(dialog).toContainElement(document.activeElement as HTMLElement)
		}
	})

	it("reports open changes to the owner", async () => {
		const user = userEvent.setup()
		const onOpenChange = vi.fn()
		render(
			<Dialog isOpen onOpenChange={onOpenChange} title="Ekspor" closeIcon={closeIcon}>
				Isi
			</Dialog>,
		)

		await user.click(screen.getByRole("button", { name: "Tutup" }))

		expect(onOpenChange).toHaveBeenCalledWith(false)
	})

	it("works inside a DialogTrigger without isOpen and restores focus", async () => {
		const user = userEvent.setup()
		render(
			<DialogTrigger>
				<Button>Buka tanpa state</Button>
				<Dialog title="Tanpa state" closeIcon={closeIcon}>
					Isi
				</Dialog>
			</DialogTrigger>,
		)
		const opener = screen.getByRole("button", { name: "Buka tanpa state" })

		await user.click(opener)
		await screen.findByRole("dialog", { name: "Tanpa state" })
		await user.keyboard("{Escape}")

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
		await waitFor(() => expect(opener).toHaveFocus())
	})

	it.each(["light", "dark"])(
		"styles the dialog and its dimmed overlay only with theme tokens in %s mode",
		async (mode) => {
			document.documentElement.classList.toggle("dark", mode === "dark")
			const user = userEvent.setup()
			render(<ControlledDialog footer />)

			await user.click(screen.getByRole("button", { name: "Buka dialog" }))
			const dialog = await screen.findByRole("dialog")

			const overlay = (dialog.parentElement as HTMLElement).parentElement as HTMLElement
			expect(overlay).toHaveClass("bg-scrim")
			expect(overlay.className).not.toMatch(/#[0-9a-f]{3,8}|rgba?\(/i)
			expect(dialog).toHaveClass("bg-surface", "text-text")
			expect(dialog.className).not.toMatch(/#[0-9a-f]{3,8}|rgba?\(/i)
		},
	)
})

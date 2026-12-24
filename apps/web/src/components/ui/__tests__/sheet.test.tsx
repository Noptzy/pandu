import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useState } from "react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { Sheet } from "../sheet.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

function ControlledSheet(props: { title?: string; footer?: boolean; lines?: string[] }) {
	const [isOpen, setOpen] = useState(false)

	return (
		<>
			<button type="button" onClick={() => setOpen(true)}>
				Buka laci
			</button>
			<Sheet
				isOpen={isOpen}
				onOpenChange={setOpen}
				title={props.title ?? "Cara menilai"}
				footer={props.footer && <p>Sumber data</p>}
			>
				{props.lines?.map((line) => (
					<p key={line}>{line}</p>
				))}
				<a href="#isi">Tautan isi</a>
			</Sheet>
		</>
	)
}

async function openSheet() {
	const user = userEvent.setup()
	const opener = screen.getByRole("button", { name: "Buka laci" })
	await user.click(opener)
	const dialog = await screen.findByRole("dialog")
	return { user, opener, dialog }
}

describe("Sheet", () => {
	it("stays out of the document while closed", () => {
		render(<ControlledSheet />)

		expect(screen.queryByRole("dialog")).not.toBeInTheDocument()
	})

	it("opens as a named modal with a level two title, the body and a Tutup button", async () => {
		render(<ControlledSheet footer lines={["Isi pertama"]} />)

		const { dialog } = await openSheet()

		expect(dialog).toHaveAccessibleName("Cara menilai")
		expect(screen.getByRole("heading", { level: 2, name: "Cara menilai" })).toBeInTheDocument()
		expect(screen.getByText("Isi pertama")).toBeVisible()
		expect(screen.getByText("Sumber data")).toBeVisible()
		expect(screen.getByRole("button", { name: "Tutup" })).toBeInTheDocument()
	})

	it("renders no footer strip when none is given", async () => {
		render(<ControlledSheet />)

		const { dialog } = await openSheet()

		expect(dialog.querySelector(".border-t")).not.toBeInTheDocument()
	})

	it("closes on Escape and returns focus to the opener", async () => {
		render(<ControlledSheet />)

		const { user, opener } = await openSheet()
		await user.keyboard("{Escape}")

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
		await waitFor(() => expect(opener).toHaveFocus())
	})

	it("closes from the Tutup button with the keyboard and returns focus to the opener", async () => {
		render(<ControlledSheet />)

		const { user, opener } = await openSheet()
		await user.tab()
		expect(screen.getByRole("button", { name: "Tutup" })).toHaveFocus()
		await user.keyboard("{Enter}")

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
		await waitFor(() => expect(opener).toHaveFocus())
	})

	it("closes when the dimmed background is clicked", async () => {
		render(<ControlledSheet />)

		const { user } = await openSheet()
		await user.click(document.body)

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
	})

	it("keeps focus trapped inside while tabbing past the last control", async () => {
		render(<ControlledSheet footer />)

		const { user, dialog } = await openSheet()

		for (let step = 0; step < 6; step += 1) {
			await user.tab()
			expect(dialog).toContainElement(document.activeElement as HTMLElement)
		}
	})

	it("reports open changes to the owner", async () => {
		const user = userEvent.setup()
		const onOpenChange = vi.fn()
		render(
			<Sheet isOpen onOpenChange={onOpenChange} title="Cara menilai">
				Isi
			</Sheet>,
		)

		await user.click(screen.getByRole("button", { name: "Tutup" }))

		expect(onOpenChange).toHaveBeenCalledWith(false)
	})

	it("scrolls long content vertically and never sideways", async () => {
		const lines = Array.from({ length: 200 }, (_, index) => `Baris ${index}`)
		render(<ControlledSheet lines={lines} />)

		const { dialog } = await openSheet()

		const body = screen.getByText("Baris 0").parentElement as HTMLElement
		expect(body).toHaveClass("overflow-y-auto", "overflow-x-hidden", "min-h-0", "flex-1")
		expect(dialog).toContainElement(screen.getByText("Baris 199"))
	})

	it("wraps a title with no spaces instead of widening the sheet", async () => {
		const title = "Judul".repeat(60)
		render(<ControlledSheet title={title} />)

		await openSheet()

		const heading = screen.getByRole("heading", { level: 2, name: title })
		expect(heading).toHaveClass("min-w-0", "[overflow-wrap:anywhere]")
	})

	it("keeps unbroken body and footer text inside the sheet", async () => {
		const unbroken = "tautan-tanpa-spasi-".repeat(30)
		render(<ControlledSheet footer lines={[unbroken]} />)

		const { dialog } = await openSheet()

		expect(screen.getByText(unbroken).parentElement).toHaveClass("[overflow-wrap:anywhere]")
		expect(screen.getByText("Sumber data").parentElement).toHaveClass("[overflow-wrap:anywhere]")
		expect(dialog).toHaveClass("min-w-0")
	})

	it("is a right-side drawer of at most 540 px that fills a phone", async () => {
		render(<ControlledSheet />)

		const { dialog } = await openSheet()

		const modal = dialog.parentElement as HTMLElement
		expect(modal.parentElement).toHaveClass("justify-end")
		expect(modal).toHaveClass("h-full", "w-[min(540px,100%)]")
	})

	it.each(["light", "dark"])("styles itself only with theme tokens in %s mode", async (mode) => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		render(<ControlledSheet footer />)

		const { dialog } = await openSheet()

		const overlay = (dialog.parentElement as HTMLElement).parentElement as HTMLElement
		expect(overlay).toHaveClass("bg-scrim-soft")
		expect(overlay.className).not.toMatch(/#[0-9a-f]{3,8}|rgba?\(/i)
		expect(dialog).toHaveClass("bg-surface", "text-text", "border-border")
		expect(dialog.className).not.toMatch(/#[0-9a-f]{3,8}|rgba?\(/i)
	})
})

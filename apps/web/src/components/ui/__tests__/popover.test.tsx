import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it } from "vitest"
import { Popover } from "../popover.tsx"

function setup(trigger = "Lapisan") {
	render(
		<Popover label="Pilih lapisan" trigger={trigger} triggerIcon="layers">
			<p>Isi panel</p>
		</Popover>,
	)
}

describe("Popover", () => {
	it("menyembunyikan panel sampai tombolnya ditekan", () => {
		setup()
		expect(screen.queryByText("Isi panel")).toBeNull()
		expect(screen.getByRole("button", { name: "Lapisan" })).toHaveAttribute(
			"aria-expanded",
			"false",
		)
	})

	it("membuka panel bernama dan menandai tombolnya terbuka", async () => {
		setup()
		await userEvent.click(screen.getByRole("button", { name: "Lapisan" }))
		expect(screen.getByRole("dialog", { name: "Pilih lapisan" })).toBeVisible()
		expect(screen.getByText("Isi panel")).toBeVisible()
		expect(screen.getByRole("button", { name: "Lapisan", hidden: true })).toHaveAttribute(
			"aria-expanded",
			"true",
		)
	})

	it("menutup dengan Esc dan mengembalikan fokus ke tombol", async () => {
		setup()
		const trigger = screen.getByRole("button", { name: "Lapisan" })
		await userEvent.click(trigger)
		await userEvent.keyboard("{Escape}")
		expect(screen.queryByText("Isi panel")).toBeNull()
		await waitFor(() => expect(trigger).toHaveFocus())
	})

	it("menutup saat mengeklik di luar panel", async () => {
		setup()
		await userEvent.click(screen.getByRole("button", { name: "Lapisan" }))
		await userEvent.click(document.body)
		expect(screen.queryByText("Isi panel")).toBeNull()
	})

	it("bisa dibuka dengan papan ketik", async () => {
		setup()
		await userEvent.tab()
		await userEvent.keyboard("{Enter}")
		expect(screen.getByText("Isi panel")).toBeVisible()
	})

	it("tetap memuat teks tombol yang sangat panjang", () => {
		const long = "T".repeat(200)
		setup(long)
		expect(screen.getByRole("button", { name: long })).toBeInTheDocument()
	})
})

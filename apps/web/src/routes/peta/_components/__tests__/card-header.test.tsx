import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { CardHeader } from "../card-header.tsx"

function setup(title = "Coblong") {
	const onClose = vi.fn()
	render(
		<CardHeader
			title={title}
			subtitle="Peringkat 1"
			closeLabel="Tutup rincian"
			onClose={onClose}
		/>,
	)
	return onClose
}

describe("CardHeader", () => {
	it("menampilkan judul tingkat dua, keterangan, dan tombol tutup bernama", async () => {
		const onClose = setup()
		expect(screen.getByRole("heading", { level: 2, name: "Coblong" })).toBeVisible()
		expect(screen.getByText("Peringkat 1")).toBeVisible()
		await userEvent.click(screen.getByRole("button", { name: "Tutup rincian" }))
		expect(onClose).toHaveBeenCalledTimes(1)
	})

	it("membungkus judul yang sangat panjang tanpa spasi", () => {
		setup("K".repeat(300))
		expect(screen.getByRole("heading", { level: 2 })).toHaveClass("[overflow-wrap:anywhere]")
	})

	it("menutup lewat papan ketik", async () => {
		const onClose = setup()
		await userEvent.tab()
		await userEvent.keyboard("{Enter}")
		expect(onClose).toHaveBeenCalledTimes(1)
	})
})

import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { SelectionSummaryView } from "@web/routes/peta/_data/side-panel-view.ts"
import { describe, expect, it, vi } from "vitest"
import { SelectionSummary } from "../selection-summary.tsx"

const SUMMARY: SelectionSummaryView = {
	id: 15,
	title: "Kiaracondong",
	rankLine: "Peringkat 1 dari 30 untuk kedai kopi",
	value: "70",
	unit: "dari 100",
	verdict: "Potensial",
}

function setup(summary: Partial<SelectionSummaryView> = {}, sentence?: string) {
	const onClose = vi.fn()
	render(
		<SelectionSummary
			summary={{ ...SUMMARY, ...summary }}
			sentence={sentence}
			closeLabel="Tutup rincian"
			onClose={onClose}
		/>,
	)
	return onClose
}

describe("SelectionSummary", () => {
	it("menampilkan nama, kalimat peringkat, skor, dan vonis", () => {
		setup()
		expect(screen.getByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(screen.getByText("Peringkat 1 dari 30 untuk kedai kopi")).toBeVisible()
		expect(screen.getByText("70")).toBeVisible()
		expect(screen.getByText("dari 100")).toBeVisible()
		expect(screen.getByText("Potensial.")).toBeVisible()
	})

	it("menutup rincian lewat tombol bernama jelas", async () => {
		const onClose = setup()
		await userEvent.click(screen.getByRole("button", { name: "Tutup rincian" }))
		expect(onClose).toHaveBeenCalledTimes(1)
	})

	it("menyembunyikan vonis pada mode kepadatan", () => {
		setup({ verdict: null, unit: "titik usaha per km²" })
		expect(screen.queryByText("Potensial.")).toBeNull()
		expect(screen.getByText("titik usaha per km²")).toBeVisible()
	})

	it("membungkus nama kecamatan yang sangat panjang", () => {
		setup({ title: "K".repeat(200) })
		expect(screen.getByRole("heading", { level: 2 })).toHaveClass("[overflow-wrap:anywhere]")
	})

	it("menulis penjelasan setelah vonis begitu datanya tiba", () => {
		setup({}, "Ada 29 kafe untuk sekitar 108 ribu calon pelanggan.")
		expect(screen.getByText(/Ada 29 kafe/)).toHaveTextContent(/^Potensial\. Ada 29 kafe/)
	})

	it("menjadikan judul satu-satunya tempat pengumuman, bukan seluruh kartu", () => {
		setup()
		const heading = screen.getByRole("heading", { level: 2 })
		expect(heading).toHaveAttribute("aria-live", "polite")
		expect(heading).toHaveAttribute("tabindex", "-1")
		expect(heading).toHaveAttribute("data-focus-target", "card")
		expect(document.querySelectorAll("[aria-live]")).toHaveLength(1)
	})

	it("bisa difokuskan lewat kode setelah kecamatan dipilih", () => {
		setup()
		const heading = screen.getByRole("heading", { level: 2 })
		heading.focus()
		expect(heading).toHaveFocus()
	})
})

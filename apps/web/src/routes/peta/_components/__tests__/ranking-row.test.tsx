import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { ListBox } from "@web/components/ui"
import type { RankingRowView } from "@web/routes/peta/_hooks/use-ranking-list.ts"
import { describe, expect, it, vi } from "vitest"
import { RankingRow } from "../ranking-row.tsx"

const BASE: RankingRowView = {
	id: 15,
	name: "Kiaracondong",
	rank: 1,
	ramp: 4,
	value: "70",
	caption: "Potensial",
	label: "Kiaracondong, peringkat 1, 70, Potensial",
	isSelected: false,
	isHot: false,
}

function setup(row: Partial<RankingRowView> = {}, onHover = vi.fn()) {
	const selectedKey = row.isSelected ? BASE.id : null
	render(
		<ListBox label="Daftar uji" selectedKey={selectedKey} onSelect={vi.fn()}>
			<RankingRow row={{ ...BASE, ...row }} onHover={onHover} />
		</ListBox>,
	)
	return { onHover }
}

describe("RankingRow", () => {
	it("menampilkan cincin peringkat, nama, vonis, dan skor", () => {
		setup()
		const option = screen.getByRole("option", { name: BASE.label })
		expect(option).toHaveTextContent("1")
		expect(option).toHaveTextContent("Kiaracondong")
		expect(option).toHaveTextContent("Potensial")
		expect(option).toHaveTextContent("70")
	})

	it("mewarnai skor sesuai kelas", () => {
		setup({ ramp: 1 })
		expect(screen.getByText("70")).toHaveAttribute("data-ramp", "1")
	})

	it("menandai baris terpilih dan baris yang disorot", () => {
		setup({ isSelected: true, isHot: true })
		const option = screen.getByRole("option")
		expect(option).toHaveAttribute("aria-selected", "true")
		expect(option).toHaveAttribute("data-highlighted", "true")
	})

	it("tidak menandai apa pun secara bawaan", () => {
		setup()
		const option = screen.getByRole("option")
		expect(option).toHaveAttribute("aria-selected", "false")
		expect(option).not.toHaveAttribute("data-highlighted")
	})

	it("menyebut dipilih di nama aksesibel baris yang terpilih", () => {
		setup({ isSelected: true, label: `${BASE.label}, dipilih` })
		expect(screen.getByRole("option", { name: `${BASE.label}, dipilih` })).toBeVisible()
	})

	it("melaporkan hover dengan nomor kecamatannya", async () => {
		const { onHover } = setup()
		const user = userEvent.setup()
		await user.hover(screen.getByRole("option"))
		expect(onHover).toHaveBeenLastCalledWith(15, true)
		await user.unhover(screen.getByRole("option"))
		expect(onHover).toHaveBeenLastCalledWith(15, false)
	})

	it("memotong nama 200 karakter dan menyimpan nama penuh di tooltip", () => {
		const name = "N".repeat(200)
		setup({ name })
		expect(screen.getByTitle(name)).toHaveClass("truncate")
	})

	it("menerima skor tiga digit dan keterangan panjang tanpa membuat kolom skor menyusut", () => {
		setup({ value: "1.234", caption: "Perlu cek lapangan sebelum memutuskan apa pun".repeat(3) })
		expect(screen.getByText("1.234")).toHaveClass("min-w-[38px]")
	})
})

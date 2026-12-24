import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { Checkbox } from "../checkbox.tsx"

describe("Checkbox", () => {
	it("memberi nama pada kotak lewat isinya dan mengikuti status terpilih", () => {
		render(
			<Checkbox isSelected onChange={() => undefined}>
				Kafe
			</Checkbox>,
		)
		expect(screen.getByRole("checkbox", { name: "Kafe" })).toBeChecked()
	})

	it("memanggil onChange dengan nilai baru saat diklik", async () => {
		const onChange = vi.fn()
		render(
			<Checkbox isSelected={false} onChange={onChange}>
				Kampus
			</Checkbox>,
		)
		await userEvent.click(screen.getByRole("checkbox", { name: "Kampus" }))
		expect(onChange).toHaveBeenCalledWith(true)
	})

	it("bisa dioperasikan dengan papan ketik memakai spasi", async () => {
		const onChange = vi.fn()
		render(
			<Checkbox isSelected={false} onChange={onChange}>
				Mal
			</Checkbox>,
		)
		await userEvent.tab()
		expect(screen.getByRole("checkbox", { name: "Mal" })).toHaveFocus()
		await userEvent.keyboard(" ")
		expect(onChange).toHaveBeenCalledWith(true)
	})

	it("tidak bereaksi saat dinonaktifkan", async () => {
		const onChange = vi.fn()
		render(
			<Checkbox isDisabled isSelected={false} onChange={onChange}>
				Sekolah
			</Checkbox>,
		)
		await userEvent.click(screen.getByRole("checkbox", { name: "Sekolah" }))
		expect(onChange).not.toHaveBeenCalled()
	})

	it("menampilkan label sangat panjang sebagai nama kotak", () => {
		const long = "L".repeat(250)
		render(
			<Checkbox isSelected={false} onChange={() => undefined}>
				{long}
			</Checkbox>,
		)
		expect(screen.getByRole("checkbox", { name: long })).toBeInTheDocument()
	})
})

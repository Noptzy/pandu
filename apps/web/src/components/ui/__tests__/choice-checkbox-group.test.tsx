import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { ChoiceCheckboxGroup } from "../choice-checkbox-group.tsx"
import type { ChoiceItem } from "../choice-group.tsx"

const ITEMS: ChoiceItem[] = [
	{ value: "mahasiswa", label: "Mahasiswa" },
	{ value: "pekerja_kantor", label: "Pekerja kantor" },
	{ value: "keluarga", label: "Keluarga" },
]

function setup(value: string[] = [], items = ITEMS) {
	const onChange = vi.fn()
	render(
		<ChoiceCheckboxGroup
			name="customers"
			label="Pelanggan utama"
			items={items}
			value={value}
			onChange={onChange}
		/>,
	)
	return { onChange }
}

describe("ChoiceCheckboxGroup", () => {
	it("renders a named group with one checkbox per choice", () => {
		setup()
		expect(screen.getByRole("group", { name: "Pelanggan utama" })).toBeInTheDocument()
		expect(screen.getAllByRole("checkbox")).toHaveLength(3)
	})

	it("starts with nothing checked, which is allowed", () => {
		setup()
		for (const box of screen.getAllByRole("checkbox")) expect(box).not.toBeChecked()
	})

	it("checks every value it is given", () => {
		setup(["mahasiswa", "keluarga"])
		expect(screen.getByRole("checkbox", { name: "Mahasiswa" })).toBeChecked()
		expect(screen.getByRole("checkbox", { name: "Pekerja kantor" })).not.toBeChecked()
		expect(screen.getByRole("checkbox", { name: "Keluarga" })).toBeChecked()
	})

	it("reports the new list when a choice is added", async () => {
		const user = userEvent.setup()
		const { onChange } = setup(["mahasiswa"])
		await user.click(screen.getByRole("checkbox", { name: "Keluarga" }))
		expect(onChange).toHaveBeenCalledWith(["mahasiswa", "keluarga"])
	})

	it("reports an empty list when the last choice is removed", async () => {
		const user = userEvent.setup()
		const { onChange } = setup(["mahasiswa"])
		await user.click(screen.getByRole("checkbox", { name: "Mahasiswa" }))
		expect(onChange).toHaveBeenCalledWith([])
	})

	it("toggles with the space key", async () => {
		const user = userEvent.setup()
		const { onChange } = setup()
		screen.getByRole("checkbox", { name: "Keluarga" }).focus()
		await user.keyboard(" ")
		expect(onChange).toHaveBeenCalledWith(["keluarga"])
	})

	it("renders nothing to check for an empty list", () => {
		setup([], [])
		expect(screen.queryAllByRole("checkbox")).toHaveLength(0)
	})
})

describe("ChoiceCheckboxGroup errors", () => {
	it("links the group to its error text and marks it invalid", () => {
		render(
			<>
				<ChoiceCheckboxGroup
					name="customers"
					label="Pelanggan utama"
					items={ITEMS}
					value={[]}
					onChange={vi.fn()}
					isInvalid
					describedBy="err-customers"
				/>
				<p id="err-customers">Pilih minimal satu</p>
			</>,
		)
		const group = screen.getByRole("group", { name: "Pelanggan utama" })
		expect(group).toHaveAccessibleDescription("Pilih minimal satu")
		expect(group).toHaveAttribute("data-invalid", "true")
	})

	it("gives every choice a 48 px touch target", () => {
		setup()
		for (const box of screen.getAllByRole("checkbox")) {
			expect(box.closest("label")).toHaveClass("h-12")
		}
	})
})

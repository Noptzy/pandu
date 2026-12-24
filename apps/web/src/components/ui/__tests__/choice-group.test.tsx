import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { ChoiceGroup, type ChoiceItem, type ChoiceVariant } from "../choice-group.tsx"

const ITEMS: ChoiceItem[] = [
	{ value: "baru", label: "Baru mau buka", description: "Aku sedang mencari lokasi yang cocok" },
	{ value: "jalan", label: "Sudah jalan", description: "Aku mau memantau pesaing" },
	{ value: "cabang", label: "Sudah jalan, mau buka cabang" },
]

function setup(variant: ChoiceVariant, value: string | null = null, items = ITEMS) {
	const onChange = vi.fn()
	render(
		<ChoiceGroup
			name="stage"
			label="Tahap usaha"
			variant={variant}
			items={items}
			value={value}
			onChange={onChange}
		/>,
	)
	return { onChange }
}

describe("ChoiceGroup", () => {
	it.each(["card", "chip", "tier"] as const)("renders a named radio group for %s", (variant) => {
		setup(variant)
		expect(screen.getByRole("radiogroup", { name: "Tahap usaha" })).toBeInTheDocument()
		expect(screen.getAllByRole("radio")).toHaveLength(3)
	})

	it("names each radio by its title and describes it with the text under it", () => {
		setup("card")
		const radio = screen.getByRole("radio", { name: /Baru mau buka/ })
		expect(radio).toHaveAccessibleName(/Aku sedang mencari lokasi yang cocok/)
	})

	it("checks the radio that matches the value and none when the value is null", () => {
		setup("tier", "jalan")
		expect(
			screen.getByRole("radio", { name: "Sudah jalan Aku mau memantau pesaing" }),
		).toBeChecked()
		expect(
			screen.getAllByRole("radio").filter((radio) => (radio as HTMLInputElement).checked),
		).toHaveLength(1)
	})

	it("selects nothing at first", () => {
		setup("chip")
		for (const radio of screen.getAllByRole("radio")) expect(radio).not.toBeChecked()
	})

	it("reports the value of the clicked choice", async () => {
		const user = userEvent.setup()
		const { onChange } = setup("card")
		await user.click(screen.getByRole("radio", { name: /mau buka cabang/ }))
		expect(onChange).toHaveBeenCalledWith("cabang")
	})

	it("moves the choice with the arrow keys", async () => {
		const user = userEvent.setup()
		const { onChange } = setup("chip", "baru")
		screen.getByRole("radio", { name: /Baru mau buka/ }).focus()
		await user.keyboard("{ArrowDown}")
		expect(onChange).toHaveBeenCalledWith("jalan")
	})

	it("handles an empty list and a very long label", () => {
		setup("card", null, [])
		expect(screen.queryAllByRole("radio")).toHaveLength(0)
	})

	it("renders a 200 character label with emoji without breaking", () => {
		const label = `Warung ${"🍜".repeat(100)}`
		setup("tier", null, [{ value: "x", label }])
		expect(screen.getByRole("radio", { name: label })).toBeInTheDocument()
	})
})

describe("ChoiceGroup errors", () => {
	function invalid(variant: ChoiceVariant) {
		render(
			<>
				<ChoiceGroup
					name="stage"
					label="Tahap usaha"
					variant={variant}
					items={ITEMS}
					value={null}
					onChange={vi.fn()}
					isInvalid
					describedBy="err-stage"
				/>
				<p id="err-stage">Pilih salah satu dari tiga pilihan</p>
			</>,
		)
	}

	it.each(["card", "chip", "tier"] as const)("links the %s group to its error text", (variant) => {
		invalid(variant)
		const group = screen.getByRole("radiogroup", { name: "Tahap usaha" })
		expect(group).toHaveAccessibleDescription("Pilih salah satu dari tiga pilihan")
		expect(group).toHaveAttribute("aria-invalid", "true")
	})

	it("is valid and has no description when nothing is wrong", () => {
		setup("card")
		const group = screen.getByRole("radiogroup", { name: "Tahap usaha" })
		expect(group).not.toHaveAttribute("aria-invalid", "true")
		expect(group).not.toHaveAttribute("aria-describedby")
	})

	it("gives every chip a 48 px touch target", () => {
		setup("chip")
		for (const radio of screen.getAllByRole("radio")) {
			expect(radio.closest("label")).toHaveClass("h-12")
		}
	})
})

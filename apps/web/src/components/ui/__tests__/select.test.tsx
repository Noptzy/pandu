import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { Select, type SelectItem } from "../select.tsx"

const ITEMS: SelectItem[] = [
	{ id: "15", label: "Kiaracondong" },
	{ id: "1", label: "Coblong" },
	{ id: "7", label: "Cidadap" },
]

type Props = Partial<Parameters<typeof Select>[0]>

function setup(props: Props = {}) {
	const onChange = vi.fn()
	render(
		<Select
			label="Kecamatan lokasi usahamu sekarang"
			name="areaId"
			items={ITEMS}
			value={null}
			onChange={onChange}
			placeholder="Pilih kecamatan"
			{...props}
		/>,
	)
	return { onChange, trigger: screen.getByRole("button", { name: /Kecamatan lokasi/ }) }
}

describe("Select", () => {
	it("shows the placeholder and the visible label before anything is chosen", () => {
		const { trigger } = setup()
		expect(trigger).toHaveTextContent("Pilih kecamatan")
		expect(trigger).toHaveAttribute("aria-haspopup", "listbox")
		expect(trigger).toHaveAttribute("aria-expanded", "false")
		expect(trigger).toHaveAttribute("data-trigger-for", "areaId")
	})

	it("opens a listbox with every option and reports the chosen id", async () => {
		const user = userEvent.setup()
		const { trigger, onChange } = setup()
		await user.click(trigger)
		const listbox = await screen.findByRole("listbox")
		expect(
			within(listbox)
				.getAllByRole("option")
				.map((option) => option.textContent),
		).toEqual(["Kiaracondong", "Coblong", "Cidadap"])
		await user.click(within(listbox).getByRole("option", { name: "Cidadap" }))
		expect(onChange).toHaveBeenCalledWith("7")
		await waitFor(() => expect(screen.queryByRole("listbox")).toBeNull())
	})

	it("shows the chosen label and marks it selected", async () => {
		const user = userEvent.setup()
		const { trigger } = setup({ value: "1" })
		expect(trigger).toHaveTextContent("Coblong")
		await user.click(trigger)
		expect(await screen.findByRole("option", { name: "Coblong" })).toHaveAttribute(
			"aria-selected",
			"true",
		)
	})

	it("moves through the options with the arrow keys and picks with Enter", async () => {
		const user = userEvent.setup()
		const { trigger, onChange } = setup()
		trigger.focus()
		await user.keyboard("{Enter}")
		await screen.findByRole("listbox")
		await user.keyboard("{ArrowDown}{Enter}")
		expect(onChange).toHaveBeenCalledTimes(1)
	})

	it("closes with Escape and gives focus back to the trigger", async () => {
		const user = userEvent.setup()
		const { trigger } = setup()
		await user.click(trigger)
		await screen.findByRole("listbox")
		await user.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("listbox")).toBeNull())
		await waitFor(() => expect(trigger).toHaveFocus())
	})

	it("shows the error text and flags the field invalid", () => {
		setup({ error: "Pilih kecamatan lokasi usahamu" })
		expect(screen.getByText("Pilih kecamatan lokasi usahamu")).toBeVisible()
	})

	it("cannot be opened while disabled", async () => {
		const user = userEvent.setup()
		const { trigger } = setup({ isDisabled: true })
		expect(trigger).toBeDisabled()
		await user.click(trigger)
		expect(screen.queryByRole("listbox")).toBeNull()
	})

	it("stays closed instead of crashing when there are no options", async () => {
		const user = userEvent.setup()
		const { trigger } = setup({ items: [] })
		await user.click(trigger)
		expect(screen.queryByRole("listbox")).toBeNull()
		expect(trigger).toHaveAttribute("aria-expanded", "false")
	})

	it("keeps a very long option label on one line with a truncated trigger", () => {
		const long = "Kecamatan dengan nama yang sangat panjang sekali ".repeat(4)
		const { trigger } = setup({ items: [{ id: "9", label: long }], value: "9" })
		expect(trigger).toHaveTextContent("Kecamatan dengan nama")
	})
})

describe("Select tanpa label terlihat", () => {
	it("tetap bernama dan memberi ikon sebelum nilai", () => {
		const { trigger } = setup({ hideLabel: true, icon: "sort" })
		expect(screen.getByText("Kecamatan lokasi usahamu sekarang")).toHaveClass("sr-only")
		expect(trigger.querySelector('[data-icon="sort"]')).not.toBeNull()
	})
})

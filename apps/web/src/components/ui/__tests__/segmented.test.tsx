import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useState } from "react"
import { describe, expect, it, vi } from "vitest"
import { Segmented, type SegmentedProps } from "../segmented.tsx"

const PILL = "span.absolute.bg-surface, div.absolute.bg-surface"

const items = [
	{ id: "porsi", label: "Porsi" },
	{ id: "gelas", label: "Gelas" },
	{ id: "pcs", label: "Pcs" },
]

type HarnessProps = Partial<Omit<SegmentedProps, "value">> & { initial?: string }

function Harness({ initial = "porsi", ...rest }: HarnessProps) {
	const [value, setValue] = useState(initial)
	return <Segmented label="Satuan" items={items} {...rest} value={value} onChange={setValue} />
}

describe("Segmented as radios", () => {
	it("is a named radio group with one radio per item", () => {
		render(<Harness />)
		expect(screen.getByRole("radiogroup", { name: "Satuan" })).toBeInTheDocument()
		expect(screen.getAllByRole("radio")).toHaveLength(3)
	})

	it("checks the radio that matches the value", () => {
		render(<Harness initial="gelas" />)
		expect(screen.getByRole("radio", { name: "Gelas" })).toBeChecked()
		expect(screen.getByRole("radio", { name: "Porsi" })).not.toBeChecked()
	})

	it("puts the sliding pill under the selected item only", async () => {
		const user = userEvent.setup()
		render(<Harness />)
		const pillOf = (name: string) => screen.getByText(name).closest("label")?.querySelector(PILL)
		expect(pillOf("Porsi")).not.toBeNull()
		expect(pillOf("Gelas")).toBeNull()
		await user.click(screen.getByText("Gelas"))
		expect(pillOf("Gelas")).not.toBeNull()
	})

	it("stretches the group and the items when full", () => {
		render(<Harness full />)
		expect(screen.getByRole("radiogroup")).toHaveClass("flex")
		expect(screen.getByRole("radiogroup")).not.toHaveClass("inline-flex")
		expect(screen.getByText("Porsi").closest("label")).toHaveClass("flex-1")
	})

	it("selects an item on click", async () => {
		const user = userEvent.setup()
		render(<Harness />)
		await user.click(screen.getByText("Pcs"))
		expect(screen.getByRole("radio", { name: "Pcs" })).toBeChecked()
		expect(screen.getByRole("radio", { name: "Porsi" })).not.toBeChecked()
	})

	it("moves the selection with the arrow keys and wraps around", async () => {
		const user = userEvent.setup()
		render(<Harness />)
		await user.tab()
		expect(screen.getByRole("radio", { name: "Porsi" })).toHaveFocus()
		await user.keyboard("{ArrowRight}")
		expect(screen.getByRole("radio", { name: "Gelas" })).toBeChecked()
		expect(screen.getByRole("radio", { name: "Gelas" })).toHaveFocus()
		await user.keyboard("{ArrowDown}")
		expect(screen.getByRole("radio", { name: "Pcs" })).toBeChecked()
		await user.keyboard("{ArrowRight}")
		expect(screen.getByRole("radio", { name: "Porsi" })).toBeChecked()
		await user.keyboard("{ArrowLeft}")
		expect(screen.getByRole("radio", { name: "Pcs" })).toBeChecked()
	})

	it("keeps only the selected radio in the tab order", async () => {
		const user = userEvent.setup()
		render(
			<>
				<Harness initial="gelas" />
				<button type="button">Sesudah</button>
			</>,
		)
		await user.tab()
		expect(screen.getByRole("radio", { name: "Gelas" })).toHaveFocus()
		await user.tab()
		expect(screen.getByRole("button", { name: "Sesudah" })).toHaveFocus()
	})

	it("marks keyboard focus on the item", async () => {
		const user = userEvent.setup()
		render(<Harness />)
		await user.tab()
		expect(screen.getByText("Porsi").closest("label")).toHaveAttribute("data-focus-visible", "true")
	})

	it("reports the id of the chosen item", async () => {
		const onChange = vi.fn()
		const user = userEvent.setup()
		render(<Segmented label="Satuan" items={items} value="porsi" onChange={onChange} />)
		await user.click(screen.getByText("Gelas"))
		expect(onChange).toHaveBeenCalledWith("gelas")
	})

	it("renders without crashing when there are no items", () => {
		render(<Segmented label="Satuan" items={[]} value="" onChange={() => undefined} />)
		expect(screen.getByRole("radiogroup", { name: "Satuan" })).toBeEmptyDOMElement()
		render(<Segmented mode="tab" label="Bagian" items={[]} value="" onChange={() => undefined} />)
		expect(screen.queryAllByRole("tab")).toHaveLength(0)
	})

	it("checks nothing when the value matches no item", () => {
		render(<Harness initial="tidak-ada" />)
		for (const radio of screen.getAllByRole("radio")) {
			expect(radio).not.toBeChecked()
		}
	})
})

describe("Segmented as tabs", () => {
	it("is a named tab list with one tab per item", () => {
		render(<Harness mode="tab" />)
		expect(screen.getByRole("tablist", { name: "Satuan" })).toBeInTheDocument()
		expect(screen.getAllByRole("tab")).toHaveLength(3)
	})

	it("selects the tab that matches the value", () => {
		render(<Harness mode="tab" initial="gelas" />)
		expect(screen.getByRole("tab", { name: "Gelas" })).toHaveAttribute("aria-selected", "true")
		expect(screen.getByRole("tab", { name: "Porsi" })).toHaveAttribute("aria-selected", "false")
	})

	it("selects a tab on click", async () => {
		const user = userEvent.setup()
		render(<Harness mode="tab" />)
		await user.click(screen.getByRole("tab", { name: "Pcs" }))
		expect(screen.getByRole("tab", { name: "Pcs" })).toHaveAttribute("aria-selected", "true")
		expect(screen.getByRole("tab", { name: "Porsi" })).toHaveAttribute("aria-selected", "false")
	})

	it("moves the selection with the arrow keys, Home and End", async () => {
		const user = userEvent.setup()
		render(<Harness mode="tab" />)
		await user.tab()
		expect(screen.getByRole("tab", { name: "Porsi" })).toHaveFocus()
		await user.keyboard("{ArrowRight}")
		expect(screen.getByRole("tab", { name: "Gelas" })).toHaveAttribute("aria-selected", "true")
		expect(screen.getByRole("tab", { name: "Gelas" })).toHaveFocus()
		await user.keyboard("{End}")
		expect(screen.getByRole("tab", { name: "Pcs" })).toHaveAttribute("aria-selected", "true")
		await user.keyboard("{ArrowRight}")
		expect(screen.getByRole("tab", { name: "Porsi" })).toHaveAttribute("aria-selected", "true")
		await user.keyboard("{ArrowLeft}")
		expect(screen.getByRole("tab", { name: "Pcs" })).toHaveAttribute("aria-selected", "true")
		await user.keyboard("{Home}")
		expect(screen.getByRole("tab", { name: "Porsi" })).toHaveAttribute("aria-selected", "true")
	})

	it("reports the id of the chosen tab as text", async () => {
		const onChange = vi.fn()
		const user = userEvent.setup()
		render(<Segmented mode="tab" label="Satuan" items={items} value="porsi" onChange={onChange} />)
		await user.click(screen.getByRole("tab", { name: "Pcs" }))
		expect(onChange).toHaveBeenCalledWith("pcs")
	})
})

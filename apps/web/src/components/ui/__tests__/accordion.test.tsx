import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it } from "vitest"
import { Accordion, type AccordionItem } from "../accordion.tsx"

const items: readonly AccordionItem[] = [
	{ id: "satu", question: "Pertanyaan satu?", answer: "Jawaban satu." },
	{ id: "dua", question: "Pertanyaan dua?", answer: "Jawaban dua." },
	{ id: "tiga", question: "Pertanyaan tiga?", answer: "Jawaban tiga." },
]

function trigger(question: string): HTMLElement {
	return screen.getByRole("button", { name: question })
}

function itemOf(question: string): HTMLElement {
	return trigger(question).closest("h3, h4")?.parentElement as HTMLElement
}

function manyItems(count: number): AccordionItem[] {
	return Array.from({ length: count }, (_, index) => ({
		id: `tanya-${index}`,
		question: `Pertanyaan ke ${index}?`,
		answer: `Jawaban ke ${index}.`,
	}))
}

describe("Accordion", () => {
	it.each([
		["md", "text-[14px]"],
		["lg", "text-[16px]"],
	] as const)("writes %s questions at their own size, only with tokens", (size, type) => {
		render(<Accordion items={items} headingLevel={4} size={size} />)
		expect(trigger("Pertanyaan satu?")).toHaveClass(type, "w-full", "font-semibold")
		expect(trigger("Pertanyaan satu?").className).not.toMatch(/#[0-9a-f]{3,8}|rgba?\(/i)
		expect(itemOf("Pertanyaan satu?")).toHaveClass("border-b", "border-border")
	})

	it("starts with the asked answer open", () => {
		render(<Accordion items={items} headingLevel={4} openId="dua" />)
		expect(screen.getByRole("region", { name: "Pertanyaan dua?" })).toBeVisible()
		expect(trigger("Pertanyaan satu?")).toHaveAttribute("aria-expanded", "false")
	})

	it("merges the caller class onto the group", () => {
		const { container } = render(
			<Accordion items={items} headingLevel={4} className="px-5 shadow-md" />,
		)

		expect(container.firstElementChild).toHaveClass("px-5", "shadow-md")
	})

	it.each([3, 4] as const)("wraps every button in a level %i heading", (level) => {
		render(<Accordion items={items} headingLevel={level} />)

		expect(screen.getAllByRole("heading", { level })).toHaveLength(items.length)
		expect(screen.queryAllByRole("heading", { level: level === 3 ? 4 : 3 })).toHaveLength(0)
	})

	it("keeps every question collapsed and every answer out of the page at first", () => {
		render(<Accordion items={items} headingLevel={4} />)

		for (const item of items) {
			expect(trigger(item.question)).toHaveAttribute("aria-expanded", "false")
		}
		expect(screen.queryAllByRole("region")).toHaveLength(0)
	})

	it("opens an answer on click, labels it with its question and closes it on a second click", async () => {
		const user = userEvent.setup()
		render(<Accordion items={items} headingLevel={4} />)
		const button = trigger("Pertanyaan satu?")

		await user.click(button)
		expect(button).toHaveAttribute("aria-expanded", "true")
		expect(screen.getByRole("region", { name: "Pertanyaan satu?" })).toHaveTextContent(
			"Jawaban satu.",
		)

		await user.click(button)
		expect(button).toHaveAttribute("aria-expanded", "false")
		expect(screen.queryByRole("region", { name: "Pertanyaan satu?" })).not.toBeInTheDocument()
	})

	it("lets several answers stay open at once", async () => {
		const user = userEvent.setup()
		render(<Accordion items={items} headingLevel={4} />)

		await user.click(trigger("Pertanyaan satu?"))
		await user.click(trigger("Pertanyaan dua?"))

		expect(trigger("Pertanyaan satu?")).toHaveAttribute("aria-expanded", "true")
		expect(trigger("Pertanyaan dua?")).toHaveAttribute("aria-expanded", "true")
		expect(screen.getAllByRole("region")).toHaveLength(2)
	})

	it("opens and closes with Enter and Space and moves through questions with Tab", async () => {
		const user = userEvent.setup()
		render(<Accordion items={items} headingLevel={4} />)

		for (const item of items) {
			await user.tab()
			expect(trigger(item.question)).toHaveFocus()
		}
		await user.tab({ shift: true })
		await user.tab({ shift: true })
		const first = trigger("Pertanyaan satu?")
		expect(first).toHaveFocus()
		await user.keyboard("{Enter}")
		expect(first).toHaveAttribute("aria-expanded", "true")
		await user.keyboard(" ")
		expect(first).toHaveAttribute("aria-expanded", "false")
	})

	it("turns the chevron through the expanded state instead of script", () => {
		render(<Accordion items={items} headingLevel={4} />)

		const chevron = trigger("Pertanyaan satu?").querySelector("svg[data-icon='down']")
		expect(chevron).toHaveClass("text-text-faint", "group-aria-expanded:rotate-180")
		expect(trigger("Pertanyaan satu?")).toHaveClass("group")
	})

	it("renders an empty group and no buttons when there are no items", () => {
		const { container } = render(<Accordion items={[]} headingLevel={4} />)

		expect(container.firstElementChild).toBeEmptyDOMElement()
		expect(screen.queryByRole("button")).not.toBeInTheDocument()
	})

	it("renders eighty items and keeps each independently openable", async () => {
		const user = userEvent.setup()
		render(<Accordion items={manyItems(80)} headingLevel={4} />)

		expect(screen.getAllByRole("button")).toHaveLength(80)
		await user.click(trigger("Pertanyaan ke 79?"))

		expect(screen.getByRole("region", { name: "Pertanyaan ke 79?" })).toHaveTextContent(
			"Jawaban ke 79.",
		)
		expect(trigger("Pertanyaan ke 0?")).toHaveAttribute("aria-expanded", "false")
	})

	it("keeps a 300 character question without spaces inside a shrinkable cell", () => {
		const question = `${"Pertanyaan".repeat(30)}?`
		render(<Accordion items={[{ id: "panjang", question, answer: "Jawab." }]} headingLevel={4} />)

		expect(trigger(question).querySelector("span")).toHaveClass("min-w-0")
	})

	it("renders an empty answer without crashing", async () => {
		const user = userEvent.setup()
		render(
			<Accordion items={[{ id: "kosong", question: "Kosong?", answer: "" }]} headingLevel={4} />,
		)

		await user.click(trigger("Kosong?"))

		expect(screen.getByRole("region", { name: "Kosong?" })).toBeInTheDocument()
	})

	it("writes emoji, percent, underscore and markup as plain text", async () => {
		const user = userEvent.setup()
		const question = "Harga 50% _murah_ ☕?"
		render(
			<Accordion
				items={[{ id: "aneh", question, answer: "100% aman 🙂 <b>bukan tebal</b>." }]}
				headingLevel={4}
			/>,
		)

		await user.click(trigger(question))

		const panel = screen.getByRole("region", { name: question })
		expect(panel).toHaveTextContent("100% aman 🙂 <b>bukan tebal</b>.")
		expect(panel.querySelector("b")).not.toBeInTheDocument()
	})
})

import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { METHOD_FAQ } from "@web/routes/peta/_constants/faq.ts"
import { afterEach, describe, expect, it } from "vitest"
import { Faq } from "../faq.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

const first = METHOD_FAQ[0]
const second = METHOD_FAQ[1]

function trigger(question: string): HTMLElement {
	return screen.getByRole("button", { name: question })
}

describe.each(["light", "dark"])("Faq in %s mode", (mode) => {
	it("renders the heading and one collapsed button per question", () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		render(<Faq items={METHOD_FAQ} />)

		expect(
			screen.getByRole("heading", { level: 3, name: "Pertanyaan yang sering muncul" }),
		).toBeInTheDocument()
		for (const item of METHOD_FAQ) {
			expect(trigger(item.question)).toHaveAttribute("aria-expanded", "false")
		}
	})

	it("styles questions and answers only with tokens", () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		render(<Faq items={METHOD_FAQ} />)

		const button = trigger(first?.question ?? "")
		expect(button).toHaveClass("text-left", "bg-transparent")
		expect(button.className).not.toMatch(/#[0-9a-f]{3,8}/i)
	})
})

describe("Faq", () => {
	it("renders one button per item the caller passes", () => {
		render(<Faq items={METHOD_FAQ} />)

		expect(screen.getAllByRole("button")).toHaveLength(METHOD_FAQ.length)
	})

	it("keeps every answer hidden until its question is opened", () => {
		render(<Faq items={METHOD_FAQ} />)

		for (const item of METHOD_FAQ) {
			expect(screen.queryByRole("region", { name: item.question })).not.toBeInTheDocument()
		}
	})

	it("opens an answer on click and labels it with its question", async () => {
		const user = userEvent.setup()
		render(<Faq items={METHOD_FAQ} />)

		await user.click(trigger(first?.question ?? ""))

		expect(trigger(first?.question ?? "")).toHaveAttribute("aria-expanded", "true")
		const panel = screen.getByRole("region", { name: first?.question })
		expect(panel).toBeVisible()
		expect(panel).toHaveTextContent(first?.answer ?? "")
	})

	it("closes an open answer on a second click", async () => {
		const user = userEvent.setup()
		render(<Faq items={METHOD_FAQ} />)
		const button = trigger(first?.question ?? "")

		await user.click(button)
		await user.click(button)

		expect(button).toHaveAttribute("aria-expanded", "false")
		expect(screen.queryByRole("region", { name: first?.question })).not.toBeInTheDocument()
	})

	it("lets several answers stay open at once", async () => {
		const user = userEvent.setup()
		render(<Faq items={METHOD_FAQ} />)

		await user.click(trigger(first?.question ?? ""))
		await user.click(trigger(second?.question ?? ""))

		expect(trigger(first?.question ?? "")).toHaveAttribute("aria-expanded", "true")
		expect(trigger(second?.question ?? "")).toHaveAttribute("aria-expanded", "true")
		expect(screen.getAllByRole("region")).toHaveLength(2)
	})

	it("opens and closes with Enter and Space from the keyboard", async () => {
		const user = userEvent.setup()
		render(<Faq items={METHOD_FAQ} />)

		await user.tab()
		const button = trigger(first?.question ?? "")
		expect(button).toHaveFocus()
		await user.keyboard("{Enter}")
		expect(button).toHaveAttribute("aria-expanded", "true")
		await user.keyboard(" ")
		expect(button).toHaveAttribute("aria-expanded", "false")
	})

	it("moves focus through the questions in order with Tab", async () => {
		const user = userEvent.setup()
		render(<Faq items={METHOD_FAQ} />)

		for (const item of METHOD_FAQ) {
			await user.tab()
			expect(trigger(item.question)).toHaveFocus()
		}
	})

	it("shows the full answer of every item once all are opened", async () => {
		const user = userEvent.setup()
		render(<Faq items={METHOD_FAQ} />)

		for (const item of METHOD_FAQ) {
			await user.click(trigger(item.question))
		}

		for (const item of METHOD_FAQ) {
			expect(screen.getByRole("region", { name: item.question })).toHaveTextContent(item.answer)
		}
	})

	it("wraps each button in a level four heading under the level three section title", () => {
		render(<Faq items={METHOD_FAQ} />)

		expect(screen.getAllByRole("heading", { level: 4 })).toHaveLength(METHOD_FAQ.length)
		expect(screen.getAllByRole("heading", { level: 3 })).toHaveLength(1)
	})

	it("renders only the heading when the list is empty", () => {
		render(<Faq items={[]} />)

		expect(screen.getByRole("heading", { level: 3 })).toBeInTheDocument()
		expect(screen.queryByRole("button")).not.toBeInTheDocument()
	})

	it("renders a single item without adding the drawer questions", async () => {
		const user = userEvent.setup()
		render(<Faq items={[{ id: "satu", question: "Satu?", answer: "Satu jawaban." }]} />)

		expect(screen.getAllByRole("button")).toHaveLength(1)
		await user.click(screen.getByRole("button", { name: "Satu?" }))
		expect(screen.getByRole("region", { name: "Satu?" })).toHaveTextContent("Satu jawaban.")
	})

	it("renders many items and keeps each one independently openable", async () => {
		const user = userEvent.setup()
		const items = Array.from({ length: 80 }, (_, index) => ({
			id: `tanya-${index}`,
			question: `Pertanyaan ke ${index}?`,
			answer: `Jawaban ke ${index}.`,
		}))
		render(<Faq items={items} />)

		expect(screen.getAllByRole("button")).toHaveLength(80)
		await user.click(trigger("Pertanyaan ke 79?"))
		expect(screen.getByRole("region", { name: "Pertanyaan ke 79?" })).toHaveTextContent(
			"Jawaban ke 79.",
		)
		expect(trigger("Pertanyaan ke 0?")).toHaveAttribute("aria-expanded", "false")
	})

	it("keeps a 300 character question without spaces inside a shrinkable cell", () => {
		const question = `${"Pertanyaan".repeat(30)}?`
		render(<Faq items={[{ id: "panjang", question, answer: "Jawab." }]} />)

		const button = trigger(question)
		expect(button.querySelector("span")).toHaveClass("min-w-0")
		expect(button).toHaveClass("w-full", "justify-between")
	})

	it("renders emoji, percent and underscore text as plain text", async () => {
		const user = userEvent.setup()
		const question = "Harga 50% _murah_ ☕?"
		render(<Faq items={[{ id: "aneh", question, answer: "100% aman 🙂 <b>bukan tebal</b>." }]} />)

		await user.click(trigger(question))

		const panel = screen.getByRole("region", { name: question })
		expect(panel).toHaveTextContent("100% aman 🙂 <b>bukan tebal</b>.")
		expect(panel.querySelector("b")).not.toBeInTheDocument()
	})
})

import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { AnswerParagraphs } from "../answer-paragraphs.tsx"
import { toParagraphs } from "../answer-text.ts"

describe("AnswerParagraphs", () => {
	it("memisahkan paragraf dan menebalkan bagian penting", () => {
		render(
			<AnswerParagraphs paragraphs={toParagraphs("**Coblong** unggul.\n\nCek lokasi.", null)} />,
		)
		expect(screen.getAllByRole("paragraph")).toHaveLength(2)
		expect(screen.getByText("Coblong")).toHaveClass("font-semibold")
	})

	it("menulis tag dari model sebagai teks biasa", () => {
		const { container } = render(
			<AnswerParagraphs paragraphs={toParagraphs("<img src=x onerror=alert(1)>", null)} />,
		)
		expect(container.querySelector("img")).toBeNull()
		expect(container).toHaveTextContent("<img src=x")
	})
})

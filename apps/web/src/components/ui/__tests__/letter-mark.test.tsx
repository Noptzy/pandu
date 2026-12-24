import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { LetterMark } from "../letter-mark.tsx"

describe("LetterMark", () => {
	it("memakai bentuk daun dan ukuran yang diminta", () => {
		const { rerender } = render(<LetterMark letter="A" />)
		expect(screen.getByText("A")).toHaveClass("rounded-leaf", "size-6", "bg-accent")
		rerender(<LetterMark letter="B" size="sm" tone="soft" className="mr-2" />)
		expect(screen.getByText("B")).toHaveClass("size-5", "bg-accent-soft", "mr-2")
	})
})

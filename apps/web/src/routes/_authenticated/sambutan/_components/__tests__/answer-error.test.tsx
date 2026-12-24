import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { AnswerError } from "../answer-error.tsx"

describe("AnswerError", () => {
	it("keeps an empty alert region when there is no message", () => {
		render(<AnswerError id="err-stage" message={undefined} />)
		expect(screen.getByRole("alert")).toBeEmptyDOMElement()
	})

	it("shows the message in the alert", () => {
		render(<AnswerError id="err-stage" message="Pilih satu jenis usaha" className="mt-2" />)
		expect(screen.getByRole("alert")).toHaveTextContent("Pilih satu jenis usaha")
		expect(screen.getByRole("alert")).toHaveClass("mt-2")
		expect(screen.getByText("Pilih satu jenis usaha")).toHaveClass("text-danger")
	})

	it("shows nothing for an empty string", () => {
		render(<AnswerError id="err-stage" message="" />)
		expect(screen.getByRole("alert")).toBeEmptyDOMElement()
	})

	it("carries the id the answer group points to", () => {
		render(<AnswerError id="err-fnbType" message="Pilih satu jenis usaha" />)
		expect(screen.getByRole("alert")).toHaveAttribute("id", "err-fnbType")
	})
})

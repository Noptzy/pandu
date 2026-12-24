import { render } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { Spinner } from "../spinner.tsx"

describe("Spinner", () => {
	it("is decorative and spins", () => {
		const { container } = render(<Spinner />)
		const spinner = container.firstElementChild
		expect(spinner).toHaveAttribute("aria-hidden", "true")
		expect(spinner).toHaveClass("animate-[spin_700ms_linear_infinite]", "rounded-full")
	})

	it("accepts an extra class that wins over the default size", () => {
		const { container } = render(<Spinner className="size-6" />)
		expect(container.firstElementChild).toHaveClass("size-6")
		expect(container.firstElementChild).not.toHaveClass("size-[15px]")
	})
})

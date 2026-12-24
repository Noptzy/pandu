import { render, screen } from "@testing-library/react"
import { WELCOME_STEPS } from "@web/routes/_authenticated/sambutan/_constants/welcome-copy.ts"
import { describe, expect, it } from "vitest"
import { StepHeading } from "../step-heading.tsx"

describe("StepHeading", () => {
	it.each(WELCOME_STEPS)("renders the title and lead of $name", (step) => {
		render(<StepHeading step={step} />)
		const heading = screen.getByRole("heading", { level: 1, name: step.title })
		expect(heading).toHaveAttribute("id", step.headingId)
		expect(screen.getByText(step.lead)).toBeInTheDocument()
	})

	it("can take focus from code but not from the Tab key", () => {
		render(<StepHeading step={WELCOME_STEPS[0]} />)
		expect(screen.getByRole("heading", { level: 1 })).toHaveAttribute("tabindex", "-1")
	})
})

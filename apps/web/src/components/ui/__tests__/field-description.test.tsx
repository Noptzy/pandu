import { render, screen } from "@testing-library/react"
import { Input, Label, TextField } from "react-aria-components"
import { describe, expect, it } from "vitest"
import { FieldDescription } from "../field-description.tsx"

function setup(live = false) {
	render(
		<TextField>
			<Label>Kata sandi</Label>
			<Input />
			<FieldDescription live={live}>Minimal 12 karakter</FieldDescription>
		</TextField>,
	)
}

describe("FieldDescription", () => {
	it("describes the field that contains it", () => {
		setup()
		const description = screen.getByText("Minimal 12 karakter")
		expect(screen.getByRole("textbox")).toHaveAccessibleDescription("Minimal 12 karakter")
		expect(description.tagName).toBe("P")
		expect(description).not.toHaveAttribute("aria-live")
	})

	it("announces its changes politely when asked to", () => {
		setup(true)
		expect(screen.getByText("Minimal 12 karakter")).toHaveAttribute("aria-live", "polite")
	})
})

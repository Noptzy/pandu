import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { StepForm } from "../step-form.tsx"

function setup() {
	const onSubmit = vi.fn()
	render(
		<StepForm onSubmit={onSubmit}>
			<label>
				Pilihan
				<input type="radio" name="tahap" value="baru" />
			</label>
			<button type="submit">Lanjut</button>
			<button type="button">Kembali</button>
		</StepForm>,
	)
	return { onSubmit, user: userEvent.setup() }
}

describe("StepForm", () => {
	it("submits once when the submit button is pressed and never reloads the page", async () => {
		const { onSubmit, user } = setup()
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(onSubmit).toHaveBeenCalledTimes(1)
	})

	it("submits when Enter is pressed on a radio inside the form", async () => {
		const { onSubmit, user } = setup()
		await user.click(screen.getByRole("radio"))
		await user.keyboard("{Enter}")
		expect(onSubmit).toHaveBeenCalledTimes(1)
	})

	it("does not submit for a plain button", async () => {
		const { onSubmit, user } = setup()
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		expect(onSubmit).not.toHaveBeenCalled()
	})
})

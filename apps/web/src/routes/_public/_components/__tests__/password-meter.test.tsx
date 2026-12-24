import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useAppForm } from "@web/components/ui/form"
import { describe, expect, it } from "vitest"
import { PasswordMeter } from "../password-meter.tsx"

function Harness() {
	const form = useAppForm({ defaultValues: { password: "" } })
	return (
		<form.AppForm>
			<form.AppField name="password">
				{(field) => (
					<field.FieldPassword label="Kata sandi">
						<PasswordMeter />
					</field.FieldPassword>
				)}
			</form.AppField>
		</form.AppForm>
	)
}

const level = () => document.querySelector("[data-level]")?.getAttribute("data-level")

describe("PasswordMeter", () => {
	it("mengikuti kata sandi yang diketik", async () => {
		const user = userEvent.setup()
		render(<Harness />)
		expect(level()).toBe("0")
		expect(screen.getByText("Minimal 12 karakter")).toBeInTheDocument()
		await user.type(screen.getByLabelText("Kata sandi"), "pendek")
		expect(level()).toBe("1")
		expect(screen.getByText("Kurang 6 karakter lagi")).toBeInTheDocument()
		await user.type(screen.getByLabelText("Kata sandi"), " tapi panjang")
		expect(level()).toBe("3")
		expect(screen.getByText("Kuat")).toBeInTheDocument()
	})
})

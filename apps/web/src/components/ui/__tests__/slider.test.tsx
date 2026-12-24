import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { Slider } from "../slider.tsx"

function setup(props: { hint?: string; value?: number } = {}) {
	const onChange = vi.fn()
	render(
		<Slider
			label="Margin per porsi"
			value={props.value ?? 15}
			hint={props.hint}
			maxValue={60}
			step={5}
			onChange={onChange}
		/>,
	)
	return { onChange, user: userEvent.setup() }
}

describe("Slider", () => {
	it("menamai geseran, menulis nilainya, dan menautkan petunjuk", () => {
		setup({ hint: "Makin tinggi makin baik" })
		expect(screen.getByRole("slider", { name: "Margin per porsi" })).toHaveValue("15")
		expect(screen.getByRole("status")).toHaveTextContent("15")
		expect(screen.getByRole("slider")).toHaveAccessibleDescription("Makin tinggi makin baik")
	})

	it("bisa digeser dengan papan ketik sampai batas", async () => {
		const { onChange, user } = setup()
		await user.tab()
		await user.keyboard("{ArrowRight}")
		expect(onChange).toHaveBeenLastCalledWith(20)
		await user.keyboard("{End}")
		expect(onChange).toHaveBeenLastCalledWith(60)
	})

	it("tanpa petunjuk tidak membuat deskripsi kosong", () => {
		setup()
		expect(screen.getByRole("slider")).not.toHaveAccessibleDescription()
	})
})

import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { LinkButton } from "../link-button.tsx"

describe("LinkButton", () => {
	it("tampak seperti tautan tetapi tetap tombol", async () => {
		const onPress = vi.fn()
		render(<LinkButton onPress={onPress}>Coba lagi</LinkButton>)
		const button = screen.getByRole("button", { name: "Coba lagi" })
		expect(button).toHaveClass("underline", "text-accent")
		await userEvent.click(button)
		expect(onPress).toHaveBeenCalledOnce()
	})
})

import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { createRef } from "react"
import { describe, expect, it, vi } from "vitest"
import { PlainButton } from "../plain-button.tsx"

describe("PlainButton", () => {
	it("bisa ditekan lewat papan ketik dan diberi fokus dari luar", async () => {
		const onPress = vi.fn()
		const buttonRef = createRef<HTMLButtonElement>()
		render(
			<PlainButton buttonRef={buttonRef} onPress={onPress}>
				Buka
			</PlainButton>,
		)
		buttonRef.current?.focus()
		await userEvent.keyboard("{Enter}")
		expect(onPress).toHaveBeenCalledOnce()
	})

	it("diam saat dimatikan", async () => {
		const onPress = vi.fn()
		render(
			<PlainButton onPress={onPress} isDisabled>
				Buka
			</PlainButton>,
		)
		await userEvent.click(screen.getByRole("button"))
		expect(onPress).not.toHaveBeenCalled()
	})
})

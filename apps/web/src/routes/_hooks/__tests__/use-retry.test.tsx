import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { renderInRouter } from "@web/test-utils/render-app"
import { describe, expect, it, vi } from "vitest"
import { useRetry } from "../use-retry"

function Probe({ reset }: { reset: () => void }) {
	const retry = useRetry(reset)

	return (
		<button type="button" onClick={retry}>
			ulangi
		</button>
	)
}

describe("useRetry", () => {
	it("mereset batas galat lalu memuat ulang data rute", async () => {
		const order: string[] = []
		const reset = vi.fn(() => order.push("reset"))
		const router = renderInRouter(<Probe reset={reset} />)
		vi.spyOn(router, "invalidate").mockImplementation(async () => {
			order.push("invalidate")
		})

		await userEvent.click(await screen.findByRole("button", { name: "ulangi" }))

		expect(order).toEqual(["reset", "invalidate"])
	})

	it("tidak menjalankan apa pun sebelum ditekan", async () => {
		const reset = vi.fn()
		renderInRouter(<Probe reset={reset} />)

		await screen.findByRole("button", { name: "ulangi" })

		expect(reset).not.toHaveBeenCalled()
	})
})

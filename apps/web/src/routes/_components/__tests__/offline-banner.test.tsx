import { act, render, screen } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { OFFLINE_TEXT, OfflineBanner } from "../offline-banner.tsx"

afterEach(() => vi.restoreAllMocks())

describe("OfflineBanner", () => {
	it("says nothing while the connection is up", () => {
		render(<OfflineBanner />)

		expect(screen.queryByRole("status")).toBeNull()
	})

	it("appears when the connection drops and leaves when it returns", () => {
		render(<OfflineBanner />)
		const online = vi.spyOn(navigator, "onLine", "get").mockReturnValue(false)
		act(() => {
			window.dispatchEvent(new Event("offline"))
		})
		expect(screen.getByRole("status")).toHaveTextContent(OFFLINE_TEXT)

		online.mockReturnValue(true)
		act(() => {
			window.dispatchEvent(new Event("online"))
		})
		expect(screen.queryByRole("status")).toBeNull()
	})
})

import { act, renderHook } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { useOnline } from "../use-online.ts"

afterEach(() => vi.restoreAllMocks())

function goTo(online: boolean) {
	vi.spyOn(navigator, "onLine", "get").mockReturnValue(online)
	act(() => {
		window.dispatchEvent(new Event(online ? "online" : "offline"))
	})
}

describe("useOnline", () => {
	it("follows the browser when the connection drops and comes back", () => {
		const { result } = renderHook(() => useOnline())
		expect(result.current).toBe(true)

		goTo(false)
		expect(result.current).toBe(false)

		goTo(true)
		expect(result.current).toBe(true)
	})

	it("starts offline when the page opens without a connection", () => {
		vi.spyOn(navigator, "onLine", "get").mockReturnValue(false)

		expect(renderHook(() => useOnline()).result.current).toBe(false)
	})

	it("stops listening once unmounted", () => {
		const remove = vi.spyOn(window, "removeEventListener")

		renderHook(() => useOnline()).unmount()

		expect(remove.mock.calls.map(([name]) => name)).toEqual(
			expect.arrayContaining(["online", "offline"]),
		)
	})
})

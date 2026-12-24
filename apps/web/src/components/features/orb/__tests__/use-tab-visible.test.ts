import { act, renderHook } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { useTabVisible } from "../use-tab-visible.ts"
import { stubVisibility } from "./fake-observers.ts"

let visibility: ReturnType<typeof stubVisibility> | undefined

afterEach(() => {
	visibility?.restore()
	visibility = undefined
	vi.restoreAllMocks()
})

describe("useTabVisible", () => {
	it("is true while the tab is shown", () => {
		visibility = stubVisibility("visible")
		expect(renderHook(() => useTabVisible()).result.current).toBe(true)
	})

	it("is false when the tab starts hidden", () => {
		visibility = stubVisibility("hidden")
		expect(renderHook(() => useTabVisible()).result.current).toBe(false)
	})

	it("follows the tab being hidden and shown again", () => {
		visibility = stubVisibility("visible")
		const { result } = renderHook(() => useTabVisible())
		act(() => visibility?.set("hidden"))
		expect(result.current).toBe(false)
		act(() => visibility?.set("visible"))
		expect(result.current).toBe(true)
	})

	it("removes its listener on unmount", () => {
		visibility = stubVisibility("visible")
		const remove = vi.spyOn(document, "removeEventListener")
		renderHook(() => useTabVisible()).unmount()
		expect(remove).toHaveBeenCalledWith("visibilitychange", expect.any(Function))
	})
})

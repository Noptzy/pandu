import { act, renderHook } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useTheme } from "../use-theme.ts"

type ChangeListener = (event: MediaQueryListEvent) => void

function stubSystemTheme() {
	const listeners = new Set<ChangeListener>()
	vi.stubGlobal(
		"matchMedia",
		vi.fn(() => ({
			matches: false,
			addEventListener: (_type: string, listener: ChangeListener) => listeners.add(listener),
			removeEventListener: (_type: string, listener: ChangeListener) => listeners.delete(listener),
		})),
	)
	return {
		emit(dark: boolean) {
			for (const listener of listeners) listener({ matches: dark } as MediaQueryListEvent)
		},
		count: () => listeners.size,
	}
}

const root = document.documentElement

describe("useTheme", () => {
	let system: ReturnType<typeof stubSystemTheme>

	beforeEach(() => {
		localStorage.clear()
		root.classList.remove("dark")
		root.removeAttribute("data-theme")
		system = stubSystemTheme()
	})

	afterEach(() => {
		vi.restoreAllMocks()
		vi.unstubAllGlobals()
	})

	it("reads light mode when the html element has no dark class", () => {
		const { result } = renderHook(() => useTheme())
		expect(result.current.dark).toBe(false)
	})

	it("reads dark mode from the dark class set before first paint", () => {
		root.classList.add("dark")
		const { result } = renderHook(() => useTheme())
		expect(result.current.dark).toBe(true)
	})

	it("flips to dark in one toggle and remembers the choice", () => {
		const { result } = renderHook(() => useTheme())
		act(() => result.current.toggle())
		expect(result.current.dark).toBe(true)
		expect(root.classList.contains("dark")).toBe(true)
		expect(root.getAttribute("data-theme")).toBe("dark")
		expect(localStorage.getItem("pandu-tema")).toBe("gelap")
	})

	it("flips back to light on the next toggle and remembers it", () => {
		root.classList.add("dark")
		const { result } = renderHook(() => useTheme())
		act(() => result.current.toggle())
		expect(result.current.dark).toBe(false)
		expect(root.classList.contains("dark")).toBe(false)
		expect(root.getAttribute("data-theme")).toBe("light")
		expect(localStorage.getItem("pandu-tema")).toBe("terang")
	})

	it("keeps every mounted hook in sync", () => {
		const first = renderHook(() => useTheme())
		const second = renderHook(() => useTheme())
		act(() => first.result.current.toggle())
		expect(second.result.current.dark).toBe(true)
	})

	it("follows a system change while nothing was chosen", () => {
		const { result } = renderHook(() => useTheme())
		act(() => system.emit(true))
		expect(result.current.dark).toBe(true)
		expect(localStorage.getItem("pandu-tema")).toBeNull()
		act(() => system.emit(false))
		expect(result.current.dark).toBe(false)
	})

	it("ignores a system change after the user chose dark", () => {
		const { result } = renderHook(() => useTheme())
		act(() => result.current.toggle())
		act(() => system.emit(false))
		expect(result.current.dark).toBe(true)
	})

	it("ignores a system change after the user chose light", () => {
		root.classList.add("dark")
		const { result } = renderHook(() => useTheme())
		act(() => result.current.toggle())
		act(() => system.emit(true))
		expect(result.current.dark).toBe(false)
	})

	it("treats an unknown stored value as no choice", () => {
		localStorage.setItem("pandu-tema", "biru")
		const { result } = renderHook(() => useTheme())
		act(() => system.emit(true))
		expect(result.current.dark).toBe(true)
	})

	it("still follows the system when reading storage throws", () => {
		vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
			throw new Error("blocked")
		})
		const { result } = renderHook(() => useTheme())
		act(() => system.emit(true))
		expect(result.current.dark).toBe(true)
	})

	it("still flips the theme when writing storage throws", () => {
		vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
			throw new Error("quota")
		})
		const { result } = renderHook(() => useTheme())
		act(() => result.current.toggle())
		expect(result.current.dark).toBe(true)
		expect(root.classList.contains("dark")).toBe(true)
	})

	it("stops listening to the system after unmount", () => {
		const { unmount } = renderHook(() => useTheme())
		expect(system.count()).toBe(1)
		unmount()
		expect(system.count()).toBe(0)
	})
})

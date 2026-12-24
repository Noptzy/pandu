import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import {
	clearToasts,
	dismissToast,
	MAX_TOASTS,
	pushToast,
	TOAST_AUTO_CLOSE_MS,
	TOAST_FADE_MS,
	toastStore,
} from "../toast-store.ts"

function titles(): string[] {
	return toastStore.get().items.map((item) => item.title)
}

describe("toast store", () => {
	beforeEach(() => {
		vi.useFakeTimers()
		clearToasts()
	})

	afterEach(() => {
		clearToasts()
		vi.useRealTimers()
	})

	it("starts empty", () => {
		expect(toastStore.get().items).toEqual([])
	})

	it("adds a toast with a unique id and the given content", () => {
		const first = pushToast({ kind: "success", title: "Tersimpan", text: "Incaran baru" })
		const second = pushToast({ kind: "info", title: "Info" })

		expect(first).not.toBe(second)
		expect(toastStore.get().items[0]).toEqual({
			id: first,
			kind: "success",
			title: "Tersimpan",
			text: "Incaran baru",
			closing: false,
		})
	})

	it("keeps at most three toasts and drops the oldest first", () => {
		for (const title of ["a", "b", "c", "d", "e"]) pushToast({ kind: "danger", title })

		expect(MAX_TOASTS).toBe(3)
		expect(titles()).toEqual(["c", "d", "e"])
	})

	it("closes a success toast after 4.2 seconds and removes it after the fade", () => {
		pushToast({ kind: "success", title: "Tersimpan" })

		vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS - 1)
		expect(toastStore.get().items[0]?.closing).toBe(false)

		vi.advanceTimersByTime(1)
		expect(toastStore.get().items[0]?.closing).toBe(true)

		vi.advanceTimersByTime(TOAST_FADE_MS)
		expect(toastStore.get().items).toEqual([])
	})

	it("closes an info toast automatically", () => {
		pushToast({ kind: "info", title: "Info" })

		vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS + TOAST_FADE_MS)

		expect(toastStore.get().items).toEqual([])
	})

	it("keeps a danger toast until it is closed by hand", () => {
		const id = pushToast({ kind: "danger", title: "Gagal" })

		vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS * 10)
		expect(titles()).toEqual(["Gagal"])

		dismissToast(id)
		vi.advanceTimersByTime(TOAST_FADE_MS)
		expect(toastStore.get().items).toEqual([])
	})

	it("fades a dismissed toast before removing it", () => {
		const id = pushToast({ kind: "success", title: "Tersimpan" })

		dismissToast(id)
		expect(toastStore.get().items[0]?.closing).toBe(true)

		vi.advanceTimersByTime(TOAST_FADE_MS - 1)
		expect(titles()).toEqual(["Tersimpan"])

		vi.advanceTimersByTime(1)
		expect(titles()).toEqual([])
	})

	it("ignores an unknown id and a second dismiss", () => {
		const id = pushToast({ kind: "danger", title: "Gagal" })

		dismissToast("toast-unknown")
		dismissToast(id)
		dismissToast(id)
		vi.advanceTimersByTime(TOAST_FADE_MS)

		expect(toastStore.get().items).toEqual([])
	})

	it("does not let a dropped toast timer remove a newer toast", () => {
		pushToast({ kind: "success", title: "a" })
		vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS - 100)
		for (const title of ["b", "c", "d"]) pushToast({ kind: "danger", title })

		vi.advanceTimersByTime(TOAST_FADE_MS + 100)

		expect(titles()).toEqual(["b", "c", "d"])
		expect(toastStore.get().items.every((item) => !item.closing)).toBe(true)
	})

	it("clears every toast and its timer", () => {
		pushToast({ kind: "success", title: "a" })
		pushToast({ kind: "danger", title: "b" })

		clearToasts()
		pushToast({ kind: "danger", title: "c" })
		vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS * 2)

		expect(titles()).toEqual(["c"])
	})
})

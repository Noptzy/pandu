import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import {
	FOCUS_TARGET,
	focusNow,
	focusSoon,
	neighborOf,
	removeFocusTarget,
} from "../focus-target.ts"

function addTarget(name: string, tag = "button") {
	const node = document.createElement(tag)
	node.setAttribute("data-focus-target", name)
	node.setAttribute("tabindex", "-1")
	document.body.append(node)
	return node
}

beforeEach(() => {
	vi.useFakeTimers()
})

afterEach(() => {
	vi.useRealTimers()
	document.body.replaceChildren()
})

describe("neighborOf", () => {
	it("memilih kolom sesudahnya, atau sebelumnya bila yang dikeluarkan paling akhir", () => {
		expect(neighborOf([1, 2, 3], 1)).toBe(2)
		expect(neighborOf([1, 2, 3], 2)).toBe(3)
		expect(neighborOf([1, 2, 3], 3)).toBe(2)
	})

	it("memilih satu-satunya tetangga pada dua kecamatan", () => {
		expect(neighborOf([4, 9], 4)).toBe(9)
		expect(neighborOf([4, 9], 9)).toBe(4)
	})

	it("mengembalikan null bila tidak ada tetangga atau nomor tidak ada", () => {
		expect(neighborOf([5], 5)).toBeNull()
		expect(neighborOf([], 5)).toBeNull()
		expect(neighborOf([1, 2], 99)).toBeNull()
	})

	it("memperlakukan nomor 0 sebagai nomor sah", () => {
		expect(neighborOf([0, 1], 1)).toBe(0)
		expect(neighborOf([0, 1], 0)).toBe(1)
	})
})

describe("removeFocusTarget", () => {
	it("memberi nama unik per kecamatan", () => {
		expect(removeFocusTarget(3)).toBe("remove-3")
		expect(removeFocusTarget(0)).toBe("remove-0")
		expect(removeFocusTarget(3)).not.toBe(removeFocusTarget(30))
	})
})

describe("focusNow", () => {
	it("memindahkan fokus ke elemen bertanda dan melaporkan berhasil", () => {
		const node = addTarget("kartu")
		expect(focusNow("kartu")).toBe(true)
		expect(document.activeElement).toBe(node)
	})

	it("melaporkan gagal tanpa error bila elemen tidak ada", () => {
		expect(focusNow("tidak-ada")).toBe(false)
	})

	it("tidak menggulir halaman", () => {
		const node = addTarget("kartu")
		const focus = vi.spyOn(node, "focus")
		focusNow("kartu")
		expect(focus).toHaveBeenCalledWith({ preventScroll: true })
	})
})

describe("focusSoon", () => {
	it("menunggu sampai elemen muncul lalu memindahkan fokus", async () => {
		focusSoon(FOCUS_TARGET.card)
		await vi.advanceTimersByTimeAsync(100)
		const node = addTarget(FOCUS_TARGET.card, "h2")
		await vi.advanceTimersByTimeAsync(100)
		expect(document.activeElement).toBe(node)
	})

	it("berhenti mencoba setelah batas bingkai dan tidak error", async () => {
		focusSoon("tidak-pernah-ada")
		await vi.advanceTimersByTimeAsync(5000)
		expect(vi.getTimerCount()).toBe(0)
	})

	it("langsung berhasil bila elemen sudah ada", async () => {
		const node = addTarget(FOCUS_TARGET.compareBar, "section")
		focusSoon(FOCUS_TARGET.compareBar)
		await vi.advanceTimersByTimeAsync(50)
		expect(document.activeElement).toBe(node)
	})
})

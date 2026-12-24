import { renderHook } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { useAutoGrow } from "../use-auto-grow.ts"

function inputOf(height: number) {
	const input = document.createElement("textarea")
	Object.defineProperty(input, "scrollHeight", { value: height })
	return { current: input }
}

describe("useAutoGrow", () => {
	it("meninggi mengikuti isi dan kembali saat dikosongkan", () => {
		const ref = inputOf(96)
		const { rerender } = renderHook((value: string) => useAutoGrow(ref, true, value), {
			initialProps: "baris\nbaris",
		})
		expect(ref.current.style.height).toBe("96px")
		rerender("")
		expect(ref.current.style.height).toBe("auto")
	})

	it("tidak menyentuh tinggi saat dimatikan", () => {
		const ref = inputOf(96)
		renderHook(() => useAutoGrow(ref, false, "isi"))
		expect(ref.current.style.height).toBe("")
	})
})

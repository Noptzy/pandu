import { renderHook } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { useRequestKey } from "../use-request-key.ts"

describe("useRequestKey", () => {
	it("mempertahankan satu kunci selama formulir terbuka", () => {
		const hook = renderHook(() => useRequestKey())
		const first = hook.result.current
		hook.rerender()
		expect(hook.result.current).toBe(first)
	})

	it("memberi kunci baru untuk formulir yang dibuka lagi", () => {
		const first = renderHook(() => useRequestKey()).result.current
		expect(renderHook(() => useRequestKey()).result.current).not.toBe(first)
	})
})

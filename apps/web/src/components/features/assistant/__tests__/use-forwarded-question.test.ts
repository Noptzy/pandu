import { renderHook } from "@testing-library/react"
import { StrictMode } from "react"
import { describe, expect, it, vi } from "vitest"
import { useForwardedQuestion } from "../use-forwarded-question.ts"

function mount(forwarded: string | undefined) {
	const ask = vi.fn(() => true)
	const taken = vi.fn()
	const hook = renderHook(
		(props: { forwarded: string | undefined }) => useForwardedQuestion(props.forwarded, ask, taken),
		{ initialProps: { forwarded }, wrapper: StrictMode },
	)
	return { ask, taken, ...hook }
}

describe("useForwardedQuestion", () => {
	it("menjalankan pertanyaan dari alamat tepat sekali lalu meminta alamat dibersihkan", () => {
		const { ask, taken, rerender } = mount("Bandingkan Coblong")
		rerender({ forwarded: "Bandingkan Coblong" })
		expect(ask).toHaveBeenCalledExactlyOnceWith("Bandingkan Coblong")
		expect(taken).toHaveBeenCalledTimes(1)
	})

	it("tidak melakukan apa pun tanpa pertanyaan", () => {
		const { ask, taken } = mount(undefined)
		expect(ask).not.toHaveBeenCalled()
		expect(taken).not.toHaveBeenCalled()
	})

	it("menjalankan pertanyaan yang sama lagi setelah alamat sempat bersih", () => {
		const { ask, rerender } = mount("ulang")
		rerender({ forwarded: undefined })
		rerender({ forwarded: "ulang" })
		expect(ask).toHaveBeenCalledTimes(2)
	})
})

import { act, renderHook } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { COPY_NOTICE_MS, useCopyButton } from "../use-copy-button.ts"

const writeText = vi.fn<(text: string) => Promise<void>>()

beforeEach(() => {
	vi.useFakeTimers()
	writeText.mockReset().mockResolvedValue()
	vi.stubGlobal("navigator", { clipboard: { writeText } })
})

afterEach(() => {
	vi.useRealTimers()
	vi.unstubAllGlobals()
})

describe("useCopyButton", () => {
	it("memberi tahu sudah tersalin lalu kembali seperti semula", async () => {
		const { result } = renderHook(() => useCopyButton("isi jawaban"))
		await act(() => result.current.copy())
		expect(writeText).toHaveBeenCalledWith("isi jawaban")
		expect(result.current).toMatchObject({ tip: "Tersalin", icon: "check", isIdle: false })
		act(() => vi.advanceTimersByTime(COPY_NOTICE_MS))
		expect(result.current).toMatchObject({ tip: "Salin", isIdle: true })
	})

	it("jujur saat peramban menolak menyalin", async () => {
		writeText.mockRejectedValue(new Error("ditolak"))
		const { result } = renderHook(() => useCopyButton("isi"))
		await act(() => result.current.copy())
		expect(result.current.tip).toBe("Gagal menyalin")
	})

	it("menghitung ulang waktu tampil saat ditekan dua kali", async () => {
		const { result } = renderHook(() => useCopyButton("isi"))
		await act(() => result.current.copy())
		act(() => vi.advanceTimersByTime(COPY_NOTICE_MS - 100))
		await act(() => result.current.copy())
		act(() => vi.advanceTimersByTime(COPY_NOTICE_MS - 100))
		expect(result.current.tip).toBe("Tersalin")
	})
})

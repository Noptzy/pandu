import { act, renderHook } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { RASA_DEFAULTS } from "../rasa.ts"
import { resetRasa, setRasa } from "../rasa-store.ts"
import { useRasa } from "../use-rasa.ts"

const panel = vi.hoisted(() => ({ stop: vi.fn(), mount: vi.fn() }))

vi.mock("../rasa-dialkit.ts", () => ({ mountRasaDialKit: panel.mount }))

beforeEach(() => {
	panel.stop.mockReset()
	panel.mount.mockReset().mockReturnValue(panel.stop)
})

afterEach(() => {
	resetRasa()
	vi.unstubAllEnvs()
})

describe("useRasa", () => {
	it("mengembalikan nilai bawaan", () => {
		const { result } = renderHook(() => useRasa())
		expect(result.current).toEqual(RASA_DEFAULTS)
	})

	it("ikut berubah saat penyimpanan rasa berubah", () => {
		const { result } = renderHook(() => useRasa())
		act(() => setRasa({ ...RASA_DEFAULTS, orb: { ...RASA_DEFAULTS.orb, aliran: 12 } }))
		expect(result.current.orb.aliran).toBe(12)
	})

	it("tidak memuat panel di luar mode pengembangan", async () => {
		vi.stubEnv("MODE", "production")
		const { unmount } = renderHook(() => useRasa())
		await vi.dynamicImportSettled()
		unmount()
		expect(panel.mount).not.toHaveBeenCalled()
	})

	it("memuat panel satu kali di mode pengembangan", async () => {
		vi.stubEnv("MODE", "development")
		renderHook(() => useRasa())
		await vi.waitFor(() => expect(panel.mount).toHaveBeenCalledTimes(1))
	})

	it("melepas panel saat komponen dibuang", async () => {
		vi.stubEnv("MODE", "development")
		const { unmount } = renderHook(() => useRasa())
		await vi.waitFor(() => expect(panel.mount).toHaveBeenCalled())
		unmount()
		expect(panel.stop).toHaveBeenCalledTimes(1)
	})

	it("tidak memasang panel bila komponen dibuang sebelum muatan selesai", async () => {
		vi.stubEnv("MODE", "development")
		const { unmount } = renderHook(() => useRasa())
		unmount()
		await vi.dynamicImportSettled()
		expect(panel.mount).not.toHaveBeenCalled()
	})
})

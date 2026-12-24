import { act, renderHook } from "@testing-library/react"
import {
	ACCOUNT_PROMPT,
	accountPromptActions,
	accountPromptStore,
} from "@web/routes/peta/_stores/account-prompt-store.ts"
import { beforeEach, describe, expect, it } from "vitest"
import { useAccountPrompt } from "../use-account-prompt.ts"

beforeEach(() => accountPromptActions.close())

describe("useAccountPrompt", () => {
	it("tertutup dan tanpa judul saat tidak diminta", () => {
		const { result } = renderHook(() => useAccountPrompt())
		expect(result.current.isOpen).toBe(false)
		expect(result.current.title).toBe("")
	})

	it("memberi judul sesuai yang disimpan", () => {
		const { result } = renderHook(() => useAccountPrompt())
		act(() => accountPromptActions.open(ACCOUNT_PROMPT.save))
		expect(result.current.isOpen).toBe(true)
		expect(result.current.title).toBe("Menyimpan incaran butuh akun gratis")
		act(() => accountPromptActions.open(ACCOUNT_PROMPT.compare))
		expect(result.current.title).toBe("Menyimpan perbandingan butuh akun gratis")
	})

	it("menutup hanya saat diminta tertutup", () => {
		const { result } = renderHook(() => useAccountPrompt())
		act(() => accountPromptActions.open(ACCOUNT_PROMPT.save))
		act(() => result.current.setOpen(true))
		expect(accountPromptStore.get().kind).toBe("save")
		act(() => result.current.setOpen(false))
		expect(accountPromptStore.get().kind).toBeNull()
	})

	it("menyediakan teks tombol dan penutup langsung", () => {
		const { result } = renderHook(() => useAccountPrompt())
		expect(result.current.loginLabel).toBe("Masuk")
		expect(result.current.registerLabel).toBe("Daftar gratis")
		act(() => accountPromptActions.open(ACCOUNT_PROMPT.save))
		act(() => result.current.close())
		expect(result.current.isOpen).toBe(false)
	})
})

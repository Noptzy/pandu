import {
	goToBusiness,
	REGISTER_STEP,
	registerStore,
	resetRegister,
} from "@web/routes/_public/daftar/_stores/register-store.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { backToAccount } from "../register-navigation.ts"

beforeEach(() => resetRegister())

afterEach(() => {
	vi.useRealTimers()
	document.body.replaceChildren()
})

describe("backToAccount", () => {
	it("kembali ke langkah akun dan memfokuskan kolom nama", () => {
		vi.useFakeTimers()
		const input = document.createElement("input")
		input.name = "name"
		document.body.append(input)
		goToBusiness()
		backToAccount()
		expect(registerStore.get().step).toBe(REGISTER_STEP.account)
		vi.runAllTimers()
		expect(input).toHaveFocus()
	})
})

import { beforeEach, describe, expect, it } from "vitest"
import {
	goToAccount,
	goToBusiness,
	REGISTER_STEP,
	registerStore,
	resetRegister,
} from "../register-store.ts"

beforeEach(() => resetRegister())

describe("registerStore", () => {
	it("mulai di langkah akun", () => {
		expect(registerStore.get()).toEqual({ step: REGISTER_STEP.account, wentBack: false })
	})

	it("mengingat arah perpindahan langkah", () => {
		goToBusiness()
		expect(registerStore.get()).toEqual({ step: REGISTER_STEP.business, wentBack: false })
		goToAccount()
		expect(registerStore.get()).toEqual({ step: REGISTER_STEP.account, wentBack: true })
	})

	it("kembali ke awal saat direset", () => {
		goToBusiness()
		goToAccount()
		resetRegister()
		expect(registerStore.get().wentBack).toBe(false)
	})
})

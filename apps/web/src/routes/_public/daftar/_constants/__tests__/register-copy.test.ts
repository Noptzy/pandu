import { REGISTER_STEP } from "@web/routes/_public/daftar/_stores/register-store.ts"
import { describe, expect, it } from "vitest"
import { ACCOUNT_COPY, BUSINESS_COPY, STEP_STATUS } from "../register-copy.ts"

describe("register-copy", () => {
	it("menyebut langkah di tiap halaman", () => {
		expect(ACCOUNT_COPY.text).toContain("Langkah 1 dari 2")
		expect(BUSINESS_COPY.text).toContain("Langkah 2 dari 2")
	})

	it("hanya mengumumkan perpindahan ke langkah kedua", () => {
		expect(STEP_STATUS[REGISTER_STEP.account]).toBe("")
		expect(STEP_STATUS[REGISTER_STEP.business]).toBe("Langkah 2 dari 2, nama usaha")
	})
})

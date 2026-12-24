import { ACCOUNT_PROMPT } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { describe, expect, it } from "vitest"
import { ACCOUNT_PROMPT_COPY, ACCOUNT_PROMPT_TITLES } from "../account-prompt-copy.ts"

describe("ACCOUNT_PROMPT_TITLES", () => {
	it("punya judul ramah untuk tiap jenis ajakan", () => {
		for (const kind of Object.values(ACCOUNT_PROMPT)) {
			expect(ACCOUNT_PROMPT_TITLES[kind]).toMatch(/butuh akun gratis$/)
		}
	})

	it("tidak menjanjikan sesuatu yang belum ada", () => {
		expect(ACCOUNT_PROMPT_COPY.body).not.toMatch(/dibawa|otomatis/i)
		expect(ACCOUNT_PROMPT_COPY.login).toBe("Masuk")
		expect(ACCOUNT_PROMPT_COPY.register).toBe("Daftar gratis")
	})
})

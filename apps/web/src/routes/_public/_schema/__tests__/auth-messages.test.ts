import { FIELD_MESSAGES } from "@web/libs/api/field-messages.ts"
import { describe, expect, it } from "vitest"
import { AUTH_MESSAGES, BUSINESS_NAME_MESSAGES, PERSON_NAME_MESSAGES } from "../auth-messages.ts"

const SAME_AS_SERVER: [string, string][] = [
	["NAME_REQUIRED", AUTH_MESSAGES.nameRequired],
	["NAME_TOO_SHORT", AUTH_MESSAGES.nameTooShort],
	["NAME_TOO_LONG", AUTH_MESSAGES.nameTooLong],
	["NAME_INVALID", AUTH_MESSAGES.nameInvalid],
	["EMAIL_REQUIRED", AUTH_MESSAGES.emailRequired],
	["EMAIL_TOO_LONG", AUTH_MESSAGES.emailTooLong],
	["EMAIL_INVALID", AUTH_MESSAGES.emailInvalid],
	["PASSWORD_REQUIRED", AUTH_MESSAGES.passwordRequired],
	["PASSWORD_TOO_SHORT", AUTH_MESSAGES.passwordTooShort],
	["PASSWORD_TOO_LONG", AUTH_MESSAGES.passwordTooLong],
	["BUSINESS_NAME_REQUIRED", AUTH_MESSAGES.businessRequired],
	["BUSINESS_NAME_TOO_SHORT", AUTH_MESSAGES.businessTooShort],
	["BUSINESS_NAME_TOO_LONG", AUTH_MESSAGES.businessTooLong],
	["BUSINESS_NAME_INVALID", AUTH_MESSAGES.businessInvalid],
]

describe("AUTH_MESSAGES", () => {
	it.each(SAME_AS_SERVER)("sama dengan teks server untuk %s", (code, text) => {
		expect(FIELD_MESSAGES.get(code)).toBe(text)
	})

	it("memasangkan teks orang dan usaha ke aturan nama", () => {
		expect(PERSON_NAME_MESSAGES.required).toBe(AUTH_MESSAGES.nameRequired)
		expect(BUSINESS_NAME_MESSAGES.invalid).toBe(AUTH_MESSAGES.businessInvalid)
	})

	it("memakai bahasa Indonesia tanpa kata teknis", () => {
		for (const text of Object.values(AUTH_MESSAGES)) {
			expect(text).not.toMatch(/undefined|null|error|invalid/i)
		}
	})
})

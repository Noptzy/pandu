import { describe, expect, it } from "vitest"
import { isRetakeHref, validateWelcomeSearch, WELCOME_RETAKE_SEARCH } from "../welcome-retake.ts"

describe("validateWelcomeSearch", () => {
	it("keeps the retake flag", () => {
		expect(validateWelcomeSearch({ ulang: "ya" })).toEqual(WELCOME_RETAKE_SEARCH)
	})

	it.each([{}, { ulang: "tidak" }, { ulang: true }, { ulang: "YA" }, { lain: "ya" }])(
		"drops anything else: %j",
		(search) => {
			expect(validateWelcomeSearch(search)).toEqual({})
		},
	)
})

describe("isRetakeHref", () => {
	it.each(["/sambutan?ulang=ya", "/sambutan?x=1&ulang=ya", "/sambutan?ulang=ya#atas"])(
		"says yes to %s",
		(href) => {
			expect(isRetakeHref(href)).toBe(true)
		},
	)

	it.each([
		"/sambutan",
		"/sambutan?",
		"/sambutan?ulang=",
		"/sambutan?ulang=yaa",
		"/sambutan#?ulang=ya",
		"/ulang=ya",
		"",
	])("says no to %s", (href) => {
		expect(isRetakeHref(href)).toBe(false)
	})
})

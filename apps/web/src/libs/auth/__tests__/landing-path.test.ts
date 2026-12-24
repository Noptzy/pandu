import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { describe, expect, it } from "vitest"
import { HOME_PATH, LOGIN_PATH, landingPath, WELCOME_PATH } from "../landing-path.ts"

describe("landing paths", () => {
	it("names the three fixed destinations", () => {
		expect(HOME_PATH).toBe("/app/chat")
		expect(WELCOME_PATH).toBe("/sambutan")
		expect(LOGIN_PATH).toBe("/masuk")
	})
})

describe("landingPath", () => {
	it("sends a new user to the welcome screen whatever they asked for", () => {
		expect(landingPath(FRESH_SESSION, null)).toBe("/sambutan")
		expect(landingPath(FRESH_SESSION, "/app/peta")).toBe("/sambutan")
	})

	it("sends an onboarded user to the page they asked for", () => {
		expect(landingPath(ONBOARDED_SESSION, "/app/peta?x=1")).toBe("/app/peta?x=1")
	})

	it("sends an onboarded user home when they asked for nothing", () => {
		expect(landingPath(ONBOARDED_SESSION, null)).toBe("/app/chat")
	})
})

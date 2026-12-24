import { describe, expect, it } from "vitest"
import { authKeys, isAuthKey, isSessionKey } from "../keys.ts"

describe("authKeys", () => {
	it("nests every auth key under one root so one call can clear them all", () => {
		const keys = [
			authKeys.session,
			authKeys.login,
			authKeys.register,
			authKeys.logout,
			authKeys.forgotPassword,
			authKeys.resetPassword,
		]
		for (const key of keys) {
			expect(key[0]).toBe("auth")
		}
	})

	it("keeps the business keys apart from the auth root", () => {
		expect(authKeys.business).toEqual(["business"])
		expect(authKeys.saveBusiness).toEqual(["business", "save"])
		expect(authKeys.deleteBusiness).toEqual(["business", "delete"])
	})

	it("gives every key a different value", () => {
		const keys = Object.values(authKeys).map((key) => key.join("/"))
		expect(new Set(keys).size).toBe(keys.length)
	})
})

describe("isAuthKey", () => {
	it.each([
		[authKeys.session, true],
		[authKeys.login, true],
		[authKeys.logout, true],
		[["auth"], true],
		[["areas", "list"], false],
		[authKeys.business, false],
		[["authors"], false],
		[[], false],
		[undefined, false],
		[[null], false],
	])("says %j is auth: %s", (key, expected) => {
		expect(isAuthKey(key)).toBe(expected)
	})
})

describe("isSessionKey", () => {
	it.each([
		[authKeys.session, true],
		[["auth", "session"], true],
		[authKeys.login, false],
		[authKeys.logout, false],
		[["auth"], false],
		[["business", "session"], false],
		[["areas", "session"], false],
		[[], false],
		[undefined, false],
	])("says %j is the session key: %s", (key, expected) => {
		expect(isSessionKey(key)).toBe(expected)
	})
})
